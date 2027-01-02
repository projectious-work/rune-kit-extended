//! Burn-down, cumulative flow, cycle time and throughput from the records of work items
//! (`delivery-charts`).
//!
//! A record is what an item looks like today: the days it joined, started, was finished and
//! left. [`Delivery`] checks the records, lists what it cannot use in its [`Audit`], and computes
//! each chart from the same checked items.

mod figures;
#[cfg(test)]
mod tests;

use std::collections::HashSet;

use crate::model::base::{Id, ModelError};
use crate::model::time::{DAY_MS, Date, Instant, Zone};

pub use figures::{
    BurnDay, BurnValues, CyclePoint, CycleTimes, FlowDay, Grain, PERCENTILES, Throughput,
};

/// The most records and the longest range.
const ITEMS: usize = 100_000;
const DAYS: i64 = 3660;

/// The date on which an instant falls in `zone`, for hosts that have instants. `None` outside
/// the years of the calendar.
pub fn day_of(instant: Instant, zone: &Zone) -> Option<Date> {
    Date::from_day_number(zone.wall_millis(instant).div_euclid(DAY_MS))
}

/// One work item as the host has it (`DLV-001`).
#[derive(Clone, Debug, PartialEq)]
pub struct WorkItem {
    /// Its identity, unique among the records.
    pub id: Id,
    /// The day it counts from; for a sprint, the day it joined the sprint.
    pub created: Date,
    /// The day work on it began.
    pub started: Option<Date>,
    /// The day it was finished.
    pub finished: Option<Date>,
    /// The day it was taken out of the scope.
    pub removed: Option<Date>,
    /// Its size, for [`Measure::Points`].
    pub points: Option<f64>,
    /// Whether it was opened again after it had been finished.
    pub reopened: bool,
}

impl WorkItem {
    /// An item that counts from `created` and is waiting.
    pub fn new(id: Id, created: Date) -> WorkItem {
        WorkItem {
            id,
            created,
            started: None,
            finished: None,
            removed: None,
            points: None,
            reopened: false,
        }
    }

    /// The same item, started on `day`.
    #[must_use]
    pub fn started(mut self, day: Date) -> WorkItem {
        self.started = Some(day);
        self
    }

    /// The same item, finished on `day`.
    #[must_use]
    pub fn finished(mut self, day: Date) -> WorkItem {
        self.finished = Some(day);
        self
    }

    /// The same item, taken out of the scope on `day`.
    #[must_use]
    pub fn removed(mut self, day: Date) -> WorkItem {
        self.removed = Some(day);
        self
    }

    /// The same item with this size.
    #[must_use]
    pub fn points(mut self, points: f64) -> WorkItem {
        self.points = Some(points);
        self
    }

    /// The same item, marked as opened again.
    #[must_use]
    pub fn reopened(mut self) -> WorkItem {
        self.reopened = true;
        self
    }
}

/// What the charts add up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Measure {
    /// Each item counts as one.
    #[default]
    Items,
    /// Each item counts with its points.
    Points,
}

/// The days that the charts show (`DLV-003`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeliveryRange {
    /// The first day.
    pub from: Date,
    /// The last day, the target of the ideal line.
    pub to: Date,
    /// The last day of which the host knows; nothing later has happened.
    pub as_of: Date,
}

/// Why a record is left out (`DLV-005`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fault {
    /// Started before the day it counts from.
    StartedBeforeCreated,
    /// Finished before the day it counts from.
    FinishedBeforeCreated,
    /// Finished before it was started.
    FinishedBeforeStarted,
    /// Removed before the day it counts from.
    RemovedBeforeCreated,
    /// Started or finished after it was removed.
    WorkedAfterRemoval,
    /// Points that are negative or not finite.
    BadPoints,
}

/// What the charts left out or what a reader should know (`DLV-006`). Lists are in the order of
/// the records.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Audit {
    /// Records that the charts use.
    pub counted: usize,
    /// Records created after `as_of`, which do not count yet.
    pub later: usize,
    /// Records that the charts do not use, and why.
    pub left_out: Vec<(Id, Fault)>,
    /// Counted records that were opened again.
    pub reopened: Vec<Id>,
    /// Counted records that were finished without a start, so they have no cycle time.
    pub without_start: Vec<Id>,
    /// Counted records without points, which count as zero.
    pub without_points: Vec<Id>,
}

/// A checked record with its days as numbers, as far as they are known on `as_of`.
#[derive(Clone, Debug)]
struct Entry {
    id: Id,
    size: f64,
    created: i64,
    started: Option<i64>,
    finished: Option<i64>,
    removed: Option<i64>,
}

/// The checked records of one range, from which every chart is computed.
#[derive(Clone, Debug)]
pub struct Delivery {
    range: DeliveryRange,
    measure: Measure,
    entries: Vec<Entry>,
    audit: Audit,
}

fn fault(item: &WorkItem, measure: Measure) -> Option<Fault> {
    let created = item.created;
    let before = |day: Option<Date>, than: Date| day.is_some_and(|d| d < than);
    if before(item.started, created) {
        return Some(Fault::StartedBeforeCreated);
    }
    if before(item.finished, created) {
        return Some(Fault::FinishedBeforeCreated);
    }
    if item.started.is_some_and(|s| before(item.finished, s)) {
        return Some(Fault::FinishedBeforeStarted);
    }
    if before(item.removed, created) {
        return Some(Fault::RemovedBeforeCreated);
    }
    let after = |day: Option<Date>| day.zip(item.removed).is_some_and(|(d, r)| d > r);
    if after(item.started) || after(item.finished) {
        return Some(Fault::WorkedAfterRemoval);
    }
    let bad = |p: f64| !p.is_finite() || p < 0.0;
    (measure == Measure::Points && item.points.is_some_and(bad)).then_some(Fault::BadPoints)
}

fn entry(item: &WorkItem, measure: Measure, as_of: Date) -> Entry {
    let known = |day: Option<Date>| day.filter(|&d| d <= as_of).map(Date::day_number);
    let finished = known(item.finished);
    Entry {
        id: item.id.clone(),
        size: match measure {
            Measure::Items => 1.0,
            Measure::Points => item.points.unwrap_or(0.0),
        },
        created: item.created.day_number(),
        started: known(item.started),
        finished,
        // Finished work stays, whenever it was taken out (`DLV-007`).
        removed: known(item.removed).filter(|_| finished.is_none()),
    }
}

impl Delivery {
    /// Checks the records for this range and measure.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidInterval`] for `to` or `as_of` before `from`,
    /// [`ModelError::LimitExceeded`] for too many records or days,
    /// [`ModelError::DuplicateId`], and [`ModelError::Overflow`] for points whose sum no number
    /// can hold.
    pub fn new(
        items: &[WorkItem],
        range: DeliveryRange,
        measure: Measure,
    ) -> Result<Delivery, ModelError> {
        if range.to < range.from || range.as_of < range.from {
            return Err(ModelError::InvalidInterval { index: 0 });
        }
        if items.len() > ITEMS {
            return Err(ModelError::LimitExceeded {
                limit: "delivery.items",
            });
        }
        if range.to.day_number() - range.from.day_number() >= DAYS {
            return Err(ModelError::LimitExceeded {
                limit: "delivery.days",
            });
        }
        let mut seen = HashSet::with_capacity(items.len());
        let mut audit = Audit::default();
        let mut entries = Vec::with_capacity(items.len());
        let mut total = 0.0;
        for item in items {
            if !seen.insert(&item.id) {
                return Err(ModelError::DuplicateId {
                    id: item.id.clone(),
                });
            }
            if let Some(why) = fault(item, measure) {
                audit.left_out.push((item.id.clone(), why));
            } else if item.created > range.as_of {
                audit.later += 1;
            } else {
                let entry = entry(item, measure, range.as_of);
                total += entry.size;
                note(&mut audit, item, &entry, measure);
                entries.push(entry);
            }
        }
        if !f64::is_finite(total) {
            return Err(ModelError::Overflow);
        }
        Ok(Delivery {
            range,
            measure,
            entries,
            audit,
        })
    }

    /// The range.
    pub fn range(&self) -> DeliveryRange {
        self.range
    }

    /// The measure.
    pub fn measure(&self) -> Measure {
        self.measure
    }

    /// What was left out and what else a reader should know.
    pub fn audit(&self) -> &Audit {
        &self.audit
    }
}

fn note(audit: &mut Audit, item: &WorkItem, entry: &Entry, measure: Measure) {
    audit.counted += 1;
    if item.reopened {
        audit.reopened.push(item.id.clone());
    }
    if entry.finished.is_some() && entry.started.is_none() {
        audit.without_start.push(item.id.clone());
    }
    if measure == Measure::Points && item.points.is_none() {
        audit.without_points.push(item.id.clone());
    }
}
