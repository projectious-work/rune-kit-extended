//! Module `model.time`: dates and instants.
//!
//! Intervals come with the features that use them.

use std::fmt;

mod calendar;
mod worktime;
mod zone;

pub use calendar::{Unit, Weekday, WorkCalendar, WorkInterval, ticks, ticks_from};
pub use worktime::WorkTime;
pub use zone::{DAY_MS, Zone};

/// A calendar date without a time zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date(jiff::civil::Date);

impl Date {
    /// The date, or `None` when the calendar does not have it.
    pub fn new(year: i16, month: i8, day: i8) -> Option<Date> {
        jiff::civil::Date::new(year, month, day).ok().map(Date)
    }

    /// Reads `YYYY-MM-DD`, and nothing else.
    pub fn parse(text: &str) -> Option<Date> {
        let digits = |b: &[u8]| b.iter().all(u8::is_ascii_digit);
        let b = text.as_bytes();
        let shape = b.len() == 10 && b[4] == b'-' && b[7] == b'-';
        if !(shape && digits(&b[..4]) && digits(&b[5..7]) && digits(&b[8..])) {
            return None;
        }
        text.parse().ok().map(Date)
    }

    /// The year.
    pub fn year(self) -> i16 {
        self.0.year()
    }

    /// The month, 1 to 12.
    pub fn month(self) -> i8 {
        self.0.month()
    }

    /// The day of the month, from 1.
    pub fn day(self) -> i8 {
        self.0.day()
    }

    /// The day of the week.
    pub fn weekday(self) -> Weekday {
        Weekday::ALL[usize::from(self.0.weekday().to_monday_zero_offset().unsigned_abs())]
    }

    /// Days since 1970-01-01, negative before it.
    pub fn day_number(self) -> i64 {
        let start = jiff::civil::Date::constant(1970, 1, 1);
        // Both are midnight, so their difference is a whole number of days.
        start.duration_until(self.0).as_secs() / 86_400
    }

    /// The date of a day number, or `None` outside the years that the calendar covers.
    pub fn from_day_number(day: i64) -> Option<Date> {
        let start = jiff::civil::Date::constant(1970, 1, 1);
        let span = jiff::SignedDuration::from_secs(day.checked_mul(86_400)?);
        start.checked_add(span).ok().map(Date)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// A point in time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant(jiff::Timestamp);

impl Instant {
    /// The start of 1970 in coordinated universal time.
    pub const EPOCH: Instant = Instant(jiff::Timestamp::UNIX_EPOCH);

    /// The point `millis` milliseconds after the start of 1970 in UTC, or `None` outside the years
    /// that the calendar covers.
    pub fn from_millis(millis: i64) -> Option<Instant> {
        jiff::Timestamp::from_millisecond(millis).ok().map(Instant)
    }

    /// Reads RFC 3339 text with an offset, such as `2026-12-23T10:00:00Z`.
    pub fn parse(text: &str) -> Option<Instant> {
        text.parse().ok().map(Instant)
    }

    /// Milliseconds since the start of 1970 in UTC.
    pub fn millis(self) -> i64 {
        self.0.as_millisecond()
    }
}

impl fmt::Display for Instant {
    /// RFC 3339 in UTC with `Z`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use crate::model::time::{Date, Instant};

    #[test]
    fn dates_and_instants_read_and_write_their_iso_form() {
        let date = Date::new(2026, 2, 3).unwrap();
        assert_eq!(date.to_string(), "2026-02-03");
        assert_eq!(Date::parse("2026-02-03"), Some(date));
        for bad in [
            "2026-2-3",
            "2026-02-30",
            "20260203",
            "2026-02-03T00:00",
            "",
            "éééééé",
        ] {
            assert_eq!(Date::parse(bad), None, "{bad}");
        }
        assert_eq!(Date::new(2026, 13, 1), None);
        let instant = Instant::parse("2026-12-23T12:00:00+02:00").unwrap();
        assert_eq!(instant.to_string(), "2026-12-23T10:00:00Z");
        assert_eq!(
            Instant::from_millis(0).unwrap().to_string(),
            "1970-01-01T00:00:00Z"
        );
        assert_eq!(Instant::from_millis(i64::MAX), None);
    }
}
