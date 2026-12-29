//! Reads the details of a task: its deadline, the rule for its dates, and its pauses.
//!
//! Project has no list of pauses. They are where the work of the assignments, which it states over
//! time (`TimephasedData`), leaves out working time.

use std::collections::HashMap;

use roxmltree::Node;

use super::read::{child, children, number, value};
use super::times::{last_day, read_time, starts_day};
use super::{LossKind, Losses};
use crate::model::plan::{Constraint, ConstraintKind, Task};
use crate::model::time::{DAY_MS, Date, WorkCalendar};

const MINUTE_MS: i64 = 60_000;
/// The most days that are looked at for a pause in a whole file. A gap ends at its first working
/// day, so that only calendars without work come near it.
const MOST_DAYS: usize = 5_000_000;

/// Two times on the clock of the project, in milliseconds.
pub(super) type Run = [i64; 2];

/// The rule of a task as a plan holds it, and whether that is all of it. `None` for no rule.
fn rule(
    node: Node<'_, '_>,
    calendar: &WorkCalendar,
    is_milestone: bool,
) -> Option<(Option<Constraint>, bool)> {
    let kind = match number(node, "ConstraintType")? {
        // "As soon as possible" is no rule.
        0 => return None,
        2 => ConstraintKind::StartOn,
        3 => ConstraintKind::FinishOn,
        4 => ConstraintKind::StartNoEarlier,
        5 => ConstraintKind::StartNoLater,
        6 => ConstraintKind::FinishNoEarlier,
        7 => ConstraintKind::FinishNoLater,
        _ => return Some((None, false)),
    };
    let Some(wall) = value(node, "ConstraintDate").and_then(read_time) else {
        return Some((None, false));
    };
    // A milestone ends where it starts, so that a midnight is not the end of the day before.
    let (day, whole) = if kind.is_start() || (is_milestone && starts_day(calendar, wall)) {
        (wall.div_euclid(DAY_MS), starts_day(calendar, wall))
    } else {
        last_day(calendar, wall)
    };
    let date = Date::from_day_number(day);
    Some((date.map(|date| Constraint { kind, date }), whole))
}

/// The task with its deadline and its rule. Those that a plan holds in part or not at all are
/// losses.
pub(super) fn with_rules(
    task: Task,
    node: Node<'_, '_>,
    calendar: &WorkCalendar,
    losses: &mut Losses,
) -> Task {
    let mut task = task;
    if let Some((constraint, whole)) = rule(node, calendar, task.is_milestone()) {
        if constraint.is_none() || !whole {
            losses.add(LossKind::Constraint, Some(task.id()));
        }
        if let Some(constraint) = constraint {
            task = task.constraint(constraint);
        }
    }
    if let Some(text) = value(node, "Deadline") {
        let found = read_time(text).map(|wall| last_day(calendar, wall));
        let day = found.and_then(|(day, _)| Date::from_day_number(day));
        if day.is_none() || found.is_some_and(|(_, whole)| !whole) {
            losses.add(LossKind::Deadline, Some(task.id()));
        }
        if let Some(day) = day {
            task = task.deadline(day);
        }
    }
    task
}

/// Whether the calendar has working time between two times. Takes the days it looks at from
/// `room`; `None` if that is used up.
pub(super) fn has_work(calendar: &WorkCalendar, [from, to]: Run, room: &mut usize) -> Option<bool> {
    for day in from.div_euclid(DAY_MS)..=(to - 1).div_euclid(DAY_MS) {
        *room = room.checked_sub(1)?;
        let Some(date) = Date::from_day_number(day) else {
            return Some(false);
        };
        let hours = calendar.intervals_on(date);
        let works = calendar.is_working(date)
            && hours.iter().any(|hours| {
                let at = |minute: u16| day * DAY_MS + i64::from(minute) * MINUTE_MS;
                at(hours.start) < to && at(hours.end) > from
            });
        if works {
            return Some(true);
        }
    }
    Some(false)
}

/// The runs in order, joined where they touch or where the calendar has no work between them.
fn joined(mut runs: Vec<Run>, calendar: &WorkCalendar, room: &mut usize) -> Option<Vec<Run>> {
    runs.sort_unstable();
    let mut out: Vec<Run> = Vec::new();
    for next in runs {
        match out.last_mut() {
            Some(last) if next[0] <= last[1] || !has_work(calendar, [last[1], next[0]], room)? => {
                last[1] = last[1].max(next[1]);
            }
            _ => out.push(next),
        }
    }
    Some(out)
}

/// When an assignment is worked on, as far as the file says it.
fn runs(node: Node<'_, '_>) -> Vec<Run> {
    let all = children(Some(node), "TimephasedData").filter_map(|data| {
        // The work that remains and the work that was done; the others are costs and baselines.
        number(data, "Type").filter(|kind| matches!(kind, 1 | 2))?;
        // An amount such as PT8H0M0S; one without another digit than 0 is none.
        let amount = value(data, "Value")?;
        amount.contains(|c| matches!(c, '1'..='9')).then_some(())?;
        let time = |name| read_time(value(data, name)?);
        let run = [time("Start")?, time("Finish")?];
        (run[0] < run[1]).then_some(run)
    });
    all.collect()
}

/// What is known about the pauses of tasks, by the number of the task: `None` if finding out would
/// take too long.
pub(super) fn pauses<'c>(
    project: Node<'_, '_>,
    calendar: &'c WorkCalendar,
    known: impl Fn(i64) -> Option<&'c WorkCalendar>,
) -> HashMap<i64, Option<Vec<Run>>> {
    // Material is no work: `None`.
    let resources: HashMap<i64, Option<&WorkCalendar>> =
        children(child(project, "Resources"), "Resource")
            .filter_map(|node| {
                let works = number(node, "Type").is_none_or(|kind| kind == 1);
                let own = number(node, "CalendarUID").and_then(&known);
                Some((
                    number(node, "UID")?,
                    works.then_some(own.unwrap_or(calendar)),
                ))
            })
            .collect();
    let mut room = MOST_DAYS;
    let mut tasks: HashMap<i64, Option<Vec<Run>>> = HashMap::new();
    for node in children(child(project, "Assignments"), "Assignment") {
        let resource = number(node, "ResourceUID").and_then(|uid| resources.get(&uid));
        let (Some(task), Some(own)) = (
            number(node, "TaskUID"),
            resource.copied().unwrap_or(Some(calendar)),
        ) else {
            continue;
        };
        let runs = runs(node);
        if runs.is_empty() {
            continue;
        }
        let runs = joined(runs, own, &mut room);
        let entry = tasks.entry(task).or_insert_with(|| Some(Vec::new()));
        match (entry.as_mut(), runs) {
            (Some(all), Some(runs)) => all.extend(runs),
            _ => *entry = None,
        }
    }
    for runs in tasks.values_mut() {
        let all = runs.take().and_then(|all| joined(all, calendar, &mut room));
        *runs = all.map(|all| all.windows(2).map(|two| [two[0][1], two[1][0]]).collect());
    }
    tasks.retain(|_, pauses| pauses.as_ref().is_none_or(|p| !p.is_empty()));
    tasks
}
