//! Module `model.exchange` (`project-exchange`): plans from and to the XML format of Microsoft
//! Project.
//!
//! [`read_project`] and [`write_project`] are functions over text; the host opens and writes the
//! file. What one side has and the other does not is never dropped in silence: both give a list of
//! [`Loss`]es.
//!
//! Project knows times only. A task of whole days is written from the first working minute of its
//! first day to the last one of its last day, and a task with such times is read as one of days.
//!
//! Project tells pauses only by the work of assignments over time. A task with pauses that nobody
//! has is therefore written with an assignment without a resource, as Project does it.

use crate::model::base::{Id, ModelError};
use crate::model::plan::{Baseline, Plan};
use crate::model::time::{WorkCalendar, WorkInterval};

mod detail;
mod guard;
mod read;
mod times;
mod write;

pub use read::read_project;
pub use write::{WriteProject, write_project};

/// The most tasks that a loss names; it counts all of them.
const NAMED: usize = 20;
/// The most levels of tasks below each other: the number of a task names each level above it.
const MOST_LEVELS: usize = 100;
/// The hours of a working day for which nobody stated any: those of the calendar "Standard".
const HOURS: [WorkInterval; 2] = [WorkInterval::new(480, 720), WorkInterval::new(780, 1020)];

/// How much is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExchangeLimits {
    /// The most bytes of the text.
    pub bytes: usize,
    /// The most tasks, and the most links, resources and assignments each.
    pub items: usize,
}

impl Default for ExchangeLimits {
    fn default() -> ExchangeLimits {
        ExchangeLimits {
            bytes: 67_108_864,
            items: 50_000,
        }
    }
}

/// Why a file cannot be read. No error holds text of the file (`RKA-060`).
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum ExchangeError {
    /// The text is not well-formed XML, or it uses what no file of Project has: a document type,
    /// deep nesting or elements with many attributes.
    #[error("the text is not readable XML at line {line}")]
    Xml {
        /// Where reading ended, counted from 1.
        line: usize,
    },
    /// The XML is something else than a project.
    #[error("the file holds no project")]
    NotAProject,
    /// The file is larger than the limits, or its tasks do not form a plan.
    #[error(transparent)]
    Model(#[from] ModelError),
}

/// What was read.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct ReadProject {
    /// The title of the project, or its name.
    pub name: String,
    /// The tasks with their links, resources and assignments. The identities are the numbers of
    /// Project (`UID`).
    pub plan: Plan,
    /// The calendar of the project.
    pub calendar: WorkCalendar,
    /// The first baseline, if a task has one.
    pub baseline: Option<Baseline>,
    /// What the plan does not hold.
    pub losses: Vec<Loss>,
}

/// Something that the other side does not know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loss {
    /// What it is.
    pub kind: LossKind,
    /// How often it occurs.
    pub count: usize,
    /// The first 20 items that it concerns, as the plan names them.
    pub items: Vec<Id>,
}

/// The kinds of [`Loss`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum LossKind {
    /// Read: a rule for the date of a task that a plan holds in part or not at all: "as late as
    /// possible", one without a date, or its time of day. The dates of the task are kept.
    Constraint,
    /// Read: the time of day of a deadline, or a deadline that is no date.
    Deadline,
    /// Read: costs.
    Cost,
    /// Read: notes.
    Notes,
    /// Read: a task that was switched off. It is left out.
    Inactive,
    /// Read: a task whose dates are missing in part, reversed or outside the calendar. It is not
    /// scheduled.
    Dates,
    /// Read: a milestone that takes time. It is an ordinary task.
    LongMilestone,
    /// Read: a link to a task that the file does not have, to another file, or that closes a
    /// circle. It is left out.
    Link,
    /// Read: a lag in working time. A working day became a whole day, other lags kept their
    /// minutes.
    WorkingLag,
    /// Read: a lag in percent or of more than ten years. It is zero.
    Lag,
    /// Read: material or cost instead of people. Such resources are left out.
    Material,
    /// Read: an assignment without a known task or resource, or of an amount that no plan holds.
    Assignment,
    /// Read: a repeated or invalid exception of a calendar, or more of them than are read. A resource
    /// whose calendar has too many follows the project.
    CalendarException,
    /// Read: baselines after the first.
    Baselines,
    /// Read and written: a task more than 100 levels deep. It stands on level 100.
    Depth,
    /// Written: hours were assumed, 08:00 to 12:00 and 13:00 to 17:00, because the calendar states
    /// none.
    AssumedHours,
    /// Written: a holiday or exception that the format cannot tell.
    WrittenException,
    /// Written: an amount of work, which reads back as a share of the capacity.
    WorkAmount,
    /// Written: parts of a second, which Project does not keep.
    Milliseconds,
    /// Written: a date outside the years 1984 to 2149, which Project does not open.
    Years,
    /// Read: pauses of a task that a plan cannot hold, such as more than 100. Written: a pause in
    /// which the project or a resource of the task does not work anyway, so that it does not come
    /// back.
    Pause,
}

/// Collects losses in the order of their kinds.
#[derive(Default)]
struct Losses(std::collections::BTreeMap<LossKind, (usize, Vec<Id>)>);

impl Losses {
    fn add(&mut self, kind: LossKind, item: Option<&Id>) {
        let (count, items) = self.0.entry(kind).or_default();
        *count += 1;
        if let Some(item) = item
            && items.len() < NAMED
        {
            items.push(item.clone());
        }
    }

    fn list(self) -> Vec<Loss> {
        let loss = |(kind, (count, items))| Loss { kind, count, items };
        self.0.into_iter().map(loss).collect()
    }
}
