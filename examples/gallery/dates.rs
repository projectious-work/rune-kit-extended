//! Dates and times as text.

use jiff::{Timestamp, tz::TimeZone};

/// One day in milliseconds.
pub const DAY_MS: i64 = 86_400_000;

/// 2026-01-01 as milliseconds since the Unix epoch.
pub const NEW_YEAR_MS: i64 = 1_767_225_600_000;

/// The UTC date of an instant as `YYYY-MM-DD` (`gantt_switch.date_format`); empty outside the
/// range of dates.
pub fn date(ms: i64) -> String {
    Timestamp::from_millisecond(ms).map_or_else(
        |_| String::new(),
        |t| TimeZone::UTC.to_datetime(t).date().to_string(),
    )
}
