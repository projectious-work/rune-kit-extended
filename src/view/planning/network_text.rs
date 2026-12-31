//! What a network view says about tasks and links (`TNW-050`).

use super::network_state::NetworkState;
use super::text::{Dates, columns, kind_name, lag, when};
use crate::model::plan::{DependencyKind, Kind, Scheduled};
use crate::view::messages::{Messages, fill};

/// When a task is, as short as a box needs it.
pub(super) fn short_when(task: &Scheduled, messages: &Messages, dates: &Dates) -> String {
    let [start, end] = columns(task, dates);
    if task.timed || task.span.is_none() || start == end {
        return when(task, messages, dates);
    }
    // The year of an ISO date stands once where it is the same.
    let end = match end.split_once('-') {
        Some((year, rest)) if year.len() == 4 && start.starts_with(&format!("{year}-")) => rest,
        _ => &end,
    };
    fill(&messages.network_range, &[("start", &start), ("end", end)])
}

/// The tasks at the other end of these dependencies, as short as the columns of the list need them.
pub(super) fn beside(
    state: &NetworkState,
    links: &[usize],
    end: usize,
    messages: &Messages,
) -> String {
    let plan = state.plan();
    let names = links.iter().map(|&at| {
        let title = plan.tasks()[plan.links()[at][end]].title();
        match sign(state, at, messages) {
            sign if sign.is_empty() => title.to_owned(),
            sign => format!("{title} ({sign})"),
        }
    });
    names.collect::<Vec<_>>().join(", ")
}

/// The tasks at the other end of these dependencies, with the type of each.
fn list(state: &NetworkState, links: &[usize], end: usize, messages: &Messages) -> String {
    let plan = state.plan();
    let names = links.iter().map(|&at| {
        let dependency = &plan.dependencies()[at];
        let title = plan.tasks()[plan.links()[at][end]].title();
        let kind = kind_name(dependency.dependency_kind(), messages);
        let lag = lag(dependency.lag(), messages);
        fill(
            &messages.gantt_after,
            &[("title", title), ("type", kind), ("lag", &lag)],
        )
    });
    names.collect::<Vec<_>>().join(", ")
}

/// The name of the task at a position of the plan.
pub(super) fn task_name(
    state: &NetworkState,
    at: usize,
    messages: &Messages,
    dates: &Dates,
) -> String {
    let plan = state.plan();
    let task = &plan.tasks()[at];
    let scheduled = &state.schedule()[at];
    let kind = match scheduled.kind {
        Kind::Task | Kind::Unscheduled => &messages.gantt_task,
        Kind::Summary => &messages.gantt_summary,
        Kind::Milestone => &messages.gantt_milestone,
    };
    let done = format!("{:.0}", scheduled.progress * 100.0);
    let mut name = fill(
        &messages.network_task,
        &[
            ("title", task.title()),
            ("kind", kind),
            ("when", &when(scheduled, messages, dates)),
            ("progress", &done),
        ],
    );
    let mut add = |more: String| name = format!("{name}, {more}");
    if state.critical().tasks.contains(task.id()) {
        add(messages.network_critical.clone());
    }
    if state.edit.desk.waiting(task.id()) {
        add(messages.gantt_pending.clone());
    }
    if let Some(parent) = plan.parent_of(at) {
        let title = plan.tasks()[parent].title();
        add(fill(&messages.network_part_of, &[("title", title)]));
    }
    let before = list(state, plan.incoming(at), 0, messages);
    if !before.is_empty() {
        add(fill(&messages.network_before, &[("list", &before)]));
    }
    let after = list(state, state.leaving(at), 1, messages);
    if !after.is_empty() {
        add(fill(&messages.network_after, &[("list", &after)]));
    }
    name
}

/// The name of the dependency at a position of the plan.
pub(super) fn link_name(state: &NetworkState, at: usize, messages: &Messages) -> String {
    let plan = state.plan();
    let dependency = &plan.dependencies()[at];
    let [from, to] = plan.links()[at];
    let name = fill(
        &messages.network_link,
        &[
            ("from", plan.tasks()[from].title()),
            ("to", plan.tasks()[to].title()),
            ("type", kind_name(dependency.dependency_kind(), messages)),
            ("lag", &lag(dependency.lag(), messages)),
        ],
    );
    if state.critical().links.contains(dependency.id()) {
        format!("{name}, {}", messages.network_critical)
    } else {
        name
    }
}

/// What is written on a link: nothing for finish to start without lag.
pub(super) fn sign(state: &NetworkState, at: usize, messages: &Messages) -> String {
    let dependency = &state.plan().dependencies()[at];
    let kind = dependency.dependency_kind();
    if kind == DependencyKind::FinishToStart && dependency.lag() == 0 {
        return String::new();
    }
    let place = match kind {
        DependencyKind::FinishToStart => 0,
        DependencyKind::StartToStart => 1,
        DependencyKind::FinishToFinish => 2,
        DependencyKind::StartToFinish => 3,
    };
    let signs = &messages.network_signs;
    let sign = signs.split_whitespace().nth(place).unwrap_or_default();
    match dependency.lag() {
        0 => sign.to_owned(),
        lag => format!("{sign} {}", short_lag(lag, messages)),
    }
}

/// A lag in the largest unit that holds it exactly, with its sign.
fn short_lag(minutes: i64, messages: &Messages) -> String {
    let (count, unit) = if minutes % (24 * 60) == 0 {
        (minutes / (24 * 60), &messages.network_lag_days)
    } else if minutes % 60 == 0 {
        (minutes / 60, &messages.network_lag_hours)
    } else {
        (minutes, &messages.network_lag_minutes)
    };
    fill(unit, &[("count", &format!("{count:+}"))])
}
