//! A plan shown by groups instead of its own tree (`gantt-view`), such as by team or by state.

use std::collections::HashMap;

use super::{Plan, Task};
use crate::model::base::{Id, ModelError};

/// Tasks that are shown together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskGroup {
    /// The identity, which no task of the plan has.
    pub id: Id,
    /// The heading.
    pub title: String,
    /// Its tasks. Those with parts and those that the plan does not have are left out.
    pub tasks: Vec<Id>,
}

impl TaskGroup {
    /// A group of these tasks.
    pub fn new(id: Id, title: impl Into<String>, tasks: impl IntoIterator<Item = Id>) -> TaskGroup {
        TaskGroup {
            id,
            title: title.into(),
            tasks: tasks.into_iter().collect(),
        }
    }
}

impl Plan {
    /// The tasks without parts under the groups, each group as a summary task, in the order of the
    /// groups and of the tasks in them. Tasks of no group follow without one, in the order of the
    /// plan. A group without tasks is left out, and so are dependencies of tasks with parts and all
    /// resources. The result is for showing; a change belongs to this plan.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`] for a group that has the identity of a task or of another group,
    /// and for a task in two groups.
    pub fn grouped(&self, groups: &[TaskGroup]) -> Result<Plan, ModelError> {
        let mut tasks: Vec<Task> = Vec::with_capacity(self.tasks().len() + groups.len());
        let mut taken = vec![false; self.tasks().len()];
        let mut names = HashMap::new();
        let twice = |id: &Id| ModelError::DuplicateId { id: id.clone() };
        for group in groups {
            if self.position(&group.id).is_some() || names.insert(&group.id, ()).is_some() {
                return Err(twice(&group.id));
            }
            let mut heading = Some(Task::group(group.id.clone(), group.title.clone()));
            for id in &group.tasks {
                let found = self.position(id);
                let Some(at) = found.filter(|&at| self.children_of(at).is_empty()) else {
                    continue;
                };
                if std::mem::replace(&mut taken[at], true) {
                    return Err(twice(id));
                }
                tasks.extend(heading.take());
                tasks.push(self.tasks()[at].clone().parent(group.id.clone()));
            }
        }
        for &at in self.order() {
            if !taken[at] && self.children_of(at).is_empty() {
                let mut task = self.tasks()[at].clone();
                task.parent = None;
                tasks.push(task);
            }
        }
        let parts = |at: usize| self.children_of(at).is_empty();
        let links = self.dependencies().iter().zip(self.links());
        let links = links.filter(|(_, ends)| ends.iter().all(|&at| parts(at)));
        Plan::new(tasks, links.map(|(d, _)| d.clone()).collect())
    }
}
