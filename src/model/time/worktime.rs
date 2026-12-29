//! Working time as one unbroken axis: the milliseconds that a [`WorkCalendar`] works, without the
//! others, and the working days as a count. Both are exact and found without walking over days.

use std::collections::BTreeMap;

use super::{DAY_MS, Date, Weekday, WorkCalendar, WorkInterval};
use crate::model::base::ModelError;

/// 1969-12-29, the Monday before day 0.
const MONDAY: i64 = -3;
const MINUTE_MS: i64 = 60_000;

/// An amount for each day that repeats with the week, apart from single days, summed up to any
/// day.
#[derive(Clone, Debug, Default)]
struct Tally {
    /// The sum before each day of the week, from Monday, and of the whole week.
    before_in_week: [i64; 8],
    /// Days that differ from their weekday, in order.
    days: Vec<i64>,
    /// How much all of those before the one at `i` differ.
    extra: Vec<i64>,
}

impl Tally {
    fn new(week: [i64; 7], special: impl Iterator<Item = (i64, i64)>) -> Tally {
        let mut tally = Tally {
            extra: vec![0],
            ..Tally::default()
        };
        for (at, amount) in week.into_iter().enumerate() {
            tally.before_in_week[at + 1] = tally.before_in_week[at] + amount;
        }
        let mut sum = 0;
        for (day, amount) in special {
            let weekday = (day - MONDAY).rem_euclid(7) as usize;
            sum += amount - week[weekday];
            tally.days.push(day);
            tally.extra.push(sum);
        }
        tally
    }

    /// The sum of all days from `MONDAY` up to and without `day`.
    fn before(&self, day: i64) -> i64 {
        let since = day - MONDAY;
        let (weeks, rest) = (since.div_euclid(7), since.rem_euclid(7));
        let special = self.days.partition_point(|&d| d < day);
        weeks * self.before_in_week[7] + self.before_in_week[rest as usize] + self.extra[special]
    }

    /// The last day before which the sum is at most `sum`: the day that holds the unit after
    /// `sum` of them.
    fn day_at(&self, sum: i64) -> Result<i64, ModelError> {
        let [first, after] = day_bounds();
        if sum < self.before(first) || sum >= self.before(after) {
            return Err(ModelError::Overflow);
        }
        let (mut low, mut high) = (first, after);
        while high - low > 1 {
            let middle = low + (high - low) / 2;
            if self.before(middle) <= sum {
                low = middle;
            } else {
                high = middle;
            }
        }
        Ok(low)
    }
}

/// The first day that a date can name and the day after the last one.
fn day_bounds() -> [i64; 2] {
    let day = |year, month, day| Date::new(year, month, day).map(Date::day_number);
    let first = day(-9999, 1, 1).unwrap_or(0);
    let last = day(9999, 12, 31).unwrap_or(0);
    [first, last + 1]
}

fn length(intervals: &[WorkInterval]) -> i64 {
    intervals
        .iter()
        .map(|i| i64::from(i.minutes()))
        .sum::<i64>()
        * MINUTE_MS
}

/// The working time of one calendar. All times are wall-clock milliseconds since 1970-01-01 of
/// the plan's zone; positions are milliseconds of work since an arbitrary day, so only their
/// differences mean something.
#[derive(Clone, Debug)]
pub struct WorkTime {
    calendar: WorkCalendar,
    millis: Tally,
    days: Tally,
}

impl WorkTime {
    /// The axis of `calendar`. Its time and size grow with the holidays and exceptions.
    pub fn new(calendar: &WorkCalendar) -> WorkTime {
        let mut special: BTreeMap<i64, &[WorkInterval]> = BTreeMap::new();
        for date in calendar.holidays() {
            special.insert(date.day_number(), &[]);
        }
        for (date, intervals) in calendar.exceptions() {
            special.insert(date.day_number(), intervals);
        }
        let week = Weekday::ALL.map(|day| calendar.intervals_of(day));
        let millis = Tally::new(
            week.map(length),
            special.iter().map(|(&day, i)| (day, length(i))),
        );
        let one = |intervals: &[WorkInterval]| i64::from(!intervals.is_empty());
        let days = Tally::new(week.map(one), special.iter().map(|(&d, i)| (d, one(i))));
        WorkTime {
            calendar: calendar.clone(),
            millis,
            days,
        }
    }

    /// The calendar of this axis.
    pub fn calendar(&self) -> &WorkCalendar {
        &self.calendar
    }

    fn intervals(&self, day: i64) -> impl Iterator<Item = [i64; 2]> + '_ {
        let date = Date::from_day_number(day);
        let intervals = date.map_or(&[][..], |d| self.calendar.intervals_on(d));
        intervals
            .iter()
            .map(|i| [i.start, i.end].map(|m| i64::from(m) * MINUTE_MS))
    }

    /// The position of a wall-clock time: the work done before it. A time without work stands
    /// where the work before it ends.
    pub fn working(&self, wall_ms: i64) -> i64 {
        let (day, rest) = (wall_ms.div_euclid(DAY_MS), wall_ms.rem_euclid(DAY_MS));
        let within: i64 = self
            .intervals(day)
            .map(|[start, end]| (rest.min(end) - start).max(0))
            .sum();
        self.millis.before(day) + within
    }

    /// The wall-clock time `offset` of work into a day, at the end of an interval if `ends`.
    fn within(&self, day: i64, mut offset: i64, ends: bool) -> Result<i64, ModelError> {
        for [start, end] in self.intervals(day) {
            if offset < end - start || (ends && offset == end - start) {
                return Ok(day * DAY_MS + start + offset);
            }
            offset -= end - start;
        }
        Err(ModelError::Overflow)
    }

    /// The wall-clock time at which work that begins at the position `at` begins.
    ///
    /// # Errors
    ///
    /// [`ModelError::Overflow`] for a position beyond the calendar.
    pub fn start_of(&self, at: i64) -> Result<i64, ModelError> {
        let day = self.millis.day_at(at)?;
        self.within(day, at - self.millis.before(day), false)
    }

    /// The wall-clock time at which work that ends at the position `at` ends: the excluded end of
    /// the last interval, not the start of the next one.
    ///
    /// # Errors
    ///
    /// As [`WorkTime::start_of`].
    pub fn finish_of(&self, at: i64) -> Result<i64, ModelError> {
        let day = self.millis.day_at(at.saturating_sub(1))?;
        self.within(day, at - self.millis.before(day), true)
    }

    /// How many working days lie before the position `at`, a day that is begun not counted.
    ///
    /// # Errors
    ///
    /// As [`WorkTime::start_of`].
    pub fn days_before(&self, at: i64) -> Result<i64, ModelError> {
        Ok(self.days.before(self.millis.day_at(at)?))
    }

    /// The day number of the working day with this count, as [`WorkTime::days_before`] counts.
    ///
    /// # Errors
    ///
    /// As [`WorkTime::start_of`].
    pub fn day_of(&self, count: i64) -> Result<i64, ModelError> {
        self.days.day_at(count)
    }

    /// The position at which the working day with this count begins.
    ///
    /// # Errors
    ///
    /// As [`WorkTime::start_of`].
    pub fn position_of_day(&self, count: i64) -> Result<i64, ModelError> {
        Ok(self.millis.before(self.days.day_at(count)?))
    }
}

#[cfg(test)]
mod tests {
    use crate::model::base::ModelError;
    use crate::model::time::{
        DAY_MS, Date, Instant, Weekday, WorkCalendar, WorkInterval, WorkTime, Zone,
    };

    fn date(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    fn at(text: &str) -> Instant {
        Instant::parse(text).unwrap()
    }

    fn hm(from: u16, to: u16) -> WorkInterval {
        WorkInterval::new(from * 60, to * 60)
    }

    /// 08:00 to 12:00 and 13:00 to 17:00, Monday to Friday.
    fn office() -> WorkCalendar {
        WorkCalendar::default()
            .hours(&[hm(13, 17), hm(8, 12)])
            .unwrap()
    }

    #[test]
    fn cpa_hours_refuse_empty_overlapping_and_touching_intervals() {
        let bad = |intervals: &[WorkInterval], index| {
            let found = WorkCalendar::default().hours(intervals);
            assert_eq!(
                found,
                Err(ModelError::InvalidInterval { index }),
                "{intervals:?}"
            );
        };
        bad(&[], 0);
        bad(&[hm(9, 9)], 0);
        bad(&[hm(8, 12), WorkInterval::new(1_000, 1_441)], 1);
        bad(&[hm(8, 12), hm(11, 13)], 1);
        bad(&[hm(12, 17), hm(8, 12)], 0);
        assert!(WorkCalendar::default().hours(&[hm(0, 24)]).is_ok());
        let day_off = WorkCalendar::default().exception(date("2026-03-02"), &[]);
        assert_eq!(day_off.unwrap().minutes_on(date("2026-03-02")), 0);
    }

    #[test]
    fn cpa_capacity_of_a_day_follows_weekday_holiday_and_exception() {
        // 2 March 2026 is a Monday.
        let calendar = office()
            .hours_on(Weekday::Friday, &[hm(8, 12)])
            .unwrap()
            .holiday(date("2026-03-03"))
            .exception(date("2026-03-04"), &[hm(9, 10)])
            .unwrap()
            .exception(date("2026-03-07"), &[hm(10, 12)])
            .unwrap();
        let minutes: Vec<u32> = (2..9)
            .map(|d| calendar.minutes_on(date(&format!("2026-03-0{d}"))))
            .collect();
        assert_eq!(minutes, [480, 0, 60, 480, 240, 120, 0]);
        // Monday, Wednesday, Thursday, Friday and the worked Saturday.
        assert_eq!(
            calendar.working_days(date("2026-03-02"), date("2026-03-09")),
            5
        );
        assert!(calendar.has_hours());
        assert!(!WorkCalendar::default().has_hours());
        let plain = WorkCalendar::default();
        assert_eq!(plain.minutes_on(date("2026-03-02")), 1_440);
        assert_eq!(plain.stated_minutes(date("2026-03-02")), None);
        assert_eq!(plain.stated_minutes(date("2026-03-07")), Some(0));
    }

    #[test]
    fn cpa_minutes_between_and_after_instants_by_hand() {
        let calendar = office();
        let zone = Zone::utc();
        let friday = at("2026-03-06T16:00:00Z");
        let monday = at("2026-03-09T09:30:00Z");
        assert_eq!(calendar.working_minutes(&zone, friday, monday), 150);
        assert_eq!(calendar.working_minutes(&zone, monday, friday), -150);
        assert_eq!(calendar.add_working_minutes(&zone, friday, 150), Ok(monday));
        assert_eq!(
            calendar.add_working_minutes(&zone, monday, -150),
            Ok(friday)
        );
        // Work that fills an interval ends at its end, and leads back to the next start.
        let noon = at("2026-03-09T12:00:00Z");
        assert_eq!(calendar.add_working_minutes(&zone, monday, 150), Ok(noon));
        assert_eq!(calendar.add_working_minutes(&zone, noon, 0), Ok(noon));
        let afternoon = at("2026-03-09T13:00:00Z");
        assert_eq!(
            calendar.add_working_minutes(&zone, at("2026-03-09T14:00:00Z"), -60),
            Ok(afternoon)
        );
        let never = WorkCalendar::new(&[]);
        assert_eq!(
            never.add_working_minutes(&zone, noon, 1),
            Err(ModelError::Overflow)
        );
        assert_eq!(
            calendar.add_working_minutes(&zone, noon, i64::MAX),
            Err(ModelError::Overflow)
        );
    }

    #[test]
    fn cpa_a_change_of_the_clock_adds_and_removes_no_working_time() {
        let berlin = Zone::new("Europe/Berlin").unwrap();
        let night = WorkCalendar::new(&Weekday::ALL).hours(&[hm(0, 8)]).unwrap();
        // 29 March 2026: 02:00 is skipped. The wall clock still shows eight hours of work.
        let start = at("2026-03-28T23:00:00Z");
        let end = at("2026-03-29T06:00:00Z");
        assert_eq!(night.working_minutes(&berlin, start, end), 480);
        assert_eq!(night.minutes_on(date("2026-03-29")), 480);
        assert_eq!(night.add_working_minutes(&berlin, start, 480), Ok(end));
        // 02:30 does not exist: the instant after the gap.
        assert_eq!(
            night.add_working_minutes(&berlin, start, 150),
            Ok(at("2026-03-29T01:30:00Z"))
        );
        // 25 October 2026: 02:00 to 03:00 happens twice. The earlier pass is taken.
        let start = at("2026-10-24T22:00:00Z");
        assert_eq!(
            night.add_working_minutes(&berlin, start, 150),
            Ok(at("2026-10-25T00:30:00Z"))
        );
        // Within the second pass the result never goes back before the start.
        let second = at("2026-10-25T01:30:00Z");
        assert_eq!(night.add_working_minutes(&berlin, second, 10), Ok(second));
        let first = at("2026-10-25T00:30:00Z");
        assert_eq!(night.working_minutes(&berlin, first, second), 0);
    }

    struct Random(u64);

    impl Random {
        fn below(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % n
        }

        /// Up to three intervals on whole minutes, with gaps.
        fn intervals(&mut self) -> Vec<WorkInterval> {
            let mut out = Vec::new();
            let mut from = self.below(600) as u16;
            for _ in 0..=self.below(3) {
                let to = (from + 1 + self.below(400) as u16).min(1_440);
                if from >= to {
                    break;
                }
                out.push(WorkInterval::new(from, to));
                from = to + 1 + self.below(200) as u16;
            }
            out
        }

        fn calendar(&mut self, first: i64) -> WorkCalendar {
            let worked: Vec<Weekday> = Weekday::ALL
                .into_iter()
                .filter(|&d| d == Weekday::Monday || self.below(3) > 0)
                .collect();
            let mut calendar = WorkCalendar::new(&worked);
            for day in Weekday::ALL {
                if self.below(3) > 0 {
                    let hours = self.intervals();
                    calendar = calendar.hours_on(day, &hours).unwrap();
                }
            }
            for _ in 0..self.below(5) {
                let date = Date::from_day_number(first + self.below(20) as i64).unwrap();
                calendar = if self.below(2) == 0 {
                    calendar.holiday(date)
                } else {
                    let hours = if self.below(3) == 0 {
                        Vec::new()
                    } else {
                        self.intervals()
                    };
                    calendar.exception(date, &hours).unwrap()
                };
            }
            calendar
        }
    }

    /// Whether the minute that begins at `minute` of wall-clock time is worked.
    fn worked(calendar: &WorkCalendar, minute: i64) -> bool {
        let date = Date::from_day_number(minute.div_euclid(1_440)).unwrap();
        let of_day = minute.rem_euclid(1_440) as u16;
        let intervals = calendar.intervals_on(date);
        intervals
            .iter()
            .any(|i| i.start <= of_day && of_day < i.end)
    }

    #[test]
    fn cpa_the_axis_agrees_with_counting_minute_by_minute() {
        let mut random = Random(40);
        let first = date("2026-03-20").day_number();
        let zone = Zone::utc();
        let instant = |minute: i64| Instant::from_millis(minute * 60_000).unwrap();
        for round in 0..300 {
            let calendar = random.calendar(first);
            let time = WorkTime::new(&calendar);
            let from = first * 1_440 + random.below(20 * 1_440) as i64;
            let to = from + random.below(8 * 1_440) as i64;
            let counted = (from..to).filter(|&m| worked(&calendar, m)).count() as i64;
            let found = calendar.working_minutes(&zone, instant(from), instant(to));
            assert_eq!(found, counted, "round {round}: {calendar:?}");
            let days = |a: i64, b: i64| {
                (a..b)
                    .filter(|&d| calendar.is_working(Date::from_day_number(d).unwrap()))
                    .count() as i64
            };
            let [a, b] = [from, to].map(|m| m.div_euclid(1_440));
            let [a_date, b_date] = [a, b].map(|d| Date::from_day_number(d).unwrap());
            assert_eq!(calendar.working_days(a_date, b_date), days(a, b));
            let position = |d: i64| time.working(d * DAY_MS);
            let count = time.days_before(position(b)).unwrap();
            assert_eq!(
                count - time.days_before(position(a)).unwrap(),
                days(a, b),
                "round {round}"
            );
            // Forward: the end of the `n`-th worked minute. Back: the start of it.
            let n = 1 + random.below(3_000) as i64;
            let mut left = n;
            let mut minute = from;
            while left > 0 {
                left -= i64::from(worked(&calendar, minute));
                minute += 1;
            }
            let found = calendar.add_working_minutes(&zone, instant(from), n);
            assert_eq!(found, Ok(instant(minute)), "round {round}: {n}");
            let (mut left, mut minute) = (n, from);
            while left > 0 {
                minute -= 1;
                left -= i64::from(worked(&calendar, minute));
            }
            let found = calendar.add_working_minutes(&zone, instant(from), -n);
            assert_eq!(found, Ok(instant(minute)), "round {round}: -{n}");
        }
    }
}
