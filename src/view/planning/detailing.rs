//! The actions on the details of a task: its pauses, its deadline and its constraint
//! (`gantt-editing`, `GED-050` to `GED-056`). Each has a preview and ends as one proposal, like
//! the others.

use super::edit::{Action, Refusal};
use super::state::GanttState;
use crate::model::base::Id;
use crate::model::plan::{
    Constraint, ConstraintKind, MOST_PAUSES, Parts, Plan, PlanChange, Timing,
};
use crate::model::time::{DAY_MS, Date};

const HOUR_MS: i64 = 3_600_000;

/// The preview of an action on a detail.
#[derive(Clone, Debug)]
pub(super) enum Detail {
    /// A new pause, after some work and of some length, in milliseconds.
    Split {
        task: Id,
        before: Parts,
        worked: i64,
        pause: i64,
    },
    /// A pause less.
    Join { task: Id, before: Parts, at: usize },
    Deadline {
        task: Id,
        before: Option<Date>,
        value: Option<Date>,
        /// Where a new deadline starts.
        first: Date,
    },
    Constraint {
        task: Id,
        before: Option<Constraint>,
        kind: Option<ConstraintKind>,
        date: Date,
        /// The first and the last day of the task, where a new constraint starts.
        days: Option<[Date; 2]>,
    },
}

/// The step of the place and the length of a pause.
fn step_of(parts: &Parts) -> i64 {
    match parts.timing {
        Timing::Days { .. } => DAY_MS,
        Timing::Times { .. } => HOUR_MS,
    }
}

fn day_after(day: Date, by: i64) -> Date {
    let moved = day.day_number().checked_add(by);
    moved.and_then(Date::from_day_number).unwrap_or(day)
}

impl Detail {
    pub(super) fn task(&self) -> &Id {
        match self {
            Detail::Split { task, .. }
            | Detail::Join { task, .. }
            | Detail::Deadline { task, .. }
            | Detail::Constraint { task, .. } => task,
        }
    }

    /// The time and the pauses that the previewed task would have.
    pub(super) fn parts(&self) -> Option<Parts> {
        match self {
            Detail::Split {
                before,
                worked,
                pause,
                ..
            } => before.split(*worked, *pause),
            Detail::Join { before, at, .. } => before.join(*at),
            Detail::Deadline { .. } | Detail::Constraint { .. } => None,
        }
    }

    /// The pause that is new or goes.
    pub(super) fn pause(&self) -> Option<Timing> {
        match self {
            Detail::Split { worked, .. } => {
                let after = self.parts()?;
                after.pauses.get(after.pause_after(*worked)?).copied()
            }
            Detail::Join { before, at, .. } => before.pauses.get(*at).copied(),
            Detail::Deadline { .. } | Detail::Constraint { .. } => None,
        }
    }

    /// The constraint that the task would have.
    pub(super) fn constraint(&self) -> Option<Constraint> {
        match self {
            Detail::Constraint { kind, date, .. } => {
                kind.map(|kind| Constraint { kind, date: *date })
            }
            _ => None,
        }
    }

    /// Left and right: the place, the pause or the date.
    pub(super) fn step(&mut self, by: i64) {
        match self {
            Detail::Split {
                before,
                worked,
                pause,
                ..
            } => {
                let next = worked.saturating_add(by.saturating_mul(step_of(before)));
                // A step past the first or last work goes as far as there is some.
                let step = step_of(before);
                let most = (before.worked_ms() - 1).div_euclid(step) * step;
                let next = next.clamp(step.min(most), most);
                if before.split(next, *pause).is_some() {
                    *worked = next;
                }
            }
            Detail::Join { before, at, .. } => {
                let count = before.pauses.len().max(1) as i64;
                *at = (*at as i64 + by).rem_euclid(count).unsigned_abs() as usize;
            }
            Detail::Deadline { value, first, .. } => {
                *value = Some(value.map_or(*first, |day| day_after(day, by)));
            }
            Detail::Constraint { kind, date, .. } => {
                if kind.is_some() {
                    *date = day_after(*date, by);
                }
            }
        }
    }

    /// Up and down: a longer or shorter pause, or the next kind of constraint.
    pub(super) fn turn(&mut self, by: i64) {
        match self {
            Detail::Split {
                before,
                worked,
                pause,
                ..
            } => {
                let step = step_of(before);
                let next = pause.saturating_sub(by.saturating_mul(step)).max(step);
                if before.split(*worked, next).is_some() {
                    *pause = next;
                }
            }
            Detail::Constraint {
                before,
                kind,
                date,
                days,
                ..
            } => {
                let all = ConstraintKind::ALL;
                // No constraint stands before the first kind.
                let at = kind.and_then(|k| all.iter().position(|&a| a == k));
                let at = at.map_or(0, |at| at as i64 + 1);
                let next = (at + by).rem_euclid(all.len() as i64 + 1);
                let was = *kind;
                *kind = usize::try_from(next - 1)
                    .ok()
                    .and_then(|n| all.get(n).copied());
                // Until the user chooses a date, it is the one that the task has now.
                let own = before.map(|c| c.date) == Some(*date)
                    || days.is_some_and(|[a, b]| *date != a && *date != b);
                if let (Some(now), Some([first, last]), false) = (*kind, *days, own) {
                    let changes = was.is_none_or(|w| w.is_start() != now.is_start());
                    if changes {
                        *date = if now.is_start() { first } else { last };
                    }
                }
            }
            Detail::Join { .. } | Detail::Deadline { .. } => {}
        }
    }

    /// No deadline or no constraint.
    pub(super) fn clear(&mut self) {
        match self {
            Detail::Deadline { value, .. } => *value = None,
            Detail::Constraint { kind, .. } => *kind = None,
            Detail::Split { .. } | Detail::Join { .. } => {}
        }
    }

    /// The change that it stands for; `None` while it changes nothing.
    pub(super) fn change(&self) -> Option<PlanChange> {
        let task = self.task().clone();
        match self {
            Detail::Split { before, .. } | Detail::Join { before, .. } => {
                Some(PlanChange::Pauses {
                    task,
                    before: before.clone(),
                    after: self.parts()?,
                })
            }
            Detail::Deadline { before, value, .. } => {
                (before != value).then_some(PlanChange::Deadline {
                    task,
                    before: *before,
                    after: *value,
                })
            }
            Detail::Constraint { before, .. } => {
                let after = self.constraint();
                (*before != after).then_some(PlanChange::Constraint {
                    task,
                    before: *before,
                    after,
                })
            }
        }
    }

    /// Whether the plan still has what the preview started from.
    pub(super) fn stands(&self, plan: &Plan) -> bool {
        plan.task(self.task()).is_some_and(|task| match self {
            Detail::Split { before, .. } | Detail::Join { before, .. } => {
                task.parts().as_ref() == Some(before)
            }
            Detail::Deadline { before, .. } => task.due() == *before,
            Detail::Constraint { before, .. } => task.constrained() == *before,
        })
    }
}

impl GanttState {
    /// Starts an action on a detail of a task that editing may change.
    pub(super) fn detail_for(&self, action: Action, id: &Id) -> Result<Detail, Refusal> {
        let undated = || Refusal::Undated(id.clone());
        let found = self.plan().task(id).ok_or_else(undated)?;
        let task = id.clone();
        let days = || {
            let at = self.drawn().position(id)?;
            let shown = self.schedule().get(at)?;
            let first = shown.span?.start_ms.div_euclid(DAY_MS);
            let last = shown.last_day()?;
            Some([Date::from_day_number(first)?, Date::from_day_number(last)?])
        };
        match action {
            Action::Join => {
                let before = found.parts().ok_or_else(undated)?;
                if before.pauses.is_empty() {
                    return Err(Refusal::NoPauses(task));
                }
                Ok(Detail::Join {
                    task,
                    before,
                    at: 0,
                })
            }
            Action::Deadline => {
                let before = found.due();
                let own = before.or_else(|| days().map(|d| d[1]));
                let first = own.ok_or_else(undated)?;
                Ok(Detail::Deadline {
                    task,
                    before,
                    value: Some(first),
                    first,
                })
            }
            Action::Constraint => {
                let (before, days) = (found.constrained(), days());
                let own = before.map(|c| c.date).or(days.map(|d| d[0]));
                Ok(Detail::Constraint {
                    task,
                    before,
                    kind: Some(before.map_or(ConstraintKind::StartNoEarlier, |c| c.kind)),
                    date: own.ok_or_else(undated)?,
                    days,
                })
            }
            _ => {
                let before = found.parts().ok_or_else(undated)?;
                if before.pauses.len() >= MOST_PAUSES {
                    return Err(Refusal::ManyPauses(task));
                }
                let step = step_of(&before);
                // The middle in whole steps, but behind some work.
                let half = (before.worked_ms() / 2).div_euclid(step) * step;
                let half = half.max(step);
                if before.split(half, step).is_none() {
                    return Err(Refusal::Short(task));
                }
                Ok(Detail::Split {
                    task,
                    before,
                    worked: half,
                    pause: step,
                })
            }
        }
    }
}
