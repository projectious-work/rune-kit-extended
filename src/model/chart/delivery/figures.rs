//! The numbers of the four charts.

use super::{Delivery, Entry};
use crate::model::base::{Id, ModelError};
use crate::model::chart::statistical::quantile;
use crate::model::time::{Date, WorkCalendar};

/// The percentiles of cycle time that are usual.
pub const PERCENTILES: [f64; 4] = [50.0, 70.0, 85.0, 95.0];

/// The values of one day of a burn-down or burn-up, at its end.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BurnValues {
    /// What belongs to the scope.
    pub scope: f64,
    /// What of it is finished.
    pub done: f64,
    /// What is left: scope less done.
    pub remaining: f64,
    /// What joined the scope on this day, after the first day of the range.
    pub added: f64,
    /// What left it on this day, after the first day of the range.
    pub removed: f64,
}

/// One day of a burn-down or burn-up. The first is the day before the range, which holds the
/// values the range starts with (`DLV-010`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BurnDay {
    /// The day.
    pub date: Date,
    /// What was, up to `as_of`.
    pub actual: Option<BurnValues>,
    /// What would remain if the work went evenly over the working days; `None` without one.
    pub ideal: Option<f64>,
}

/// The bands of one day of the cumulative flow, at its end (`DLV-020`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowDay {
    /// The day.
    pub date: Date,
    /// Created and not started.
    pub waiting: f64,
    /// Started and not finished.
    pub progress: f64,
    /// Finished.
    pub done: f64,
}

impl FlowDay {
    /// Everything that has been created and not removed.
    pub fn total(&self) -> f64 {
        self.waiting + self.progress + self.done
    }
}

/// One finished item with a start.
#[derive(Clone, Debug, PartialEq)]
pub struct CyclePoint {
    /// The item.
    pub id: Id,
    /// The day it was finished.
    pub finished: Date,
    /// Calendar days from start to finish, both counted: 1 for the same day.
    pub days: i64,
}

/// The cycle times of the range (`DLV-030`, `DLV-031`).
#[derive(Clone, Debug, PartialEq)]
pub struct CycleTimes {
    /// By finishing day; equal days in the order of the records.
    pub points: Vec<CyclePoint>,
    /// Each percentile asked for with its value; empty without a point.
    pub percentiles: Vec<(f64, f64)>,
}

/// The period of a throughput value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Grain {
    /// Each calendar day.
    Day,
    /// ISO weeks, Monday to Sunday.
    Week,
}

/// What was finished in one day or week.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Throughput {
    /// The day, or the Monday of the week.
    pub first: Date,
    /// The ISO year and week number, for weeks.
    pub iso: Option<(i16, u8)>,
    /// Items or points finished.
    pub value: f64,
    /// Whether the range or `as_of` cuts the week.
    pub partial: bool,
}

/// Sums of points carry the rounding of their terms; a sum of zero must read as zero.
fn clean(value: f64) -> f64 {
    let scaled = value * 1e9;
    if scaled.abs() < 9e15 {
        scaled.round() / 1e9 + 0.0
    } else {
        value
    }
}

/// Changes per day, summed to a value per day.
struct Steps(Vec<f64>);

impl Steps {
    /// The changes of day `first` collect everything before it.
    fn add(&mut self, first: i64, day: i64, by: f64) {
        let at = usize::try_from(day - first).unwrap_or(0);
        if let Some(change) = self.0.get_mut(at) {
            *change += by;
        }
    }

    fn summed(&self) -> impl Iterator<Item = f64> + '_ {
        self.0.iter().scan(0.0, |total, &change| {
            *total += change;
            Some(clean(*total))
        })
    }
}

impl Delivery {
    /// The last day with values: `as_of` or `to`, whichever is earlier.
    fn end(&self) -> i64 {
        self.range.as_of.min(self.range.to).day_number()
    }

    fn date(day: i64, fallback: Date) -> Date {
        Date::from_day_number(day).unwrap_or(fallback)
    }

    /// Scope, done, added and removed from the day before `from` to the end.
    fn burn_values(&self) -> Vec<BurnValues> {
        let from = self.range.from.day_number();
        let base = from - 1;
        let days = usize::try_from(self.end() - base).unwrap_or(0) + 1;
        let mut scope = Steps(vec![0.0; days]);
        let mut done = Steps(vec![0.0; days]);
        let mut added = vec![0.0; days];
        let mut removed = vec![0.0; days];
        for e in &self.entries {
            // What joins or leaves on the first day is part of the scope it starts with.
            let start = |day: i64| if day == from { base } else { day };
            scope.add(base, start(e.created), e.size);
            if let Some(day) = e.removed {
                scope.add(base, start(day), -e.size);
            }
            if let Some(day) = e.finished {
                done.add(base, day, e.size);
            }
            let after = |day: i64| usize::try_from(day - base).ok().filter(|_| day > from);
            if let Some(change) = after(e.created).and_then(|i| added.get_mut(i)) {
                *change += e.size;
            }
            if let Some(change) = e.removed.and_then(after).and_then(|i| removed.get_mut(i)) {
                *change += e.size;
            }
        }
        scope
            .summed()
            .zip(done.summed())
            .zip(added.into_iter().zip(removed))
            .map(|((scope, done), (added, removed))| BurnValues {
                scope,
                done,
                remaining: clean(scope - done),
                added: clean(added),
                removed: clean(removed),
            })
            .collect()
    }

    /// Burn-down and burn-up: one day before the range, then every day of it (`DLV-010` to
    /// `DLV-013`).
    pub fn burn(&self, calendar: &WorkCalendar) -> Vec<BurnDay> {
        let (from, to) = (self.range.from, self.range.to);
        let base = from.day_number() - 1;
        let actual = self.burn_values();
        let start = actual.first().map_or(0.0, |v| v.remaining);
        let after_to = Date::from_day_number(to.day_number() + 1).unwrap_or(to);
        let working = calendar.working_days(from, after_to);
        let mut gone = 0;
        (0..=to.day_number() - base)
            .map(|i| {
                let date = Delivery::date(base + i, from);
                gone += i64::from(i > 0 && calendar.is_working(date));
                BurnDay {
                    date,
                    actual: usize::try_from(i).ok().and_then(|i| actual.get(i).copied()),
                    ideal: (working > 0).then(|| start * (working - gone) as f64 / working as f64),
                }
            })
            .collect()
    }

    /// The bands of every day from `from` to the end (`DLV-020`, `DLV-021`).
    pub fn flow(&self) -> Vec<FlowDay> {
        let from = self.range.from.day_number();
        let days = usize::try_from(self.end() - from).unwrap_or(0) + 1;
        let mut bands = [vec![0.0; days], vec![0.0; days], vec![0.0; days]].map(Steps);
        let [waiting, progress, done] = &mut bands;
        for e in &self.entries {
            waiting.add(from, e.created, e.size);
            let left = [e.started, e.finished, e.removed];
            if let Some(day) = left.into_iter().flatten().min() {
                waiting.add(from, day, -e.size);
            }
            if let Some(day) = e.started {
                progress.add(from, day, e.size);
                if let Some(end) = e.finished.or(e.removed) {
                    progress.add(from, end, -e.size);
                }
            }
            if let Some(day) = e.finished {
                done.add(from, day, e.size);
            }
        }
        let [waiting, progress, done] = &bands;
        (from..)
            .zip(waiting.summed().zip(progress.summed()).zip(done.summed()))
            .map(|(day, ((waiting, progress), done))| FlowDay {
                date: Delivery::date(day, self.range.from),
                waiting,
                progress,
                done,
            })
            .collect()
    }

    /// The finished entries of the range with their finishing day.
    fn finished(&self) -> impl Iterator<Item = (&Entry, i64)> {
        let range = self.range.from.day_number()..=self.end();
        self.entries
            .iter()
            .filter_map(|e| e.finished.map(|day| (e, day)))
            .filter(move |(_, day)| range.contains(day))
    }

    /// The cycle times of the items finished in the range, with these percentiles.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a percentile outside 0 to 100.
    pub fn cycle_times(&self, percentiles: &[f64]) -> Result<CycleTimes, ModelError> {
        if percentiles.iter().any(|p| !(0.0..=100.0).contains(p)) {
            return Err(ModelError::InvalidDomain);
        }
        let mut points: Vec<CyclePoint> = self
            .finished()
            .filter_map(|(e, day)| {
                Some(CyclePoint {
                    id: e.id.clone(),
                    finished: Delivery::date(day, self.range.from),
                    days: day - e.started? + 1,
                })
            })
            .collect();
        points.sort_by_key(|p| p.finished);
        let mut sorted: Vec<f64> = points.iter().map(|p| p.days as f64).collect();
        sorted.sort_by(f64::total_cmp);
        let percentiles = if sorted.is_empty() {
            Vec::new()
        } else {
            let of = |&p: &f64| (p, clean(quantile(&sorted, p / 100.0)));
            percentiles.iter().map(of).collect()
        };
        Ok(CycleTimes {
            points,
            percentiles,
        })
    }

    /// What was finished per day or ISO week, with the empty ones (`DLV-032`).
    pub fn throughput(&self, grain: Grain) -> Vec<Throughput> {
        let (from, end) = (self.range.from.day_number(), self.end());
        // 1970-01-01, day 0, was a Thursday.
        let monday = |day: i64| day - (day + 3).rem_euclid(7);
        let (first, width) = match grain {
            Grain::Day => (from, 1),
            Grain::Week => (monday(from), 7),
        };
        let count = usize::try_from((end - first) / width).unwrap_or(0) + 1;
        let mut values = vec![0.0; count];
        for (e, day) in self.finished() {
            let at = usize::try_from((day - first) / width).unwrap_or(0);
            if let Some(value) = values.get_mut(at) {
                *value += e.size;
            }
        }
        (0..)
            .zip(values)
            .map(|(i, value): (i64, f64)| {
                let start = first + i * width;
                let date = Delivery::date(start, self.range.from);
                Throughput {
                    first: date,
                    iso: (grain == Grain::Week).then(|| iso_week(date)),
                    value: clean(value),
                    partial: start < from || start + width - 1 > end,
                }
            })
            .collect()
    }
}

/// The ISO 8601 year and week of a Monday: those of its Thursday.
fn iso_week(monday: Date) -> (i16, u8) {
    let thursday = Date::from_day_number(monday.day_number() + 3).unwrap_or(monday);
    let first = Date::new(thursday.year(), 1, 1).unwrap_or(thursday);
    let week = (thursday.day_number() - first.day_number()) / 7 + 1;
    (thursday.year(), u8::try_from(week).unwrap_or(0))
}
