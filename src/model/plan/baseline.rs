//! A named baseline: the planned dates of tasks, to compare a plan against (`GNT-011` to
//! `GNT-014`).

use std::collections::HashMap;

use super::{Kind, Plan, Scheduled, Task};
use crate::model::base::{Id, ModelError};
use crate::model::plot::{MarkerShape, PaintRole, Primitive};
use crate::model::time::{DAY_MS, Date, Instant, Zone};

use super::Frame;

/// The most tasks a baseline may date.
pub const MOST_PLANNED: usize = 100_000;
/// The height of the bar of a planned task, and the size of its diamond.
const THIN: f32 = 3.0;
const DIAMOND: f32 = 6.0;

/// The planned dates of one task. The end is excluded, as that of a [`Task`].
#[derive(Clone, Debug, PartialEq)]
pub struct Planned(Task);

impl Planned {
    /// Planned for the days from `start` up to and without `end`.
    pub fn days(task: Id, start: Date, end: Date) -> Planned {
        Planned(Task::days(task, "", start, end))
    }

    /// Planned from one instant to another.
    pub fn timed(task: Id, start: Instant, end: Instant) -> Planned {
        Planned(Task::timed(task, "", start, end))
    }

    /// Planned as a milestone at the start of a day.
    pub fn milestone(task: Id, date: Date) -> Planned {
        Planned(Task::milestone(task, "", date))
    }

    /// Planned as a milestone at an instant.
    pub fn timed_milestone(task: Id, at: Instant) -> Planned {
        Planned(Task::timed_milestone(task, "", at))
    }

    /// The task that these dates are of.
    pub fn task(&self) -> &Id {
        self.0.id()
    }
}

/// Planned dates under a name, checked and kept apart from the plan: no change of a plan changes
/// them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Baseline {
    name: String,
    planned: Vec<Planned>,
}

impl Baseline {
    /// Checks the dates and keeps them.
    ///
    /// # Errors
    ///
    /// The first of: [`ModelError::LimitExceeded`] beyond [`MOST_PLANNED`] entries,
    /// [`ModelError::DuplicateId`] for a task dated twice and [`ModelError::InvalidInterval`] for
    /// one that ends before it starts, or at it without being a milestone.
    pub fn new(name: impl Into<String>, planned: Vec<Planned>) -> Result<Baseline, ModelError> {
        if planned.len() > MOST_PLANNED {
            return Err(ModelError::LimitExceeded {
                limit: "baseline_tasks",
            });
        }
        super::unique(planned.iter().map(Planned::task))?;
        for (index, entry) in planned.iter().enumerate() {
            entry.0.check(index)?;
        }
        Ok(Baseline {
            name: name.into(),
            planned,
        })
    }

    /// The name the host gave.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The planned dates, as the host gave them.
    pub fn planned(&self) -> &[Planned] {
        &self.planned
    }

    /// How many entries date a task that `plan` does not have. They are ignored: a baseline is
    /// older than its plan, which may have lost tasks since.
    pub fn unknown(&self, plan: &Plan) -> usize {
        let unknown = |p: &&Planned| plan.position(p.task()).is_none();
        self.planned.iter().filter(unknown).count()
    }

    /// The planned time of every task of `plan` in `zone`, in the order of [`Plan::tasks`];
    /// `None` for a task that the baseline does not date. A summary task has what the baseline
    /// gives for it, nothing computed from its parts.
    pub fn schedule(&self, plan: &Plan, zone: &Zone) -> Vec<Option<Scheduled>> {
        let entries: HashMap<&Id, &Planned> = self.planned.iter().map(|p| (p.task(), p)).collect();
        // The dates of the entries, placed as a plan of tasks without parents would be.
        let tasks = self.planned.iter().map(|p| p.0.clone()).collect();
        let Ok(alone) = Plan::new(tasks, Vec::new()) else {
            return vec![None; plan.tasks().len()];
        };
        let placed = alone.schedule(zone);
        let of = |task: &Task| {
            entries.get(task.id())?;
            placed.get(alone.position(task.id())?).copied()
        };
        plan.tasks().iter().map(of).collect()
    }
}

/// How many days the first and the last day of a task are after the planned ones; negative where
/// they are earlier. `None` where either has no time.
pub fn deviation(current: &Scheduled, planned: &Scheduled) -> Option<[i64; 2]> {
    let days = |task: &Scheduled| {
        let span = task.span?;
        // The end is excluded; a milestone ends on the day it starts.
        let last = span.start_ms.max(span.end_ms - 1);
        Some([span.start_ms.div_euclid(DAY_MS), last.div_euclid(DAY_MS)])
    };
    let ([a, b], [c, d]) = (days(current)?, days(planned)?);
    Some([a - c, b - d])
}

/// The marks of the planned dates, at the foot of the shown rows: a thin bar, or a small diamond
/// for a milestone. `rows` holds the position of the task of each row.
pub fn baseline_marks(
    rows: &[usize],
    planned: &[Option<Scheduled>],
    frame: &Frame,
) -> Vec<Primitive> {
    let mut out = Vec::new();
    for row in frame.rows(rows.len()) {
        let at = rows.get(row).and_then(|&at| planned.get(at));
        let Some(Some(task)) = at else { continue };
        let Some(span) = task.span else { continue };
        let foot = frame.y(row) + frame.row_height;
        let (left, right) = (frame.x(span.start_ms), frame.x(span.end_ms));
        if right < -DIAMOND || left > frame.width + DIAMOND {
            continue;
        }
        out.push(if task.kind == Kind::Milestone {
            Primitive::Marker {
                at: [left, foot - DIAMOND / 2.0],
                size: DIAMOND,
                shape: MarkerShape::Diamond,
                role: PaintRole::Baseline,
            }
        } else {
            Primitive::Rect {
                rect: [left, foot - THIN, (right - left).max(2.0), THIN],
                role: PaintRole::Baseline,
            }
        });
    }
    out
}
