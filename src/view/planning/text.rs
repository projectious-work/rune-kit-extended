//! What the view says about a task: dates, kind, progress and dependencies (`GNT-041`).

use std::rc::Rc;

use super::slack::slack_text;
use super::state::GanttState;
use crate::model::plan::{DependencyKind, Kind, Scheduled, deviation, plan_days};
use crate::model::time::{DAY_MS, Date};
use crate::view::messages::{Messages, fill};

pub(super) type Dates = Rc<dyn Fn(Date) -> String>;

/// The date of a wall-clock time.
fn date(ms: i64, dates: &Dates) -> String {
    Date::from_day_number(ms.div_euclid(DAY_MS)).map_or_else(String::new, |d| dates(d))
}

/// The date of a time, with the time of day.
fn moment(ms: i64, dates: &Dates) -> String {
    let minutes = ms.rem_euclid(DAY_MS) / 60_000;
    format!(
        "{} {:02}:{:02}",
        date(ms, dates),
        minutes / 60,
        minutes % 60
    )
}

/// The start and the end as the columns show them: a task of days names its last day, not the
/// day after it (`GNT-002`).
pub(super) fn columns(task: &Scheduled, dates: &Dates) -> [String; 2] {
    let Some(span) = task.span else {
        return [String::new(), String::new()];
    };
    let start = date(span.start_ms, dates);
    let end = if task.timed || span.start_ms == span.end_ms {
        date(span.end_ms, dates)
    } else {
        task.last_day()
            .map_or_else(String::new, |day| date(day * DAY_MS, dates))
    };
    [start, end]
}

/// When a task is, in words.
pub(super) fn when(task: &Scheduled, messages: &Messages, dates: &Dates) -> String {
    let Some(span) = task.span else {
        return messages.gantt_no_dates.clone();
    };
    let [start, end] = if task.timed {
        [moment(span.start_ms, dates), moment(span.end_ms, dates)]
    } else {
        columns(task, dates)
    };
    if task.kind == Kind::Milestone || (!task.timed && start == end) {
        start
    } else {
        fill(&messages.gantt_range, &[("start", &start), ("end", &end)])
    }
}

/// The name of a dependency type.
pub(super) fn kind_name(kind: DependencyKind, messages: &Messages) -> &str {
    match kind {
        DependencyKind::FinishToStart => &messages.gantt_finish_to_start,
        DependencyKind::StartToStart => &messages.gantt_start_to_start,
        DependencyKind::FinishToFinish => &messages.gantt_finish_to_finish,
        DependencyKind::StartToFinish => &messages.gantt_start_to_finish,
    }
}

/// A number of minutes in the largest unit that holds it exactly.
pub(super) fn amount(minutes: i64, messages: &Messages) -> String {
    let (count, unit) = if minutes % (24 * 60) == 0 {
        (minutes / (24 * 60), &messages.gantt_days)
    } else if minutes % 60 == 0 {
        (minutes / 60, &messages.gantt_hours)
    } else {
        (minutes, &messages.gantt_minutes)
    };
    fill(unit, &[("count", &count.to_string())])
}

/// A lag, or nothing for none.
pub(super) fn lag(minutes: i64, messages: &Messages) -> String {
    if minutes == 0 {
        return String::new();
    }
    fill(&messages.gantt_lag, &[("lag", &amount(minutes, messages))])
}

/// The tasks that the task at `at` depends on, or nothing.
fn depends(state: &GanttState, at: usize, messages: &Messages) -> Option<String> {
    let plan = state.plan();
    let list: Vec<String> = plan
        .incoming(at)
        .iter()
        .map(|&index| {
            #[cfg(test)]
            LOOKED.set(LOOKED.get() + 1);
            let (dependency, link) = (&plan.dependencies()[index], plan.links()[index]);
            let kind = kind_name(dependency.dependency_kind(), messages);
            let lag = lag(dependency.lag(), messages);
            let title = plan.tasks()[link[0]].title();
            fill(
                &messages.gantt_after,
                &[("title", title), ("type", kind), ("lag", &lag)],
            )
        })
        .collect();
    let list = list.join(", ");
    (!list.is_empty()).then(|| fill(&messages.gantt_depends, &[("list", &list)]))
}

/// The planned time of the task at `at` and how far its days are from it, where a baseline is
/// shown and dates the task.
fn planned(state: &GanttState, at: usize, messages: &Messages, dates: &Dates) -> Option<String> {
    let planned = state.planned().get(at)?.as_ref()?;
    let name = state.baseline()?.name();
    let mut out = fill(
        &messages.gantt_planned,
        &[("name", name), ("when", &when(planned, messages, dates))],
    );
    if let Some(days) = deviation(&state.schedule()[at], planned) {
        // A sign says which way; none is needed for no deviation.
        let [start, end] = days.map(|d| {
            if d == 0 {
                d.to_string()
            } else {
                format!("{d:+}")
            }
        });
        let days = fill(
            &messages.gantt_deviation,
            &[("start", &start), ("end", &end)],
        );
        out = format!("{out}, {days}");
    }
    Some(out)
}

/// The name of the row of the task at `at`.
pub(super) fn row_name(
    state: &GanttState,
    at: usize,
    pending: bool,
    messages: &Messages,
    dates: &Dates,
) -> String {
    let task = &state.schedule()[at];
    let kind = match task.kind {
        Kind::Task | Kind::Unscheduled => &messages.gantt_task,
        Kind::Summary => &messages.gantt_summary,
        Kind::Milestone => &messages.gantt_milestone,
    };
    let done = format!("{:.0}", task.progress * 100.0);
    let mut name = fill(
        &messages.gantt_row,
        &[
            ("title", state.plan().tasks()[at].title()),
            ("kind", kind),
            ("when", &when(task, messages, dates)),
            ("progress", &done),
        ],
    );
    let pending = pending.then(|| messages.gantt_pending.clone());
    let planned = planned(state, at, messages, dates);
    let slack = state.shown_slack(at).map(|s| slack_text(s, messages));
    for more in [depends(state, at, messages), planned, slack, pending]
        .into_iter()
        .flatten()
    {
        name = format!("{name}, {more}");
    }
    name
}

/// The summary of the whole plan: how many tasks, and from when to when.
pub(super) fn summary(state: &GanttState, messages: &Messages, dates: &Dates) -> String {
    let count = state.plan().tasks().len().to_string();
    let Some([first, last]) = plan_days(state.schedule()) else {
        return fill(&messages.gantt_count, &[("count", &count)]);
    };
    let start = date(first * DAY_MS, dates);
    let end = date(last * DAY_MS, dates);
    fill(
        &messages.gantt_plan,
        &[("count", &count), ("start", &start), ("end", &end)],
    )
}

#[cfg(test)]
thread_local! {
    /// How many dependencies a row name looked at, for the test of the work.
    static LOOKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod work {
    use super::*;
    use crate::model::base::Id;
    use crate::model::plan::{Dependency, Plan, Task};
    use crate::model::time::Zone;

    #[test]
    fn gnt004_a_group_that_ends_with_a_milestone_takes_its_day() {
        let id = |id: &str| Id::new(id);
        let date = |month, day| Date::new(2026, month, day).unwrap();
        let group = |last: Task| {
            let bar = Task::days(id("bar"), "Bar", date(3, 2), date(4, 20));
            let tasks = vec![Task::group(id("p"), "P"), bar, last.parent(id("p"))];
            let tasks = tasks.into_iter().map(|t| {
                let bar = t.id().as_str() == "bar";
                if bar { t.parent(id("p")) } else { t }
            });
            let plan = Plan::new(tasks.collect(), Vec::new()).unwrap();
            plan.schedule(&Zone::utc())[0]
        };
        let ends = group(Task::milestone(id("m"), "M", date(4, 20)));
        let dates: Dates = Rc::new(|day| day.to_string());
        assert_eq!(columns(&ends, &dates), ["2026-03-02", "2026-04-20"]);
        let said = when(&ends, &Messages::default(), &dates);
        assert!(said.contains("2026-04-20"), "{said}");
        let before = group(Task::milestone(id("m"), "M", date(4, 1)));
        assert_eq!(columns(&before, &dates), ["2026-03-02", "2026-04-19"]);
        assert_eq!(deviation(&ends, &before), Some([0, 1]));
    }

    #[test]
    fn gnt041_a_row_name_looks_only_at_its_own_dependencies() {
        let id = |at: usize| Id::new(format!("t{at}"));
        let day = Date::new(2026, 3, 2).unwrap();
        let next = Date::new(2026, 3, 3).unwrap();
        let tasks = (0..1_000)
            .map(|at| Task::days(id(at), format!("T{at}"), day, next))
            .collect();
        let links = (1..1_000)
            .map(|at| Dependency::new(Id::new(format!("d{at}")), id(at - 1), id(at)))
            .collect();
        let plan = Plan::new(tasks, links).unwrap();
        let state = GanttState::new("g", plan, Zone::utc());
        LOOKED.set(0);
        let said = depends(&state, 500, &Messages::default()).unwrap();
        assert!(said.contains("T499"), "{said}");
        assert_eq!(LOOKED.get(), 1);
    }
}
