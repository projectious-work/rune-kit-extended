//! Rules as the text of RFC 5545, such as `FREQ=WEEKLY;BYDAY=MO,WE;COUNT=10`.

use std::fmt;

use super::{Ends, Repeats, Rule, RuleError, When};
use crate::model::time::{DAY_MS, Date, Instant, Weekday, Zone};

/// The longest text that is read; a rule with every part is far shorter.
const LONGEST: usize = 512;
const DAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];

fn weekday(text: &str) -> Result<Weekday, RuleError> {
    let at = DAYS.iter().position(|&d| d == text);
    at.map(|at| Weekday::ALL[at]).ok_or(RuleError::Text)
}

/// A number written in digits alone.
fn number(text: &str) -> Result<u16, RuleError> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(RuleError::Text);
    }
    text.parse().map_err(|_| RuleError::Text)
}

/// The parts of a text, each at most once.
#[derive(Default)]
struct Parts<'a> {
    freq: Option<&'a str>,
    interval: Option<&'a str>,
    count: Option<&'a str>,
    until: Option<&'a str>,
    by_day: Option<&'a str>,
    by_month_day: Option<&'a str>,
    week_start: Option<&'a str>,
}

impl<'a> Parts<'a> {
    fn read(text: &'a str) -> Result<Parts<'a>, RuleError> {
        let mut parts = Parts::default();
        for part in text.split(';') {
            let (name, value) = part.split_once('=').ok_or(RuleError::Text)?;
            let slot = match name {
                "FREQ" => &mut parts.freq,
                "INTERVAL" => &mut parts.interval,
                "COUNT" => &mut parts.count,
                "UNTIL" => &mut parts.until,
                "BYDAY" => &mut parts.by_day,
                "BYMONTHDAY" => &mut parts.by_month_day,
                "WKST" => &mut parts.week_start,
                "BYMONTH" => return Err(RuleError::Unsupported("BYMONTH")),
                "BYSETPOS" => return Err(RuleError::Unsupported("BYSETPOS")),
                "BYWEEKNO" => return Err(RuleError::Unsupported("BYWEEKNO")),
                "BYYEARDAY" => return Err(RuleError::Unsupported("BYYEARDAY")),
                "BYHOUR" | "BYMINUTE" | "BYSECOND" => {
                    return Err(RuleError::Unsupported("times of day"));
                }
                _ => return Err(RuleError::Text),
            };
            if slot.replace(value).is_some() {
                return Err(RuleError::Text);
            }
        }
        Ok(parts)
    }

    fn repeats(&self, start: Date) -> Result<Repeats, RuleError> {
        let days = self.by_day.map(|t| t.split(',').collect::<Vec<_>>());
        let without = |given: bool, name| {
            if given {
                Err(RuleError::Unsupported(name))
            } else {
                Ok(())
            }
        };
        match self.freq.ok_or(RuleError::Text)? {
            "DAILY" => {
                without(days.is_some(), "BYDAY in a daily rule")?;
                without(self.by_month_day.is_some(), "BYMONTHDAY in a daily rule")?;
                Ok(Repeats::Daily)
            }
            "WEEKLY" => {
                without(self.by_month_day.is_some(), "BYMONTHDAY in a weekly rule")?;
                let days = match days {
                    None => vec![start.weekday()],
                    Some(days) => days.into_iter().map(weekday).collect::<Result<_, _>>()?,
                };
                Ok(Repeats::Weekly(days))
            }
            "MONTHLY" => self.monthly(start, days),
            "YEARLY" => {
                without(days.is_some(), "BYDAY in a yearly rule")?;
                without(self.by_month_day.is_some(), "BYMONTHDAY in a yearly rule")?;
                Ok(Repeats::Yearly)
            }
            "HOURLY" | "MINUTELY" | "SECONDLY" => Err(RuleError::Unsupported("times of day")),
            _ => Err(RuleError::Text),
        }
    }

    fn monthly(&self, start: Date, days: Option<Vec<&str>>) -> Result<Repeats, RuleError> {
        match (days.as_deref(), self.by_month_day) {
            (None, None) => Ok(Repeats::MonthlyOnDay(start.day().unsigned_abs())),
            (None, Some(day)) if day.contains(',') => {
                Err(RuleError::Unsupported("several days of a month"))
            }
            (None, Some(day)) if day.starts_with('-') => {
                Err(RuleError::Unsupported("days from the end of a month"))
            }
            (None, Some(day)) => {
                let day = u8::try_from(number(day)?).map_err(|_| RuleError::Day)?;
                Ok(Repeats::MonthlyOnDay(day))
            }
            (Some([day]), None) => {
                let at = day.len().checked_sub(2).ok_or(RuleError::Text)?;
                let (nth, day) = day.split_at_checked(at).ok_or(RuleError::Text)?;
                let weekday = weekday(day)?;
                if nth.is_empty() {
                    return Err(RuleError::Unsupported("every such weekday of a month"));
                }
                let digits = nth.strip_prefix(['+', '-']).unwrap_or(nth);
                let size = i8::try_from(number(digits)?).map_err(|_| RuleError::Day)?;
                Ok(Repeats::MonthlyOn {
                    nth: if nth.starts_with('-') { -size } else { size },
                    weekday,
                })
            }
            _ => Err(RuleError::Unsupported("several days of a month")),
        }
    }

    fn ends(&self, when: &When, zone: &Zone) -> Result<Ends, RuleError> {
        match (self.count, self.until) {
            (None, None) => Ok(Ends::Never),
            (Some(count), None) => Ok(Ends::After(number(count)?)),
            (None, Some(until)) => Ok(Ends::On(last_date(until, when, zone)?)),
            (Some(_), Some(_)) => Err(RuleError::Text),
        }
    }
}

/// The last date that `UNTIL` allows: a date, or an instant in UTC, which leaves out the time of
/// its own day if that begins later.
fn last_date(until: &str, when: &When, zone: &Zone) -> Result<Date, RuleError> {
    if !until.is_ascii() || until.len() < 8 {
        return Err(RuleError::Text);
    }
    let iso = |d: &str| format!("{}-{}-{}", &d[..4], &d[4..6], &d[6..8]);
    let date = iso(until);
    if until.len() == 8 {
        return Date::parse(&date).ok_or(RuleError::Text);
    }
    if until.len() == 15 {
        return Err(RuleError::Unsupported("UNTIL without a time zone"));
    }
    let time = until[8..]
        .strip_prefix('T')
        .and_then(|t| t.strip_suffix('Z'));
    let time = time.filter(|t| t.len() == 6).ok_or(RuleError::Text)?;
    let text = format!("{date}T{}:{}:{}Z", &time[..2], &time[2..4], &time[4..]);
    let until = zone.wall_millis(Instant::parse(&text).ok_or(RuleError::Text)?);
    let begins = when.wall(zone)[0].rem_euclid(DAY_MS);
    let day = (until - begins).div_euclid(DAY_MS);
    Date::from_day_number(day).ok_or(RuleError::Text)
}

impl Rule {
    /// Reads the value of an `RRULE` for an appointment whose first time is `when` and which follows
    /// the clocks of `zone`. What it leaves out, such as the day of the week, comes from there.
    ///
    /// # Errors
    ///
    /// [`RuleError::Unsupported`] for a valid rule that is not offered, otherwise as
    /// [`Rule::check`].
    pub fn parse(text: &str, when: &When, zone: &Zone) -> Result<Rule, RuleError> {
        if text.len() > LONGEST {
            return Err(RuleError::Text);
        }
        let start = Date::from_day_number(when.days(zone)[0]).ok_or(RuleError::Text)?;
        // Names and values are the same in small letters.
        let text = text.to_ascii_uppercase();
        let parts = Parts::read(&text)?;
        let interval = parts.interval.map_or(Ok(1), number)?;
        let rule = Rule::new(parts.repeats(start)?)
            .every(interval)
            .ends(parts.ends(when, zone)?);
        if let Some(first) = parts.week_start {
            // It only matters where weeks are left out.
            let monday = weekday(first)? == Weekday::Monday;
            if !monday && interval > 1 && matches!(rule.repeats, Repeats::Weekly(_)) {
                return Err(RuleError::Unsupported("weeks that do not start on Monday"));
            }
        }
        rule.check(start)?;
        Ok(rule)
    }
}

impl fmt::Display for Rule {
    /// The value of an `RRULE`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let day = |d: &Weekday| DAYS[*d as usize];
        match &self.repeats {
            Repeats::Daily => f.write_str("FREQ=DAILY")?,
            Repeats::Weekly(days) => {
                let days: Vec<_> = days.iter().map(day).collect();
                write!(f, "FREQ=WEEKLY;BYDAY={}", days.join(","))?;
            }
            Repeats::MonthlyOnDay(day) => write!(f, "FREQ=MONTHLY;BYMONTHDAY={day}")?,
            Repeats::MonthlyOn { nth, weekday } => {
                write!(f, "FREQ=MONTHLY;BYDAY={nth}{}", day(weekday))?;
            }
            Repeats::Yearly => f.write_str("FREQ=YEARLY")?,
        }
        if self.interval != 1 {
            write!(f, ";INTERVAL={}", self.interval)?;
        }
        match self.ends {
            Ends::Never => Ok(()),
            Ends::After(count) => write!(f, ";COUNT={count}"),
            Ends::On(date) => write!(f, ";UNTIL={}", date.to_string().replace('-', "")),
        }
    }
}
