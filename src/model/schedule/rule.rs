//! Rules of repetition: the part of RFC 5545 that people set in a calendar. A rule gives dates;
//! the time of day comes from the appointment.

use crate::model::time::{Date, Weekday};

/// The largest interval between two periods.
pub const MOST_INTERVAL: u16 = 1_000;
/// The largest number of times of a rule that ends after a number.
pub const MOST_COUNT: u16 = 1_000;

/// On which days of its periods a rule falls.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Repeats {
    /// Every day.
    Daily,
    /// On these days of a week, which starts on Monday.
    Weekly(Vec<Weekday>),
    /// On this day of a month, 1 to 31. A month without it is left out.
    MonthlyOnDay(u8),
    /// On a day of the week of a month: the first to fifth, or with -1 to -5 counted from the end.
    /// A month without it is left out.
    MonthlyOn {
        /// Which one.
        nth: i8,
        /// The day of the week.
        weekday: Weekday,
    },
    /// On the date of the first time in a year. A year without it is left out.
    Yearly,
}

/// When a rule ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Ends {
    /// Never.
    #[default]
    Never,
    /// After so many times, those with an exception among them.
    After(u16),
    /// With the last time on or before this date.
    On(Date),
}

/// How something repeats.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Rule {
    pub(super) repeats: Repeats,
    pub(super) interval: u16,
    pub(super) ends: Ends,
}

/// Why a rule was refused.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RuleError {
    /// The interval is 0 or above [`MOST_INTERVAL`].
    #[error("the interval is not between 1 and {MOST_INTERVAL}")]
    Interval,
    /// The number of times is 0 or above [`MOST_COUNT`].
    #[error("the number of times is not between 1 and {MOST_COUNT}")]
    Count,
    /// A weekly rule without a day of the week.
    #[error("a weekly rule needs a day of the week")]
    NoWeekday,
    /// A day that no month has.
    #[error("no month has this day")]
    Day,
    /// The first time is not one of the rule, so that it would not be clear whether it counts.
    #[error("the first time does not follow the rule")]
    Start,
    /// It ends before it starts.
    #[error("the rule ends before its first time")]
    Ended,
    /// The text is no rule, or longer than any rule needs.
    #[error("the text is not a rule")]
    Text,
    /// A valid part of RFC 5545 that is not offered.
    #[error("rules with {0} are not supported")]
    Unsupported(&'static str),
}

/// The number of the month, counted from the year 0.
fn month_number(date: Date) -> i64 {
    i64::from(date.year()) * 12 + i64::from(date.month()) - 1
}

/// The date of a day in the month of this number, if it has one.
fn in_month(number: i64, day: u8) -> Option<Date> {
    let year = i16::try_from(number.div_euclid(12)).ok()?;
    let month = i8::try_from(number.rem_euclid(12) + 1).ok()?;
    Date::new(year, month, i8::try_from(day).ok()?)
}

/// The nth day of the week of a month, from its end for a negative `nth`.
fn nth_in_month(number: i64, nth: i8, weekday: Weekday) -> Option<Date> {
    let first = in_month(number, 1)?;
    let to_first = (weekday as i64 - first.weekday() as i64).rem_euclid(7);
    let last = (28..=31).rev().find_map(|d| in_month(number, d))?;
    let day = if nth > 0 {
        1 + to_first + 7 * (i64::from(nth) - 1)
    } else {
        let back = (last.weekday() as i64 - weekday as i64).rem_euclid(7);
        i64::from(last.day()) - back + 7 * (i64::from(nth) + 1)
    };
    in_month(number, u8::try_from(day).ok()?)
}

impl Rule {
    /// Repeats in every period, without an end.
    pub fn new(repeats: Repeats) -> Rule {
        let repeats = match repeats {
            Repeats::Weekly(mut days) => {
                days.sort_unstable();
                days.dedup();
                Repeats::Weekly(days)
            }
            other => other,
        };
        Rule {
            repeats,
            interval: 1,
            ends: Ends::Never,
        }
    }

    /// Only in every `interval`-th period, counted from that of the first time.
    #[must_use]
    pub fn every(mut self, interval: u16) -> Rule {
        self.interval = interval;
        self
    }

    /// Until then.
    #[must_use]
    pub fn ends(mut self, ends: Ends) -> Rule {
        self.ends = ends;
        self
    }

    /// The days it falls on.
    pub fn repeats(&self) -> &Repeats {
        &self.repeats
    }

    /// In every how many-th period.
    pub fn interval(&self) -> u16 {
        self.interval
    }

    /// When it ends.
    pub fn end(&self) -> Ends {
        self.ends
    }

    /// Whether it is a rule whose first time is on `start`.
    ///
    /// # Errors
    ///
    /// The first [`RuleError`] that applies.
    pub fn check(&self, start: Date) -> Result<(), RuleError> {
        if !(1..=MOST_INTERVAL).contains(&self.interval) {
            return Err(RuleError::Interval);
        }
        match &self.repeats {
            Repeats::Weekly(days) if days.is_empty() => return Err(RuleError::NoWeekday),
            Repeats::MonthlyOnDay(day) if !(1..=31).contains(day) => return Err(RuleError::Day),
            Repeats::MonthlyOn { nth, .. } if *nth == 0 || !(-5..=5).contains(nth) => {
                return Err(RuleError::Day);
            }
            _ => {}
        }
        match self.ends {
            Ends::After(count) if !(1..=MOST_COUNT).contains(&count) => {
                return Err(RuleError::Count);
            }
            Ends::On(date) if date < start => return Err(RuleError::Ended),
            _ => {}
        }
        let day = start.day_number();
        if self.falls(start, 0).first() == Some(&day) {
            Ok(())
        } else {
            Err(RuleError::Start)
        }
    }

    /// The days of the period `number` of a rule that starts on `start`, none before it, in order.
    fn falls(&self, start: Date, number: i64) -> Vec<i64> {
        let by = number * i64::from(self.interval);
        let first = start.day_number();
        let one = |date: Option<Date>| date.map(Date::day_number).into_iter().collect::<Vec<_>>();
        let mut days = match &self.repeats {
            Repeats::Daily => vec![first + by],
            Repeats::Weekly(days) => {
                let monday = first - start.weekday() as i64 + 7 * by;
                days.iter().map(|&d| monday + d as i64).collect()
            }
            Repeats::MonthlyOnDay(day) => one(in_month(month_number(start) + by, *day)),
            Repeats::MonthlyOn { nth, weekday } => {
                one(nth_in_month(month_number(start) + by, *nth, *weekday))
            }
            Repeats::Yearly => one(in_month(
                month_number(start) + 12 * by,
                start.day().unsigned_abs(),
            )),
        };
        days.retain(|&day| day >= first);
        days
    }

    /// The last period that begins on or before `day`.
    fn period_of(&self, start: Date, day: i64) -> i64 {
        let interval = i64::from(self.interval);
        let first = start.day_number();
        let months = |each: i64| {
            Date::from_day_number(day).map_or(0, |date| {
                (month_number(date) - month_number(start)).div_euclid(each * interval)
            })
        };
        match self.repeats {
            Repeats::Daily => (day - first).div_euclid(interval),
            Repeats::Weekly(_) => (day - first + start.weekday() as i64).div_euclid(7 * interval),
            Repeats::MonthlyOnDay(_) | Repeats::MonthlyOn { .. } => months(1),
            Repeats::Yearly => months(12),
        }
    }

    /// The last day of a rule that [`Rule::check`] allows: `None` without an end.
    pub(super) fn last(&self, start: Date) -> Option<i64> {
        match self.ends {
            Ends::Never => None,
            Ends::On(date) => Some(date.day_number()),
            Ends::After(count) => {
                let mut left = usize::from(count);
                let mut last = start.day_number();
                // Beyond the years of the calendar no period has a day any more.
                let most = self.period_of(start, last_day());
                for number in 0..=most {
                    let days = self.falls(start, number);
                    if let Some(&day) = days.get(left - 1) {
                        return Some(day);
                    }
                    left -= days.len();
                    last = days.last().copied().unwrap_or(last);
                }
                Some(last)
            }
        }
    }

    /// The days from `from` up to and without `to` that a rule gives which starts on `start` and
    /// ends with `last`, at most `most`. It begins at the period of `from`, however long ago the
    /// rule started.
    pub(super) fn days_in(
        &self,
        start: Date,
        last: Option<i64>,
        [from, to]: [i64; 2],
        most: usize,
    ) -> Vec<i64> {
        let to = last.map_or(to, |last| to.min(last + 1)).min(last_day() + 1);
        let from = from.max(start.day_number());
        let mut out = Vec::new();
        if from >= to {
            return out;
        }
        for number in self.period_of(start, from)..=self.period_of(start, to - 1) {
            let days = self.falls(start, number).into_iter();
            out.extend(days.filter(|day| (from..to).contains(day)));
            if out.len() >= most {
                out.truncate(most);
                break;
            }
        }
        out
    }

    /// The dates of a rule that starts on `start`, from `from` on and at most `most`, such as the
    /// next ones for a preview.
    ///
    /// # Errors
    ///
    /// As [`Rule::check`].
    pub fn dates(&self, start: Date, from: Date, most: usize) -> Result<Vec<Date>, RuleError> {
        self.check(start)?;
        let range = [from.day_number(), last_day() + 1];
        let days = self.days_in(start, self.last(start), range, most);
        Ok(days.into_iter().filter_map(Date::from_day_number).collect())
    }

    /// The same rule where it falls on `start` already, or else the nearest one that does: with that
    /// day of the week or that day of the month. The end stays unless it would be before the start.
    pub fn starting(&self, start: Date) -> Rule {
        let mut rule = self.clone();
        if matches!(self.ends, Ends::On(last) if last < start) {
            rule.ends = Ends::On(start);
        }
        if rule.check(start).is_ok() {
            return rule;
        }
        rule.repeats = match &self.repeats {
            Repeats::Weekly(days) => {
                let mut days = days.clone();
                if days.len() == 1 {
                    days.clear();
                }
                days.push(start.weekday());
                days.sort_unstable();
                Repeats::Weekly(days)
            }
            Repeats::MonthlyOnDay(_) => Repeats::MonthlyOnDay(start.day().unsigned_abs()),
            Repeats::MonthlyOn { .. } => Repeats::MonthlyOn {
                nth: (start.day() - 1) / 7 + 1,
                weekday: start.weekday(),
            },
            other => other.clone(),
        };
        rule
    }

    /// The same rule for a first time that is `by` days later. `None` where a rule that names a day of
    /// the month or year would have to name another one.
    pub(super) fn shifted(&self, by: i64) -> Option<Rule> {
        let mut rule = self.clone();
        if let Ends::On(date) = self.ends {
            rule.ends = Ends::On(Date::from_day_number(date.day_number().checked_add(by)?)?);
        }
        match &self.repeats {
            _ if by == 0 => {}
            Repeats::Daily | Repeats::Yearly => {}
            Repeats::Weekly(days) => {
                let later = |&d: &Weekday| Weekday::ALL[(d as i64 + by).rem_euclid(7) as usize];
                let mut days: Vec<_> = days.iter().map(later).collect();
                days.sort_unstable();
                rule.repeats = Repeats::Weekly(days);
            }
            Repeats::MonthlyOnDay(_) | Repeats::MonthlyOn { .. } => return None,
        }
        Some(rule)
    }
}

/// The last day that a date can name.
fn last_day() -> i64 {
    Date::new(9999, 12, 31).map_or(0, Date::day_number)
}
