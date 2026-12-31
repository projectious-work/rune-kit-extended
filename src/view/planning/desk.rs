//! Moving tasks in the views that show no tree: the preview, the open proposals and the keys, which
//! the roadmap and the calendar share (`planning-views`, `PLV-060` to `PLV-071`).

use std::borrow::Cow;
use std::collections::BTreeSet;

use rune::{Key, KeyEvent, LiveRegion, Phase, Tx};

use super::common::Link;
use super::edit::{Notice, PlanProposal, Refusal};
use super::text::{RowText, when};
use super::words;
use crate::model::base::{Applied, Id, effort};
use crate::model::plan::{
    Kind, Part, Plan, PlanChange, Scheduled, Timing, TreePlace, default_lanes,
};
use crate::model::time::{DAY_MS, Zone};
use crate::view::messages::fill;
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
    before: Timing,
    /// Wall-clock milliseconds that the part moved.
    delta: i64,
    /// Another lane that it goes to; its time stays then.
    pub(super) lane: Option<usize>,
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
}

/// What a view keeps of moving tasks.
#[derive(Clone, Debug, Default)]
pub(super) struct Desk {
    pub(super) shift: Option<Shift>,
    pub(super) grab: Option<Grab>,
    pub(super) notice: Option<Notice>,
    proposals: Vec<PlanProposal>,
    made: u64,
}

/// The state of a view on which tasks move.
pub(super) trait Moves: 'static {
    /// What the view tells its host.
    type Event;

    fn desk(&self) -> &Desk;
    fn desk_mut(&mut self) -> &mut Desk;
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
    /// Shows the time that the preview has now.
    fn follow(&mut self);
    /// Ends the preview: what else changed for the host to know.
    fn settled(&mut self, applied: bool) -> Option<Self::Event>;
    /// How far a drag went from its press to a point of the element: days and, over another lane,
    /// that lane.
    fn travel(&mut self, grab: &Grab, to: [f32; 2]) -> (i64, Option<usize>);
    fn chosen(task: Id) -> Self::Event;
    fn proposed(proposal: PlanProposal) -> Self::Event;
}

/// The top-level summary task of a lane, or `None` for the lane of the tasks below none. The outer
/// `None` is for no lane.
fn lane_parent(plan: &Plan, lane: usize) -> Option<Option<Id>> {
    let top = plan.order().iter().copied();
    let top = top.filter(|&at| plan.depth_of(at) == 0 && !plan.children_of(at).is_empty());
    let parents: Vec<Id> = top.map(|at| plan.tasks()[at].id().clone()).collect();
    match parents.get(lane) {
        Some(parent) => Some(Some(parent.clone())),
        None => (lane == parents.len()).then_some(None),
    }
}

/// The lane of a task: that of the summary task on top of it.
fn lane_of(plan: &Plan, task: &Id) -> Option<usize> {
    let mut at = plan.position(task)?;
    while let Some(parent) = plan.parent_of(at) {
        at = parent;
    }
    let top = plan.tasks()[at].id();
    let count = default_lanes(plan).len();
    let own = (0..count).find(|&lane| lane_parent(plan, lane).flatten().as_ref() == Some(top));
    // A task on the top level is in the last lane, which has no summary task.
    Some(own.unwrap_or_else(|| {
        let parents = (0..count).filter(|&lane| lane_parent(plan, lane).flatten().is_some());
        parents.count()
    }))
}

impl Desk {
    pub(super) fn proposals(&self) -> &[PlanProposal] {
        &self.proposals
    }

    pub(super) fn waiting(&self, task: &Id) -> bool {
        let mut open = self.proposals.iter();
        open.any(|p| p.change.tasks().contains(&task))
    }

    fn take(&mut self, number: u64) -> Option<PlanProposal> {
        let at = self.proposals.iter().position(|p| p.number == number)?;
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
        if let Some(task) = proposal.change.tasks().last().map(|&id| id.clone()) {
            self.notice = Some(Notice::Rejected {
                title: title(plan, &task).into_owned(),
                task: Some(task),
                reason,
            });
        }
        Applied::Accepted
    }

    /// Drops what no longer fits the plan: a preview of another time, and what is about tasks
    /// that are gone.
    pub(super) fn reconcile(&mut self, plan: &Plan) {
        let stands = |shift: &Shift| {
            let task = plan.task(&shift.task);
            task.and_then(|t| t.timing()) == Some(shift.before)
        };
        if self.shift.as_ref().is_some_and(|shift| !stands(shift)) {
            self.shift = None;
            self.grab = None;
        }
        let has = |id: &Id| plan.task(id).is_some();
        self.proposals
            .retain(|p| p.change.tasks().into_iter().all(has));
        let gone =
            matches!(&self.notice, Some(Notice::Rejected { task: Some(task), .. }) if !has(task));
        if gone {
            self.notice = None;
        }
    }
}

fn title<'a>(plan: &'a Plan, task: &'a Id) -> Cow<'a, str> {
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
    Some((shift, after.unwrap_or(shift.before)))
}

/// The change that the preview stands for; `None` while it changes nothing.
fn change<T: Moves>(state: &T) -> Option<PlanChange> {
    let (shift, after) = after(state)?;
    let task = shift.task.clone();
    if let Some(lane) = shift.lane {
        let after = TreePlace {
            parent: lane_parent(state.plan(), lane)?,
            before: None,
        };
        let before = state.plan().place_of(&task)?;
        let may = state.plan().can_place(&task, &after);
        return may.then_some(PlanChange::Place {
            task,
            before,
            after,
        });
    }
    (after != shift.before).then_some(PlanChange::Time {
        task,
        before: shift.before,
        after,
    })
}

impl<S: 'static, T: Moves> Link<S, T, T::Event> {
    fn words(&self) -> RowText<'_> {
        RowText {
            messages: &self.messages,
            details: &self.details,
            tree: &self.edit,
            dates: &self.dates,
            outline: false,
        }
    }

    /// Whether a task goes to another lane by a drag or a key.
    pub(super) fn lanes(&self, state: &T) -> bool {
        self.structured && state.own_lanes()
    }

    /// What the preview would do, and which deadline or constraint it would break.
    pub(super) fn preview(&self, state: &T) -> Option<String> {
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
        for more in words::off(plan.task(&shift.task)?, &shown, &self.words()) {
            said = format!("{said}, {more}");
        }
        Some(said)
    }

    /// The message of the state in words.
    pub(super) fn told(&self, state: &T) -> Option<String> {
        let plan = state.plan();
        Some(match state.desk().notice.as_ref()? {
            Notice::Rejected { title, reason, .. } => fill(
                &self.messages.gantt_rejected,
                &[("title", &effort::name(title)), ("reason", reason)],
            ),
            Notice::Refused(refusal) => {
                words::refused(|id| title(plan, id).into_owned(), refusal, &self.words())
            }
        })
    }

    fn speak(&self, s: &S, text: &str, tx: &mut Tx) {
        if let Some(value) = self.preview((self.get)(s)) {
            tx.announce(fill(text, &[("value", &value)]), LiveRegion::Polite);
        }
    }

    /// Starts to move a part of a task. Returns whether it can.
    fn take(&self, s: &mut S, task: &Id, part: Part) -> bool {
        let state = (self.get_mut)(s);
        state.desk_mut().notice = None;
        if let Some(refusal) = refuses(state, task, part, &self.locked) {
            state.desk_mut().notice = Some(Notice::Refused(refusal));
            return false;
        }
        let Some(before) = state.plan().task(task).and_then(|t| t.timing()) else {
            return false;
        };
        state.desk_mut().shift = Some(Shift {
            task: task.clone(),
            part,
            before,
            delta: 0,
            lane: None,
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
        if self.take(s, &task, part) {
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
        shift.lane = None;
        shift.delta = shift.delta.saturating_add(add);
        if after(state).map(|a| a.1) == old
            && let Some(shift) = &mut state.desk_mut().shift
        {
            shift.delta = shift.delta.saturating_sub(add);
        }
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
        let proposal = change.map(|change| {
            state.desk_mut().made += 1;
            let number = state.desk().made;
            let proposal = PlanProposal::new(number, change, state.plan(), state.zone());
            state.desk_mut().proposals.push(proposal.clone());
            proposal
        });
        if let Some(more) = more {
            self.send(s, more, tx);
        }
        match proposal {
            Some(proposal) => {
                let value = said.unwrap_or_default();
                let text = fill(&self.messages.gantt_proposed, &[("value", &value)]);
                tx.announce(text, LiveRegion::Polite);
                self.send(s, T::proposed(proposal), tx);
            }
            None if !apply => {
                tx.announce(self.messages.gantt_cancelled.clone(), LiveRegion::Polite);
            }
            None => {}
        }
        true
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
        let [step, page] = state.steps();
        let row = state.row_days();
        match (&event.key, row) {
            // Shift with an arrow still pans.
            (Key::Left | Key::Right, _) if mods.shift => return false,
            (Key::Escape, _) => {
                self.finish(s, false, tx);
            }
            (Key::Enter, _) => {
                self.finish(s, true, tx);
            }
            (Key::Left, _) => self.step(s, -step, tx),
            (Key::Right, _) => self.step(s, step, tx),
            (Key::PageUp, _) => self.step(s, -page, tx),
            (Key::PageDown, _) => self.step(s, page, tx),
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
                    if !self.take(s, &task, part) {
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
                let own = lane_of(state.plan(), &grab.task);
                let lane = lane.filter(|&lane| lanes && Some(lane) != own);
                if let Some(shift) = &mut state.desk_mut().shift {
                    shift.lane = lane;
                    shift.delta = if lane.is_some() {
                        0
                    } else {
                        days.saturating_mul(DAY_MS)
                    };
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
