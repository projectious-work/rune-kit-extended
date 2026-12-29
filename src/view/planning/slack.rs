//! What the slack of a task says in words (`critical-path`, `CRP-051`).

use super::text::amount;
use crate::model::plan::{SlackLevel, TaskSlack};
use crate::view::messages::{Messages, fill};

/// The slack of one task as a sentence part, for a list, a table or a tooltip of the host:
/// whether it is critical, its total slack and, where another task would move earlier than the
/// end, its free slack. Amounts are working time, 24 hours to a working day.
#[must_use]
pub fn slack_text(slack: &TaskSlack, messages: &Messages) -> String {
    let words = |minutes: Option<i64>| amount(minutes.unwrap_or(0), messages);
    let text = match slack.level {
        SlackLevel::Critical => return messages.slack_critical.clone(),
        SlackLevel::Finished => return messages.slack_finished.clone(),
        SlackLevel::NearlyCritical => &messages.slack_near,
        SlackLevel::Slack => &messages.slack_total,
    };
    let (total, free) = (words(slack.total_minutes), words(slack.free_minutes));
    let mut out = fill(text, &[("total", &total), ("free", &free)]);
    if slack
        .free_minutes
        .is_some_and(|free| Some(free) < slack.total_minutes)
    {
        out += &fill(&messages.slack_free, &[("free", &free)]);
    }
    out
}
