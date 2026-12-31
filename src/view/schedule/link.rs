//! How keys, buttons and the pointer choose and change an appointment in both views. A finished
//! change becomes one proposal (`CHR-030` to `CHR-037`, `RSC-020` to `RSC-025`).

use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{Drag, Key, KeyEvent, LiveRegion, Phase, PointerPress, Tx};
use rune_kit::Kit;

use super::desk::{Desk, Grab, Notice, Part, ScheduleProposal};
use super::words::{Words, name_of};
use crate::model::base::Id;
use crate::model::base::effort::name;
use crate::model::schedule::{Bookable, OccurrenceId};
use crate::model::time::Instant;
use crate::view::messages::{Locale, fill};
use crate::view::tokens::measures;

/// How far a pointer moves before a press is a drag.
const SLOP: f32 = 4.0;

/// What a button or a key does to the change in progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Act {
    Move,
    Start,
    End,
    Open,
    Delete,
    More,
    Left,
    Right,
    Up,
    Down,
    Apply,
    Cancel,
}

/// The state of a view in which appointments can be changed.
pub(super) trait Planner: 'static {
    /// What the view reports.
    type Event;
    /// Whether an appointment may go only where its resource is free.
    const EXCLUSIVE: bool;
    /// Whether the start of an appointment can be changed by itself.
    const STARTS: bool = false;

    fn key(&self) -> &str;
    fn desk(&self) -> &Desk;
    fn desk_mut(&mut self) -> &mut Desk;
    fn resources(&self) -> &[Bookable] {
        &[]
    }
    /// Puts the cursor on the row in which an appointment was pressed.
    fn to_row(&mut self, _: &Id) {}
    /// Moves the held part by one step.
    fn step(&mut self, act: Act);
    /// Moves the held part with a pointer that went so far, in points.
    fn pull(&mut self, by: [f32; 2]);
    /// The scrolled viewport and its offsets.
    fn scroll(&self) -> [f32; 2];
    /// Brings the chosen or held appointment into view. Gives the viewport to scroll, if any.
    fn reveal(&mut self) -> Option<(String, [f32; 2])>;

    fn selected(id: Option<OccurrenceId>) -> Self::Event;
    fn activated(id: OccurrenceId) -> Self::Event;
    fn proposed(proposal: ScheduleProposal) -> Self::Event;
    /// A move is about to be reported, so that an earlier form is over.
    fn moves_on(&mut self) {}

    /// Opens the form of an appointment. `false` where the view has none.
    fn open<S: 'static>(_: &Link<S, Self>, _: &mut S, _: &OccurrenceId, _: &mut Tx) -> bool
    where
        Self: Sized,
    {
        false
    }
    /// Deletes an appointment.
    fn delete<S: 'static>(_: &Link<S, Self>, _: &mut S, _: &OccurrenceId, _: &mut Tx)
    where
        Self: Sized,
    {
    }
    /// Opens the menu of an appointment, at a point or else at the button for it.
    fn menu<S: 'static>(
        _: &Link<S, Self>,
        _: &mut S,
        _: &OccurrenceId,
        _: Option<PointerPress>,
        _: &mut Tx,
    ) where
        Self: Sized,
    {
    }
    /// The button for the menu stands there.
    fn menu_stands(&mut self, _: [f32; 4]) {}
}

type Handler<S, E> = Rc<dyn Fn(&mut S, E, &mut Tx)>;

/// The functions through which the handlers reach the host, and what `build` read from the kit.
pub(super) struct Link<S, T: Planner> {
    pub(super) get: fn(&S) -> &T,
    pub(super) get_mut: fn(&mut S) -> &mut T,
    pub(super) emit: Option<Handler<S, T::Event>>,
    pub(super) editable: bool,
    pub(super) locked: Rc<BTreeSet<Id>>,
    pub(super) now: Option<Instant>,
    pub(super) words: Words,
    /// The first day of the week.
    pub(super) first: u8,
    pub(super) touch: bool,
    /// Whether the elements get handlers. A picture in a story has none.
    pub(super) live: bool,
    /// Whether the host gave a layer for menus and forms.
    pub(super) layered: bool,
    /// The names of the colors, by their number.
    pub(super) categories: Rc<Vec<String>>,
    /// What the host adds to the menu of an appointment: a name for the event and the text.
    pub(super) entries: Rc<Vec<(String, String)>>,
}

impl<S, T: Planner> Clone for Link<S, T> {
    fn clone(&self) -> Self {
        Link {
            emit: self.emit.clone(),
            locked: Rc::clone(&self.locked),
            words: self.words.clone(),
            categories: Rc::clone(&self.categories),
            entries: Rc::clone(&self.entries),
            ..*self
        }
    }
}

impl<S: 'static, T: Planner> Link<S, T> {
    pub(super) fn new(get: fn(&S) -> &T, get_mut: fn(&mut S) -> &mut T) -> Self {
        Link {
            get,
            get_mut,
            emit: None,
            editable: false,
            locked: Rc::default(),
            now: None,
            words: Words::default(),
            first: 0,
            touch: false,
            live: true,
            layered: false,
            categories: Rc::default(),
            entries: Rc::default(),
        }
    }

    /// Takes the texts and conventions of the `Kit`.
    pub(super) fn dressed(&mut self, kit: &Kit) {
        self.words.dressed(kit);
        self.first = kit.ext::<Locale>().first_day_of_week as u8;
        self.touch = measures(kit).target > 0.0;
    }

    pub(super) fn send(&self, s: &mut S, event: T::Event, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    pub(super) fn keep_focus(&self, s: &S, tx: &mut Tx) {
        tx.focus(format!("{}/grid", (self.get)(s).key()), false);
    }

    /// Brings the chosen or held appointment into view.
    pub(super) fn reveal(&self, s: &mut S, tx: &mut Tx) {
        if let Some((key, [x, y])) = (self.get_mut)(s).reveal() {
            tx.scroll_to_instant(key, x, y);
        }
    }

    /// What the held appointment is and where it would go.
    pub(super) fn said(&self, state: &T) -> Option<String> {
        let desk = state.desk();
        let draft = desk.draft.as_ref()?;
        let title = desk.title(&draft.occurrence);
        let when = self.words.when(&draft.after, &desk.zone);
        let own = &self.words.own;
        let mut said = match &draft.to {
            Some(to) => {
                let resource = &name(name_of(state.resources(), to));
                let values = [
                    ("title", title.as_str()),
                    ("when", &when),
                    ("resource", resource),
                ];
                fill(&own.preview_on, &values)
            }
            None => fill(&own.preview, &[("title", &title), ("when", &when)]),
        };
        let others = desk.conflicts();
        if !others.is_empty() {
            let others = self.words.titles(&desk.schedule, &others);
            said = format!("{said}, {}", fill(&own.taken, &[("others", &others)]));
        }
        Some(said)
    }

    fn announce(&self, s: &S, template: &str, tx: &mut Tx) {
        if let Some(value) = self.said((self.get)(s)) {
            tx.announce(fill(template, &[("value", &value)]), LiveRegion::Polite);
        }
    }

    /// Chooses an appointment, or nothing, and reports it if it is another one.
    pub(super) fn select(&self, s: &mut S, id: Option<OccurrenceId>, tx: &mut Tx) {
        let desk = (self.get_mut)(s).desk_mut();
        if desk.selected == id {
            return;
        }
        desk.selected.clone_from(&id);
        self.reveal(s, tx);
        self.send(s, T::selected(id), tx);
    }

    /// Whether the user can change this appointment in the menu and the form.
    pub(super) fn edits(&self, state: &T, id: &OccurrenceId) -> bool {
        let waits = state.desk().proposal_of(id).is_some();
        self.layered && self.editable && !waits && !self.locked.contains(&id.appointment)
    }

    /// Opens the form of an appointment, or lets the host open it.
    pub(super) fn activate(&self, s: &mut S, id: &OccurrenceId, tx: &mut Tx) {
        if !self.edits((self.get)(s), id) || !T::open(self, s, id, tx) {
            self.send(s, T::activated(id.clone()), tx);
        }
    }

    /// A press on an appointment chooses it; one on the chosen one opens it.
    pub(super) fn press(&self, s: &mut S, id: &OccurrenceId, tx: &mut Tx) {
        self.keep_focus(s, tx);
        if (self.get)(s).desk().selected.as_ref() == Some(id) {
            self.activate(s, id, tx);
        } else {
            self.select(s, Some(id.clone()), tx);
        }
    }

    /// Begins to change an appointment.
    fn begin(
        &self,
        s: &mut S,
        (id, part, row): (&OccurrenceId, Part, Option<Id>),
        tx: &mut Tx,
    ) -> bool {
        if !self.editable {
            return false;
        }
        let desk = (self.get_mut)(s).desk_mut();
        let was = desk.selected.clone();
        let begun = desk.begin(id, part, row, &self.locked);
        if begun {
            self.announce(s, &self.words.own.picked, tx);
            if was.as_ref() != Some(id) {
                self.send(s, T::selected(Some(id.clone())), tx);
            }
        }
        begun
    }

    /// Why the held appointment cannot go where it is, where the view asks for a free place.
    fn refusal(&self, state: &T) -> Option<Notice> {
        let desk = state.desk();
        let draft = desk.draft.as_ref().filter(|_| T::EXCLUSIVE)?;
        let title = desk.title(&draft.occurrence);
        let resource = draft.to.clone()?;
        let has = desk.schedule.resources_of(&draft.occurrence);
        if draft.from.as_ref() != Some(&resource) && has.contains(&resource) {
            return Some(Notice::HasAlready { title, resource });
        }
        let others = desk.conflicts();
        if others.is_empty() || (draft.after == draft.occurrence.when && draft.from == draft.to) {
            return None;
        }
        // The one that is taken may be another one than the row, for a booking of several.
        let taken = has.iter().chain([&resource]).find(|r| {
            let id = Some(&draft.occurrence.id);
            let free = desk.schedule.conflicts(r, &draft.after, id, &desk.zone);
            !free.is_empty()
                && draft
                    .from
                    .as_ref()
                    .is_none_or(|f| f != *r || *f == resource)
        });
        Some(Notice::Overlaps {
            title,
            resource: taken.cloned().unwrap_or(resource),
            others: self.words.titles(&desk.schedule, &others),
        })
    }

    /// Ends the change with one proposal, or with none if nothing changed.
    fn apply(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get)(s);
        let Some(draft) = &state.desk().draft else {
            return;
        };
        // The host may have locked it or turned changes off meanwhile.
        if !self.editable || self.locked.contains(&draft.occurrence.id.appointment) {
            let title = state.desk().title(&draft.occurrence);
            let desk = (self.get_mut)(s).desk_mut();
            (desk.draft, desk.notice) = (None, Some(Notice::Locked(title)));
            return;
        }
        if let Some(notice) = self.refusal(state) {
            (self.get_mut)(s).desk_mut().notice = Some(notice);
            return;
        }
        let said = self.said(state);
        let Some(proposal) = (self.get_mut)(s).desk_mut().commit() else {
            return;
        };
        if let Some(value) = said {
            let text = fill(&self.words.own.proposed, &[("value", &value)]);
            tx.announce(text, LiveRegion::Polite);
        }
        (self.get_mut)(s).moves_on();
        self.send(s, T::proposed(proposal), tx);
    }

    fn cancel(&self, s: &mut S, tx: &mut Tx) -> bool {
        let desk = (self.get_mut)(s).desk_mut();
        desk.grab = None;
        if desk.draft.take().is_none() {
            return false;
        }
        desk.notice = None;
        tx.announce(self.words.own.cancelled.clone(), LiveRegion::Polite);
        true
    }

    /// The button that closes a message.
    pub(super) fn dismiss(&self, s: &mut S, tx: &mut Tx) {
        (self.get_mut)(s).desk_mut().notice = None;
        self.keep_focus(s, tx);
    }

    /// What a button or a key does to the chosen or held appointment.
    pub(super) fn act(&self, s: &mut S, act: Act, row: Option<Id>, tx: &mut Tx) {
        self.keep_focus(s, tx);
        match act {
            Act::Open | Act::Delete | Act::More => {
                let Some(id) = (self.get)(s).desk().selected.clone() else {
                    return;
                };
                match act {
                    Act::Open => self.activate(s, &id, tx),
                    Act::More => T::menu(self, s, &id, None, tx),
                    _ if self.edits((self.get)(s), &id) => T::delete(self, s, &id, tx),
                    _ => {}
                }
            }
            Act::Move | Act::Start | Act::End => {
                let part = match act {
                    Act::Start => Part::Start,
                    Act::End => Part::End,
                    _ => Part::Whole,
                };
                let Some(id) = (self.get)(s).desk().selected.clone() else {
                    return;
                };
                if self.begin(s, (&id, part, row), tx) {
                    self.reveal(s, tx);
                }
            }
            Act::Apply => self.apply(s, tx),
            Act::Cancel => {
                self.cancel(s, tx);
            }
            _ => {
                let state = (self.get_mut)(s);
                state.desk_mut().notice = None;
                state.step(act);
                self.reveal(s, tx);
                self.announce(s, "{value}", tx);
            }
        }
    }

    /// The keys while an appointment is held, and those that take it up.
    pub(super) fn edit_key(
        &self,
        s: &mut S,
        event: &KeyEvent,
        row: Option<Id>,
        tx: &mut Tx,
    ) -> bool {
        let state = (self.get)(s);
        let held = state.desk().draft.is_some();
        let act = match &event.key {
            Key::Left if held => Act::Left,
            Key::Right if held => Act::Right,
            Key::Up if held => Act::Up,
            Key::Down if held => Act::Down,
            Key::Enter if held => Act::Apply,
            Key::Escape if held => Act::Cancel,
            // A change must not slip away under another key.
            Key::Tab => return false,
            _ if held => return true,
            Key::Escape if state.desk().notice.is_some() => {
                self.dismiss(s, tx);
                return true;
            }
            Key::Escape if state.desk().selected.is_some() => {
                self.select(s, None, tx);
                return true;
            }
            Key::Text(c) if self.editable && c.eq_ignore_ascii_case("m") => Act::Move,
            Key::Text(c) if self.editable && c.eq_ignore_ascii_case("e") => Act::End,
            Key::Text(c) if T::STARTS && self.editable && c.eq_ignore_ascii_case("s") => Act::Start,
            Key::Delete | Key::Backspace if self.layered => Act::Delete,
            _ => return false,
        };
        if matches!(act, Act::Move | Act::Start | Act::End | Act::Delete)
            && state.desk().selected.is_none()
        {
            return false;
        }
        self.act(s, act, row, tx);
        true
    }

    /// The pointer on an appointment or on its end.
    pub(super) fn drag(
        &self,
        s: &mut S,
        (id, part, row): (&OccurrenceId, Part, Option<&Id>),
        drag: &Drag,
        tx: &mut Tx,
    ) {
        match drag.phase {
            Phase::Down => {
                self.keep_focus(s, tx);
                let state = (self.get_mut)(s);
                if let Some(row) = row {
                    state.to_row(row);
                }
                let scroll = state.scroll();
                let desk = state.desk_mut();
                desk.draft = None;
                desk.grab = Some(Grab {
                    id: id.clone(),
                    part,
                    row: row.cloned(),
                    moved: false,
                    scroll,
                });
            }
            Phase::Move => self.pull(s, drag, tx),
            Phase::Up => {
                if (self.get)(s).desk().grab.is_none() {
                    return;
                }
                if drag.cancelled() {
                    self.cancel(s, tx);
                    return;
                }
                self.pull(s, drag, tx);
                let desk = (self.get_mut)(s).desk_mut();
                let Some(grab) = desk.grab.take() else { return };
                if !grab.moved {
                    // On the appointment itself Rune reports the press beside the drag.
                    if grab.part != Part::Whole {
                        self.press(s, &grab.id, tx);
                    }
                } else if (self.get)(s).desk().draft.is_some() {
                    self.apply(s, tx);
                    // A place that is taken ends a drag; there is no hand left to go on.
                    (self.get_mut)(s).desk_mut().draft = None;
                }
            }
        }
    }

    fn pull(&self, s: &mut S, drag: &Drag, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let now = state.scroll();
        let Some(grab) = state.desk_mut().grab.as_mut() else {
            return;
        };
        let by = [
            drag.dx + now[0] - grab.scroll[0],
            drag.dy + now[1] - grab.scroll[1],
        ];
        if !grab.moved {
            if drag.dx.abs() <= SLOP && drag.dy.abs() <= SLOP {
                return;
            }
            grab.moved = true;
            let (id, part, row) = (grab.id.clone(), grab.part, grab.row.clone());
            self.begin(s, (&id, part, row), tx);
        }
        let state = (self.get_mut)(s);
        if state.desk().draft.is_some() {
            state.pull(by);
        }
    }
}
