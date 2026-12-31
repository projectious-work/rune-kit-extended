//! A [`Plan`] that several people change at the same time (`co-editing`).

use super::{Parts, Plan, PlanChange, Task};
use crate::model::base::{Edit, Id, Joint, ModelError};

impl Plan {
    /// The plan with other tasks. Its dependencies, resources and assignments stay.
    pub(super) fn with_tasks(&self, tasks: Vec<Task>) -> Result<Plan, ModelError> {
        let plan = Plan::new(tasks, self.dependencies().to_vec())?;
        plan.with_resources(self.resources().to_vec(), self.assignments().to_vec())
    }

    /// The change that sets what a task has now, in place of what `change` sets.
    fn now(&self, change: &PlanChange) -> Option<PlanChange> {
        let of = |id: &Id| self.tasks().get(self.position(id)?);
        let mut back = change.inverse();
        match &mut back {
            PlanChange::Time { task, after, .. } => *after = of(task)?.timing?,
            PlanChange::Progress { task, after, .. } => *after = of(task)?.progress,
            PlanChange::Pauses { task, after, .. } => {
                let task = of(task)?;
                *after = Parts {
                    timing: task.timing?,
                    pauses: task.pauses.clone(),
                };
            }
            PlanChange::Deadline { task, after, .. } => *after = of(task)?.deadline,
            PlanChange::Constraint { task, after, .. } => *after = of(task)?.constraint,
            PlanChange::Rename { task, after, .. } => after.clone_from(&of(task)?.title),
            PlanChange::Place { task, after, .. } => *after = self.place_of(task)?,
            // What is deleted comes back as it is now.
            PlanChange::Add(branch) => **branch = self.branch_of(branch.root()?.id())?,
            PlanChange::Link(_) | PlanChange::Unlink(_) | PlanChange::Remove(_) => {}
        }
        Some(back)
    }
}

/// A task that is put again gets another title and parent; what a [`PlanChange`] sets stays as it
/// is. A task goes only when no other one hangs on it, by its tree, a dependency or an assignment:
/// so nobody loses a link that they make at the same time. [`PlanChange::Remove`] names what goes with a task, and does not
/// fit once someone else has put more on it.
impl Joint for Plan {
    type Change = Edit<PlanChange, Task>;

    fn apply(&mut self, change: &Self::Change) -> bool {
        let next = match change {
            Edit::Change(change) => self.applied(change),
            Edit::Put { record, before } => {
                let mut tasks = self.tasks().to_vec();
                if let Some(at) = self.position(record.id()) {
                    let now = &tasks[at];
                    let next = Task {
                        timing: now.timing,
                        progress: now.progress,
                        deadline: now.deadline,
                        constraint: now.constraint,
                        pauses: now.pauses.clone(),
                        ..record.clone()
                    };
                    tasks[at] = next;
                } else {
                    let at = before.as_ref().and_then(|id| self.position(id));
                    tasks.insert(at.unwrap_or(tasks.len()), record.clone());
                }
                self.with_tasks(tasks)
            }
            Edit::Take(id) => {
                if self.position(id).is_none() {
                    return false;
                }
                let tasks = self.tasks().iter().filter(|task| task.id() != id);
                self.with_tasks(tasks.cloned().collect())
            }
        };
        match next {
            Ok(next) => {
                *self = next;
                true
            }
            Err(_) => false,
        }
    }

    fn inverse(&self, change: &Self::Change) -> Option<Self::Change> {
        let id = match change {
            Edit::Change(change) => return self.now(change).map(Edit::Change),
            Edit::Put { record, .. } => record.id(),
            Edit::Take(id) => id,
        };
        match self.position(id) {
            Some(at) => Some(Edit::Put {
                record: self.tasks()[at].clone(),
                before: self.tasks().get(at + 1).map(|task| task.id().clone()),
            }),
            None => matches!(change, Edit::Put { .. }).then(|| Edit::Take(id.clone())),
        }
    }

    fn same(change: &Self::Change, other: &Self::Change) -> bool {
        use PlanChange::{Constraint, Deadline, Pauses, Place, Progress, Rename, Time};
        match (change, other) {
            (Edit::Put { record, .. }, Edit::Put { record: other, .. }) => {
                record.id() == other.id()
            }
            (Edit::Change(own), Edit::Change(theirs)) => match (own, theirs) {
                (
                    Time { task, .. } | Pauses { task, .. },
                    Time { task: other, .. } | Pauses { task: other, .. },
                )
                | (Progress { task, .. }, Progress { task: other, .. })
                | (Deadline { task, .. }, Deadline { task: other, .. })
                | (Constraint { task, .. }, Constraint { task: other, .. })
                | (Rename { task, .. }, Rename { task: other, .. })
                | (Place { task, .. }, Place { task: other, .. }) => task == other,
                (PlanChange::Remove(own), theirs) if !matches!(theirs, PlanChange::Link(_)) => {
                    let theirs = theirs.tasks();
                    own.tasks.iter().any(|task| theirs.contains(&task.id()))
                }
                _ => false,
            },
            (Edit::Take(own), Edit::Put { record, .. }) => own == record.id(),
            (
                Edit::Take(own),
                Edit::Change(
                    Time { task, .. }
                    | Pauses { task, .. }
                    | Progress { task, .. }
                    | Deadline { task, .. }
                    | Constraint { task, .. }
                    | Rename { task, .. }
                    | Place { task, .. },
                ),
            ) => own == task,
            // Both set the title and the place of a task.
            (Edit::Put { record, .. }, Edit::Change(Rename { task, .. } | Place { task, .. }))
            | (Edit::Change(Rename { task, .. } | Place { task, .. }), Edit::Put { record, .. }) => {
                task == record.id()
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::plan::{Dependency, Timing};
    use crate::model::time::Date;

    fn id(text: &str) -> Id {
        Id::new(text)
    }

    fn task(name: &str, first: i8) -> Task {
        let date = |day| Date::new(2026, 3, day).unwrap();
        Task::days(id(name), name, date(first), date(first + 2))
    }

    fn plan() -> Plan {
        let tasks = vec![task("a", 2), task("b", 4), task("c", 6)];
        let link = Dependency::new(id("ab"), id("a"), id("b"));
        Plan::new(tasks, vec![link]).unwrap()
    }

    fn time(first: i8) -> Timing {
        task("x", first).timing.unwrap()
    }

    #[test]
    fn coe017_every_change_of_a_plan_has_a_way_back() {
        let plan = plan();
        let moved = PlanChange::Time {
            task: id("c"),
            // Someone else moved it since.
            before: time(20),
            after: time(10),
        };
        let done = PlanChange::Progress {
            task: id("a"),
            before: 0.5,
            after: 1.0,
        };
        for change in [
            Edit::Change(moved),
            Edit::Change(done),
            Edit::Put {
                record: task("d", 8),
                before: Some(id("b")),
            },
            Edit::Take(id("c")),
        ] {
            let mut now = plan.clone();
            let back = plan.inverse(&change).unwrap();
            assert!(now.apply(&change), "{change:?}");
            assert_ne!(now.tasks(), plan.tasks());
            assert!(now.apply(&back));
            assert_eq!(now.tasks(), plan.tasks(), "{change:?}");
        }
        // A link hangs on this one.
        assert!(!plan.clone().apply(&Edit::Take(id("a"))));
    }

    #[test]
    fn coe018_a_new_title_leaves_the_time_that_someone_else_set() {
        let mut plan = plan();
        let mut titled = task("c", 6);
        titled.title = "Check it".into();
        let moved = PlanChange::Time {
            task: id("c"),
            before: time(6),
            after: time(12),
        };
        assert!(plan.apply(&Edit::Change(moved)));
        assert!(plan.apply(&Edit::Put {
            record: titled,
            before: None
        }));
        let task = &plan.tasks()[2];
        assert_eq!((task.title(), task.timing()), ("Check it", Some(time(12))));
    }
}
