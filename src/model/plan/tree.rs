//! Changes of the tree of a plan: where a task stands, and tasks that come and go with all that
//! hangs on them (`gantt-editing`).

use std::collections::{BTreeMap, BTreeSet};

use super::{Assignment, Dependency, Plan, Task};
use crate::model::base::{Id, ModelError};

/// Where a task stands in the tree of a plan.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreePlace {
    /// The task that it is part of; `None` at the top.
    pub parent: Option<Id>,
    /// The part of `parent` that it stands before; `None` behind the last one. One that is not
    /// there any more counts as none, because somebody else may have deleted or moved it.
    pub before: Option<Id>,
}

/// A task with all its parts and with what hangs on them: what comes with it when it is created,
/// and goes when it is deleted.
#[derive(Clone, Debug, PartialEq)]
pub struct Branch {
    /// Where the task stands.
    pub place: TreePlace,
    /// The task and then its parts, each behind the one that it is part of.
    pub tasks: Vec<Task>,
    /// The dependencies from or to one of them.
    pub dependencies: Vec<Dependency>,
    /// The assignments to them.
    pub assignments: Vec<Assignment>,
}

impl Branch {
    /// A new task, without parts, at a place.
    pub fn new(task: Task, place: TreePlace) -> Branch {
        Branch {
            place,
            tasks: vec![task],
            dependencies: Vec::new(),
            assignments: Vec::new(),
        }
    }

    /// Gives the task that stands at the place another title.
    pub(crate) fn call(&mut self, title: String) {
        if let Some(root) = self.tasks.first_mut() {
            root.title = title;
        }
    }

    /// The task that stands at the place; `None` in a branch without tasks, which no plan takes.
    pub fn root(&self) -> Option<&Task> {
        self.tasks.first()
    }
}

/// The tasks of `moved` within `rest` at a place. A task to stand before that is not there any more
/// leaves the place behind the last part.
fn placed(mut rest: Vec<Task>, mut moved: Vec<Task>, place: &TreePlace) -> Vec<Task> {
    if let Some(root) = moved.first_mut() {
        root.parent.clone_from(&place.parent);
    }
    let next = place.before.as_ref().and_then(|before| {
        let found = |t: &Task| t.id == *before && t.parent == place.parent;
        rest.iter().position(found)
    });
    let at = next.unwrap_or_else(|| match &place.parent {
        None => rest.len(),
        Some(parent) => {
            // Behind the last task below the parent, so that a plan in the order of its tree stays
            // so. A part may stand before what it is part of, so the parts are looked for until
            // there are no more.
            let mut parts: BTreeMap<&Id, Vec<usize>> = BTreeMap::new();
            for (at, task) in rest.iter().enumerate() {
                if let Some(parent) = &task.parent {
                    parts.entry(parent).or_default().push(at);
                }
            }
            let mut last = rest.iter().position(|t| t.id == *parent);
            let mut open = vec![parent];
            while let Some(above) = open.pop() {
                // Taken out, so that wrong data cannot lead in a circle.
                for at in parts.remove(above).unwrap_or_default() {
                    last = last.max(Some(at));
                    open.push(&rest[at].id);
                }
            }
            last.map_or(rest.len(), |last| last + 1)
        }
    });
    rest.splice(at..at, moved);
    rest
}

impl Plan {
    fn known(&self, id: &Id) -> Result<usize, ModelError> {
        self.position(id)
            .ok_or_else(|| ModelError::UnknownId { id: id.clone() })
    }

    /// The positions of a task and of all below it, each behind the one that it is part of.
    pub(super) fn subtree(&self, task: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut open = vec![task];
        while let Some(at) = open.pop() {
            out.push(at);
            open.extend(self.children_of(at).iter().rev());
        }
        out
    }

    /// The parts of a task, or the tasks at the top, in their order.
    fn parts_of(&self, parent: Option<usize>) -> Vec<usize> {
        match parent {
            Some(parent) => self.children_of(parent).to_vec(),
            None => {
                let all = self.order().iter().copied();
                all.filter(|&at| self.depth_of(at) == 0).collect()
            }
        }
    }

    /// The part of the same task `by` places after this one, or before it.
    fn beside(&self, task: usize, by: isize) -> Option<usize> {
        let at = self.rank_of(task).checked_add_signed(by)?;
        self.parts_of(self.parent_of(task)).get(at).copied()
    }

    fn id_at(&self, task: usize) -> Id {
        self.tasks()[task].id.clone()
    }

    /// Where a task stands. The same place is right behind it for another task.
    pub fn place_of(&self, task: &Id) -> Option<TreePlace> {
        let at = self.position(task)?;
        Some(TreePlace {
            parent: self.parent_of(at).map(|p| self.id_at(p)),
            before: self.beside(at, 1).map(|n| self.id_at(n)),
        })
    }

    /// The place one step earlier among the parts of the same task; `None` for the first.
    pub fn place_earlier(&self, task: &Id) -> Option<TreePlace> {
        let at = self.position(task)?;
        Some(TreePlace {
            parent: self.parent_of(at).map(|p| self.id_at(p)),
            before: Some(self.id_at(self.beside(at, -1)?)),
        })
    }

    /// The place one step later among the parts of the same task; `None` for the last.
    pub fn place_later(&self, task: &Id) -> Option<TreePlace> {
        let at = self.position(task)?;
        self.place_of(&self.id_at(self.beside(at, 1)?))
    }

    /// The place as the last part of the task before it; `None` for the first of its parent.
    pub fn place_deeper(&self, task: &Id) -> Option<TreePlace> {
        let at = self.position(task)?;
        Some(TreePlace {
            parent: Some(self.id_at(self.beside(at, -1)?)),
            before: None,
        })
    }

    /// The place right behind the task that it is part of; `None` at the top.
    pub fn place_higher(&self, task: &Id) -> Option<TreePlace> {
        let at = self.position(task)?;
        self.place_of(&self.id_at(self.parent_of(at)?))
    }

    /// Whether a task may stand at a place: not below itself, and not where it stands already.
    pub fn can_place(&self, task: &Id, place: &TreePlace) -> bool {
        let Some(at) = self.position(task) else {
            return false;
        };
        let below = self.subtree(at);
        let inside = |id: Option<&Id>| {
            let at = id.and_then(|id| self.position(id));
            at.is_some_and(|at| below.contains(&at))
        };
        let there = place.parent.as_ref().is_none_or(|p| self.task(p).is_some());
        there
            && !inside(place.parent.as_ref())
            && !inside(place.before.as_ref())
            && self.place_of(task).as_ref() != Some(place)
    }

    /// The task with all its parts, their dependencies and assignments, as they are now.
    pub fn branch_of(&self, task: &Id) -> Option<Branch> {
        let place = self.place_of(task)?;
        let at = self.subtree(self.position(task)?);
        let taken: BTreeSet<usize> = at.iter().copied().collect();
        let links = self.dependencies().iter().zip(self.links());
        let links = links.filter(|(_, ends)| ends.iter().any(|end| taken.contains(end)));
        let work = self.assignments().iter().zip(self.assigned());
        let work = work.filter(|(_, [task, _])| taken.contains(task));
        Some(Branch {
            place,
            tasks: at.iter().map(|&at| self.tasks()[at].clone()).collect(),
            dependencies: links.map(|(d, _)| d.clone()).collect(),
            assignments: work.map(|(a, _)| a.clone()).collect(),
        })
    }

    /// The plan with a task and its parts at another place.
    pub(super) fn moved_to(&self, task: &Id, place: &TreePlace) -> Result<Plan, ModelError> {
        let at = self.subtree(self.known(task)?);
        let parent = place.parent.as_ref().map(|p| self.known(p)).transpose()?;
        if let Some(parent) = parent.filter(|p| at.contains(p)) {
            // From the task that would be its own part up to the one that moves.
            let up = self.upward(&self.id_at(parent));
            let most = up.iter().position(|&above| above == at[0]).unwrap_or(0);
            let ids = up[..=most].iter().map(|&at| self.id_at(at)).collect();
            return Err(ModelError::ParentCycle { ids });
        }
        let taken: BTreeSet<usize> = at.iter().copied().collect();
        let rest = self.tasks().iter().enumerate();
        let rest = rest.filter(|(at, _)| !taken.contains(at));
        let rest = rest.map(|(_, task)| task.clone()).collect();
        let moved = at.iter().map(|&at| self.tasks()[at].clone()).collect();
        self.with_tasks(placed(rest, moved, place))
    }

    /// The plan with the tasks of a branch and what hangs on them.
    pub(super) fn with_branch(&self, branch: &Branch) -> Result<Plan, ModelError> {
        if branch.tasks.is_empty() {
            return Err(ModelError::LimitExceeded { limit: "tasks" });
        }
        if let Some(parent) = &branch.place.parent {
            self.known(parent)?;
        }
        let tasks = placed(self.tasks().to_vec(), branch.tasks.clone(), &branch.place);
        let mut dependencies = self.dependencies().to_vec();
        dependencies.extend(branch.dependencies.iter().cloned());
        let mut assignments = self.assignments().to_vec();
        assignments.extend(branch.assignments.iter().cloned());
        Plan::new(tasks, dependencies)?.with_resources(self.resources().to_vec(), assignments)
    }

    /// The plan without the tasks, dependencies and assignments of a branch. What hangs on one of
    /// its tasks and is not in the branch makes this an error, so that nothing goes unseen.
    pub(super) fn without_branch(&self, branch: &Branch) -> Result<Plan, ModelError> {
        let mut gone = BTreeSet::new();
        for task in &branch.tasks {
            gone.insert(self.known(&task.id)?);
        }
        let links: BTreeSet<&Id> = branch.dependencies.iter().map(Dependency::id).collect();
        let work: BTreeSet<&Id> = branch.assignments.iter().map(Assignment::id).collect();
        let tasks = self.tasks().iter().enumerate();
        let tasks = tasks.filter(|(at, _)| !gone.contains(at));
        let dependencies = self.dependencies().iter();
        let dependencies = dependencies.filter(|d| !links.contains(d.id()));
        let assignments = self.assignments().iter();
        let assignments = assignments.filter(|a| !work.contains(a.id()));
        Plan::new(
            tasks.map(|(_, task)| task.clone()).collect(),
            dependencies.cloned().collect(),
        )?
        .with_resources(self.resources().to_vec(), assignments.cloned().collect())
    }

    /// The plan with another title of a task.
    pub(super) fn renamed(&self, task: &Id, title: &str) -> Result<Plan, ModelError> {
        let at = self.known(task)?;
        let mut tasks = self.tasks().to_vec();
        title.clone_into(&mut tasks[at].title);
        self.with_tasks(tasks)
    }
}
