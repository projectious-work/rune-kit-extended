//! What the view says about a task: dates, kind, progress and dependencies (`GNT-041`).

use std::rc::Rc;

use rune_kit::Kit;

use super::slack::slack_text;
use super::state::GanttState;
use crate::model::plan::{
    Constraint, ConstraintKind, DependencyKind, Kind, Scheduled, Task, days_late, deviation,
    plan_days,
};
use crate::model::time::{DAY_MS, Date};
use crate::view::messages::{
    GanttDetailMessages, Messages, PlanEditMessages, PlanWorkMessages, Written, fill,
};

pub(super) type Dates = Rc<dyn Fn(Date) -> String>;

/// Dates as all views write them, such as `2 Mar 2026`.
pub(super) fn written(kit: &Kit) -> Dates {
    let written = Written::of(kit);
    Rc::new(move |d| {
        written.day(
            d.year().into(),
            d.month().unsigned_abs(),
            d.day().unsigned_abs(),
        )
    })
}

/// The same where the year is clear, such as `2 Mar`.
pub(super) fn written_short(kit: &Kit) -> Dates {
    let written = Written::of(kit);
    Rc::new(move |d| {
        written.day_short(
            d.year().into(),
            d.month().unsigned_abs(),
            d.day().unsigned_abs(),
        )
    })
}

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
    let plan = state.drawn();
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

/// What the name of a row is made with.
pub(super) struct RowText<'a> {
    pub(super) messages: &'a Messages,
    pub(super) details: &'a GanttDetailMessages,
    pub(super) tree: &'a PlanEditMessages,
    pub(super) work: &'a PlanWorkMessages,
    pub(super) dates: &'a Dates,
    pub(super) outline: bool,
}

/// The outline number of the drawn task at `at` in the plan of the host; `None` for a group.
pub(super) fn number(state: &GanttState, at: usize) -> Option<String> {
    let plan = state.plan();
    let place = plan.position(state.drawn().tasks().get(at)?.id())?;
    Some(plan.outline(place))
}

/// A constraint in words.
pub(super) fn constraint(of: Constraint, details: &GanttDetailMessages, dates: &Dates) -> String {
    let text = match of.kind {
        ConstraintKind::StartNoEarlier => &details.start_no_earlier,
        ConstraintKind::StartNoLater => &details.start_no_later,
        ConstraintKind::StartOn => &details.start_on,
        ConstraintKind::FinishNoEarlier => &details.finish_no_earlier,
        ConstraintKind::FinishNoLater => &details.finish_no_later,
        ConstraintKind::FinishOn => &details.finish_on,
    };
    fill(text, &[("date", &dates(of.date))])
}

/// The deadline of a task with this time, and by how much it is missed.
pub(super) fn deadline(day: Date, shown: &Scheduled, text: &RowText<'_>) -> String {
    let date = (text.dates)(day);
    let late = days_late(shown, day).filter(|&days| days > 0);
    match late {
        Some(days) => {
            let days = amount(days.saturating_mul(24 * 60), text.messages);
            fill(&text.details.late, &[("date", &date), ("days", &days)])
        }
        None => fill(&text.details.deadline, &[("date", &date)]),
    }
}

/// A constraint of a task with this time, and whether it is broken.
pub(super) fn kept(of: Constraint, shown: &Scheduled, text: &RowText<'_>) -> String {
    let said = constraint(of, text.details, text.dates);
    if of.holds(shown) == Some(false) {
        fill(&text.details.broken, &[("constraint", &said)])
    } else {
        said
    }
}

/// The deadline, the constraint and the pauses of a task, as far as it has them.
fn told(task: &Task, shown: &Scheduled, text: &RowText<'_>) -> Vec<String> {
    let due = task.due().map(|day| deadline(day, shown, text));
    let held = task.constrained().map(|c| kept(c, shown, text));
    let parts = (!task.paused().is_empty()).then(|| {
        let count = (task.paused().len() + 1).to_string();
        fill(&text.details.parts, &[("count", &count)])
    });
    [due, held, parts].into_iter().flatten().collect()
}

/// The name of the row of the task at `at`.
pub(super) fn row_name(state: &GanttState, at: usize, pending: bool, text: &RowText<'_>) -> String {
    let &RowText {
        messages,
        dates,
        outline,
        ..
    } = text;
    let title = state.drawn().tasks()[at].title();
    let title = match outline.then(|| number(state, at)).flatten() {
        Some(number) => format!("{number} {title}"),
        None => title.to_owned(),
    };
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
            ("title", &title),
            ("kind", kind),
            ("when", &when(task, messages, dates)),
            ("progress", &done),
        ],
    );
    let pending = pending.then(|| messages.gantt_pending.clone());
    let planned = planned(state, at, messages, dates);
    let slack = state.shown_slack(at).map(|s| slack_text(s, messages));
    let told = told(&state.drawn().tasks()[at], task, text);
    let after = [planned, slack, pending].into_iter().flatten();
    for more in depends(state, at, messages)
        .into_iter()
        .chain(told)
        .chain(after)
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
