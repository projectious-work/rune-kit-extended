//! One value per day, for a calendar in colors (`CAL-001` to `CAL-004`).

use super::statistical::{HeatFigures, Reading};
use crate::model::base::{Id, ModelError};
use crate::model::time::{Date, Weekday};

/// The most days of one calendar: about five years.
const MOST: usize = 1830;

/// The values of the days from a first to a last one.
#[derive(Clone, Debug, PartialEq)]
pub struct DayValues {
    from: Date,
    start: Weekday,
    figures: HeatFigures,
}

impl DayValues {
    /// The days from `from` to `to`, both included, with the values that are known. A day without
    /// a value is shown as such and is not zero.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] if `to` is before `from` or a value is outside of them,
    /// [`ModelError::LimitExceeded`] for more than 1830 days, [`ModelError::NonFinite`] for a value
    /// that is not finite, and [`ModelError::DuplicateId`] for a second value of a day.
    pub fn new(from: Date, to: Date, values: &[(Date, f64)]) -> Result<DayValues, ModelError> {
        let first = from.day_number();
        let count = usize::try_from(to.day_number() - first)
            .map_err(|_| ModelError::InvalidDomain)?
            .saturating_add(1);
        if count > MOST {
            return Err(ModelError::LimitExceeded {
                limit: "calendar.days",
            });
        }
        let mut cells = vec![Reading::Missing; count];
        let mut range: Option<(f64, f64)> = None;
        for (index, &(date, value)) in values.iter().enumerate() {
            if !value.is_finite() {
                return Err(ModelError::NonFinite { index });
            }
            let at = usize::try_from(date.day_number() - first).ok();
            let cell = at
                .and_then(|at| cells.get_mut(at))
                .ok_or(ModelError::InvalidDomain)?;
            if *cell != Reading::Missing {
                return Err(ModelError::DuplicateId {
                    id: Id::new(date.to_string()),
                });
            }
            *cell = Reading::Value(value);
            let (low, high) = range.unwrap_or((value, value));
            range = Some((low.min(value), high.max(value)));
        }
        let find = |v: f64| cells.iter().position(|c| c.value() == Some(v));
        let figures = HeatFigures {
            columns: count,
            rows: 1,
            missing: count - values.len(),
            not_finite: 0,
            points_missing: 0,
            points_not_finite: 0,
            outside: 0,
            smallest: range.and_then(|r| find(r.0)),
            largest: range.and_then(|r| find(r.1)),
            range,
            cells,
        };
        Ok(DayValues {
            from,
            start: Weekday::Monday,
            figures,
        })
    }

    /// The same days in weeks that start on `day` instead of Monday.
    #[must_use]
    pub fn week_start(mut self, day: Weekday) -> DayValues {
        self.start = day;
        self
    }

    /// The number of days.
    pub fn len(&self) -> usize {
        self.figures.cells.len()
    }

    /// Whether there is no day, which cannot be.
    pub fn is_empty(&self) -> bool {
        self.figures.cells.is_empty()
    }

    /// The day at a position from the first one.
    pub fn day(&self, at: usize) -> Option<Date> {
        let at = i64::try_from(at).ok().filter(|_| at < self.len())?;
        Date::from_day_number(self.from.day_number() + at)
    }

    /// The position of a day.
    pub fn position(&self, day: Date) -> Option<usize> {
        let at = usize::try_from(day.day_number() - self.from.day_number()).ok()?;
        (at < self.len()).then_some(at)
    }

    /// The value of the day at a position.
    pub fn value(&self, at: usize) -> Option<f64> {
        self.figures.cells.get(at)?.value()
    }

    /// The number of days without a value.
    pub fn missing(&self) -> usize {
        self.figures.missing
    }

    pub(crate) fn figures(&self) -> &HeatFigures {
        &self.figures
    }

    /// The first day of the week.
    pub(crate) fn start(&self) -> Weekday {
        self.start
    }

    /// The days of the first week that are before the first day.
    pub(crate) fn before(&self) -> usize {
        let of = |day: Weekday| Weekday::ALL.iter().position(|&d| d == day).unwrap_or(0);
        (of(self.from.weekday()) + 7 - of(self.start)) % 7
    }

    /// The number of weeks, the first and the last of which may be parts.
    pub(crate) fn weeks(&self) -> usize {
        (self.before() + self.len()).div_ceil(7)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    #[test]
    fn days_stand_in_weeks() {
        // 2026 starts on a Thursday and has 365 days.
        let year = DayValues::new(
            day("2026-01-01"),
            day("2026-12-31"),
            &[(day("2026-03-02"), 4.0), (day("2026-03-01"), -1.0)],
        )
        .unwrap();
        assert_eq!((year.len(), year.before(), year.weeks()), (365, 3, 53));
        assert_eq!(year.missing(), 363);
        assert_eq!(year.value(60), Some(4.0));
        assert_eq!(year.value(0), None);
        assert_eq!(year.day(60), Some(day("2026-03-02")));
        assert_eq!(year.position(day("2027-01-01")), None);
        assert_eq!(year.figures().range, Some((-1.0, 4.0)));
        assert_eq!(year.week_start(Weekday::Sunday).before(), 4);
    }

    #[test]
    fn days_are_checked() {
        let (a, b) = (day("2026-01-01"), day("2026-01-31"));
        let of = |values: &[(Date, f64)]| DayValues::new(a, b, values).map(|_| ());
        assert_eq!(of(&[]), Ok(()));
        assert_eq!(
            of(&[(a, f64::NAN)]),
            Err(ModelError::NonFinite { index: 0 })
        );
        assert!(matches!(
            of(&[(a, 1.0), (a, 1.0)]),
            Err(ModelError::DuplicateId { .. })
        ));
        assert_eq!(
            of(&[(day("2026-02-01"), 1.0)]),
            Err(ModelError::InvalidDomain)
        );
        assert!(DayValues::new(b, a, &[]).is_err());
        assert!(DayValues::new(a, day("9999-12-31"), &[]).is_err());
    }
}
