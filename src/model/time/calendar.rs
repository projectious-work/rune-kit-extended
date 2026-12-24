//! Work calendars and the calendar units of a time axis.

use std::collections::BTreeSet;

use super::Date;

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

/// Which days are worked: days of the week, without the holidays (`GNT-010`). The default works
/// from Monday to Friday.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkCalendar {
    working: [bool; 7],
    holidays: BTreeSet<Date>,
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
        }
    }

    /// The same calendar with one more day off.
    #[must_use]
    pub fn holiday(mut self, date: Date) -> WorkCalendar {
        self.holidays.insert(date);
        self
    }

    /// Whether the date is a working day.
    pub fn is_working(&self, date: Date) -> bool {
        self.working[date.weekday() as usize] && !self.holidays.contains(&date)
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
        days / 7 * per_week + rest.count() as i64 - holidays.count() as i64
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
