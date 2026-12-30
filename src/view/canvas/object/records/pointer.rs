//! How the pointer and the keys reach a list, and how what they change reaches the canvas.

use std::rc::Rc;

use rune::{Drag, Key, KeyEvent, LiveRegion, Phase, Tx};

use super::act::{Act, Open, RecordsState, Spot, What, Words, steps_of};
use super::land::placed;
use super::plan::{Part, Plan, Sizes, View};
use crate::model::base::Id;
use crate::model::canvas::{Layout, Object, RecordValue, Records};
use crate::view::canvas::object::{Carry, ObjectLink};
use crate::view::messages::{CanvasRecordsMessages, fill};

/// How far a pointer moves before a press is a drag, in points of the drawing.
const SLOP: f32 = 4.0;
/// How near the edge of the view a drag scrolls it, and by how much.
const RIM: f32 = 28.0;
const STEP: f32 = 18.0;
/// How far a list grows by itself; beyond, it scrolls.
const MOST: [f32; 2] = [1_600.0, 1_200.0];
/// The days that a new bar has, the first one not counted.
const LONG: i64 = 4;

/// What a drag moves.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Hold {
    /// Nothing: a press on this part.
    Press(Part),
    /// A line of a table.
    Line(Id),
    /// A card.
    Card(Id),
    /// The start, the end or both of a bar.
    Bar(Id, [bool; 2]),
    /// A new bar, from where the drag began.
    Draw(Id),
    /// The edge of a column with its width.
    Edge(Id, f32),
}

impl Hold {
    /// What a press on a part takes hold of.
    fn of(part: &Part, area: [f32; 4], at: [f32; 2], list: &Records, first: f32) -> Hold {
        match part {
            Part::Handle(record) if list.sorts.is_empty() => Hold::Line(record.clone()),
            Part::Card(record) => Hold::Card(record.clone()),
            Part::Track(record)
                if list
                    .record(record)
                    .is_some_and(|r| list.days_of(r).is_none()) =>
            {
                Hold::Draw(record.clone())
            }
            Part::Bar(record) => {
                // A short bar keeps a middle to move it.
                let end = (area[2] / 4.0).clamp(2.0, 10.0);
                let sides = if at[0] < area[0] + end {
                    [true, false]
                } else if at[0] > area[0] + area[2] - end {
                    [false, true]
                } else {
                    [true, true]
                };
                Hold::Bar(record.clone(), sides)
            }
            Part::Edge(field) => {
                let is_first = list.fields().first().is_some_and(|f| f.id == *field);
                let own = list.field(field).map_or(0.0, |f| f.width);
                Hold::Edge(field.clone(), if is_first { first } else { own })
            }
            part => Hold::Press(part.clone()),
        }
    }
}

/// A press that goes on.
#[derive(Debug)]
pub(super) struct Grab {
    pub(super) hold: Hold,
    pub(super) from: [f32; 2],
    pub(super) at: [f32; 2],
    /// From the corner of what is held to the pointer.
    pub(super) grip: [f32; 2],
    /// Whether it is a drag by now.
    pub(super) moved: bool,
    /// The time that shows, which stays while a bar moves.
    pub(super) time: Option<[i64; 2]>,
    /// The list as it would be.
    pub(super) preview: Option<Records>,
    /// Whether the pointer holds it beside the list.
    pub(super) out: bool,
    /// Whether what was pressed was chosen before, or pressed twice.
    again: bool,
}

/// The list as a drag to this place would leave it.
pub(super) fn dragged(
    list: &Records,
    view: &View,
    hold: &Hold,
    [from, at]: [[f32; 2]; 2],
) -> Option<Records> {
    let mut new = list.clone();
    let plan = Plan::new(list, view);
    let section = |at: usize| -> Option<(Id, Option<RecordValue>)> {
        let field = list.section_field()?;
        Some((
            field.id.clone(),
            plan.sections.get(at)?.group.as_ref()?.value.clone(),
        ))
    };
    match hold {
        Hold::Press(_) => return None,
        Hold::Line(record) => {
            let (at, before) = plan.gap(at[1], Some(record), view.sizes.row)?;
            let values: Vec<_> = section(at).into_iter().collect();
            new.move_to(record, &values, before.as_ref()).ok()?;
        }
        Hold::Card(record) => {
            let (at, column, before) = plan.slot(at, Some(record))?;
            let field = list.column_field()?;
            let value = plan.columns.get(column)?.value.clone();
            let mut values: Vec<_> = section(at).into_iter().collect();
            values.push((field.id.clone(), value));
            new.move_to(record, &values, before.as_ref()).ok()?;
        }
        Hold::Bar(record, sides) => {
            let days = ((at[0] - from[0]) / plan.axis.day.max(1.0)).round() as i64;
            let [first, last] = list.days_of(list.record(record)?)?;
            let first = first + if sides[0] { days } else { 0 };
            let last = last + if sides[1] { days } else { 0 };
            // One end stops at the other.
            let days = match sides {
                [true, false] => [first.min(last), last],
                [false, true] => [first, last.max(first)],
                _ => [first, last],
            };
            new.set_days(record, days).ok()?;
        }
        Hold::Draw(record) => {
            let days = [from[0], at[0]].map(|x| plan.axis.at(x));
            new.set_days(record, [days[0].min(days[1]), days[0].max(days[1])])
                .ok()?;
        }
        Hold::Edge(field, width) => {
            new.set_width(field, width + at[0] - from[0]);
        }
    }
    Some(new)
}

/// Where a card or a line is while the pointer holds it beside the list, or that it came back.
fn beyond(list: &Records, view: &View, grab: &Grab, [left, top]: [f32; 2]) -> Option<Carry> {
    let (Hold::Card(record) | Hold::Line(record)) = &grab.hold else {
        return None;
    };
    let head = view.sizes.head();
    // The place in the object, which does not scroll.
    let at = [grab.at[0] - left, grab.at[1] - top + head];
    let within = [0, 1].map(|i| (0.0..=view.room[i] + [0.0, head][i]).contains(&at[i]));
    if within == [true; 2] {
        return Some(Carry::Back);
    }
    let size = card_size(list, view, record);
    let grip = match &grab.hold {
        Hold::Card(_) => grab.grip,
        // A line is held at its left end.
        _ => [view.sizes.gutter / 2.0, size[1] / 2.0],
    };
    Some(Carry::Hold {
        record: record.clone(),
        at,
        grip,
        size,
    })
}

/// The size of the card of a record, also where the list shows no cards.
fn card_size(list: &Records, view: &View, record: &Id) -> [f32; 2] {
    let plan = Plan::new(list, view);
    let item = plan.place(&Part::Card(record.clone()));
    item.map_or_else(
        || super::land::card_size(list, view.sizes),
        |item| [item.area[2], item.area[3]],
    )
}

/// The size that a changed list needs, if it was all to be seen before and is not any more.
pub(super) fn grown(
    old: &Records,
    new: &Records,
    size: [f32; 2],
    sizes: Sizes,
) -> Option<[f32; 2]> {
    let head = sizes.head();
    let need = |list: &Records| {
        let view = View {
            sizes,
            room: [size[0], size[1] - head],
            shows: [0.0; 2],
            time: None,
            today: None,
        };
        let [w, h] = Plan::new(list, &view).size;
        // Time has no end, so a time line scrolls.
        let w = if list.layout == Layout::Timeline {
            size[0]
        } else {
            w
        };
        [w, h + head]
    };
    let (before, now) = (need(old), need(new));
    let to = [0, 1].map(|i| {
        if before[i] <= size[i] + 1.0 {
            now[i].min(MOST[i]).max(size[i])
        } else {
            size[i]
        }
    });
    (to != size).then_some(to)
}

/// How the parts of a list reach the canvas.
pub(super) struct Wire<S> {
    pub(super) link: ObjectLink<S>,
    pub(super) key: Rc<str>,
    pub(super) messages: Rc<CanvasRecordsMessages>,
    pub(super) decimal: char,
    pub(super) sizes: Sizes,
    pub(super) size: [f32; 2],
    /// The day that it is, if the canvas says it.
    pub(super) today: Option<i64>,
}

impl<S> Clone for Wire<S> {
    fn clone(&self) -> Wire<S> {
        Wire {
            link: self.link.clone(),
            key: Rc::clone(&self.key),
            messages: Rc::clone(&self.messages),
            ..*self
        }
    }
}

impl<S: 'static> Wire<S> {
    pub(super) fn surface(&self) -> String {
        format!("{}/list", self.key)
    }

    pub(super) fn scroll(&self) -> String {
        format!("{}/scroll", self.key)
    }

    pub(super) fn field(&self) -> String {
        format!("{}/write", self.key)
    }

    pub(super) fn state<'a>(&self, s: &'a mut S) -> &'a mut RecordsState {
        &mut (self.link.state_mut)(s).records
    }

    fn list(&self, s: &S) -> Option<Records> {
        match (self.link.object)(s)? {
            Object::Records(list) => Some(list),
            _ => None,
        }
    }

    pub(super) fn view(&self, state: &RecordsState) -> View {
        view_of(state, self.sizes, self.size, self.today)
    }

    /// Hands on the changed list.
    fn change(&self, s: &mut S, old: &Records, new: Records, tx: &mut Tx) {
        if new != *old {
            let size = grown(old, &new, self.size, self.sizes);
            (self.link.change)(s, Object::Records(new), size, tx);
        }
    }

    /// Takes the text that the focus has left.
    pub(super) fn blurred(&self, s: &mut S, tx: &mut Tx) {
        self.change_by(s, Act::Finish, tx);
        // A text that cannot be there does not wait for a user who is elsewhere.
        self.state(s).draft = None;
    }

    /// Does something, and puts the keys where they belong then.
    pub(super) fn act(&self, s: &mut S, act: Act, tx: &mut Tx) {
        let what = |state: &RecordsState| state.draft.as_ref().map(|draft| draft.what.clone());
        let before = what(self.state(s));
        self.change_by(s, act, tx);
        let now = what(self.state(s));
        if now.is_some() && now != before {
            tx.focus(self.field(), false);
        } else if now.is_none() && before.is_some() {
            tx.focus(self.surface(), false);
        }
    }

    fn change_by(&self, s: &mut S, act: Act, tx: &mut Tx) {
        let Some(old) = self.list(s) else {
            return;
        };
        let mut new = old.clone();
        let words = Words {
            messages: &self.messages,
            decimal: self.decimal,
            today: self.today,
        };
        let state = self.state(s);
        let before = state.at.clone();
        state.act(&mut new, act, &words);
        let moved = state.at != before;
        let at = self.reveal(state, &new, moved);
        self.change(s, &old, new, tx);
        if let Some([x, y]) = at {
            tx.scroll_to(self.scroll(), x, y);
        }
    }

    /// Where to scroll so that the chosen part is in view.
    fn reveal(&self, state: &mut RecordsState, list: &Records, moved: bool) -> Option<[f32; 2]> {
        let spot = state.at.as_ref().filter(|_| moved)?;
        let part = match list.layout {
            Layout::Table => Part::Cell(spot.record.clone(), spot.field.clone()),
            Layout::Columns => Part::Card(spot.record.clone()),
            Layout::Timeline => Part::Track(spot.record.clone()),
        };
        let all = View {
            shows: [f32::MIN, f32::MAX],
            ..self.view(state)
        };
        let plan = Plan::new(list, &all);
        let [x, y, w, h] = plan.place(&part)?.area;
        let [left, top, wide, high] = state.scroll;
        if wide <= 0.0 || high <= 0.0 {
            return None;
        }
        let into = |at: f32, room: f32, from: f32, long: f32, fixed: f32| {
            at.min(from - fixed)
                .max((from + long - room).min(from - fixed))
                .max(0.0)
        };
        let to_y = into(top, high, y, h, plan.fixed[0]);
        // A line of the time line is wider than what shows; its bar decides.
        let to_x = match list.layout {
            Layout::Timeline => {
                let bar = plan.place(&Part::Bar(spot.record.clone()));
                bar.map_or(left, |bar| {
                    into(left, wide, bar.area[0], bar.area[2], plan.fixed[1])
                })
            }
            _ => into(left, wide, x, w, 0.0),
        };
        if [to_x, to_y] == [left, top] {
            return None;
        }
        state.scroll = [to_x, to_y, wide, high];
        Some([to_x, to_y])
    }

    pub(super) fn drag(&self, s: &mut S, drag: &Drag, tx: &mut Tx) {
        let at = [drag.x, drag.y];
        match drag.phase {
            _ if drag.cancelled() => {
                self.give_up(s, tx);
            }
            Phase::Down => {
                self.act(s, Act::Finish, tx);
                self.press(s, at, drag.clicks, tx);
            }
            Phase::Move => self.pull(s, at, tx),
            Phase::Up => self.let_go(s, tx),
        }
    }

    fn press(&self, s: &mut S, at: [f32; 2], clicks: u32, tx: &mut Tx) {
        let Some(list) = self.list(s) else {
            return;
        };
        let state = self.state(s);
        let view = self.view(state);
        let scrolled = [state.scroll[0], state.scroll[1]];
        let plan = Plan::new(&list, &view);
        let found = plan.at(at, scrolled);
        state.open = None;
        state.test = None;
        let spot = found.and_then(|item| spot_of(&item.part, &list));
        if state.pick.is_some() && state.pick != spot {
            state.pick = None;
        }
        let again = spot.is_some() && (state.at == spot || clicks > 1);
        if let Some(item) = found {
            let area = item.area;
            state.grab = Some(Grab {
                hold: Hold::of(&item.part, area, at, &list, plan.first),
                from: at,
                at,
                grip: [at[0] - area[0], at[1] - area[1]],
                moved: false,
                time: (list.layout == Layout::Timeline).then_some([plan.axis.from, plan.axis.to]),
                preview: None,
                out: false,
                again,
            });
        }
        if let Some(spot) = spot {
            state.at = Some(spot);
        }
        tx.focus(self.surface(), false);
    }

    fn pull(&self, s: &mut S, at: [f32; 2], tx: &mut Tx) {
        let Some(list) = self.list(s) else {
            return;
        };
        let state = self.state(s);
        let mut view = self.view(state);
        // Whatever a drag reaches counts, not only what shows.
        view.shows = [f32::MIN, f32::MAX];
        let [left, top, wide, high] = state.scroll;
        let Some(grab) = &mut state.grab else {
            return;
        };
        let way = [at[0] - grab.from[0], at[1] - grab.from[1]];
        grab.moved |= way[0].hypot(way[1]) > SLOP;
        grab.at = at;
        if !grab.moved || matches!(grab.hold, Hold::Press(_)) {
            return;
        }
        // A card goes where its middle is, not where it was taken.
        let aim = match &grab.hold {
            Hold::Card(record) => {
                let plan = Plan::new(&list, &view);
                let half = plan
                    .place(&Part::Card(record.clone()))
                    .map_or([0.0; 2], |item| [item.area[2] / 2.0, item.area[3] / 2.0]);
                [0, 1].map(|i| at[i] - grab.grip[i] + half[i])
            }
            _ => at,
        };
        grab.preview = dragged(&list, &view, &grab.hold, [grab.from, aim]);
        let edge = matches!(grab.hold, Hold::Edge(..));
        if let Some(carry) = beyond(&list, &view, grab, [left, top]) {
            let was = std::mem::replace(&mut grab.out, matches!(carry, Carry::Hold { .. }));
            if grab.out {
                // The list stays as it was, with the room that the entry leaves.
                grab.preview = None;
            }
            let out = grab.out;
            if was || out {
                (self.link.carry)(s, carry, tx);
            }
            if out {
                return;
            }
        }
        if wide <= 0.0 || edge {
            return;
        }
        let rim = |at: f32, room: f32| {
            if at < RIM {
                -STEP
            } else if at > room - RIM {
                STEP
            } else {
                0.0
            }
        };
        let full = Plan::new(&list, &view).size;
        let to = [
            (left + rim(at[0] - left, wide)).clamp(0.0, (full[0] - wide).max(0.0)),
            (top + rim(at[1] - top, high)).clamp(0.0, (full[1] - high).max(0.0)),
        ];
        if to != [left, top] {
            tx.scroll_to(self.scroll(), to[0], to[1]);
        }
    }

    fn let_go(&self, s: &mut S, tx: &mut Tx) {
        let Some(grab) = self.state(s).grab.take() else {
            return;
        };
        if grab.out {
            (self.link.carry)(s, Carry::Drop, tx);
            self.state(s).at = None;
            return;
        }
        if grab.moved {
            if let (Some(new), Some(old)) = (grab.preview, self.list(s)) {
                if let Hold::Card(record) = &grab.hold {
                    self.say(&new, record, tx);
                }
                self.change(s, &old, new, tx);
            }
            return;
        }
        let Some(list) = self.list(s) else {
            return;
        };
        let act = match grab.hold {
            Hold::Press(part) => self.pressed(&list, part, grab.again),
            // A press on something that can be moved chooses it, and a second one opens it.
            Hold::Card(record) | Hold::Bar(record, _) => {
                grab.again.then_some(Act::Open(Some(Open::Sheet(record))))
            }
            Hold::Draw(record) if grab.again => {
                let state = self.state(s);
                let view = View {
                    time: grab.time,
                    ..self.view(state)
                };
                let day = Plan::new(&list, &view).axis.at(grab.from[0]);
                let mut new = list.clone();
                if new.set_days(&record, [day, day + LONG]).is_ok() {
                    self.change(s, &list, new, tx);
                }
                None
            }
            Hold::Line(_) | Hold::Edge(..) | Hold::Draw(_) => None,
        };
        if let Some(act) = act {
            self.act(s, act, tx);
        }
    }

    /// What a press on a part does that a drag does not move.
    fn pressed(&self, list: &Records, part: Part, again: bool) -> Option<Act> {
        match part {
            Part::Cell(record, field) => {
                let writes = list.field(&field).is_some_and(|f| {
                    use crate::model::canvas::FieldKind as K;
                    matches!(f.kind, K::Text | K::Number | K::Person)
                });
                // A text is chosen first; a list, a calendar and a check answer at once.
                (again || !writes).then_some(Act::Use(Spot { record, field }))
            }
            Part::Name(record) if again => Some(Act::Open(Some(Open::Sheet(record)))),
            Part::Field(field) => Some(Act::Open(Some(Open::Field(field)))),
            Part::Column(at) => {
                let field = list.column_field()?;
                let open = match list.groups_by(field).get(at)?.value.clone() {
                    Some(RecordValue::Choice(choice)) => Open::Column(field.id.clone(), choice),
                    _ => Open::Field(field.id.clone()),
                };
                Some(Act::Open(Some(open)))
            }
            Part::AddField => Some(Act::AddField),
            Part::Add(section, column) => {
                let view = View {
                    sizes: self.sizes,
                    room: self.size,
                    shows: [0.0; 2],
                    time: None,
                    today: None,
                };
                Some(add_to(list, &Plan::new(list, &view), section, column))
            }
            _ => None,
        }
    }

    /// Says where a card is now.
    fn say(&self, list: &Records, record: &Id, tx: &mut Tx) {
        let record = list.record(record);
        if let Some(words) = record.and_then(|record| placed(list, record, &self.messages)) {
            tx.announce(words, LiveRegion::Polite);
        }
    }

    /// Takes back a drag that goes on. Gives whether there was one.
    fn give_up(&self, s: &mut S, tx: &mut Tx) -> bool {
        let grab = self.state(s).grab.take();
        if grab.as_ref().is_some_and(|grab| grab.out) {
            (self.link.carry)(s, Carry::Back, tx);
        }
        grab.is_some_and(|grab| grab.moved)
    }

    /// Makes a card on the canvas of a record.
    pub(super) fn take_out(&self, s: &mut S, record: &Id, tx: &mut Tx) {
        self.act(s, Act::Finish, tx);
        (self.link.carry)(s, Carry::Aside(record.clone()), tx);
    }

    pub(super) fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let state = self.state(s);
        if state.draft.is_some() {
            return false;
        }
        if event.key == Key::Escape {
            if self.give_up(s, tx) {
                return true;
            }
            let state = self.state(s);
            let open = state.open.is_some() || state.pick.is_some();
            if open {
                self.act(s, Act::Escape, tx);
            }
            return open;
        }
        let Some(list) = self.list(s) else {
            return false;
        };
        let state = self.state(s);
        if event.key == Key::Enter
            && event.mods.alt
            && let Some(record) = state.at.as_ref().map(|spot| spot.record.clone())
        {
            self.take_out(s, &record, tx);
            return true;
        }
        let view = View {
            shows: [f32::MIN, f32::MAX],
            ..self.view(state)
        };
        let act = key_act(&list, &Plan::new(&list, &view), state.at.as_ref(), event);
        let Some(act) = act else {
            return false;
        };
        let moved = match &act {
            Act::Move(record, ..) => Some(record.clone()),
            _ => None,
        };
        self.act(s, act, tx);
        if let (Some(record), Some(list)) = (moved, self.list(s))
            && list.layout == Layout::Columns
        {
            self.say(&list, &record, tx);
        }
        true
    }

    /// Escape while the focus is on a button of the list: it closes what is open, not the list.
    pub(super) fn escape(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let state = self.state(s);
        let open = state.open.is_some() || state.pick.is_some();
        if event.key != Key::Escape || !open {
            return false;
        }
        self.act(s, Act::Escape, tx);
        tx.focus(self.surface(), false);
        true
    }

    /// The keys while a text is written.
    pub(super) fn writing(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let Some(what) = self.state(s).draft.as_ref().map(|draft| draft.what.clone()) else {
            return false;
        };
        let shift = event.mods.shift;
        let by = match event.key {
            Key::Escape => {
                self.act(s, Act::Escape, tx);
                return true;
            }
            Key::Enter if shift => return false,
            Key::Enter => [0, 1],
            Key::Tab => [if shift { -1 } else { 1 }, 0],
            _ => return false,
        };
        self.act(s, Act::Finish, tx);
        if let (Key::Enter, What::Step(spot, at)) = (&event.key, &what) {
            // Who has written a new step can go on with the next one.
            let count = self.list(s).map_or(0, |list| steps_of(&list, spot).len());
            if count == at + 1 && self.state(s).draft.is_none() {
                self.act(s, Act::Write(What::Step(spot.clone(), count), None), tx);
            }
            return true;
        }
        let (Some(list), What::Cell(spot)) = (self.list(s), what) else {
            return true;
        };
        let state = self.state(s);
        if state.draft.is_none()
            && state.open.is_none()
            && list.layout == Layout::Table
            && let Some(next) = beside(&list, &spot, by)
        {
            self.act(s, Act::Select(next), tx);
        }
        true
    }
}

/// What the plan needs to know of the state.
pub(super) fn view_of(
    state: &RecordsState,
    sizes: Sizes,
    size: [f32; 2],
    today: Option<i64>,
) -> View {
    let room = [size[0], (size[1] - sizes.head()).max(0.0)];
    let top = state.scroll[1];
    // Half a view more on both sides, so that scrolling does not show gaps.
    let more = room[1] / 2.0;
    View {
        sizes,
        room,
        shows: [top - more, top + room[1] + more],
        time: state.grab.as_ref().and_then(|grab| grab.time),
        today,
    }
}

/// The name of a group; `field` is the name of its field.
pub(super) fn group_name(
    group: &crate::model::canvas::RecordGroup,
    field: &str,
    messages: &CanvasRecordsMessages,
) -> String {
    let text = match &group.value {
        None => &messages.without,
        Some(RecordValue::Check(true)) => &messages.checked,
        Some(RecordValue::Check(false)) => &messages.unchecked,
        Some(_) => return group.name.clone(),
    };
    fill(text, &[("field", field)])
}

fn spot_of(part: &Part, list: &Records) -> Option<Spot> {
    let first = list.fields().first()?.id.clone();
    let (record, field) = match part {
        Part::Cell(record, field) => (record, field.clone()),
        Part::Handle(record)
        | Part::Card(record)
        | Part::Name(record)
        | Part::Track(record)
        | Part::Bar(record) => (record, first),
        _ => return None,
    };
    Some(Spot {
        record: record.clone(),
        field,
    })
}

/// Adds a record to a section and a column, behind the last one there.
fn add_to(list: &Records, plan: &Plan<'_>, section: usize, column: usize) -> Act {
    let mut values = Vec::new();
    let mut put = |field: Option<&crate::model::canvas::RecordField>,
                   value: Option<RecordValue>| {
        if let Some((field, value)) = field.zip(value) {
            values.push((field.id.clone(), value));
        }
    };
    let group = plan.sections.get(section).and_then(|s| s.group.as_ref());
    put(list.section_field(), group.and_then(|g| g.value.clone()));
    let group = plan.columns.get(column);
    put(list.column_field(), group.and_then(|g| g.value.clone()));
    let last = plan.sections.get(section).and_then(|s| s.members.last());
    let after = last.filter(|_| list.layout != Layout::Columns);
    Act::Add(values, after.map(|record| record.id.clone()))
}

/// The field of a table that lies this many columns and lines beside another one.
fn beside(list: &Records, spot: &Spot, [across, down]: [i32; 2]) -> Option<Spot> {
    let fields = list.fields();
    let ids = in_order(list);
    let step = |at: usize, by: i32, count: usize| {
        at.saturating_add_signed(by as isize)
            .min(count.saturating_sub(1))
    };
    let field = fields.iter().position(|f| f.id == spot.field)?;
    let record = ids.iter().position(|id| *id == spot.record)?;
    Some(Spot {
        record: ids.get(step(record, down, ids.len()))?.clone(),
        field: fields.get(step(field, across, fields.len()))?.id.clone(),
    })
}

/// The records from top to bottom, section after section.
fn in_order(list: &Records) -> Vec<Id> {
    let Some(field) = list.section_field() else {
        return list.shown().map(|record| record.id.clone()).collect();
    };
    let all: Vec<_> = list.shown().collect();
    let groups = list.groups_by(field);
    let of = |group| all.iter().filter(move |r| list.belongs(r, field, group));
    groups.iter().flat_map(of).map(|r| r.id.clone()).collect()
}

/// What a key does with the chosen record.
fn key_act(list: &Records, plan: &Plan<'_>, at: Option<&Spot>, event: &KeyEvent) -> Option<Act> {
    let command = event.mods.cmd || event.mods.ctrl;
    let Some(spot) = at else {
        let arrow = matches!(event.key, Key::Up | Key::Down | Key::Left | Key::Right);
        let first = in_order(list).into_iter().next()?;
        let field = list.fields().first()?.id.clone();
        return (arrow && !command).then_some(Act::Select(Spot {
            record: first,
            field,
        }));
    };
    let record = spot.record.clone();
    let way = match event.key {
        Key::Up => Some([0, -1]),
        Key::Down => Some([0, 1]),
        Key::Left => Some([-1, 0]),
        Key::Right => Some([1, 0]),
        _ => None,
    };
    if let Some(way) = way {
        if command {
            return None;
        }
        if event.mods.alt {
            return moved_by_key(list, plan, spot, way, event.mods.shift);
        }
        return match list.layout {
            Layout::Columns => card_beside(list, plan, &record, way).map(|record| {
                Act::Select(Spot {
                    record,
                    field: spot.field.clone(),
                })
            }),
            _ => beside(list, spot, way).map(Act::Select),
        };
    }
    let opens = list.layout != Layout::Table;
    match &event.key {
        Key::Enter if command => Some(Act::Add(Vec::new(), Some(record))),
        Key::Enter | Key::Function(2) if opens => Some(Act::Open(Some(Open::Sheet(record)))),
        Key::Enter | Key::Function(2) => Some(Act::Use(spot.clone())),
        Key::Delete | Key::Backspace if opens || event.mods.shift => Some(Act::Remove(record)),
        Key::Delete | Key::Backspace => Some(Act::Set(spot.clone(), None)),
        Key::Command('d') => Some(Act::Duplicate(record)),
        Key::Text(text) if command && text.eq_ignore_ascii_case("d") => {
            Some(Act::Duplicate(record))
        }
        Key::Text(text) if !command && !event.mods.alt => {
            use crate::model::canvas::FieldKind as K;
            if opens {
                return (text == " ").then_some(Act::Open(Some(Open::Sheet(record))));
            }
            match list.field(&spot.field)?.kind {
                K::Text | K::Number | K::Person if text != " " => {
                    Some(Act::Write(What::Cell(spot.clone()), Some(text.clone())))
                }
                _ => (text == " ").then_some(Act::Use(spot.clone())),
            }
        }
        _ => None,
    }
}

/// The cards of the board by section and column.
fn cells(list: &Records, plan: &Plan<'_>) -> Vec<Vec<Id>> {
    let Some(field) = list.column_field() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for section in &plan.sections {
        for group in &plan.columns {
            let members = section.members.iter();
            let cards = members.filter(|record| list.belongs(record, field, group));
            out.push(cards.map(|record| record.id.clone()).collect());
        }
    }
    out
}

fn card_beside(list: &Records, plan: &Plan<'_>, card: &Id, way: [i32; 2]) -> Option<Id> {
    let cells = cells(list, plan);
    let wide = plan.columns.len();
    let cell = cells.iter().position(|cards| cards.contains(card))?;
    let row = cells[cell].iter().position(|id| id == card)?;
    if way[0] == 0 {
        // Over the end of a column to the next section.
        let next = row as i32 + way[1];
        if let Some(found) = usize::try_from(next)
            .ok()
            .and_then(|row| cells[cell].get(row))
        {
            return Some(found.clone());
        }
        let mut cell = cell;
        loop {
            cell = cell.checked_add_signed(way[1] as isize * wide as isize)?;
            let cards = cells.get(cell)?;
            let found = if way[1] > 0 {
                cards.first()
            } else {
                cards.last()
            };
            if let Some(found) = found {
                return Some(found.clone());
            }
        }
    }
    let start = cell - cell % wide;
    let mut column = cell % wide;
    loop {
        column = column.checked_add_signed(way[0] as isize)?;
        if column >= wide {
            return None;
        }
        let cards = &cells[start + column];
        if let Some(found) = cards.get(row).or_else(|| cards.last()) {
            return Some(found.clone());
        }
    }
}

/// Moves the chosen record: a line up and down, a card in all directions, a bar through time.
fn moved_by_key(
    list: &Records,
    plan: &Plan<'_>,
    spot: &Spot,
    way: [i32; 2],
    shift: bool,
) -> Option<Act> {
    let record = &spot.record;
    if list.layout == Layout::Timeline && way[0] != 0 {
        let by = i64::from(way[0]);
        return Some(Act::Shift(record.clone(), [if shift { 0 } else { by }, by]));
    }
    // The records among which it moves up and down.
    let cards = cells(list, plan);
    let cell = cards.iter().position(|cards| cards.contains(record));
    let among: Vec<Id> = match (list.layout, cell) {
        (Layout::Columns, Some(cell)) => cards[cell].clone(),
        _ => {
            let all = |id: &Id| {
                plan.sections
                    .iter()
                    .find(|s| s.members.iter().any(|r| r.id == *id))
            };
            all(record)?.members.iter().map(|r| r.id.clone()).collect()
        }
    };
    let at = among.iter().position(|id| id == record)?;
    if way[1] != 0 {
        // What is sorted has no other place.
        if !list.sorts.is_empty() {
            return None;
        }
        let before = if way[1] < 0 {
            Some(among.get(at.checked_sub(1)?)?.clone())
        } else {
            among.get(at + 1)?;
            among.get(at + 2).cloned()
        };
        return Some(Act::Move(record.clone(), Vec::new(), before));
    }
    if list.layout != Layout::Columns {
        return None;
    }
    let field = list.column_field()?;
    let cell = cell?;
    let wide = plan.columns.len();
    let to = (cell % wide).checked_add_signed(way[0] as isize)?;
    let value = plan.columns.get(to)?.value.clone();
    let there = &cards[cell - cell % wide + to];
    let before = there.get(at).cloned();
    let values = vec![(field.id.clone(), value)];
    Some(Act::Move(record.clone(), values, before))
}
