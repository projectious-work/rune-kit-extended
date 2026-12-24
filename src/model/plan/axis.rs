//! Working time as one unbroken axis: the milliseconds of the working days, without the others.

use crate::model::base::ModelError;
use crate::model::time::{DAY_MS, Date, Weekday, WorkCalendar};

/// 1969-12-29, the Monday before day 0.
const MONDAY: i64 = -3;

/// A work calendar as a count of working days. Every working day is 24 hours long; a day that is
/// not worked takes no room, so a moment in it stands where the next working day starts.
pub(super) struct Axis<'a> {
    calendar: &'a WorkCalendar,
    /// Which weekdays are worked, from Monday, and how many of them come before each.
    week: [bool; 7],
    before_in_week: [i64; 8],
    /// The holidays that fall on a worked weekday, as day numbers, in order.
    holidays: Vec<i64>,
}

impl<'a> Axis<'a> {
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a calendar that never works.
    pub(super) fn new(calendar: &'a WorkCalendar) -> Result<Axis<'a>, ModelError> {
        let week = Weekday::ALL.map(|day| calendar.works_on(day));
        let mut before_in_week = [0; 8];
        for (at, &worked) in week.iter().enumerate() {
            before_in_week[at + 1] = before_in_week[at] + i64::from(worked);
        }
        if before_in_week[7] == 0 {
            return Err(ModelError::InvalidDomain);
        }
        let holidays = calendar
            .holidays()
            .filter(|date| week[date.weekday() as usize])
            .map(Date::day_number)
            .collect();
        Ok(Axis {
            calendar,
            week,
            before_in_week,
            holidays,
        })
    }

    /// How many days of the worked weekdays lie from `MONDAY` to `day`, holidays included.
    fn weekdays_before(&self, day: i64) -> i64 {
        let since = day - MONDAY;
        let (weeks, rest) = (since.div_euclid(7), since.rem_euclid(7));
        weeks * self.before_in_week[7] + self.before_in_week[rest as usize]
    }

    /// Where a moment of wall-clock time stands on the axis of working time.
    pub(super) fn working(&self, wall_ms: i64) -> i64 {
        let (day, rest) = (wall_ms.div_euclid(DAY_MS), wall_ms.rem_euclid(DAY_MS));
        let off = self.holidays.partition_point(|&h| h < day);
        let days = self.weekdays_before(day) - off as i64;
        let worked = Date::from_day_number(day).is_some_and(|d| self.calendar.is_working(d));
        days.saturating_mul(DAY_MS) + if worked { rest } else { 0 }
    }

    /// The day number of the working day with this count.
    fn day(&self, count: i64) -> Result<i64, ModelError> {
        // Before the holiday at `i` there are `weekdays_before - i` working days, which never
        // falls with `i`, so the holidays before the wanted day are found by halving.
        let (mut low, mut high) = (0, self.holidays.len());
        while low < high {
            let middle = usize::midpoint(low, high);
            if self.weekdays_before(self.holidays[middle]) - middle as i64 <= count {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        let index = count.saturating_add(low as i64);
        let weeks = index.div_euclid(self.before_in_week[7]);
        let mut rest = index.rem_euclid(self.before_in_week[7]);
        let weekday = self.week.iter().position(|&worked| {
            let found = worked && rest == 0;
            rest -= i64::from(worked);
            found
        });
        let weekday = weekday.ok_or(ModelError::Overflow)? as i64;
        let day = weeks
            .checked_mul(7)
            .and_then(|days| days.checked_add(MONDAY + weekday))
            .ok_or(ModelError::Overflow)?;
        Date::from_day_number(day)
            .map(|_| day)
            .ok_or(ModelError::Overflow)
    }

    /// The wall-clock time at which work that begins at `at` begins.
    pub(super) fn start_of(&self, at: i64) -> Result<i64, ModelError> {
        let day = self.day(at.div_euclid(DAY_MS))?;
        Ok(day * DAY_MS + at.rem_euclid(DAY_MS))
    }

    /// The wall-clock time at which work that ends at `at` ends: the excluded end of the last
    /// working day, not the start of the next one.
    pub(super) fn finish_of(&self, at: i64) -> Result<i64, ModelError> {
        if at.rem_euclid(DAY_MS) == 0 {
            let day = self.day(at.div_euclid(DAY_MS) - 1)?;
            return Ok((day + 1) * DAY_MS);
        }
        self.start_of(at)
    }
}
