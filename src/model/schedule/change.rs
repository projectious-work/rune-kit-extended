//! What a user asks for in a schedule.

use super::{OccurrenceId, When};
use crate::model::base::Id;

/// Another time or another resource for one time of an appointment, with the old values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduleChange {
    /// Which one.
    pub occurrence: OccurrenceId,
    /// When it was.
    pub before: When,
    /// When it is meant to be.
    pub after: When,
    /// The resource that it leaves; `None` where the resources stay.
    pub from: Option<Id>,
    /// The resource that it goes to instead.
    pub to: Option<Id>,
}

impl ScheduleChange {
    /// The change that takes this one back.
    #[must_use]
    pub fn inverse(&self) -> ScheduleChange {
        ScheduleChange {
            occurrence: self.occurrence.clone(),
            before: self.after,
            after: self.before,
            from: self.to.clone(),
            to: self.from.clone(),
        }
    }
}
