//! Module `model.plan`: tasks, dependencies and their checks (`gantt-view`).
//!
//! A [`Plan`] is valid by construction. It is data only: [`Plan::schedule`] computes where its
//! tasks stand in a time zone, and [`draw`] which shapes show them. [`Plan::with_resources`] adds
//! who works on them; [`Loads`] adds up that work, [`lay_week`] lays out a week of a calendar and
//! [`pack`] the rows of a roadmap (`planning-views`); [`Capacity`] sets the work against capacity
//! that changes over time (`capacity-analysis`);
//! [`Network`] lays out the dependencies as a network (`task-network`). [`Plan::critical_path`] says
//! which tasks delay the end (`critical-path`). A [`Baseline`] holds planned dates to
//! compare a plan against (`gantt-view`).

use std::collections::HashMap;
use std::sync::Arc;

use crate::model::base::{Id, ModelError};
use crate::model::time::{Date, Instant};

mod axis;
mod baseline;
#[cfg(any(feature = "portfolio", feature = "resource-plan"))]
mod capacity;
mod critical;
mod detail;
mod edit;
mod grips;
mod group;
mod layout;
mod load;
mod month;
#[cfg(feature = "task-network")]
mod network;
#[cfg(feature = "portfolio")]
mod portfolio;
mod resource;
mod roadmap;
mod schedule;
mod spans;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_baseline;
#[cfg(test)]
mod tests_capacity;
#[cfg(test)]
mod tests_critical;
#[cfg(test)]
mod tests_detail;
#[cfg(test)]
mod tests_edit;
#[cfg(test)]
mod tests_network;
#[cfg(test)]
mod tests_props;
#[cfg(test)]
mod tests_staff;
#[cfg(test)]
mod tests_tree;
#[cfg(test)]
mod tests_views;
mod together;
mod tree;
#[cfg(feature = "task-network")]
mod ways;
mod work;

pub use baseline::{Baseline, MOST_PLANNED, Planned, baseline_marks, deviation};
#[cfg(any(feature = "portfolio", feature = "resource-plan"))]
pub use capacity::{
    Allocation, Capacity, CapacityRules, Figures, Group, Line, LineKey, MOST_LOAD_DAYS, OverDay,
    Period,
};
pub use critical::{Critical, CriticalPath, SlackLevel, SlackRules, TaskSlack};
pub use detail::{
    Constraint, ConstraintKind, MOST_PAUSES, Parts, constraint_mark, days_late, deadline_mark,
    detail_marks, is_off,
};
pub use edit::{Part, PlanChange, shift};
pub use grips::{Grip, Grips};
pub use group::TaskGroup;
pub use layout::{Frame, Look, draw, ends, line_of};
pub use load::{Bucket, Cause, Loads};
#[cfg(test)]
pub(crate) use month::CHECKS;
pub use month::{DayItem, Segment, WeekLayout, lay_week, week_start};
#[cfg(feature = "task-network")]
pub use network::{
    MOST_NETWORK_LINKS, MOST_NETWORK_TASKS, Network, NetworkFrame, NetworkLink, NetworkNode,
    NetworkStep,
};
#[cfg(feature = "portfolio")]
pub use portfolio::{
    Conflict, MOST_PROJECTS, Overview, Portfolio, Project, ProjectFigures, Scenario, end_shift,
};
pub use resource::{Assignment, Resource, Units};
pub use roadmap::{Lane, Mark, RoadRow, default_lanes, pack};
pub use schedule::{Kind, Scheduled};
pub use spans::{Spans, days_of, plan_days};
pub use tree::{Branch, TreePlace};
pub use work::WorkChange;

/// The longest lag of a dependency in either direction, in minutes: 3,650 days.
const MOST_LAG: i64 = 3_650 * 24 * 60;

/// When a task is. The end is excluded (`RKA-035`): a task of one day ends on the day after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timing {
    /// Whole calendar days.
    Days {
        /// The first day.
        start: Date,
        /// The day after the last one.
        end: Date,
    },
    /// Points in time.
    Times {
        /// When it starts.
        start: Instant,
        /// When it is over.
        end: Instant,
    },
}

/// One task of a plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    id: Id,
    parent: Option<Id>,
    title: String,
    timing: Option<Timing>,
    milestone: bool,
    progress: f64,
    deadline: Option<Date>,
    constraint: Option<Constraint>,
    pauses: Vec<Timing>,
}

impl Task {
    fn of(id: Id, title: impl Into<String>, timing: Option<Timing>, milestone: bool) -> Task {
        Task {
            id,
            parent: None,
            title: title.into(),
            timing,
            milestone,
            progress: 0.0,
            deadline: None,
            constraint: None,
            pauses: Vec::new(),
        }
    }

    /// A task of the days from `start` up to and without `end`.
    pub fn days(id: Id, title: impl Into<String>, start: Date, end: Date) -> Task {
        Task::of(id, title, Some(Timing::Days { start, end }), false)
    }

    /// A task from one instant to another.
    pub fn timed(id: Id, title: impl Into<String>, start: Instant, end: Instant) -> Task {
        Task::of(id, title, Some(Timing::Times { start, end }), false)
    }

    /// A milestone at the start of a day.
    pub fn milestone(id: Id, title: impl Into<String>, date: Date) -> Task {
        let timing = Timing::Days {
            start: date,
            end: date,
        };
        Task::of(id, title, Some(timing), true)
    }

    /// A milestone at an instant.
    pub fn timed_milestone(id: Id, title: impl Into<String>, at: Instant) -> Task {
        let timing = Timing::Times { start: at, end: at };
        Task::of(id, title, Some(timing), true)
    }

    /// A task without a time of its own: a summary of its children, or one not yet scheduled.
    pub fn group(id: Id, title: impl Into<String>) -> Task {
        Task::of(id, title, None, false)
    }

    /// The same task below another one.
    #[must_use]
    pub fn parent(mut self, parent: Id) -> Task {
        self.parent = Some(parent);
        self
    }

    /// The same task, finished to this share from 0 to 1.
    #[must_use]
    pub fn progress(mut self, progress: f64) -> Task {
        self.progress = progress;
        self
    }

    /// The identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The task it is part of.
    pub fn parent_id(&self) -> Option<&Id> {
        self.parent.as_ref()
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Its own time; a task with children spans those instead.
    pub fn timing(&self) -> Option<Timing> {
        self.timing
    }

    /// Whether it is marked as a milestone.
    pub fn is_milestone(&self) -> bool {
        self.milestone
    }

    /// Its own progress; a task with children has that of its parts instead.
    pub fn done(&self) -> f64 {
        self.progress
    }

    fn check(&self, index: usize) -> Result<(), ModelError> {
        let ordered = match self.timing {
            None => true,
            Some(Timing::Days { start, end }) => end > start || (self.milestone && end == start),
            Some(Timing::Times { start, end }) => end > start || (self.milestone && end == start),
        };
        if !ordered {
            return Err(ModelError::InvalidInterval { index });
        }
        if self.progress.is_nan() {
            return Err(ModelError::NonFinite { index });
        }
        if !(0.0..=1.0).contains(&self.progress) {
            return Err(ModelError::InvalidProgress { index });
        }
        self.check_pauses(index)
    }
}

/// Which ends of two tasks a dependency joins (`RKE-062`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DependencyKind {
    /// The second starts after the first has finished.
    #[default]
    FinishToStart,
    /// The second starts after the first has started.
    StartToStart,
    /// The second finishes after the first has finished.
    FinishToFinish,
    /// The second finishes after the first has started.
    StartToFinish,
}

/// That one task depends on another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    id: Id,
    from: Id,
    to: Id,
    kind: DependencyKind,
    lag_minutes: i64,
}

impl Dependency {
    /// `to` depends on `from`: finish to start, without lag.
    pub fn new(id: Id, from: Id, to: Id) -> Dependency {
        Dependency {
            id,
            from,
            to,
            kind: DependencyKind::default(),
            lag_minutes: 0,
        }
    }

    /// The same dependency of another kind.
    #[must_use]
    pub fn kind(mut self, kind: DependencyKind) -> Dependency {
        self.kind = kind;
        self
    }

    /// The same dependency with a lag; a negative one is a lead.
    #[must_use]
    pub fn lag_minutes(mut self, minutes: i64) -> Dependency {
        self.lag_minutes = minutes;
        self
    }

    /// The identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The task that comes first.
    pub fn from(&self) -> &Id {
        &self.from
    }

    /// The task that depends on it.
    pub fn to(&self) -> &Id {
        &self.to
    }

    /// Which ends it joins.
    pub fn dependency_kind(&self) -> DependencyKind {
        self.kind
    }

    /// The lag in minutes.
    pub fn lag(&self) -> i64 {
        self.lag_minutes
    }
}

/// Tasks and dependencies that passed all checks. Positions in the slices are the positions in
/// what the host gave.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    tasks: Vec<Task>,
    dependencies: Vec<Dependency>,
    /// Shared between plans, as what hangs on the tasks: a drag makes a plan at each step that
    /// differs in one task only.
    places: Arc<HashMap<Id, usize>>,
    parents: Vec<Option<usize>>,
    children: Vec<Vec<usize>>,
    /// The place of each task among its siblings, from 0.
    ranks: Vec<usize>,
    /// Depth first, roots and children in the order of the host.
    order: Vec<usize>,
    depths: Vec<usize>,
    /// For each dependency the positions of its two tasks.
    links: Vec<[usize; 2]>,
    /// For each task the positions of the dependencies that lead to it.
    incoming: Vec<Vec<usize>>,
    resources: Arc<Vec<Resource>>,
    assignments: Arc<Vec<Assignment>>,
    /// For each assignment the positions of its task and resource.
    assigned: Vec<[usize; 2]>,
}

impl Plan {
    /// Checks the data and keeps them.
    ///
    /// # Errors
    ///
    /// The first of: [`ModelError::DuplicateId`], [`ModelError::UnknownId`] (parents),
    /// [`ModelError::InvalidInterval`], [`ModelError::NonFinite`] or
    /// [`ModelError::InvalidProgress`], for its pauses [`ModelError::LimitExceeded`] or
    /// [`ModelError::InvalidInterval`], [`ModelError::ParentCycle`], then for the dependencies
    /// [`ModelError::DuplicateId`], [`ModelError::UnknownId`], [`ModelError::InvalidLag`] and
    /// [`ModelError::DependencyCycle`].
    pub fn new(tasks: Vec<Task>, dependencies: Vec<Dependency>) -> Result<Plan, ModelError> {
        let places = unique(tasks.iter().map(|t| &t.id))?;
        let find = |id: &Id| {
            places
                .get(id)
                .copied()
                .ok_or_else(|| ModelError::UnknownId { id: id.clone() })
        };
        let parents = tasks
            .iter()
            .map(|t| t.parent.as_ref().map(find).transpose())
            .collect::<Result<Vec<_>, _>>()?;
        for (index, task) in tasks.iter().enumerate() {
            task.check(index)?;
        }
        let mut children = vec![Vec::new(); tasks.len()];
        for (child, parent) in parents.iter().enumerate() {
            if let Some(parent) = *parent {
                children[parent].push(child);
            }
        }
        let roots = parents.iter().enumerate().filter(|(_, p)| p.is_none());
        let roots: Vec<usize> = roots.map(|(at, _)| at).collect();
        let mut ranks = vec![0; tasks.len()];
        for siblings in children.iter().chain([&roots]) {
            for (rank, &at) in siblings.iter().enumerate() {
                ranks[at] = rank;
            }
        }
        let (order, depths) = depth_first(&parents, &children);
        if order.len() < tasks.len() {
            let ids = above(&parents, &order)
                .into_iter()
                .map(|i| tasks[i].id.clone())
                .collect();
            return Err(ModelError::ParentCycle { ids });
        }
        unique(dependencies.iter().map(|d| &d.id))?;
        let links = dependencies
            .iter()
            .map(|d| Ok([find(&d.from)?, find(&d.to)?]))
            .collect::<Result<Vec<_>, ModelError>>()?;
        let too_long = |d: &Dependency| d.lag_minutes.unsigned_abs() > MOST_LAG.unsigned_abs();
        if let Some(index) = dependencies.iter().position(too_long) {
            return Err(ModelError::InvalidLag { index });
        }
        if let Some(cycle) = cycle(tasks.len(), &links) {
            let ids = cycle.into_iter().map(|i| tasks[i].id.clone()).collect();
            return Err(ModelError::DependencyCycle { ids });
        }
        let mut incoming = vec![Vec::new(); tasks.len()];
        for (at, &[_, to]) in links.iter().enumerate() {
            incoming[to].push(at);
        }
        Ok(Plan {
            incoming,
            tasks,
            dependencies,
            places: Arc::new(places),
            parents,
            children,
            ranks,
            order,
            depths,
            links,
            resources: Arc::default(),
            assignments: Arc::default(),
            assigned: Vec::new(),
        })
    }

    /// The tasks, as the host gave them.
    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    /// The dependencies, as the host gave them.
    pub fn dependencies(&self) -> &[Dependency] {
        &self.dependencies
    }

    /// The task with this identity.
    pub fn task(&self, id: &Id) -> Option<&Task> {
        self.places.get(id).map(|&i| &self.tasks[i])
    }

    /// The position of a task.
    pub fn position(&self, id: &Id) -> Option<usize> {
        self.places.get(id).copied()
    }

    /// The position of the parent of the task at a position.
    pub fn parent_of(&self, task: usize) -> Option<usize> {
        self.parents.get(task).copied().flatten()
    }

    /// The positions of the children of the task at a position.
    pub fn children_of(&self, task: usize) -> &[usize] {
        self.children.get(task).map_or(&[], Vec::as_slice)
    }

    /// The place of a task among its siblings, from 0.
    fn rank_of(&self, task: usize) -> usize {
        self.ranks.get(task).copied().unwrap_or(0)
    }

    /// The positions of all tasks, depth first.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// How many tasks are above the one at a position.
    pub fn depth_of(&self, task: usize) -> usize {
        self.depths.get(task).copied().unwrap_or(0)
    }

    /// For each dependency the positions of the task that comes first and of the one that depends.
    pub fn links(&self) -> &[[usize; 2]] {
        &self.links
    }

    /// The positions of the dependencies that lead to the task at `task`, in the order of the
    /// host.
    pub fn incoming(&self, task: usize) -> &[usize] {
        self.incoming.get(task).map_or(&[], Vec::as_slice)
    }
}

fn unique<'a>(ids: impl Iterator<Item = &'a Id>) -> Result<HashMap<Id, usize>, ModelError> {
    let mut places = HashMap::new();
    for (index, id) in ids.enumerate() {
        if places.insert(id.clone(), index).is_some() {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
    }
    Ok(places)
}

/// The tasks reached from the roots, depth first, and the depth of each. Tasks in or below a cycle
/// of parents are not reached.
fn depth_first(parents: &[Option<usize>], children: &[Vec<usize>]) -> (Vec<usize>, Vec<usize>) {
    let mut order = Vec::with_capacity(parents.len());
    let mut depths = vec![0; parents.len()];
    let roots = parents.iter().enumerate().filter(|(_, p)| p.is_none());
    let mut open: Vec<usize> = roots.map(|(i, _)| i).rev().collect();
    while let Some(task) = open.pop() {
        order.push(task);
        for &child in children[task].iter().rev() {
            depths[child] = depths[task] + 1;
            open.push(child);
        }
    }
    (order, depths)
}

/// The cycle above the first task that `order` does not have.
fn above(parents: &[Option<usize>], order: &[usize]) -> Vec<usize> {
    let mut reached = vec![false; parents.len()];
    order.iter().for_each(|&i| reached[i] = true);
    let mut seen = HashMap::new();
    let mut path = Vec::new();
    let mut at = reached.iter().position(|&r| !r);
    // Every task above an unreached one has a parent, so the walk ends in a cycle.
    while let Some(task) = at {
        if let Some(&from) = seen.get(&task) {
            return path.split_off(from);
        }
        seen.insert(task, path.len());
        path.push(task);
        at = parents[task];
    }
    path
}

/// The tasks of one cycle of dependencies, in its direction.
fn cycle(tasks: usize, links: &[[usize; 2]]) -> Option<Vec<usize>> {
    let mut next = vec![Vec::new(); tasks];
    for &[from, to] in links {
        next[from].push(to);
    }
    // 0: not seen; 1: on the path; 2: done.
    let mut state = vec![0_u8; tasks];
    for root in 0..tasks {
        if state[root] != 0 {
            continue;
        }
        state[root] = 1;
        let mut path = vec![(root, 0)];
        while let Some(&(task, tried)) = path.last() {
            let Some(&to) = next[task].get(tried) else {
                state[task] = 2;
                path.pop();
                continue;
            };
            if let Some(last) = path.last_mut() {
                last.1 += 1;
            }
            if state[to] == 1 {
                let from = path.iter().position(|&(t, _)| t == to).unwrap_or(0);
                return Some(path[from..].iter().map(|&(t, _)| t).collect());
            }
            if state[to] == 0 {
                state[to] = 1;
                path.push((to, 0));
            }
        }
    }
    None
}
