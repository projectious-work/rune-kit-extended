//! Changes of who works on the tasks of a plan, beside those of the tasks themselves
//! (`planning-views`, `PLV-072`).

use std::collections::BTreeSet;

use super::{Assignment, Plan, PlanChange};
use crate::model::base::{Id, ModelError};

/// One change that a view of the work asks for, with the old value and the new one.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum WorkChange {
    /// A task itself changes, such as its days.
    Plan(PlanChange),
    /// A resource works on a task from now on.
    Assign(Assignment),
    /// A resource no longer works on a task.
    Unassign(Assignment),
    /// The work on a task goes to another resource, or takes another amount.
    Reassign {
        /// The assignment before.
        before: Assignment,
        /// The assignment after, of the same identity.
        after: Assignment,
    },
}

impl From<PlanChange> for WorkChange {
    fn from(change: PlanChange) -> WorkChange {
        WorkChange::Plan(change)
    }
}

impl WorkChange {
    /// The change that undoes this one.
    #[must_use]
    pub fn inverse(&self) -> WorkChange {
        match self.clone() {
            WorkChange::Plan(change) => WorkChange::Plan(change.inverse()),
            WorkChange::Assign(assignment) => WorkChange::Unassign(assignment),
            WorkChange::Unassign(assignment) => WorkChange::Assign(assignment),
            WorkChange::Reassign { before, after } => WorkChange::Reassign {
                before: after,
                after: before,
            },
        }
    }

    /// The tasks that it is about, as [`PlanChange::tasks`].
    pub fn tasks(&self) -> Vec<&Id> {
        match self {
            WorkChange::Plan(change) => change.tasks(),
            WorkChange::Assign(assignment)
            | WorkChange::Unassign(assignment)
            | WorkChange::Reassign {
                after: assignment, ..
            } => vec![assignment.task()],
        }
    }
}

impl Plan {
    /// The resources whose days a change can alter, for sums that follow each step of a drag. `None`
    /// where the assignments get other positions, or where it is not worth telling.
    pub(crate) fn touched(&self, change: &WorkChange) -> Option<Vec<usize>> {
        let place = |work: &Assignment| {
            let mut all = self.resources().iter();
            all.position(|r| r.id() == work.resource())
        };
        let mut out = match change {
            WorkChange::Plan(PlanChange::Time { task, .. }) => {
                // The summary tasks above get other days too.
                let mut moved = BTreeSet::new();
                let mut next = self.position(task);
                while let Some(at) = next {
                    moved.insert(at);
                    next = self.parent_of(at);
                }
                let all = self.assigned().iter();
                let all = all.filter(|[task, _]| moved.contains(task));
                all.map(|&[_, resource]| resource).collect()
            }
            WorkChange::Assign(new) => vec![place(new)?],
            WorkChange::Reassign { before, after } => vec![place(before)?, place(after)?],
            WorkChange::Plan(_) | WorkChange::Unassign(_) => return None,
        };
        out.sort_unstable();
        out.dedup();
        Some(out)
    }

    /// The plan with this change, checked like a new one. A host uses it to accept or to undo. An
    /// assignment that comes back stands last.
    ///
    /// # Errors
    ///
    /// Those of [`Plan::applied`] for a change of a task; [`ModelError::UnknownId`] for an assignment
    /// to change or delete that the plan does not have; and the errors of [`Plan::with_resources`].
    pub fn worked(&self, change: &WorkChange) -> Result<Plan, ModelError> {
        let mut assignments = self.assignments().to_vec();
        let at = |assignment: &Assignment| {
            let id = assignment.id();
            let found = self.assignments().iter().position(|a| a.id() == id);
            found.ok_or_else(|| ModelError::UnknownId { id: id.clone() })
        };
        match change {
            WorkChange::Plan(change) => return self.applied(change),
            WorkChange::Assign(new) => assignments.push(new.clone()),
            WorkChange::Unassign(old) => {
                assignments.remove(at(old)?);
            }
            WorkChange::Reassign { before, after } => assignments[at(before)?] = after.clone(),
        }
        self.clone()
            .with_resources(self.resources().to_vec(), assignments)
    }
}
