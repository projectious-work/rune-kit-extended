//! What editing says: the preview of an action and why one is refused (`GED-021`, `GED-024`).

use std::collections::BTreeSet;

use super::edit::{Draft, Refusal};
use super::state::GanttState;
use super::text::{Dates, kind_name, lag, when};
use crate::model::base::Id;
use crate::model::plan::{Kind, Scheduled, Timing};
use crate::model::plot::Span;
use crate::model::time::{DAY_MS, Zone};
use crate::view::messages::{Messages, fill};

/// The title of a task, or its identity.
pub(super) fn title<'a>(state: &'a GanttState, task: &'a Id) -> &'a str {
    state.plan().task(task).map_or(task.as_str(), |t| t.title())
}

/// The span of a time on the axis of `zone`, in wall-clock milliseconds.
pub(super) fn span(timing: Timing, zone: &Zone) -> Span {
    let (start_ms, end_ms) = match timing {
        Timing::Days { start, end } => (start.day_number() * DAY_MS, end.day_number() * DAY_MS),
        Timing::Times { start, end } => (zone.wall_millis(start), zone.wall_millis(end)),
    };
    Span {
        start_ms,
        end_ms: end_ms.max(start_ms),
    }
}

/// The previewed time of a task, as the view shows it.
fn previewed(state: &GanttState, task: &Id, after: Timing) -> Option<Scheduled> {
    let shown = *state.schedule().get(state.plan().position(task)?)?;
    Some(Scheduled {
        span: Some(span(after, state.zone())),
        ..shown
    })
}

/// What the action in progress would do.
pub(super) fn preview(state: &GanttState, messages: &Messages, dates: &Dates) -> Option<String> {
    Some(match state.draft.as_ref()? {
        Draft::Time { .. } => {
            let (task, after) = state.preview()?;
            let shown = previewed(state, task, after)?;
            let title = ("title", title(state, task));
            let when = when(&shown, messages, dates);
            fill(&messages.gantt_preview_time, &[title, ("when", &when)])
        }
        Draft::Progress { task, value, .. } => {
            let done = format!("{:.0}", value * 100.0);
            let title = ("title", title(state, task));
            fill(
                &messages.gantt_preview_progress,
                &[title, ("progress", &done)],
            )
        }
        Draft::Link { from, to, kind, .. } => match to {
            Some(to) => fill(
                &messages.gantt_preview_link,
                &[
                    ("from", title(state, from)),
                    ("to", title(state, to)),
                    ("type", kind_name(*kind, messages)),
                ],
            ),
            None => fill(
                &messages.gantt_preview_choose,
                &[("from", title(state, from))],
            ),
        },
        Draft::Unlink { choices, at } => {
            let d = choices.get(*at)?;
            let lag = lag(d.lag(), messages);
            let kind = format!("{}{lag}", kind_name(d.dependency_kind(), messages));
            fill(
                &messages.gantt_preview_unlink,
                &[
                    ("from", title(state, d.from())),
                    ("to", title(state, d.to())),
                    ("type", &kind),
                ],
            )
        }
    })
}

/// Why an action is not possible.
pub(super) fn refusal(state: &GanttState, refusal: &Refusal, messages: &Messages) -> String {
    let one = |text: &str, task: &Id| fill(text, &[("title", title(state, task))]);
    match refusal {
        Refusal::Summary(task) => one(&messages.gantt_no_summary, task),
        Refusal::Milestone(task) => one(&messages.gantt_no_milestone, task),
        Refusal::Locked(task) => one(&messages.gantt_no_locked, task),
        Refusal::Waiting(task) => one(&messages.gantt_no_waiting, task),
        Refusal::Undated(task) => one(&messages.gantt_no_dates_to_change, task),
        Refusal::NoLinks(task) => one(&messages.gantt_no_links, task),
        Refusal::Myself => messages.gantt_no_self.clone(),
        Refusal::Twice(from, to) => fill(
            &messages.gantt_no_twice,
            &[("from", title(state, from)), ("to", title(state, to))],
        ),
        Refusal::Cycle(tasks) => {
            // Back to the first, so that the circle shows.
            let names: Vec<&str> = tasks
                .iter()
                .chain(tasks.first())
                .map(|t| title(state, t))
                .collect();
            fill(&messages.gantt_no_cycle, &[("tasks", &names.join(" → "))])
        }
    }
}

/// The name of a row, with what editing adds to it.
pub(super) fn locked_name(
    name: String,
    task: &Id,
    state: &GanttState,
    locked: &BTreeSet<Id>,
    messages: &Messages,
) -> String {
    let summary = state
        .plan()
        .position(task)
        .is_some_and(|at| state.schedule().get(at).map(|t| t.kind) == Some(Kind::Summary));
    if locked.contains(task) && !summary {
        format!("{name}, {}", messages.gantt_locked)
    } else {
        name
    }
}
