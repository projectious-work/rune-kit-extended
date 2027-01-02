//! Changes of a plan as proposals: what changes, its inverse, and what it would contradict
//! (`gantt-editing`).

use std::collections::VecDeque;

use super::{
    Branch, Constraint, Dependency, DependencyKind, Parts, Plan, Task, Timing, TreePlace, is_off,
};
use crate::model::base::{Id, ModelError};
use crate::model::time::{DAY_MS, Date, Instant, Zone};

/// Which part of a task an action changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Both ends: the task moves.
    Move,
    /// The start.
    Start,
    /// The end.
    End,
}

/// One change of a plan, with the old value and the new one (`GED-001`).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PlanChange {
    /// A task is moved or resized.
    Time {
        /// The task.
        task: Id,
        /// When it was.
        before: Timing,
        /// When it shall be.
        after: Timing,
    },
    /// The finished share of a task.
    Progress {
        /// The task.
        task: Id,
        /// The share before.
        before: f64,
        /// The share after.
        after: f64,
    },
    /// A task is split by a pause, or joined again.
    Pauses {
        /// The task.
        task: Id,
        /// Its time and pauses before.
        before: Parts,
        /// Its time and pauses after.
        after: Parts,
    },
    /// The deadline of a task is set, changed or cleared.
    Deadline {
        /// The task.
        task: Id,
        /// The last day before.
        before: Option<Date>,
        /// The last day after.
        after: Option<Date>,
    },
    /// The constraint of a task is set, changed or cleared.
    Constraint {
        /// The task.
        task: Id,
        /// The constraint before.
        before: Option<Constraint>,
        /// The constraint after.
        after: Option<Constraint>,
    },
    /// A dependency is created.
    Link(Dependency),
    /// A dependency is deleted.
    Unlink(Dependency),
    /// A task gets another title.
    Rename {
        /// The task.
        task: Id,
        /// The title before.
        before: String,
        /// The title after.
        after: String,
    },
    /// A task stands at another place of the tree, with all its parts.
    Place {
        /// The task.
        task: Id,
        /// Where it stood.
        before: TreePlace,
        /// Where it shall stand.
        after: TreePlace,
    },
    /// A task is created, with its parts and what hangs on them if it has any.
    Add(Box<Branch>),
    /// A task is deleted, with all its parts, their dependencies and their assignments.
    Remove(Box<Branch>),
}

impl PlanChange {
    /// The change that undoes this one (`GED-002`).
    #[must_use]
    pub fn inverse(&self) -> PlanChange {
        match self.clone() {
            PlanChange::Time {
                task,
                before,
                after,
            } => PlanChange::Time {
                task,
                before: after,
                after: before,
            },
            PlanChange::Progress {
                task,
                before,
                after,
            } => PlanChange::Progress {
                task,
                before: after,
                after: before,
            },
            PlanChange::Pauses {
                task,
                before,
                after,
            } => PlanChange::Pauses {
                task,
                before: after,
                after: before,
            },
            PlanChange::Deadline {
                task,
                before,
                after,
            } => PlanChange::Deadline {
                task,
                before: after,
                after: before,
            },
            PlanChange::Constraint {
                task,
                before,
                after,
            } => PlanChange::Constraint {
                task,
                before: after,
                after: before,
            },
            PlanChange::Link(dependency) => PlanChange::Unlink(dependency),
            PlanChange::Unlink(dependency) => PlanChange::Link(dependency),
            PlanChange::Rename {
                task,
                before,
                after,
            } => PlanChange::Rename {
                task,
                before: after,
                after: before,
            },
            PlanChange::Place {
                task,
                before,
                after,
            } => PlanChange::Place {
                task,
                before: after,
                after: before,
            },
            PlanChange::Add(branch) => PlanChange::Remove(branch),
            PlanChange::Remove(branch) => PlanChange::Add(branch),
        }
    }

    /// The task that changes, or both ends of the dependency; the task that is created or deleted and
    /// then its parts.
    pub fn tasks(&self) -> Vec<&Id> {
        match self {
            PlanChange::Time { task, .. }
            | PlanChange::Progress { task, .. }
            | PlanChange::Pauses { task, .. }
            | PlanChange::Deadline { task, .. }
            | PlanChange::Constraint { task, .. }
            | PlanChange::Rename { task, .. }
            | PlanChange::Place { task, .. } => vec![task],
            PlanChange::Add(branch) | PlanChange::Remove(branch) => {
                branch.tasks.iter().map(Task::id).collect()
            }
            PlanChange::Link(d) | PlanChange::Unlink(d) => vec![d.from(), d.to()],
        }
    }
}

/// The instant moved by `delta` of wall-clock time in `zone`.
fn moved(at: Instant, delta: i64, zone: &Zone) -> Option<Instant> {
    zone.instant_of_wall(zone.wall_millis(at).checked_add(delta)?)
}

fn shift_days(start: Date, end: Date, part: Part, delta: i64) -> Option<Timing> {
    let days = delta / DAY_MS;
    let (s, e) = (start.day_number(), end.day_number());
    let (s, e) = match part {
        Part::Move => (s + days, e + days),
        // A milestone has no length to change.
        _ if s == e => return None,
        Part::Start => ((s + days).min(e - 1), e),
        Part::End => (s, (e + days).max(s + 1)),
    };
    Some(Timing::Days {
        start: Date::from_day_number(s)?,
        end: Date::from_day_number(e)?,
    })
}

fn shift_times(
    (start, end): (Instant, Instant),
    part: Part,
    (delta, step): (i64, i64),
    zone: &Zone,
) -> Option<Timing> {
    let length = end.millis() - start.millis();
    let least = step.min(length);
    let (start, end) = match part {
        // Elapsed time stays also across a change of the clock (`GED-003`).
        Part::Move => {
            let start = moved(start, delta, zone)?;
            (start, Instant::from_millis(start.millis() + length)?)
        }
        _ if length == 0 => return None,
        Part::Start => {
            let latest = Instant::from_millis(end.millis() - least)?;
            (moved(start, delta, zone)?.min(latest), end)
        }
        Part::End => {
            let earliest = Instant::from_millis(start.millis() + least)?;
            (start, moved(end, delta, zone)?.max(earliest))
        }
    };
    Some(Timing::Times { start, end })
}

/// The time of a task after `part` of it moved by `delta` wall-clock milliseconds, in steps of
/// `step` milliseconds (`GED-003`, `GED-004`). `None` if nothing changes, or if the calendar
/// cannot hold the result.
pub fn shift(timing: Timing, part: Part, (delta, step): (i64, i64), zone: &Zone) -> Option<Timing> {
    if delta == 0 {
        return None;
    }
    let after = match timing {
        Timing::Days { start, end } => shift_days(start, end, part, delta),
        Timing::Times { start, end } => shift_times((start, end), part, (delta, step), zone),
    };
    after.filter(|&after| after != timing)
}

impl Task {
    /// The time of the task after `part` of it moved, as [`shift`] does; its pauses keep some work
    /// before and behind them.
    pub fn shifted(&self, part: Part, by: (i64, i64), zone: &Zone) -> Option<Timing> {
        let after = shift(self.timing()?, part, by, zone)?;
        if part == Part::Move {
            return Some(after);
        }
        let after = self.around_pauses(after, by.1)?;
        (Some(after) != self.timing()).then_some(after)
    }
}

impl Plan {
    /// The plan with this change, checked like a new one. A host uses it to accept or to undo.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownId`] for a task or a dependency to delete that the plan does not
    /// have, and for something that hangs on a task to delete but is not in its [`Branch`];
    /// [`ModelError::ParentCycle`] for a task that would be a part of itself;
    /// [`ModelError::LimitExceeded`] for a branch without tasks; and the errors of [`Plan::new`]
    /// and [`Plan::with_resources`].
    pub fn applied(&self, change: &PlanChange) -> Result<Plan, ModelError> {
        let mut tasks = self.tasks().to_vec();
        let mut dependencies = self.dependencies().to_vec();
        let at = |id: &Id| {
            self.position(id)
                .ok_or_else(|| ModelError::UnknownId { id: id.clone() })
        };
        match change {
            // These change which tasks there are or their order, which the assignments follow.
            PlanChange::Rename { task, after, .. } => return self.renamed(task, after),
            PlanChange::Place { task, after, .. } => return self.moved_to(task, after),
            PlanChange::Add(branch) => return self.with_branch(branch),
            PlanChange::Remove(branch) => return self.without_branch(branch),
            PlanChange::Time { task, after, .. } => return self.timed(at(task)?, *after),
            PlanChange::Progress { task, after, .. } => tasks[at(task)?].progress = *after,
            PlanChange::Pauses { task, after, .. } => {
                let task = &mut tasks[at(task)?];
                task.timing = Some(after.timing);
                task.pauses.clone_from(&after.pauses);
            }
            PlanChange::Deadline { task, after, .. } => tasks[at(task)?].deadline = *after,
            PlanChange::Constraint { task, after, .. } => tasks[at(task)?].constraint = *after,
            PlanChange::Link(dependency) => dependencies.push(dependency.clone()),
            PlanChange::Unlink(dependency) => {
                let id = dependency.id();
                let Some(found) = dependencies.iter().position(|d| d.id() == id) else {
                    return Err(ModelError::UnknownId { id: id.clone() });
                };
                dependencies.remove(found);
            }
        }
        // None of these touches a resource or moves a task in the list, so the assignments stay valid.
        Plan::new(tasks, dependencies).map(|plan| plan.keeping_resources(self))
    }

    /// The plan with another time of one task. Only that task can become wrong, so nothing else is
    /// checked again: a drag in a large plan asks for this at each step.
    fn timed(&self, at: usize, after: Timing) -> Result<Plan, ModelError> {
        let mut plan = self.clone();
        plan.tasks[at].retime(after);
        plan.tasks[at].check(at)?;
        Ok(plan)
    }

    /// The plan with every task that has a time `days` later; see `Portfolio::moved`.
    pub(super) fn later(&self, days: i64, zone: &Zone) -> Result<Plan, ModelError> {
        let mut tasks = self.tasks().to_vec();
        for task in tasks.iter_mut().filter(|t| days != 0 && t.timing.is_some()) {
            let by = (days.saturating_mul(DAY_MS), DAY_MS);
            let limit = "calendar";
            let after = task.shifted(Part::Move, by, zone);
            task.retime(after.ok_or(ModelError::LimitExceeded { limit })?);
        }
        Plan::new(tasks, self.dependencies().to_vec()).map(|plan| plan.keeping_resources(self))
    }

    /// The tasks of the cycle that a dependency of `to` on `from` would close, from `to` to
    /// `from`, also over the `extra` pairs of dependencies that are not in the plan yet
    /// (`GED-024`). `None` if it closes none.
    pub fn cycle_with(&self, extra: &[(Id, Id)], from: &Id, to: &Id) -> Option<Vec<Id>> {
        let (goal, start) = (self.position(from)?, self.position(to)?);
        let mut next = vec![Vec::new(); self.tasks().len()];
        for &[a, b] in self.links() {
            next[a].push(b);
        }
        for (a, b) in extra {
            if let (Some(a), Some(b)) = (self.position(a), self.position(b)) {
                next[a].push(b);
            }
        }
        let mut before = vec![None; self.tasks().len()];
        let mut open = VecDeque::from([start]);
        while let Some(task) = open.pop_front() {
            if task == goal {
                let mut path = vec![task];
                let mut at = task;
                while at != start {
                    at = before[at]?;
                    path.push(at);
                }
                let ids = path.iter().rev().map(|&i| self.tasks()[i].id().clone());
                return Some(ids.collect());
            }
            for &after in &next[task] {
                if after != start && before[after].is_none() {
                    before[after] = Some(task);
                    open.push_back(after);
                }
            }
        }
        None
    }

    /// A task and those above it, from below.
    pub(super) fn upward(&self, task: &Id) -> Vec<usize> {
        let mut out = Vec::new();
        let mut at = self.position(task);
        while let Some(task) = at {
            out.push(task);
            at = self.parent_of(task);
        }
        out
    }

    /// The tasks that are later than their deadline or break their constraint after `change`: of
    /// the task that it changes and the summaries above it. A fact for the host, like
    /// [`Plan::contradicted`].
    pub fn broken_by(&self, zone: &Zone, change: &PlanChange) -> Vec<Id> {
        let task = match change {
            PlanChange::Time { task, .. }
            | PlanChange::Pauses { task, .. }
            | PlanChange::Deadline { task, .. }
            | PlanChange::Constraint { task, .. }
            | PlanChange::Place { task, .. } => task,
            PlanChange::Add(branch) => match branch.root() {
                Some(task) => task.id(),
                None => return Vec::new(),
            },
            _ => return Vec::new(),
        };
        let Ok(plan) = self.applied(change) else {
            return Vec::new();
        };
        let schedule = plan.schedule(zone);
        let touched = plan.upward(task).into_iter();
        let off = touched.filter(|&at| is_off(&plan.tasks()[at], &schedule[at]));
        off.map(|at| plan.tasks()[at].id().clone()).collect()
    }

    /// The dependencies that the new values of `change` contradict (`GED-005`): of a task that
    /// moves in time or in the tree, those of it and of the summaries above it; of a new dependency, itself. A fact for
    /// the host; nothing is rescheduled.
    pub fn contradicted(&self, zone: &Zone, change: &PlanChange) -> Vec<Id> {
        let Ok(plan) = self.applied(change) else {
            return Vec::new();
        };
        let touched = match change {
            PlanChange::Time { task, .. }
            | PlanChange::Pauses { task, .. }
            | PlanChange::Place { task, .. } => plan.upward(task),
            PlanChange::Add(branch) => branch.root().map_or_else(Vec::new, |t| plan.upward(t.id())),
            PlanChange::Link(_) => Vec::new(),
            PlanChange::Progress { .. }
            | PlanChange::Deadline { .. }
            | PlanChange::Constraint { .. }
            | PlanChange::Rename { .. }
            | PlanChange::Remove(_)
            | PlanChange::Unlink(_) => return Vec::new(),
        };
        let new = match change {
            PlanChange::Link(dependency) => Some(dependency.id()),
            _ => None,
        };
        let schedule = plan.schedule(zone);
        let broken = |(dependency, &[from, to]): (&Dependency, &[usize; 2])| {
            let relevant =
                Some(dependency.id()) == new || touched.contains(&from) || touched.contains(&to);
            let (first, second) = (schedule[from].span?, schedule[to].span?);
            let (bound, value) = match dependency.dependency_kind() {
                DependencyKind::FinishToStart => (first.end_ms, second.start_ms),
                DependencyKind::StartToStart => (first.start_ms, second.start_ms),
                DependencyKind::FinishToFinish => (first.end_ms, second.end_ms),
                DependencyKind::StartToFinish => (first.start_ms, second.end_ms),
            };
            let broken = value < bound + dependency.lag() * 60_000;
            (relevant && broken).then(|| dependency.id().clone())
        };
        let pairs = plan.dependencies().iter().zip(plan.links());
        pairs.filter_map(broken).collect()
    }
}
