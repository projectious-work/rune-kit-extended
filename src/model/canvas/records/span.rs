//! The time of records: which days a bar covers, and which part of time shows.

use super::day::DAYS;
use super::{FieldKind, Record, RecordValue, Records, month_from, weekday_of};
use crate::model::base::{Id, ModelError};

/// How much time the time line shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TimeScale {
    /// Each day has its number.
    Days,
    /// Each week has a line.
    #[default]
    Weeks,
    /// Each month has a line.
    Months,
}

impl TimeScale {
    /// All of them, the closest first.
    pub const ALL: [TimeScale; 3] = [TimeScale::Days, TimeScale::Weeks, TimeScale::Months];
}

impl Records {
    /// The fields with the first and the last day, where they are there and hold days.
    pub fn span_fields(&self) -> [Option<&Id>; 2] {
        let date = |id: &&Id| self.field(id).is_some_and(|f| f.kind == FieldKind::Date);
        [0, 1].map(|i| self.span[i].as_ref().filter(date))
    }

    /// The first and the last day of a record. With only one of them it lasts a day; an end before the
    /// start counts as the start.
    pub fn days_of(&self, record: &Record) -> Option<[i64; 2]> {
        let [from, to] = self.span_fields().map(|field| {
            match field.and_then(|field| record.values.get(field)) {
                Some(RecordValue::Date(day)) => Some(*day),
                _ => None,
            }
        });
        let from = from.or(to)?;
        Some([from, to.unwrap_or(from).max(from)])
    }

    /// Gives a record its first and last day.
    ///
    /// # Errors
    ///
    /// An unknown record, a list without a field for the start, and days outside the years 1 to 9999.
    pub fn set_days(&mut self, record: &Id, [from, to]: [i64; 2]) -> Result<(), ModelError> {
        let [start, end] = self.span_fields().map(Option::<&Id>::cloned);
        let Some(first) = start.as_ref().or(end.as_ref()) else {
            return Err(ModelError::InvalidDomain);
        };
        let days = [from, to.max(from)];
        if days.iter().any(|day| !(DAYS[0]..=DAYS[1]).contains(day)) {
            return Err(ModelError::InvalidDomain);
        }
        self.set(record, first, Some(RecordValue::Date(days[0])))?;
        match end {
            Some(end) if start.is_some() => {
                self.set(record, &end, Some(RecordValue::Date(days[1])))
            }
            _ => Ok(()),
        }
    }

    /// The days that the time line shows, the last one not included: all records with some room around
    /// them, from the start of a week or a month on. `None` where no record has a day.
    pub fn time_range(&self) -> Option<[i64; 2]> {
        let mut days = self.shown().filter_map(|record| self.days_of(record));
        let first = days.next()?;
        let [from, to] = days.fold(first, |a, b| [a[0].min(b[0]), a[1].max(b[1])]);
        Some(self.range_around([from, to]))
    }

    /// The range of time around these days.
    pub fn range_around(&self, [from, to]: [i64; 2]) -> [i64; 2] {
        let monday = |day: i64| day - i64::from(weekday_of(day));
        let range = match self.scale {
            TimeScale::Days => [monday(from - 2), monday(to + 2) + 7],
            TimeScale::Weeks => [monday(from - 7), monday(to + 7) + 7],
            TimeScale::Months => [month_from(from, 0), month_from(to, 2)],
        };
        range.map(|day| day.clamp(DAYS[0], DAYS[1]))
    }
}
