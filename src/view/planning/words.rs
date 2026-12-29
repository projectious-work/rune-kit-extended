//! What editing says: the preview of an action and why one is refused (`GED-021`, `GED-024`).

use std::collections::BTreeSet;

use super::detailing::Detail;
use super::edit::{Draft, Refusal};
use super::state::GanttState;
use super::text::{RowText, deadline, kept, kind_name, lag, when};
use crate::model::base::Id;
use crate::model::plan::{Kind, Scheduled, Timing, days_late};
use crate::model::plot::Span;
use crate::model::time::{DAY_MS, Zone};
use crate::view::messages::{Messages, fill};

/// The title of a task, or its identity.
pub(super) fn title<'a>(state: &'a GanttState, task: &'a Id) -> &'a str {
    let found = state.plan().task(task).or_else(|| state.drawn().task(task));
    found.map_or(task.as_str(), |t| t.title())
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
    let shown = *state.schedule().get(state.drawn().position(task)?)?;
    Some(Scheduled {
        span: Some(span(after, state.zone())),
        ..shown
    })
}

/// What a detail would become.
fn detail(state: &GanttState, detail: &Detail, text: &RowText<'_>) -> Option<String> {
    let details = text.details;
    let title = ("title", title(state, detail.task()));
    let shown = *state
        .schedule()
        .get(state.drawn().position(detail.task())?)?;
    Some(match detail {
        Detail::Split { .. } | Detail::Join { .. } => {
            let pause = Scheduled {
                span: Some(span(detail.pause()?, state.zone())),
                ..shown
            };
            let said = match detail {
                Detail::Split { .. } => &details.preview_split,
                _ => &details.preview_join,
            };
            let when = when(&pause, text.messages, text.dates);
            fill(said, &[title, ("when", &when)])
        }
        Detail::Deadline { value, .. } => match value {
            Some(day) => {
                let value = deadline(*day, &shown, text);
                fill(&details.preview, &[title, ("value", &value)])
            }
            None => fill(&details.preview_no_deadline, &[title]),
        },
        Detail::Constraint { .. } => match detail.constraint() {
            Some(of) => {
                let value = kept(of, &shown, text);
                fill(&details.preview, &[title, ("value", &value)])
            }
            None => fill(&details.preview_no_constraint, &[title]),
        },
    })
}

/// The deadline and the constraint that a task would not keep with another time.
fn off(state: &GanttState, task: &Id, after: Timing, text: &RowText<'_>) -> Vec<String> {
    let Some((found, shown)) = state.plan().task(task).zip(previewed(state, task, after)) else {
        return Vec::new();
    };
    let late = found
        .due()
        .filter(|&day| days_late(&shown, day).is_some_and(|d| d > 0));
    let broken = found
        .constrained()
        .filter(|c| c.holds(&shown) == Some(false));
    let late = late.map(|day| deadline(day, &shown, text));
    late.into_iter()
        .chain(broken.map(|c| kept(c, &shown, text)))
        .collect()
}

/// What the action in progress would do, and which deadline or constraint it would break.
pub(super) fn preview(state: &GanttState, text: &RowText<'_>) -> Option<String> {
    let mut said = change(state, text)?;
    let after = match state.draft.as_ref()? {
        Draft::Time { .. } => state.preview(),
        Draft::Detail(detail) => detail.parts().map(|parts| (detail.task(), parts.timing)),
        _ => None,
    };
    if let Some((task, after)) = after {
        for more in off(state, task, after, text) {
            said = format!("{said}, {more}");
        }
    }
    Some(said)
}

fn change(state: &GanttState, text: &RowText<'_>) -> Option<String> {
    let (messages, dates) = (text.messages, text.dates);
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
        Draft::Detail(changed) => detail(state, changed, text)?,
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
pub(super) fn refusal(state: &GanttState, refusal: &Refusal, text: &RowText<'_>) -> String {
    let (messages, details) = (text.messages, text.details);
    let one = |text: &str, task: &Id| fill(text, &[("title", title(state, task))]);
    match refusal {
        Refusal::Summary(task) => one(&messages.gantt_no_summary, task),
        Refusal::Milestone(task) => one(&messages.gantt_no_milestone, task),
        Refusal::Locked(task) => one(&messages.gantt_no_locked, task),
        Refusal::Waiting(task) => one(&messages.gantt_no_waiting, task),
        Refusal::Undated(task) => one(&messages.gantt_no_dates_to_change, task),
        Refusal::NoLinks(task) => one(&messages.gantt_no_links, task),
        Refusal::Group(task) => one(&details.no_group, task),
        Refusal::Short(task) => one(&details.no_split, task),
        Refusal::ManyPauses(task) => one(&details.many_pauses, task),
        Refusal::NoPauses(task) => one(&details.no_pauses, task),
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
        .drawn()
        .position(task)
        .is_some_and(|at| state.schedule().get(at).map(|t| t.kind) == Some(Kind::Summary));
    if locked.contains(task) && !summary {
        format!("{name}, {}", messages.gantt_locked)
    } else {
        name
    }
}
