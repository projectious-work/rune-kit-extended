//! Changing who works on a task, in the views that show the work of resources: the assignment that an
//! action is about, the next person and the next amount (`planning-views`, `PLV-072` to `PLV-080`).

use std::collections::BTreeSet;

use rune::Tx;

use super::common::{Link, amount};
use super::desk::{Act, Moves, Shift, title};
use super::edit::{Notice, PlanProposal, Refusal};
use crate::model::base::Id;
use crate::model::plan::{Assignment, Part, Plan, PlanChange, Units, WorkChange, days_of};
use crate::model::time::Zone;
use crate::view::messages::{Messages, fill};

/// The steps and pages of an amount: thousandths of the capacity and minutes of work.
const SHARES: [i64; 2] = [100, 500];
const MINUTES: [i64; 2] = [60, 480];
/// What a new person starts with: all of their capacity.
const WHOLE: u32 = 1_000;

/// The assignment of a task that an action changes: that of the resource `hand`, else the first.
pub(super) fn work_of(plan: &Plan, task: &Id, hand: Option<usize>) -> Option<Assignment> {
    let at = plan.position(task)?;
    let mut all = plan.assigned().iter().enumerate();
    let own = all.clone().find(|(_, a)| a[0] == at && Some(a[1]) == hand);
    let (found, _) = own.or_else(|| all.find(|(_, a)| a[0] == at))?;
    plan.assignments().get(found).cloned()
}

/// The position of the resource of an assignment.
pub(super) fn hand_of(plan: &Plan, work: &Assignment) -> Option<usize> {
    let mut all = plan.resources().iter();
    all.position(|r| r.id() == work.resource())
}

/// A change that the user asked for in a view of the work, until the host accepts or rejects it.
///
/// The identity of a new assignment is free in the plan that the view shows.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkProposal {
    /// Names this proposal in the answer.
    pub number: u64,
    /// The change, with the old and the new value.
    pub change: WorkChange,
    /// The dependencies that the new values contradict. Nothing is rescheduled.
    pub contradicts: Vec<Id>,
    /// The tasks that are later than their deadline or break their constraint with the new values.
    pub breaks: Vec<Id>,
}

/// What a view asks its host for: a change of the plan, also of who works.
pub(super) trait Asked: Clone + 'static {
    fn of(number: u64, change: WorkChange, plan: &Plan, zone: &Zone) -> Option<Self>;
    fn number(&self) -> u64;
    fn tasks(&self) -> Vec<&Id>;
}

impl Asked for PlanProposal {
    fn of(number: u64, change: WorkChange, plan: &Plan, zone: &Zone) -> Option<Self> {
        match change {
            WorkChange::Plan(change) => Some(PlanProposal::new(number, change, plan, zone)),
            _ => None,
        }
    }

    fn number(&self) -> u64 {
        self.number
    }

    fn tasks(&self) -> Vec<&Id> {
        self.change.tasks()
    }
}

impl Asked for WorkProposal {
    fn of(number: u64, change: WorkChange, plan: &Plan, zone: &Zone) -> Option<Self> {
        let own = |change: &PlanChange| {
            let contradicts = plan.contradicted(zone, change);
            (contradicts, plan.broken_by(zone, change))
        };
        // Who works says nothing about the days.
        let (contradicts, breaks) = match &change {
            WorkChange::Plan(change) => own(change),
            _ => Default::default(),
        };
        Some(WorkProposal {
            number,
            change,
            contradicts,
            breaks,
        })
    }

    fn number(&self) -> u64 {
        self.number
    }

    fn tasks(&self) -> Vec<&Id> {
        self.change.tasks()
    }
}

/// The first day of a task and the day after its last one.
pub(super) fn days(plan: &Plan, task: &Id, zone: &Zone) -> Option<[i64; 2]> {
    days_of(plan.schedule(zone).get(plan.position(task)?)?)
}

/// Whether a resource works on a task.
fn works(plan: &Plan, task: &Id, resource: usize) -> bool {
    let at = plan.position(task);
    let mut all = plan.assigned().iter();
    all.any(|&[task, who]| Some(task) == at && who == resource)
}

/// The next resource after `from` that does not work on the task yet, or `own`.
fn next(plan: &Plan, task: &Id, from: usize, by: isize, own: Option<usize>) -> Option<usize> {
    let mut at = from;
    loop {
        at = at.checked_add_signed(by)?;
        if at >= plan.resources().len() {
            return None;
        }
        if Some(at) == own || !works(plan, task, at) {
            return Some(at);
        }
    }
}

/// A name for a new assignment that the plan does not have.
fn free(plan: &Plan) -> Id {
    let names: BTreeSet<&str> = plan.assignments().iter().map(|a| a.id().as_str()).collect();
    let mut number = names.len() + 1;
    loop {
        let name = format!("assignment-{number}");
        if !names.contains(name.as_str()) {
            return Id::new(name);
        }
        number += 1;
    }
}

/// The amount after some steps. It never becomes nothing: that is the end of the work.
fn turned(units: Units, by: i64, page: bool) -> Units {
    let to = |value: u32, steps: [i64; 2], most: u32| {
        let step = by * steps[usize::from(page)];
        let least = i64::from(value).min(steps[0]);
        let value = (i64::from(value) + step).clamp(least, i64::from(most));
        u32::try_from(value).unwrap_or(most)
    };
    match units {
        Units::Share { permille } => Units::Share {
            permille: to(permille, SHARES, 10_000),
        },
        Units::Work { minutes } => Units::Work {
            minutes: to(minutes, MINUTES, 60_000_000),
        },
    }
}

fn units_text(units: Units, messages: &Messages) -> String {
    match units {
        Units::Share { permille } => {
            let percent = (permille / 10).to_string();
            fill(&messages.capacity_percent, &[("percent", &percent)])
        }
        Units::Work { minutes } => amount(i64::from(minutes) * 1_000, messages),
    }
}

/// The change of who works on a task that a preview stands for.
pub(super) fn change(plan: &Plan, shift: &Shift) -> Option<WorkChange> {
    let given = |to: usize| {
        let resource = plan.resources().get(to)?.id().clone();
        (!works(plan, &shift.task, to)).then_some(resource)
    };
    match shift.act {
        Act::Join => {
            let new = Assignment::share(free(plan), shift.task.clone(), given(shift.lane?)?, WHOLE);
            Some(WorkChange::Assign(new))
        }
        Act::Amount(units) => {
            let before = shift.work.clone()?;
            let after = before.clone().taking(units);
            (after != before).then_some(WorkChange::Reassign { before, after })
        }
        Act::Time => {
            let before = shift.work.clone()?;
            let after = before.clone().given_to(given(shift.lane?)?);
            Some(WorkChange::Reassign { before, after })
        }
    }
}

impl<S: 'static, T: Moves> Link<S, T, T::Event> {
    /// What a change of who works on a task would do.
    pub(super) fn staffed(&self, state: &T, shift: &Shift) -> Option<String> {
        let plan = state.plan();
        let own = ("title", title(plan, &shift.task));
        let name = |at: usize| plan.resources().get(at).map(|r| r.name());
        let hand = shift.work.as_ref().and_then(|work| hand_of(plan, work));
        let who = shift.lane.or(hand)?;
        let named = ("name", name(who)?);
        let already = shift.lane.is_some_and(|to| works(plan, &shift.task, to));
        let said = match shift.act {
            _ if already => return Some(fill(&self.work.already, &[named, own])),
            Act::Join => fill(&self.work.joined, &[named, own]),
            Act::Amount(units) => {
                let value = units_text(units, &self.messages);
                fill(&self.work.takes, &[named, own, ("amount", &value)])
            }
            Act::Time => {
                let from = ("from", name(hand?)?);
                fill(&self.work.given, &[own, from, ("to", named.1)])
            }
        };
        Some(self.strain(state, who, said))
    }

    /// The preview with how many days are too full for the resource then.
    pub(super) fn strain(&self, state: &T, who: usize, said: String) -> String {
        match state.strained(who) {
            0 => said,
            days => {
                let days = days.to_string();
                let more = fill(&self.messages.plan_over_days, &[("count", &days)]);
                format!("{said}, {more}")
            }
        }
    }

    /// Starts to change the amount of the work on the current task, or to add a person to it.
    pub(super) fn begin_work(&self, s: &mut S, join: bool, tx: &mut Tx) {
        self.finish(s, false, tx);
        let state = (self.get)(s);
        let plan = state.plan();
        let Some(task) = state.current().cloned() else {
            return;
        };
        let work = work_of(plan, &task, state.hand());
        let (act, lane) = if join {
            let hand = work.as_ref().and_then(|work| hand_of(plan, work));
            let from = hand.or(state.hand()).unwrap_or(0);
            let free = next(plan, &task, from, 1, None);
            let free = free.or_else(|| {
                let from = plan.resources().len();
                next(plan, &task, from, -1, None)
            });
            (Act::Join, free)
        } else {
            let units = work.as_ref().map(Assignment::units);
            (
                Act::Amount(units.unwrap_or(Units::Share { permille: WHOLE })),
                None,
            )
        };
        if self.take(s, &task, Part::Move, act) {
            let state = (self.get_mut)(s);
            if let Some(shift) = &mut state.desk_mut().shift {
                shift.lane = lane;
            }
            state.redraw();
            state.follow();
            self.speak(s, &self.messages.gantt_mode, tx);
        }
        tx.focus(format!("{}/grid", (self.get)(s).key()), false);
    }

    /// Ends the work of a resource on the current task. It can be undone, so nobody is asked.
    pub(super) fn leave(&self, s: &mut S, tx: &mut Tx) {
        self.finish(s, false, tx);
        let state = (self.get_mut)(s);
        tx.focus(format!("{}/grid", state.key()), false);
        let Some(task) = state.current().cloned() else {
            return;
        };
        let work = work_of(state.plan(), &task, state.hand());
        let refusal = self.work_refused(state, &task, work.is_some());
        state.desk_mut().notice = refusal.map(Notice::Refused);
        let Some(work) = work.filter(|_| state.desk().notice.is_none()) else {
            return;
        };
        let plan = state.plan();
        let name = hand_of(plan, &work).map_or("", |at| plan.resources()[at].name());
        let said = fill(
            &self.work.left,
            &[("name", name), ("title", title(plan, &task))],
        );
        self.propose(s, WorkChange::Unassign(work), said, tx);
    }

    /// Why nobody can be added to a task, or the work on it cannot be changed.
    pub(super) fn work_refused(&self, state: &T, task: &Id, works: bool) -> Option<Refusal> {
        let id = task.clone();
        if state.desk().waiting(task) {
            Some(Refusal::Waiting(id))
        } else if self.locked.contains(task) {
            Some(Refusal::Locked(id))
        } else {
            (!works).then_some(Refusal::NoWork(id))
        }
    }

    /// Changes the amount by steps.
    pub(super) fn turn_amount(&self, s: &mut S, by: i64, page: bool, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if let Some(shift) = &mut state.desk_mut().shift
            && let Act::Amount(units) = shift.act
        {
            shift.act = Act::Amount(turned(units, by, page));
        }
        state.redraw();
        self.speak(s, "{value}", tx);
    }

    /// The resource that Up and Down take next: one that does not work on the task yet.
    pub(super) fn next_hand(&self, state: &T, shift: &Shift, by: isize) -> Option<usize> {
        let plan = state.plan();
        let own = shift.work.as_ref().and_then(|work| hand_of(plan, work));
        let own = own.filter(|_| shift.act == Act::Time);
        next(plan, &shift.task, shift.lane.or(own)?, by, own)
    }

    /// Whether everyone works on a task already.
    pub(super) fn all_work(state: &T, task: &Id) -> bool {
        let plan = state.plan();
        (0..plan.resources().len()).all(|at| works(plan, task, at))
    }
}
