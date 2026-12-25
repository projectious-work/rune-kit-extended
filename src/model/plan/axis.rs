//! The axis of the critical path: working time, with the rules for tasks told in whole days.

use crate::model::base::ModelError;
use crate::model::time::{DAY_MS, Weekday, WorkCalendar, WorkTime};

/// A work calendar as working time. Without stated hours every working day is 24 hours long, and
/// whole days are multiples of them; with hours, whole days are found by counting working days.
pub(super) struct Axis {
    time: WorkTime,
    hours: bool,
}

impl Axis {
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a calendar that works on no day of the week.
    pub(super) fn new(calendar: &WorkCalendar) -> Result<Axis, ModelError> {
        if !Weekday::ALL.iter().any(|&day| calendar.works_on(day)) {
            return Err(ModelError::InvalidDomain);
        }
        Ok(Axis {
            time: WorkTime::new(calendar),
            hours: calendar.has_hours(),
        })
    }

    /// Where a moment of wall-clock time stands on the axis of working time.
    pub(super) fn working(&self, wall_ms: i64) -> i64 {
        self.time.working(wall_ms)
    }

    pub(super) fn start_of(&self, at: i64) -> Result<i64, ModelError> {
        self.time.start_of(at)
    }

    pub(super) fn finish_of(&self, at: i64) -> Result<i64, ModelError> {
        self.time.finish_of(at)
    }

    /// The start of the working day that holds `at`. A position beyond the calendar, as that of
    /// a gate which waits for nothing, stays as it is.
    pub(super) fn day_down(&self, at: i64) -> i64 {
        if !self.hours {
            return at.div_euclid(DAY_MS) * DAY_MS;
        }
        let count = self.time.days_before(at);
        count
            .and_then(|count| self.time.position_of_day(count))
            .unwrap_or(at)
    }

    /// `at`, or the start of the next working day where it is within one.
    pub(super) fn day_up(&self, at: i64) -> i64 {
        if !self.hours {
            return self.day_down(at.saturating_add(DAY_MS - 1));
        }
        let down = self.day_down(at);
        if down == at {
            at
        } else {
            self.days_on(down, 1)
        }
    }

    /// The position `days` working days after `at`, which keeps its place within its day.
    pub(super) fn days_on(&self, at: i64, days: i64) -> i64 {
        if !self.hours {
            return at.saturating_add(days.saturating_mul(DAY_MS));
        }
        let moved = self.time.days_before(at).and_then(|count| {
            let start = self.time.position_of_day(count)?;
            let to = self.time.position_of_day(count.saturating_add(days))?;
            Ok(to + (at - start))
        });
        // Far beyond the calendar, so that the result is refused as such.
        moved.unwrap_or_else(|_| at.saturating_add(days.saturating_mul(DAY_MS)))
    }

    /// How many working days lie from the position `from` to `to`, both at the start of a day.
    pub(super) fn days_between(&self, from: i64, to: i64) -> i64 {
        if !self.hours {
            return (to - from).div_euclid(DAY_MS);
        }
        let count = |at| self.time.days_before(at).unwrap_or(0);
        count(to) - count(from)
    }

    /// The wall-clock days of a task of days: midnight of its first working day and the midnight
    /// that ends its last one.
    pub(super) fn day_span(&self, [start, finish]: [i64; 2]) -> Result<[i64; 2], ModelError> {
        let first = self.time.day_of(self.time.days_before(start)?)?;
        if finish <= start {
            return Ok([first * DAY_MS; 2]);
        }
        // The last day is the one before the count of the finish.
        let count = self.time.days_before(finish)?;
        let last = self.time.day_of(count - 1)?;
        Ok([first * DAY_MS, (last + 1) * DAY_MS])
    }
}
