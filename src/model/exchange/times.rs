//! Dates and times as Project writes them, and the two ends of a working day.

use super::HOURS;
use crate::model::time::{DAY_MS, Date, WorkCalendar};

const MINUTE_MS: i64 = 60_000;

/// `2026-03-02T08:00:00` as wall-clock milliseconds since 1970-01-01.
pub(super) fn read_time(text: &str) -> Option<i64> {
    let (date, time) = text
        .trim()
        .split_once('T')
        .unwrap_or((text.trim(), "0:0:0"));
    Some(Date::parse(date)?.day_number() * DAY_MS + read_clock(time)?)
}

/// `08:00:00` as milliseconds after midnight.
pub(super) fn read_clock(text: &str) -> Option<i64> {
    // A time zone or parts of a second may follow.
    let clean = text.trim().split(['.', 'Z', '+', '-']).next()?;
    let mut parts = clean.split(':').map(|p| p.parse::<u8>().ok());
    let (h, m, s) = (
        parts.next()??,
        parts.next()??,
        parts.next().unwrap_or(Some(0))?,
    );
    let known = h < 24 && m < 60 && s < 60 && parts.next().is_none();
    known.then(|| (i64::from(h) * 3600 + i64::from(m) * 60 + i64::from(s)) * 1000)
}

pub(super) fn write_time(wall: i64) -> String {
    let (day, rest) = (wall.div_euclid(DAY_MS), wall.rem_euclid(DAY_MS) / 1000);
    let date = Date::from_day_number(day).map_or_else(String::new, |d| d.to_string());
    format!("{date}T{}", clock(rest / 60, rest % 60))
}

/// Minutes and seconds after midnight; midnight at the end of a day is that at its start.
pub(super) fn clock(minutes: i64, seconds: i64) -> String {
    format!("{:02}:{:02}:{seconds:02}", minutes / 60 % 24, minutes % 60)
}

/// The first and the last working minute of a day, in milliseconds after midnight.
pub(super) fn ends_of(calendar: &WorkCalendar, day: i64) -> [i64; 2] {
    let own = Date::from_day_number(day)
        .filter(|date| calendar.is_working(*date))
        .map(|date| calendar.intervals_on(date));
    let own = own.filter(|intervals| !intervals.is_empty());
    let intervals = own.unwrap_or(&HOURS);
    let first = intervals.first().map_or(0, |i| i64::from(i.start));
    let last = intervals.last().map_or(0, |i| i64::from(i.end));
    [first * MINUTE_MS, last * MINUTE_MS]
}

/// Whether a time is the start of a day, or its first working minute.
pub(super) fn starts_day(calendar: &WorkCalendar, wall: i64) -> bool {
    let (day, rest) = (wall.div_euclid(DAY_MS), wall.rem_euclid(DAY_MS));
    rest == 0 || rest == ends_of(calendar, day)[0]
}

/// The day after the one that ends at this time: with its last working minute or at midnight.
pub(super) fn after_day(calendar: &WorkCalendar, wall: i64) -> Option<i64> {
    let (day, rest) = (wall.div_euclid(DAY_MS), wall.rem_euclid(DAY_MS));
    if rest == 0 {
        Some(day)
    } else {
        (rest == ends_of(calendar, day)[1]).then_some(day + 1)
    }
}

/// The last day of a time by which something is over, and whether that is all the time says. A
/// midnight belongs to the day that it begins, for which other programs write it, unless the day
/// before is worked on until then.
pub(super) fn last_day(calendar: &WorkCalendar, wall: i64) -> (i64, bool) {
    let day = wall.div_euclid(DAY_MS);
    if wall.rem_euclid(DAY_MS) == 0 {
        let late = ends_of(calendar, day - 1)[1] == DAY_MS;
        return (day - i64::from(late), true);
    }
    let whole = starts_day(calendar, wall) || after_day(calendar, wall).is_some();
    (day, whole)
}

/// The day at which a time stands that is the end of one day of work or the start of another.
pub(super) fn border(calendar: &WorkCalendar, wall: i64) -> Option<i64> {
    if starts_day(calendar, wall) {
        return Some(wall.div_euclid(DAY_MS));
    }
    after_day(calendar, wall)
}
