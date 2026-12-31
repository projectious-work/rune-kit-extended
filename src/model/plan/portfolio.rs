//! Several projects looked at together (`portfolio-views`): one plan of all of them, the figures of
//! each project, the days on which they ask too much of a shared resource, and scenarios that
//! answer "what if" with other plans of the same projects.

use std::collections::{BTreeSet, HashMap, HashSet};

use super::{Capacity, CapacityRules, OverDay, Plan, Scheduled, Task, days_of, is_off, plan_days};
use crate::model::base::{Id, ModelError};
use crate::model::time::Zone;

/// The most projects of one portfolio.
pub const MOST_PROJECTS: usize = 10_000;
/// The most days without capacity between two days of the same conflict.
const MOST_REST: i64 = 31;

/// A plan with a name.
#[derive(Clone, Debug)]
pub struct Project {
    /// The identity, unique in its portfolio.
    pub id: Id,
    /// The name.
    pub name: String,
    /// Its tasks, dependencies, resources and assignments.
    pub plan: Plan,
}

impl Project {
    /// A project.
    pub fn new(id: Id, name: impl Into<String>, plan: Plan) -> Project {
        let name = name.into();
        Project { id, name, plan }
    }
}

/// Projects that share resources, as one plan.
#[derive(Clone, Debug)]
pub struct Portfolio {
    projects: Vec<Project>,
    plan: Plan,
    /// The project of each task of the plan.
    owner: Vec<usize>,
}

/// The identity of a part of a project in the plan of the portfolio. The first stroke ends the
/// identity of the project, so no two parts of different projects get the same one.
fn within(project: &Id, part: &Id) -> Id {
    let project = project.as_str().replace('%', "%25").replace('/', "%2F");
    Id::new(format!("{project}/{part}"))
}

impl Portfolio {
    /// The portfolio of these projects, in their order.
    ///
    /// A resource that several projects have under one identity is the same resource, so it must be
    /// told the same way in each.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`] for a project that occurs twice, for a task with an empty
    /// identity and for a resource that two projects describe differently, and
    /// [`ModelError::LimitExceeded`] for more than [`MOST_PROJECTS`] projects.
    pub fn new(projects: Vec<Project>) -> Result<Portfolio, ModelError> {
        if projects.len() > MOST_PROJECTS {
            return Err(ModelError::LimitExceeded {
                limit: "portfolio_projects",
            });
        }
        let mut known = HashSet::new();
        let (mut tasks, mut links) = (Vec::new(), Vec::new());
        let (mut resources, mut assignments) = (Vec::new(), Vec::new());
        let mut shared: HashMap<Id, usize> = HashMap::new();
        let mut owner = Vec::new();
        for (number, project) in projects.iter().enumerate() {
            let (id, plan) = (&project.id, &project.plan);
            if !known.insert(id) {
                return Err(ModelError::DuplicateId { id: id.clone() });
            }
            // The empty part stands for the project itself; a task with an empty identity would be
            // refused as the same one.
            let root = Portfolio::root(id);
            tasks.push(Task::group(root.clone(), project.name.clone()));
            owner.push(number);
            for task in plan.tasks() {
                let mut task = task.clone();
                task.id = within(id, &task.id);
                let above = task.parent.as_ref().map(|above| within(id, above));
                task.parent = Some(above.unwrap_or_else(|| root.clone()));
                tasks.push(task);
                owner.push(number);
            }
            for link in plan.dependencies() {
                let mut link = link.clone();
                link.id = within(id, &link.id);
                link.from = within(id, &link.from);
                link.to = within(id, &link.to);
                links.push(link);
            }
            for resource in plan.resources() {
                match shared.get(resource.id()) {
                    Some(&at) if resources[at] == *resource => {}
                    Some(_) => {
                        let id = resource.id().clone();
                        return Err(ModelError::DuplicateId { id });
                    }
                    None => {
                        shared.insert(resource.id().clone(), resources.len());
                        resources.push(resource.clone());
                    }
                }
            }
            for assignment in plan.assignments() {
                assignments.push(assignment.within(|part| within(id, part)));
            }
        }
        let plan = Plan::new(tasks, links)?.with_resources(resources, assignments)?;
        Ok(Portfolio {
            projects,
            plan,
            owner,
        })
    }

    /// The projects in order.
    pub fn projects(&self) -> &[Project] {
        &self.projects
    }

    /// A project by its identity.
    pub fn project(&self, id: &Id) -> Option<&Project> {
        self.projects.iter().find(|p| p.id == *id)
    }

    /// All projects as one plan, for the views of a plan: each project is a summary task with its
    /// tasks as parts.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The summary task of a project in [`Portfolio::plan`].
    pub fn root(project: &Id) -> Id {
        within(project, &Id::new(""))
    }

    /// A task of a project in [`Portfolio::plan`].
    pub fn part(project: &Id, task: &Id) -> Id {
        within(project, task)
    }

    /// The project that a task of [`Portfolio::plan`] belongs to, and its identity there; no task
    /// for the summary of the project.
    pub fn origin(&self, task: &Id) -> Option<(&Project, Option<&Id>)> {
        let at = self.plan.position(task)?;
        let project = &self.projects[self.owner[at]];
        // The tasks of a project stand behind its summary in their own order.
        let root = self.plan.position(&Portfolio::root(&project.id))?;
        let own = at.checked_sub(root + 1).map(|at| &project.plan.tasks()[at]);
        Some((project, own.map(Task::id)))
    }
}
impl Portfolio {
    /// The portfolio with a project whose tasks with their pauses are all `days` later, or earlier
    /// for a number below zero, by the calendar of `zone`. Deadlines, constraints and the other
    /// projects stay. A host uses it to accept a move or to undo it.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownId`] for a project that the portfolio does not have, and
    /// [`ModelError::LimitExceeded`] where a task would leave the calendar.
    pub fn moved(&self, project: &Id, days: i64, zone: &Zone) -> Result<Portfolio, ModelError> {
        let at = self.projects.iter().position(|p| p.id == *project);
        let at = at.ok_or_else(|| ModelError::UnknownId {
            id: project.clone(),
        })?;
        let mut projects = self.projects.clone();
        projects[at].plan = projects[at].plan.later(days, zone)?;
        Portfolio::new(projects)
    }
}

/// What a project comes to.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectFigures {
    /// The project.
    pub id: Id,
    /// Its name.
    pub name: String,
    /// Its first day and the day after its last one; `None` without a date.
    pub days: Option<[i64; 2]>,
    /// Its finished share, 0 to 1.
    pub done: f64,
    /// How many tasks it has, without those that have parts.
    pub tasks: usize,
    /// How many of its tasks are later than their deadline or break their constraint.
    pub off: usize,
    /// The work of its assignments, in thousandths of a minute.
    pub work: i64,
    /// On how many days it takes part in an over-allocation.
    pub over_days: u32,
}

/// Days in a row on which the same projects ask more of a resource than it can do. Days on which
/// the resource does not work do not end the row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    /// The position of the resource in the plan of the portfolio.
    pub resource: usize,
    /// The first day.
    pub from: i64,
    /// The day after the last one.
    pub to: i64,
    /// How many of these days have too much work.
    pub days: u32,
    /// By how much they have it, in thousandths of a minute.
    pub excess: i64,
    /// The positions of the projects that cause it, in order.
    pub projects: Vec<usize>,
}

impl Conflict {
    /// Whether more than one project takes part.
    pub fn is_shared(&self) -> bool {
        self.projects.len() > 1
    }
}

/// The figures of a portfolio at one glance.
#[derive(Clone, Debug)]
pub struct Overview {
    projects: Vec<ProjectFigures>,
    conflicts: Vec<Conflict>,
    capacity: Capacity,
    days: Option<[i64; 2]>,
    over_days: u32,
}

impl Overview {
    /// The figures of `portfolio` on the dates of `zone`, with the calendars and allocations of
    /// `rules`.
    ///
    /// # Errors
    ///
    /// Those of [`Capacity::new`].
    pub fn new(
        portfolio: &Portfolio,
        zone: &Zone,
        rules: &CapacityRules,
    ) -> Result<Overview, ModelError> {
        let plan = &portfolio.plan;
        let schedule = plan.schedule(zone);
        let capacity = Capacity::new(plan, zone, rules)?;
        let mut projects = figures(portfolio, &schedule);
        work(portfolio, &capacity, &schedule, &mut projects);
        let (conflicts, over) = conflicts(portfolio, &capacity);
        for (project, days) in projects.iter_mut().zip(&over) {
            project.over_days = u32::try_from(days.len()).unwrap_or(u32::MAX);
        }
        let all: BTreeSet<i64> = over.into_iter().flatten().collect();
        Ok(Overview {
            projects,
            conflicts,
            capacity,
            days: plan_days(&schedule).map(|[first, last]| [first, last + 1]),
            over_days: u32::try_from(all.len()).unwrap_or(u32::MAX),
        })
    }

    /// The figures of each project, in the order of the portfolio.
    pub fn projects(&self) -> &[ProjectFigures] {
        &self.projects
    }

    /// The figures of a project.
    pub fn project(&self, id: &Id) -> Option<&ProjectFigures> {
        self.projects.iter().find(|p| p.id == *id)
    }

    /// The over-allocations, by resource and day.
    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }

    /// The capacity and load of the resources over all projects.
    pub fn capacity(&self) -> &Capacity {
        &self.capacity
    }

    /// The first day of all projects and the day after the last one.
    pub fn days(&self) -> Option<[i64; 2]> {
        self.days
    }

    /// On how many days any resource is over-allocated.
    pub fn over_days(&self) -> u32 {
        self.over_days
    }
}

/// How many days the last day of a project is after that in another scenario, such as the one that
/// others are compared with; `None` where one of them has no date.
pub fn end_shift(now: Option<[i64; 2]>, before: Option<[i64; 2]>) -> Option<i64> {
    Some(now?[1] - before?[1])
}

/// The dates, the progress and the broken promises of each project.
fn figures(portfolio: &Portfolio, schedule: &[Scheduled]) -> Vec<ProjectFigures> {
    let plan = &portfolio.plan;
    let mut out: Vec<ProjectFigures> = portfolio
        .projects
        .iter()
        .map(|project| ProjectFigures {
            id: project.id.clone(),
            name: project.name.clone(),
            days: None,
            done: 0.0,
            tasks: 0,
            off: 0,
            work: 0,
            over_days: 0,
        })
        .collect();
    for (at, (task, shown)) in plan.tasks().iter().zip(schedule).enumerate() {
        let figures = &mut out[portfolio.owner[at]];
        if plan.parent_of(at).is_none() {
            figures.days = days_of(shown);
            figures.done = shown.progress;
            continue;
        }
        if plan.children_of(at).is_empty() {
            figures.tasks += 1;
        }
        figures.off += usize::from(is_off(task, shown));
    }
    out
}

/// Adds the work of the assignments to the projects.
fn work(
    portfolio: &Portfolio,
    capacity: &Capacity,
    schedule: &[Scheduled],
    projects: &mut [ProjectFigures],
) {
    let Some([from, last]) = plan_days(schedule) else {
        return;
    };
    let plan = &portfolio.plan;
    for line in 0..capacity.lines().len() {
        if capacity.lines()[line].is_group() {
            continue;
        }
        for cause in capacity.causes(plan, line, from, last + 1) {
            projects[portfolio.owner[cause.task]].work += cause.load;
        }
    }
}

/// The over-allocations in rows of days, and the days on which each project takes part in one.
fn conflicts(portfolio: &Portfolio, capacity: &Capacity) -> (Vec<Conflict>, Vec<BTreeSet<i64>>) {
    let plan = &portfolio.plan;
    let mut out: Vec<Conflict> = Vec::new();
    let mut days = vec![BTreeSet::new(); portfolio.projects.len()];
    for (line, of) in capacity.lines().iter().enumerate() {
        if of.is_group() {
            continue;
        }
        for over in capacity.over_days(line, i64::MIN, i64::MAX) {
            let causes = capacity.causes(plan, line, over.day, over.day + 1);
            let owners: BTreeSet<usize> = causes.iter().map(|c| portfolio.owner[c.task]).collect();
            for &project in &owners {
                days[project].insert(over.day);
            }
            add(&mut out, over, owners.into_iter().collect(), capacity);
        }
    }
    (out, days)
}

/// Continues the last conflict with a day, or begins another.
fn add(out: &mut Vec<Conflict>, over: OverDay, projects: Vec<usize>, capacity: &Capacity) {
    let excess = over.load - over.capacity;
    let rest = |from: i64| {
        over.day - from <= MOST_REST
            && (from..over.day).all(|day| capacity.day_capacity(over.resource, day) == 0)
    };
    match out.last_mut() {
        Some(last)
            if last.resource == over.resource && last.projects == projects && rest(last.to) =>
        {
            last.to = over.day + 1;
            last.days += 1;
            last.excess += excess;
        }
        _ => out.push(Conflict {
            resource: over.resource,
            from: over.day,
            to: over.day + 1,
            days: 1,
            excess,
            projects,
        }),
    }
}

/// The projects of a portfolio as they could be, under a name.
#[derive(Clone, Debug)]
pub struct Scenario {
    /// The identity.
    pub id: Id,
    /// The name, such as "Two teams".
    pub name: String,
    /// The projects. A project keeps its identity in every scenario.
    pub portfolio: Portfolio,
}

impl Scenario {
    /// A scenario.
    pub fn new(id: Id, name: impl Into<String>, portfolio: Portfolio) -> Scenario {
        Scenario {
            id,
            name: name.into(),
            portfolio,
        }
    }
}

#[cfg(test)]
#[path = "tests_portfolio.rs"]
mod tests;
