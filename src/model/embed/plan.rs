//! `rune-plan`: a plan of `gantt-view` on whole days as data.

use super::object::{Field, Object, head};
use super::{BlockError, BlockFault, EmbedLimits, json};
use crate::model::base::Id;
use crate::model::plan::{Dependency, DependencyKind, Plan, Task, Timing};
use crate::model::time::{Date, Zone};

/// The schema of a plan block.
const SCHEMA: &str = "rune-kit-extended/plan";
const MINUTES_PER_DAY: i64 = 24 * 60;

/// A plan that was read from a block and checked.
#[derive(Clone, Debug)]
pub struct PlanBlock {
    /// Its caption.
    pub title: String,
    /// The plan.
    pub plan: Plan,
    /// The zone of its days: UTC, since a block has whole days only.
    pub zone: Zone,
}

fn date(field: &Field<'_>) -> Result<Date, BlockError> {
    Date::parse(field.text()?).ok_or_else(|| field.fail(BlockFault::BadValue))
}

/// The task and its time: `start` with `end`, `milestone`, or `group`.
fn timed(object: &mut Object<'_>, id: Id, title: String) -> Result<Task, BlockError> {
    if let Some(at) = object.optional("milestone") {
        return Ok(Task::milestone(id, title, date(&at)?));
    }
    if let Some(group) = object.optional("group") {
        if !group.flag()? {
            return Err(group.fail(BlockFault::BadValue));
        }
        return Ok(Task::group(id, title));
    }
    let start = date(&object.take("start")?)?;
    let end = date(&object.take("end")?)?;
    Ok(Task::days(id, title, start, end))
}

fn task(field: Field<'_>) -> Result<Task, BlockError> {
    let mut object = field.object()?;
    object.known(&[
        "id",
        "title",
        "parent",
        "progress",
        "start",
        "end",
        "milestone",
        "group",
    ])?;
    let id = Id::new(object.text("id")?);
    let title = object.text("title")?;
    let mut task = timed(&mut object, id, title)?;
    if let Some(parent) = object.optional("parent") {
        task = task.parent(Id::new(parent.text()?));
    }
    if let Some(progress) = object.optional("progress") {
        task = task.progress(progress.number()?);
    }
    object.done()?;
    Ok(task)
}

fn dependency(field: Field<'_>) -> Result<Dependency, BlockError> {
    let mut object = field.object()?;
    object.known(&["id", "from", "to", "kind", "lag_days"])?;
    let id = Id::new(object.text("id")?);
    let from = Id::new(object.text("from")?);
    let to = Id::new(object.text("to")?);
    let mut dependency = Dependency::new(id, from, to);
    if let Some(kind) = object.optional("kind") {
        dependency = dependency.kind(kind.choice(&[
            ("finish_start", DependencyKind::FinishToStart),
            ("start_start", DependencyKind::StartToStart),
            ("finish_finish", DependencyKind::FinishToFinish),
            ("start_finish", DependencyKind::StartToFinish),
        ])?);
    }
    if let Some(lag) = object.optional("lag_days") {
        let days = lag.number()?;
        if days.fract() != 0.0 || days.abs() > 3_650.0 {
            return Err(lag.fail(BlockFault::BadValue));
        }
        dependency = dependency.lag_minutes(days as i64 * MINUTES_PER_DAY);
    }
    object.done()?;
    Ok(dependency)
}

/// The days from the first to the last of the tasks.
fn span(tasks: &[Task]) -> i64 {
    let days = tasks
        .iter()
        .filter_map(Task::timing)
        .filter_map(|t| match t {
            Timing::Days { start, end } => Some((start.day_number(), end.day_number())),
            Timing::Times { .. } => None,
        });
    let whole = days.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
    whole.map_or(0, |(first, last)| last - first)
}

impl PlanBlock {
    /// Reads and checks the text of a `rune-plan` block.
    ///
    /// # Errors
    ///
    /// The first reason to refuse it.
    pub fn read(source: &str, limits: &EmbedLimits) -> Result<PlanBlock, BlockError> {
        let root = json::read(source, *limits)?;
        let mut object = head(&root, SCHEMA)?;
        object.known(&["title", "tasks", "dependencies"])?;
        let title = object.text("title")?;
        let list = object.take("tasks")?.list()?;
        let tasks = list.into_iter().map(task).collect::<Result<Vec<_>, _>>()?;
        let dependencies = match object.optional("dependencies") {
            Some(list) => list.list()?.into_iter().map(dependency).collect(),
            None => Ok(Vec::new()),
        }?;
        let whole = object.fail(BlockFault::BadValue);
        let too_long = object.fail(BlockFault::Limit("plan_days"));
        object.done()?;
        if span(&tasks) > i64::try_from(limits.plan_days).unwrap_or(i64::MAX) {
            return Err(too_long);
        }
        // The model's own error names identities of the block, so only the reason is kept.
        let plan = Plan::new(tasks, dependencies).map_err(|_| whole)?;
        let zone = Zone::utc();
        Ok(PlanBlock { title, plan, zone })
    }
}
