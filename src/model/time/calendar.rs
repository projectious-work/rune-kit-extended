//! Work calendars and the calendar units of a time axis.

use std::collections::{BTreeMap, BTreeSet};

use super::{Date, Instant, WorkTime, Zone};
use crate::model::base::ModelError;

/// The minutes of a day of wall-clock time.
const DAY_MINUTES: u16 = 24 * 60;
const MINUTE_MS: i64 = 60_000;
/// A working day without stated hours.
const WHOLE_DAY: [WorkInterval; 1] = [WorkInterval {
    start: 0,
    end: DAY_MINUTES,
}];

/// A day of the week.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weekday {
    /// Monday.
    Monday,
    /// Tuesday.
    Tuesday,
    /// Wednesday.
    Wednesday,
    /// Thursday.
    Thursday,
    /// Friday.
    Friday,
    /// Saturday.
    Saturday,
    /// Sunday.
    Sunday,
}

impl Weekday {
    /// All days from Monday on.
    pub const ALL: [Weekday; 7] = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
    ];
}

/// A time of work within one day, in minutes of wall-clock time after midnight; the end is
/// excluded and may be 1,440, the midnight that ends the day. A shift over midnight is one
/// interval on each of its two days.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkInterval {
    /// The first minute.
    pub start: u16,
    /// The minute after the last one.
    pub end: u16,
}

impl WorkInterval {
    /// From minute `start` up to and without minute `end`; [`WorkCalendar`] checks them.
    pub const fn new(start: u16, end: u16) -> WorkInterval {
        WorkInterval { start, end }
    }

    /// How long it is.
    pub fn minutes(self) -> u32 {
        u32::from(self.end.saturating_sub(self.start))
    }
}

/// Which days are worked: days of the week, without the holidays (`GNT-010`). The default works
/// from Monday to Friday.
///
/// It may state the hours of work (`RKE-064`): intervals for days of the week and exceptions for
/// single dates, in the wall-clock time of the plan's zone. A working day without stated hours is
/// worked for the whole day. A change of the clock therefore adds and removes no working time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkCalendar {
    working: [bool; 7],
    holidays: BTreeSet<Date>,
    week_hours: [Option<Vec<WorkInterval>>; 7],
    /// The hours of single dates; an empty list is a day off.
    exceptions: BTreeMap<Date, Vec<WorkInterval>>,
}

/// The intervals in order, if each is within the day and no two overlap or touch.
fn ordered(intervals: &[WorkInterval]) -> Result<Vec<WorkInterval>, ModelError> {
    let outside = |i: &WorkInterval| i.start >= i.end || i.end > DAY_MINUTES;
    if let Some(index) = intervals.iter().position(outside) {
        return Err(ModelError::InvalidInterval { index });
    }
    let mut by_start: Vec<(WorkInterval, usize)> = intervals.iter().copied().zip(0..).collect();
    by_start.sort_unstable();
    for pair in by_start.windows(2) {
        if pair[0].0.end >= pair[1].0.start {
            return Err(ModelError::InvalidInterval { index: pair[1].1 });
        }
    }
    Ok(by_start.into_iter().map(|(interval, _)| interval).collect())
}

impl Default for WorkCalendar {
    fn default() -> WorkCalendar {
        WorkCalendar::new(&Weekday::ALL[..5])
    }
}

impl WorkCalendar {
    /// A calendar that works on these days of the week.
    pub fn new(working: &[Weekday]) -> WorkCalendar {
        WorkCalendar {
            working: Weekday::ALL.map(|day| working.contains(&day)),
            holidays: BTreeSet::new(),
            week_hours: Default::default(),
            exceptions: BTreeMap::new(),
        }
    }

    /// The same calendar with these hours on every day of the week. Which days are worked does
    /// not change.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidInterval`] with the position of an interval that is empty, ends
    /// after midnight, or overlaps or touches another one; 0 for no interval at all.
    pub fn hours(mut self, intervals: &[WorkInterval]) -> Result<WorkCalendar, ModelError> {
        for day in Weekday::ALL {
            self = self.hours_on(day, intervals)?;
        }
        Ok(self)
    }

    /// The same calendar with these hours on one day of the week. It has no effect on a day of
    /// the week that is not worked.
    ///
    /// # Errors
    ///
    /// As [`WorkCalendar::hours`].
    pub fn hours_on(
        mut self,
        day: Weekday,
        intervals: &[WorkInterval],
    ) -> Result<WorkCalendar, ModelError> {
        if intervals.is_empty() {
            return Err(ModelError::InvalidInterval { index: 0 });
        }
        self.week_hours[day as usize] = Some(ordered(intervals)?);
        Ok(self)
    }

    /// The same calendar with these hours on one date, whatever its day of the week and the
    /// holidays say: no interval is a day off, any interval makes it a working day. A later
    /// exception for the same date replaces the earlier one.
    ///
    /// # Errors
    ///
    /// As [`WorkCalendar::hours`], but no interval is allowed.
    pub fn exception(
        mut self,
        date: Date,
        intervals: &[WorkInterval],
    ) -> Result<WorkCalendar, ModelError> {
        self.exceptions.insert(date, ordered(intervals)?);
        Ok(self)
    }

    /// The dates with hours of their own, in order; none means a day off.
    pub fn exceptions(&self) -> impl Iterator<Item = (Date, &[WorkInterval])> + '_ {
        self.exceptions.iter().map(|(&d, i)| (d, i.as_slice()))
    }

    /// Whether some day has stated hours, so that working time is not whole days.
    pub fn has_hours(&self) -> bool {
        self.week_hours.iter().any(Option::is_some)
            || self.exceptions.values().any(|i| !i.is_empty())
    }

    /// The hours of a day of the week, apart from holidays and exceptions; the whole day where
    /// none are stated, nothing where it is not worked.
    pub fn intervals_of(&self, day: Weekday) -> &[WorkInterval] {
        if !self.works_on(day) {
            return &[];
        }
        self.week_hours[day as usize]
            .as_deref()
            .unwrap_or(&WHOLE_DAY)
    }

    /// The times of work of a date, in order; nothing on a day off.
    pub fn intervals_on(&self, date: Date) -> &[WorkInterval] {
        match self.exceptions.get(&date) {
            Some(intervals) => intervals,
            None if self.holidays.contains(&date) => &[],
            None => self.intervals_of(date.weekday()),
        }
    }

    /// The minutes of work that the calendar states for a date: `None` for a working day whose
    /// hours it does not state, 0 for a day off.
    pub fn stated_minutes(&self, date: Date) -> Option<u32> {
        let stated = self.exceptions.contains_key(&date)
            || self.week_hours[date.weekday() as usize].is_some();
        if !stated && self.is_working(date) {
            return None;
        }
        Some(self.minutes_on(date))
    }

    /// The capacity of a date: its minutes of wall-clock working time.
    pub fn minutes_on(&self, date: Date) -> u32 {
        self.intervals_on(date).iter().map(|i| i.minutes()).sum()
    }

    /// The minutes of work from `from` to `to`, on the wall clock of `zone`; negative where `to`
    /// is before `from`, and 0 between the two passes of a repeated hour. Parts of a minute are
    /// left out. Its time grows with the holidays and exceptions; keep a result, not the call,
    /// where there are very many of both.
    pub fn working_minutes(&self, zone: &Zone, from: Instant, to: Instant) -> i64 {
        let time = WorkTime::new(self);
        let [a, b] = [from, to].map(|at| time.working(zone.wall_millis(at)));
        let apart = if to >= from {
            (b - a).max(0)
        } else {
            (b - a).min(0)
        };
        apart / MINUTE_MS
    }

    /// The instant at which `minutes` of work from `from` on are done; with negative `minutes`,
    /// the one from which that much work leads to `from`. Work that fills an interval ends at its
    /// end, not at the start of the next one. A wall-clock result that the clock skips gives the
    /// instant after the gap, one that occurs twice the earlier one, but never an instant on the
    /// wrong side of `from`.
    ///
    /// # Errors
    ///
    /// [`ModelError::Overflow`] where the calendar has no such time, also because it never works.
    pub fn add_working_minutes(
        &self,
        zone: &Zone,
        from: Instant,
        minutes: i64,
    ) -> Result<Instant, ModelError> {
        if minutes == 0 {
            return Ok(from);
        }
        let time = WorkTime::new(self);
        let by = minutes.checked_mul(MINUTE_MS).ok_or(ModelError::Overflow)?;
        let at = time.working(zone.wall_millis(from)).checked_add(by);
        let at = at.ok_or(ModelError::Overflow)?;
        let wall = if minutes > 0 {
            time.finish_of(at)?
        } else {
            time.start_of(at)?
        };
        let found = zone.instant_of_wall(wall).ok_or(ModelError::Overflow)?;
        Ok(if minutes > 0 {
            found.max(from)
        } else {
            found.min(from)
        })
    }

    /// The same calendar with one more day off.
    #[must_use]
    pub fn holiday(mut self, date: Date) -> WorkCalendar {
        self.holidays.insert(date);
        self
    }

    /// Whether the date is a working day.
    pub fn is_working(&self, date: Date) -> bool {
        match self.exceptions.get(&date) {
            Some(intervals) => !intervals.is_empty(),
            None => self.usual(date),
        }
    }

    /// Whether the date is a working day apart from exceptions.
    fn usual(&self, date: Date) -> bool {
        self.working[date.weekday() as usize] && !self.holidays.contains(&date)
    }

    /// The minutes of a day of the week apart from holidays and exceptions, `otherwise` where its
    /// hours are not stated.
    #[cfg(feature = "planning-base")]
    pub(crate) fn usual_minutes(&self, day: Weekday, otherwise: u32) -> u32 {
        match &self.week_hours[day as usize] {
            _ if !self.works_on(day) => 0,
            Some(hours) => hours.iter().map(|i| i.minutes()).sum(),
            None => otherwise,
        }
    }

    /// The dates from `from` to `to`, both included, that may differ from their day of the week, in
    /// no order.
    #[cfg(feature = "planning-base")]
    pub(crate) fn special(&self, from: Date, to: Date) -> impl Iterator<Item = Date> + '_ {
        let holidays = self.holidays.range(from..=to).copied();
        let plain = holidays.filter(|date| !self.exceptions.contains_key(date));
        plain.chain(self.exceptions.range(from..=to).map(|(&date, _)| date))
    }

    /// Whether this day of the week is worked, apart from holidays.
    pub fn works_on(&self, day: Weekday) -> bool {
        self.working[day as usize]
    }

    /// The days off beside those of the week, in order.
    pub fn holidays(&self) -> impl Iterator<Item = Date> + '_ {
        self.holidays.iter().copied()
    }

    /// How many working days there are from `from` up to and without `to`, counted without
    /// walking over them.
    pub fn working_days(&self, from: Date, to: Date) -> i64 {
        let days = to.day_number() - from.day_number();
        if days <= 0 {
            return 0;
        }
        let per_week: i64 = self.working.iter().map(|&w| i64::from(w)).sum();
        let first = from.weekday() as usize;
        let rest = (0..(days % 7) as usize).filter(|i| self.working[(first + i) % 7]);
        let holidays = self
            .holidays
            .range(from..to)
            .filter(|d| self.working[d.weekday() as usize]);
        let changed: i64 = self
            .exceptions
            .range(from..to)
            .map(|(&date, i)| i64::from(!i.is_empty()) - i64::from(self.usual(date)))
            .sum();
        days / 7 * per_week + rest.count() as i64 - holidays.count() as i64 + changed
    }
}

/// A unit of the calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    /// One day.
    Day,
    /// Seven days from Monday.
    Week,
    /// A month.
    Month,
    /// Three months from January, April, July or October.
    Quarter,
    /// A year.
    Year,
}

impl Unit {
    /// The first day of the unit that holds `date`.
    fn start(self, date: Date) -> Option<Date> {
        let month_start = |month| Date::new(date.year(), month, 1);
        match self {
            Unit::Day => Some(date),
            Unit::Week => Date::from_day_number(date.day_number() - date.weekday() as i64),
            Unit::Month => month_start(date.month()),
            Unit::Quarter => month_start((date.month() - 1) / 3 * 3 + 1),
            Unit::Year => month_start(1),
        }
    }

    /// The start of the unit after the one that starts at `start`.
    fn next(self, start: Date) -> Option<Date> {
        let by_months = |months: i8| {
            let month = start.month() - 1 + months;
            Date::new(start.year() + i16::from(month / 12), month % 12 + 1, 1)
        };
        match self {
            Unit::Day => Date::from_day_number(start.day_number() + 1),
            Unit::Week => Date::from_day_number(start.day_number() + 7),
            Unit::Month => by_months(1),
            Unit::Quarter => by_months(3),
            Unit::Year => by_months(12),
        }
    }
}

/// The first days of the units from the one that holds `from` to the last one that starts before
/// `to`.
pub fn ticks(unit: Unit, from: Date, to: Date) -> Vec<Date> {
    std::iter::successors(unit.start(from), |&day| unit.next(day))
        .take_while(|&day| day < to)
        .collect()
}

/// [`ticks`], with weeks that start on the weekday `first_day` (0 is Monday). Other units are
/// those of `ticks`.
pub fn ticks_from(unit: Unit, from: Date, to: Date, first_day: u8) -> Vec<Date> {
    let shift = match unit {
        Unit::Week => i64::from(first_day % 7),
        _ => 0,
    };
    let moved = |date: Date, by: i64| Date::from_day_number(date.day_number() + by);
    // Weeks from another day are the weeks from Monday of dates moved back by that many days.
    let Some((from, to)) = moved(from, -shift).zip(moved(to, -shift)) else {
        return Vec::new();
    };
    let starts = ticks(unit, from, to).into_iter();
    starts.filter_map(|date| moved(date, shift)).collect()
}

#[cfg(test)]
mod tests {
    use super::{Unit, Weekday, WorkCalendar, ticks};
    use crate::model::base::ModelError;
    use crate::model::time::{DAY_MS, Date, Instant, Zone};

    fn date(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    fn texts(unit: Unit, from: &str, to: &str) -> Vec<String> {
        let all = ticks(unit, date(from), date(to));
        all.iter().map(Date::to_string).collect()
    }

    #[test]
    fn gnt_units_start_at_their_first_day_across_years_and_leap_days() {
        assert_eq!(date("2026-12-23").weekday(), Weekday::Wednesday);
        assert_eq!(date("1970-01-01").day_number(), 0);
        assert_eq!(date("1969-12-31").day_number(), -1);
        assert_eq!(
            Date::from_day_number(date("2028-02-29").day_number()),
            Some(date("2028-02-29"))
        );
        assert_eq!(
            texts(Unit::Day, "2028-02-28", "2028-03-02"),
            ["2028-02-28", "2028-02-29", "2028-03-01"]
        );
        assert_eq!(
            texts(Unit::Week, "2026-12-31", "2027-01-12"),
            ["2026-12-28", "2027-01-04", "2027-01-11"]
        );
        assert_eq!(
            texts(Unit::Month, "2026-11-30", "2027-02-01"),
            ["2026-11-01", "2026-12-01", "2027-01-01"]
        );
        assert_eq!(
            texts(Unit::Quarter, "2026-08-15", "2027-01-02"),
            ["2026-07-01", "2026-10-01", "2027-01-01"]
        );
        assert_eq!(
            texts(Unit::Year, "2026-08-15", "2027-01-02"),
            ["2026-01-01", "2027-01-01"]
        );
        assert_eq!(Date::from_day_number(i64::MAX), None);
    }

    #[test]
    fn gnt010_a_calendar_knows_working_days_and_holidays() {
        let calendar = WorkCalendar::default().holiday(date("2026-12-25"));
        let worked = ["2026-12-24", "2026-12-25", "2026-12-26", "2026-12-28"]
            .map(|d| calendar.is_working(date(d)));
        assert_eq!(worked, [true, false, false, true]);
    }

    #[test]
    fn gnt009_an_instant_is_placed_by_the_wall_clock_of_the_zone() {
        let berlin = Zone::new("Europe/Berlin").unwrap();
        assert_eq!(Zone::new("Mars/Olympus"), Err(ModelError::UnknownZone));
        let wall = |text| berlin.wall_millis(Instant::parse(text).unwrap());
        let midnight = date("2026-03-29").day_number() * DAY_MS;
        // The clock jumps from 02:00 to 03:00 on that night.
        assert_eq!(wall("2026-03-28T23:00:00Z"), midnight);
        assert_eq!(wall("2026-03-29T01:00:00Z"), midnight + 3 * 3_600_000);
        assert_eq!(wall("2026-03-29T22:00:00Z"), midnight + DAY_MS);
    }
}
