//! Where the tasks of a plan stand in a time zone, and what summary tasks span (`GNT-004`,
//! `GNT-005`).

use std::cmp::Ordering;

use super::{Plan, Task, Timing};
use crate::model::plot::Span;
use crate::model::time::{DAY_MS, Zone};

/// What a task is on the axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Kind {
    /// A task with a bar.
    Task,
    /// A task with children.
    Summary,
    /// A point in time.
    Milestone,
    /// A task without children and without a time.
    Unscheduled,
}

/// One task as it is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scheduled {
    /// What it is.
    pub kind: Kind,
    /// Its start and excluded end in wall-clock milliseconds since 1970-01-01 of the zone; `None`
    /// without a time.
    pub span: Option<Span>,
    /// The finished share, from 0 to 1.
    pub progress: f64,
    /// Whether it is told in instants rather than days.
    pub timed: bool,
    /// Whether the day at which `span` ends is one of its days: for a summary that ends with a
    /// milestone, which takes the day that it starts.
    pub through_end: bool,
}

impl Scheduled {
    /// The last day that it takes, as a day number of the zone; `None` without a time.
    pub fn last_day(&self) -> Option<i64> {
        let span = self.span?;
        // Otherwise the end is excluded: what ends at midnight does not touch the new day.
        let end = if self.through_end || self.kind == Kind::Milestone {
            span.end_ms
        } else {
            span.end_ms - 1
        };
        Some(end.max(span.start_ms).div_euclid(DAY_MS))
    }
}

/// What the tasks below a summary add up to.
#[derive(Clone, Copy, Default)]
struct Sum {
    span: Option<Span>,
    timed: bool,
    /// Whether a milestone stands where the span ends.
    through_end: bool,
    /// Duration and duration times progress of the tasks without children.
    weight: f64,
    weighted: f64,
    /// Their number and the sum of their progress.
    count: f64,
    plain: f64,
}

impl Sum {
    fn add(&mut self, other: Sum) {
        let end = |sum: &Sum| sum.span.map(|s| s.end_ms);
        self.through_end = match end(&other).cmp(&end(self)) {
            Ordering::Greater => other.through_end,
            Ordering::Equal => self.through_end || other.through_end,
            Ordering::Less => self.through_end,
        };
        self.span = match (self.span, other.span) {
            (Some(a), Some(b)) => Some(Span {
                start_ms: a.start_ms.min(b.start_ms),
                end_ms: a.end_ms.max(b.end_ms),
            }),
            (a, b) => a.or(b),
        };
        self.timed |= other.timed;
        self.weight += other.weight;
        self.weighted += other.weighted;
        self.count += other.count;
        self.plain += other.plain;
    }

    /// Of one task without children.
    fn leaf(task: &Task, zone: &Zone) -> Sum {
        let (span, duration, timed) = match task.timing {
            None => (None, 0, false),
            Some(Timing::Days { start, end }) => {
                let span = Span {
                    start_ms: start.day_number() * DAY_MS,
                    end_ms: end.day_number() * DAY_MS,
                };
                (Some(span), span.end_ms - span.start_ms, false)
            }
            Some(Timing::Times { start, end }) => {
                let start_ms = zone.wall_millis(start);
                // A clock set back must not end a task before it starts.
                let end_ms = zone.wall_millis(end).max(start_ms);
                let span = Span { start_ms, end_ms };
                (Some(span), end.millis() - start.millis(), true)
            }
        };
        // The pauses of a task are no work.
        let weight = task.parts().map_or(duration, |p| p.worked_ms()) as f64;
        Sum {
            span,
            timed,
            through_end: task.milestone,
            weight,
            weighted: weight * task.progress,
            count: 1.0,
            plain: task.progress,
        }
    }

    fn progress(&self) -> f64 {
        let share = if self.weight > 0.0 {
            self.weighted / self.weight
        } else {
            self.plain / self.count.max(1.0)
        };
        share.clamp(0.0, 1.0)
    }
}

impl Plan {
    /// Every task as it is shown in `zone`, in the order of [`Plan::tasks`].
    pub fn schedule(&self, zone: &Zone) -> Vec<Scheduled> {
        let mut sums = vec![Sum::default(); self.tasks().len()];
        let mut out = vec![
            Scheduled {
                kind: Kind::Unscheduled,
                span: None,
                progress: 0.0,
                timed: false,
                through_end: false,
            };
            self.tasks().len()
        ];
        // Backwards through a depth-first order, every child comes before its parent.
        for &at in self.order().iter().rev() {
            let task = &self.tasks()[at];
            let leaf = self.children_of(at).is_empty();
            if leaf {
                sums[at] = Sum::leaf(task, zone);
            }
            let sum = sums[at];
            let kind = match (leaf, task.milestone, sum.span) {
                (false, ..) => Kind::Summary,
                (true, _, None) => Kind::Unscheduled,
                (true, true, _) => Kind::Milestone,
                (true, false, _) => Kind::Task,
            };
            out[at] = Scheduled {
                kind,
                span: sum.span,
                progress: if leaf { task.progress } else { sum.progress() },
                timed: sum.timed,
                through_end: !leaf && sum.through_end,
            };
            if let Some(parent) = self.parent_of(at) {
                sums[parent].add(sum);
            }
        }
        out
    }
}
