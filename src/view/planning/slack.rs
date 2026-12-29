//! The critical path in the Gantt view, and what the slack of a task says in words
//! (`critical-path`, `CRP-051`; `gantt-view`, `GNT-060` to `GNT-065`).

use super::state::GanttState;
use super::text::amount;
use crate::model::base::{Id, ModelError};
use crate::model::plan::{Critical, CriticalPath, SlackLevel, SlackRules, TaskSlack};
use crate::view::messages::{Messages, fill};

/// The critical path of the plan that a view shows, kept with the rules it follows.
#[derive(Clone, Debug)]
pub(super) struct Shown {
    rules: SlackRules,
    found: Result<CriticalPath, ModelError>,
    /// The critical tasks and dependencies; empty where the plan has no critical path.
    marks: Critical,
    /// By the position of the task: when it must be finished, for the tasks without children that
    /// can still be late.
    latest: Vec<Option<i64>>,
    hidden: bool,
}

impl GanttState {
    /// Shows the critical path under these rules, or none. It follows every new plan at once, in
    /// time linear in tasks and dependencies. Whether it is shown stays as the user chose it.
    pub fn set_slack_rules(&mut self, rules: Option<SlackRules>) {
        let hidden = self.slack.as_ref().is_some_and(|s| s.hidden);
        self.slack = rules.map(|rules| Shown {
            rules,
            found: Ok(CriticalPath::default()),
            marks: Critical::default(),
            latest: Vec::new(),
            hidden,
        });
        self.find_slack();
    }

    /// The critical path of the plan, shown or not: `None` without rules, and an error where the
    /// plan has none, such as with dependencies that go in a circle through summary tasks.
    pub fn critical_path(&self) -> Option<Result<&CriticalPath, &ModelError>> {
        self.slack.as_ref().map(|s| s.found.as_ref())
    }

    /// Whether the host gives rules and the user did not hide the critical path.
    pub fn critical_shown(&self) -> bool {
        self.slack.as_ref().is_some_and(|s| !s.hidden)
    }

    /// Shows or hides the critical path. Returns whether that changed what is shown.
    pub fn set_critical_shown(&mut self, shown: bool) -> bool {
        match &mut self.slack {
            Some(slack) if slack.hidden == shown => {
                slack.hidden = !shown;
                true
            }
            _ => false,
        }
    }

    /// The slack of a task, shown or not; `None` without rules and for a task without a time.
    pub fn slack_of(&self, task: &Id) -> Option<&TaskSlack> {
        let found = self.slack.as_ref()?.found.as_ref().ok()?;
        found.tasks().get(self.plan().position(task)?)?.as_ref()
    }

    /// Calculates the critical path of the plan again.
    pub(super) fn find_slack(&mut self) {
        let Some(mut slack) = self.slack.take() else {
            return;
        };
        slack.found = self.plan().critical_path(self.zone(), &slack.rules);
        let marks = slack.found.as_ref().map(|f| f.marks(self.plan(), false));
        slack.marks = marks.unwrap_or_default();
        let tasks = slack.found.as_ref().map_or(&[][..], CriticalPath::tasks);
        let latest = self.drawn().tasks().iter().map(|drawn| {
            let at = self.plan().position(drawn.id())?;
            let late = tasks
                .get(at)?
                .filter(|t| t.total_minutes.is_some_and(|m| m > 0));
            let late = late.filter(|_| self.plan().children_of(at).is_empty());
            late.map(|t| t.late.end_ms)
        });
        slack.latest = latest.collect();
        self.slack = Some(slack);
    }

    /// What is drawn as critical, while it is shown.
    pub(super) fn critical_marks(&self) -> Option<&Critical> {
        let slack = self.slack.as_ref().filter(|s| !s.hidden)?;
        slack.found.is_ok().then_some(&slack.marks)
    }

    /// The slack of the task at a position, while the critical path is shown.
    pub(super) fn shown_slack(&self, at: usize) -> Option<&TaskSlack> {
        self.critical_marks()?;
        self.slack_of(self.drawn().tasks().get(at)?.id())
    }

    /// When each task must be finished, by its position, while the critical path is shown.
    pub(super) fn latest(&self) -> &[Option<i64>] {
        let slack = self.slack.as_ref().filter(|s| !s.hidden);
        slack.map_or(&[], |s| &s.latest)
    }
}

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
