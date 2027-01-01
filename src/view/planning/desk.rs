//! Moving tasks in the views that show no tree: the preview, the open proposals and the keys, which
//! the roadmap and the calendar share (`planning-views`, `PLV-060` to `PLV-071`).

use std::borrow::Cow;
use std::collections::BTreeSet;

use rune::{Key, KeyEvent, LiveRegion, Phase, Tx};

use super::common::Link;
use super::edit::{Notice, PlanProposal, Refusal};
use super::staff::{self, Asked};
use super::text::{RowText, when};
use super::words;
use crate::model::base::{Applied, Id, effort};
use crate::model::plan::{
    Assignment, Kind, Part, Plan, PlanChange, Scheduled, Timing, TreePlace, Units, WorkChange,
    default_lanes,
};
use crate::model::time::{DAY_MS, Zone};
use crate::view::messages::fill;
use crate::view::patterns::Fold;
use crate::view::render::Pull;

/// How far a pointer moves before a press is a drag.
const SLOP: f32 = 4.0;
/// How wide the ends of a bar are, for a pointer and for a finger.
const END: f32 = 6.0;
const FINGER_END: f32 = 22.0;

/// A task that is being moved.
#[derive(Clone, Debug)]
pub(super) struct Shift {
    pub(super) task: Id,
    pub(super) part: Part,
    /// Its time before; none only where its work is changed.
    before: Option<Timing>,
    /// Wall-clock milliseconds that the part moved.
    delta: i64,
    /// Another lane or resource that it goes to; its time stays then.
    pub(super) lane: Option<usize>,
    /// What is changed, and the work that it is about where resources are shown.
    pub(super) act: Act,
    pub(super) work: Option<Assignment>,
}

/// What an action changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Act {
    /// The days, or by a lane where the task belongs.
    Time,
    /// How much a resource works on the task.
    Amount(Units),
    /// Who else works on the task.
    Join,
}

/// A press that may become a drag.
#[derive(Clone, Debug)]
pub(super) struct Grab {
    pub(super) task: Id,
    part: Part,
    /// Where the pointer pressed, from the corner of the element.
    pub(super) from: [f32; 2],
    /// Where that corner is in the room of the view, where it stays during a drag.
    pub(super) corner: [f32; 2],
    moved: bool,
    /// The resource whose work it is about, where the element shows one.
    pub(super) hand: Option<usize>,
}

/// What a view keeps of moving tasks.
#[derive(Clone, Debug)]
pub(super) struct Desk<P = PlanProposal> {
    pub(super) shift: Option<Shift>,
    pub(super) grab: Option<Grab>,
    pub(super) notice: Option<Notice>,
    proposals: Vec<P>,
    made: u64,
    /// What has room in the line of buttons.
    pub(super) tools: Fold,
}

impl<P> Default for Desk<P> {
    fn default() -> Desk<P> {
        Desk {
            shift: None,
            grab: None,
            notice: None,
            proposals: Vec::new(),
            made: 0,
            tools: Fold::default(),
        }
    }
}

/// The state of a view on which tasks move.
pub(super) trait Moves: 'static {
    /// What the view tells its host.
    type Event;
    /// What it asks the host for.
    type Asks: Asked;

    fn desk(&self) -> &Desk<Self::Asks>;
    fn desk_mut(&mut self) -> &mut Desk<Self::Asks>;
    fn key(&self) -> &str;
    fn plan(&self) -> &Plan;
    fn zone(&self) -> &Zone;
    fn shown(&self) -> &[Scheduled];
    fn current(&self) -> Option<&Id>;
    /// Makes a task that is held current, without scrolling to it.
    fn hold(&mut self, task: &Id);
    /// The days of a step and of a page of the keys.
    fn steps(&self) -> [i64; 2];
    /// The days that Up and Down go, where these keys do not change the lane.
    fn row_days(&self) -> Option<i64>;
    /// Whether the lanes are those of the plan.
    fn own_lanes(&self) -> bool;
    /// Whether the lanes are the resources that work on the tasks.
    fn staff(&self) -> bool {
        false
    }
    /// The resource whose work the actions are about.
    fn hand(&self) -> Option<usize> {
        None
    }
    /// On how many days the resource has too much work in the preview, while the task runs.
    fn strained(&self, _: usize) -> u32 {
        0
    }
    /// Takes over what the preview changes, where the view shows more than its box.
    fn redraw(&mut self) {}
    /// Shows the time that the preview has now.
    fn follow(&mut self);
    /// Ends the preview: what else changed for the host to know.
    fn settled(&mut self, applied: bool) -> Option<Self::Event>;
    /// How far a drag went from its press to a point of the element: days and, over another lane,
    /// that lane.
    fn travel(&mut self, grab: &Grab, to: [f32; 2]) -> (i64, Option<usize>);
    fn chosen(task: Id) -> Self::Event;
    /// Hands a proposal to the host.
    fn propose<S>(link: &Link<S, Self, Self::Event>, s: &mut S, proposal: Self::Asks, tx: &mut Tx)
    where
        Self: Sized;
}

/// The top-level summary task of a lane, or `None` for the lane of the tasks below none. The outer
/// `None` is for no lane.
fn lane_parent(plan: &Plan, lane: usize) -> Option<Option<Id>> {
    let mut parents = lane_parents(plan);
    match parents.nth(lane) {
        Some(parent) => Some(Some(plan.tasks()[parent].id().clone())),
        None => (lane == lane_parents(plan).count()).then_some(None),
    }
}

/// The summary tasks of the lanes, which are those at the top.
fn lane_parents(plan: &Plan) -> impl Iterator<Item = usize> {
    let top = plan.order().iter().copied();
    top.filter(|&at| plan.depth_of(at) == 0 && !plan.children_of(at).is_empty())
}

/// The lane of a task: that of the summary task on top of it.
fn lane_of(plan: &Plan, task: &Id) -> Option<usize> {
    let mut at = plan.position(task)?;
    while let Some(parent) = plan.parent_of(at) {
        at = parent;
    }
    // A task on the top level is in the last lane, which has no summary task.
    let own = lane_parents(plan).position(|top| top == at);
    Some(own.unwrap_or_else(|| lane_parents(plan).count()))
}

impl<P: Asked> Desk<P> {
    pub(super) fn proposals(&self) -> &[P] {
        &self.proposals
    }

    /// Keeps a change as an open proposal.
    pub(super) fn ask(&mut self, change: WorkChange, plan: &Plan, zone: &Zone) -> Option<P> {
        self.made += 1;
        let proposal = P::of(self.made, change, plan, zone)?;
        self.proposals.push(proposal.clone());
        Some(proposal)
    }

    pub(super) fn waiting(&self, task: &Id) -> bool {
        let mut open = self.proposals.iter();
        open.any(|p| p.tasks().contains(&task))
    }

    fn take(&mut self, number: u64) -> Option<P> {
        let at = self.proposals.iter().position(|p| p.number() == number)?;
        Some(self.proposals.remove(at))
    }

    pub(super) fn accept(&mut self, number: u64) -> Applied {
        match self.take(number) {
            Some(_) => Applied::Accepted,
            None => Applied::Stale,
        }
    }

    pub(super) fn reject(&mut self, number: u64, plan: &Plan, reason: String) -> Applied {
        let Some(proposal) = self.take(number) else {
            return Applied::Stale;
        };
        if let Some(new) = proposal.created() {
            // The plan does not have it, so nothing but its title can name it.
            self.notice = Some(Notice::Rejected {
                title: new.title().to_owned(),
                task: None,
                reason,
            });
        } else if let Some(task) = proposal.tasks().last().map(|&id| id.clone()) {
            self.notice = Some(Notice::Rejected {
                title: title(plan, &task).into_owned(),
                task: Some(task),
                reason,
            });
        }
        Applied::Accepted
    }

    /// Drops what no longer fits the plan: a preview of another time, and what is about tasks
    /// that are gone. Tells whether a preview ended.
    pub(super) fn reconcile(&mut self, was: &Plan, plan: &Plan) -> bool {
        let stands = |shift: &Shift| {
            let task = plan.task(&shift.task);
            let works = shift.work.as_ref();
            let works = works.is_none_or(|work| plan.assignment(work.id()) == Some(work));
            // The lane is a position, which other lanes or resources would give another meaning.
            let lanes = shift.lane.is_none() || same_lanes(was, plan);
            works && lanes && task.is_some_and(|t| t.timing() == shift.before)
        };
        let ended = self.shift.as_ref().is_some_and(|shift| !stands(shift));
        if ended {
            self.shift = None;
            self.grab = None;
        }
        let has = |id: &Id| plan.task(id).is_some();
        self.proposals.retain(|p| p.fits(plan));
        let gone =
            matches!(&self.notice, Some(Notice::Rejected { task: Some(task), .. }) if !has(task));
        if gone {
            self.notice = None;
        }
        ended
    }
}

/// Whether two plans have the same resources and the same summary tasks on top, in one order.
fn same_lanes(was: &Plan, plan: &Plan) -> bool {
    let people = |plan: &Plan| plan.resources().iter().map(|r| r.id().clone()).collect();
    let [before, after]: [Vec<Id>; 2] = [people(was), people(plan)];
    let id = |plan: &Plan, top: usize| plan.tasks()[top].id().clone();
    let was_on_top = lane_parents(was).map(|top| id(was, top));
    // The last lane is there only if a task is below none of them.
    let same = before == after && default_lanes(was).len() == default_lanes(plan).len();
    same && was_on_top.eq(lane_parents(plan).map(|top| id(plan, top)))
}

pub(super) fn title<'a>(plan: &'a Plan, task: &'a Id) -> Cow<'a, str> {
    effort::name(plan.task(task).map_or(task.as_str(), |t| t.title()))
}

/// Why a part of a task cannot be moved.
pub(super) fn refuses<T: Moves>(
    state: &T,
    task: &Id,
    part: Part,
    locked: &BTreeSet<Id>,
) -> Option<Refusal> {
    let id = task.clone();
    let kind = state.shown().get(state.plan().position(task)?)?.kind;
    if state.desk().waiting(task) {
        return Some(Refusal::Waiting(id));
    }
    match kind {
        Kind::Summary => Some(Refusal::Summary(id)),
        _ if locked.contains(task) => Some(Refusal::Locked(id)),
        Kind::Unscheduled => Some(Refusal::Undated(id)),
        Kind::Milestone if part != Part::Move => Some(Refusal::Milestone(id)),
        _ => None,
    }
}

/// The part of a bar at a point: its ends, where it has them and there is room beside them.
pub(super) fn part_at(x: f32, long: f32, ends: [bool; 2], touch: bool) -> Part {
    let end = if touch { FINGER_END } else { END };
    // Most of a bar moves it.
    if long < 4.0 * end {
        Part::Move
    } else if ends[0] && x < end {
        Part::Start
    } else if ends[1] && x > long - end && x < long + end {
        Part::End
    } else {
        Part::Move
    }
}

/// The time that the moved task would have; its old one while nothing moved.
pub(super) fn after<T: Moves>(state: &T) -> Option<(&Shift, Timing)> {
    let shift = state.desk().shift.as_ref()?;
    let task = state.plan().task(&shift.task)?;
    let after = task.shifted(shift.part, (shift.delta, DAY_MS), state.zone());
    Some((shift, after.or(shift.before)?))
}

/// The change that the preview stands for; `None` while it changes nothing.
pub(super) fn change<T: Moves>(state: &T) -> Option<WorkChange> {
    let shift = state.desk().shift.as_ref()?;
    if state.staff() && (shift.lane.is_some() || shift.act != Act::Time) {
        return staff::change(state.plan(), shift, state.desk().proposals());
    }
    let (shift, after) = after(state)?;
    let task = shift.task.clone();
    if let Some(lane) = shift.lane {
        let after = TreePlace {
            parent: lane_parent(state.plan(), lane)?,
            before: None,
        };
        let before = state.plan().place_of(&task)?;
        let may = state.plan().can_place(&task, &after);
        let change = PlanChange::Place {
            task,
            before,
            after,
        };
        return may.then_some(change.into());
    }
    let before = shift.before?;
    let change = PlanChange::Time {
        task,
        before,
        after,
    };
    (after != before).then_some(change.into())
}

impl<S, T, E> Link<S, T, E> {
    pub(super) fn row_text(&self) -> RowText<'_> {
        RowText {
            messages: &self.messages,
            details: &self.details,
            tree: &self.edit,
            work: &self.work,
            dates: &self.dates,
            outline: false,
        }
    }

    /// A message in words.
    pub(super) fn notice_said(&self, plan: &Plan, notice: &Notice) -> String {
        match notice {
            Notice::Rejected { title, reason, .. } => fill(
                &self.messages.gantt_rejected,
                &[("title", &effort::name(title)), ("reason", reason)],
            ),
            Notice::Refused(refusal) => {
                words::refused(|id| title(plan, id).into_owned(), refusal, &self.row_text())
            }
        }
    }
}

impl<S: 'static, T: Moves> Link<S, T, T::Event> {
    /// Whether a task goes to another lane by a drag or a key.
    pub(super) fn lanes(&self, state: &T) -> bool {
        self.structured && state.own_lanes()
    }

    /// What the preview would do, and which deadline or constraint it would break.
    pub(super) fn preview(&self, state: &T) -> Option<String> {
        let shift = state.desk().shift.as_ref()?;
        if state.staff() && (shift.lane.is_some() || shift.act != Act::Time) {
            return self.staffed(state, shift);
        }
        let (shift, after) = after(state)?;
        let plan = state.plan();
        let own = title(plan, &shift.task);
        let own = ("title", &*own);
        if let Some(lane) = shift.lane {
            let parent = lane_parent(plan, lane)?;
            let lane = parent.as_ref().map(|id| title(plan, id));
            let lane = lane.unwrap_or(Cow::Borrowed(&self.messages.plan_other_lane));
            return Some(fill(&self.edit.to_lane, &[own, ("lane", &lane)]));
        }
        let shown = *state.shown().get(plan.position(&shift.task)?)?;
        let shown = Scheduled {
            span: Some(words::span(after, state.zone())),
            ..shown
        };
        let when = when(&shown, &self.messages, &self.dates);
        let mut said = fill(&self.messages.gantt_preview_time, &[own, ("when", &when)]);
        for more in words::off(plan.task(&shift.task)?, &shown, &self.row_text()) {
            said = format!("{said}, {more}");
        }
        let who = shift.work.as_ref().and_then(|w| staff::hand_of(plan, w));
        if let Some(who) = who.filter(|_| state.staff()) {
            said = self.strain(state, who, said);
        }
        Some(said)
    }

    /// The message of the state in words.
    pub(super) fn told(&self, state: &T) -> Option<String> {
        let notice = state.desk().notice.as_ref()?;
        Some(self.notice_said(state.plan(), notice))
    }

    pub(super) fn speak(&self, s: &S, text: &str, tx: &mut Tx) {
        if let Some(value) = self.preview((self.get)(s)) {
            tx.announce(fill(text, &[("value", &value)]), LiveRegion::Polite);
        }
    }

    /// Starts to move a part of a task. Returns whether it can.
    pub(super) fn take(&self, s: &mut S, task: &Id, part: Part, act: Act) -> bool {
        let state = (self.get_mut)(s);
        state.desk_mut().notice = None;
        let hand = state.desk().grab.as_ref().and_then(|grab| grab.hand);
        let hand = hand.or(state.hand());
        let work = staff::work_of(state.plan(), task, hand).filter(|_| state.staff());
        let refusal = match act {
            Act::Time => refuses(state, task, part, &self.locked),
            Act::Amount(_) => {
                let none = work.is_none().then(|| Refusal::NoWork(task.clone()));
                self.work_refused(state, task).or(none)
            }
            Act::Join => {
                let full = Self::all_work(state, task).then(|| Refusal::AllWork(task.clone()));
                self.work_refused(state, task).or(full)
            }
        };
        if let Some(refusal) = refusal {
            state.desk_mut().notice = Some(Notice::Refused(refusal));
            return false;
        }
        let before = state.plan().task(task).and_then(|t| t.timing());
        if before.is_none() && act == Act::Time {
            return false;
        }
        state.desk_mut().shift = Some(Shift {
            task: task.clone(),
            part,
            before,
            delta: 0,
            lane: None,
            act,
            work,
        });
        true
    }

    /// Starts an action on the current task, by a key or a button.
    pub(super) fn begin(&self, s: &mut S, part: Part, tx: &mut Tx) {
        self.finish(s, false, tx);
        let state = (self.get)(s);
        tx.focus(format!("{}/grid", state.key()), false);
        let Some(task) = state.current().cloned() else {
            return;
        };
        if self.take(s, &task, part, Act::Time) {
            (self.get_mut)(s).follow();
            self.speak(s, &self.messages.gantt_mode, tx);
        }
    }

    /// Moves the preview by days. A step past a limit is not kept, so that the way back starts at
    /// once.
    pub(super) fn step(&self, s: &mut S, days: i64, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let old = after(state).map(|a| a.1);
        let Some(shift) = &mut state.desk_mut().shift else {
            return;
        };
        let add = days.saturating_mul(DAY_MS);
        let lane = shift.lane.take();
        shift.delta = shift.delta.saturating_add(add);
        if after(state).map(|a| a.1) == old
            && let Some(shift) = &mut state.desk_mut().shift
        {
            shift.delta = shift.delta.saturating_sub(add);
            // Nothing else to do that way.
            shift.lane = lane;
        }
        state.redraw();
        state.follow();
        self.speak(s, "{value}", tx);
    }

    /// Takes the next lane, or the one before; its own one is no change.
    pub(super) fn change_lane(&self, s: &mut S, by: isize, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if !self.lanes(state) {
            return;
        }
        let Some(shift) = state.desk().shift.clone() else {
            return;
        };
        if state.staff() {
            if matches!(shift.act, Act::Amount(_)) {
                return;
            }
            let own = shift.work.as_ref();
            let own = own.and_then(|work| staff::hand_of(state.plan(), work));
            let to = self.next_hand(state, &shift, by);
            if let (Some(to), Some(shift)) = (to, &mut state.desk_mut().shift) {
                shift.delta = 0;
                shift.lane = Some(to).filter(|&to| shift.act == Act::Join || Some(to) != own);
            }
            state.redraw();
            state.follow();
            self.speak(s, "{value}", tx);
            return;
        }
        let last = default_lanes(state.plan()).len().saturating_sub(1);
        let Some(own) = lane_of(state.plan(), &shift.task) else {
            return;
        };
        let to = shift.lane.unwrap_or(own).saturating_add_signed(by);
        let to = to.min(last);
        if let Some(shift) = &mut state.desk_mut().shift {
            shift.delta = 0;
            shift.lane = (to != own).then_some(to);
        }
        state.follow();
        self.speak(s, "{value}", tx);
    }

    /// Ends the preview, with one proposal if it is applied and changes something.
    pub(super) fn finish(&self, s: &mut S, apply: bool, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        if state.desk().shift.is_none() {
            return false;
        }
        let said = self.preview(state);
        let change = change(state).filter(|_| apply);
        tx.focus(format!("{}/grid", state.key()), false);
        let more = state.settled(change.is_some());
        let desk = state.desk_mut();
        desk.shift = None;
        desk.grab = None;
        state.redraw();
        if let Some(more) = more {
            self.send(s, more, tx);
        }
        match change {
            Some(change) => self.propose(s, change, said.unwrap_or_default(), tx),
            None if !apply => {
                tx.announce(self.messages.gantt_cancelled.clone(), LiveRegion::Polite);
            }
            None => {}
        }
        true
    }

    /// Asks the host for a change.
    pub(super) fn propose(&self, s: &mut S, change: WorkChange, value: String, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let (plan, zone) = (state.plan().clone(), state.zone().clone());
        let Some(proposal) = state.desk_mut().ask(change, &plan, &zone) else {
            return;
        };
        let text = fill(&self.messages.gantt_proposed, &[("value", &value)]);
        tx.announce(text, LiveRegion::Polite);
        T::propose(self, s, proposal, tx);
    }

    /// Takes steps forwards or backwards: of days, or of an amount.
    pub(super) fn turn(&self, s: &mut S, by: i64, page: bool, tx: &mut Tx) {
        let state = (self.get)(s);
        let steps = state.steps();
        match state.desk().shift.as_ref().map(|shift| shift.act) {
            Some(Act::Amount(_)) => self.turn_amount(s, by, page, tx),
            Some(Act::Time) => self.step(s, by * steps[usize::from(page)], tx),
            _ => {}
        }
    }

    /// Whether a key moves a task. The keys of the view come after it.
    pub(super) fn edit_key(
        &self,
        s: &mut S,
        event: &KeyEvent,
        move_key: &str,
        tx: &mut Tx,
    ) -> bool {
        let mods = event.mods;
        if !self.editable || mods.cmd || mods.ctrl || mods.alt {
            return false;
        }
        let state = (self.get_mut)(s);
        if state.desk().shift.is_none() {
            if state.staff() {
                match &event.key {
                    Key::Text(c) if c.eq_ignore_ascii_case("a") => {
                        self.begin_work(s, false, tx);
                        return true;
                    }
                    Key::Text(c) if c.eq_ignore_ascii_case("g") => {
                        self.begin_work(s, true, tx);
                        return true;
                    }
                    Key::Delete | Key::Backspace => {
                        self.leave(s, tx);
                        return true;
                    }
                    _ => {}
                }
            }
            let part = match &event.key {
                Key::Escape => return state.desk_mut().notice.take().is_some(),
                Key::Text(c) if c.eq_ignore_ascii_case(move_key) => Part::Move,
                Key::Text(c) if c.eq_ignore_ascii_case("s") => Part::Start,
                Key::Text(c) if c.eq_ignore_ascii_case("e") => Part::End,
                _ => return false,
            };
            self.begin(s, part, tx);
            return true;
        }
        if state.desk().grab.is_some() && event.key != Key::Escape {
            // The pointer has it.
            return true;
        }
        let row = state.row_days();
        let amount =
            matches!(&state.desk().shift, Some(shift) if matches!(shift.act, Act::Amount(_)));
        match (&event.key, row) {
            // Shift with an arrow still pans.
            (Key::Left | Key::Right, _) if mods.shift => return false,
            (Key::Escape, _) => {
                self.finish(s, false, tx);
            }
            (Key::Enter, _) => {
                self.finish(s, true, tx);
            }
            (Key::Left, _) => self.turn(s, -1, false, tx),
            (Key::Right, _) => self.turn(s, 1, false, tx),
            (Key::PageUp, _) => self.turn(s, -1, true, tx),
            (Key::PageDown, _) => self.turn(s, 1, true, tx),
            (Key::Up, _) if amount => self.turn(s, 1, false, tx),
            (Key::Down, _) if amount => self.turn(s, -1, false, tx),
            (Key::Up, Some(days)) => self.step(s, -days, tx),
            (Key::Down, Some(days)) => self.step(s, days, tx),
            (Key::Up, None) => self.change_lane(s, -1, tx),
            (Key::Down, None) => self.change_lane(s, 1, tx),
            // The keys of the view would lead away from the preview.
            (Key::Tab | Key::Function(_), _) => return false,
            _ => {}
        }
        true
    }

    /// Makes the task that a pressed cell offers the current one, so that the buttons are about it.
    pub(super) fn choose(&self, s: &mut S, task: Option<&Id>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let free = self.editable && state.desk().shift.is_none();
        if let Some(task) = task.filter(|&task| free && state.current() != Some(task)) {
            state.hold(task);
            self.send(s, T::chosen(task.clone()), tx);
        }
    }

    /// A drag of a cell with the work of a resource on a task.
    pub(super) fn pull_work(
        &self,
        s: &mut S,
        task: &Id,
        (hand, corner): (usize, [f32; 2]),
        pull: Pull,
        tx: &mut Tx,
    ) {
        self.pull(s, task, (|_| Part::Move, corner), pull, tx);
        if pull.phase == Phase::Down
            && let Some(grab) = &mut (self.get_mut)(s).desk_mut().grab
        {
            grab.hand = Some(hand);
        }
    }

    /// A drag of the element of a task: the part at a distance from its left edge, and the corner of
    /// the element.
    pub(super) fn pull(
        &self,
        s: &mut S,
        task: &Id,
        (part, corner): (impl Fn(f32) -> Part, [f32; 2]),
        pull: Pull,
        tx: &mut Tx,
    ) {
        match pull.phase {
            Phase::Down => {
                self.finish(s, false, tx);
                (self.get_mut)(s).desk_mut().grab = Some(Grab {
                    task: task.clone(),
                    part: part(pull.at[0]),
                    from: pull.at,
                    corner,
                    moved: false,
                    hand: None,
                });
            }
            Phase::Move => {
                let still = pull.by.iter().all(|by| by.abs() <= SLOP);
                let state = (self.get_mut)(s);
                let Some(grab) = state.desk_mut().grab.as_mut() else {
                    return;
                };
                if !grab.moved {
                    if still {
                        return;
                    }
                    grab.moved = true;
                    // A finger is here only after it has gone some way.
                    grab.from = [pull.at[0] - pull.by[0], pull.at[1] - pull.by[1]];
                    grab.part = part(grab.from[0]);
                    let (task, part) = (grab.task.clone(), grab.part);
                    if state.current() != Some(&task) {
                        state.hold(&task);
                        self.send(s, T::chosen(task.clone()), tx);
                    }
                    if !self.take(s, &task, part, Act::Time) {
                        (self.get_mut)(s).desk_mut().grab = None;
                        return;
                    }
                }
                let state = (self.get_mut)(s);
                let Some(grab) = state.desk().grab.clone() else {
                    return;
                };
                let (days, lane) = state.travel(&grab, pull.at);
                let lanes = self.lanes(state) && grab.part == Part::Move;
                let own = if state.staff() {
                    let work = state.desk().shift.as_ref().and_then(|s| s.work.as_ref());
                    work.and_then(|work| staff::hand_of(state.plan(), work))
                } else {
                    lane_of(state.plan(), &grab.task)
                };
                let lane = lane.filter(|&lane| lanes && Some(lane) != own);
                if let Some(shift) = &mut state.desk_mut().shift {
                    let before = (shift.lane, shift.delta);
                    shift.lane = lane;
                    shift.delta = if lane.is_some() {
                        0
                    } else {
                        days.saturating_mul(DAY_MS)
                    };
                    if before != (shift.lane, shift.delta) {
                        state.redraw();
                    }
                }
            }
            Phase::Up => {
                let state = (self.get_mut)(s);
                let moved = state.desk_mut().grab.take().is_some_and(|grab| grab.moved);
                if moved {
                    self.finish(s, !pull.cancelled, tx);
                }
            }
        }
    }
}
