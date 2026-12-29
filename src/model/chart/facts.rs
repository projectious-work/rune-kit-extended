//! What can be asked about the data of a chart: the values at a place, the summary and the
//! table (`CHT-007`, `CHT-010` to `CHT-012`).

use std::collections::{BTreeSet, VecDeque};
use std::sync::Arc;

use super::spec::{ChartSpec, Series};
use crate::model::base::Id;
use crate::model::plot::{Sample, Samples, Scale};

/// How near to a place a sample must be drawn, in points.
const NEAR: f32 = 8.0;
/// The mark of a cell without a sample.
const ABSENT: u64 = u64::MAX;

/// The order of the samples of each series by x; `None` for samples that are in order already.
#[derive(Clone, Debug, Default)]
pub(crate) struct Orders(Vec<Option<Arc<[u32]>>>);

impl Orders {
    pub(crate) fn of(spec: &ChartSpec) -> Orders {
        let order = |series: &Series| {
            let samples = &series.samples;
            let sorted = samples.windows(2).all(|p| p[0].x <= p[1].x);
            (!sorted).then(|| {
                let mut order: Vec<u32> = (0..samples.len() as u32).collect();
                order.sort_by(|&a, &b| samples[a as usize].x.total_cmp(&samples[b as usize].x));
                order.into()
            })
        };
        Orders(spec.all_series().iter().map(order).collect())
    }

    /// The samples of the series at `n` in the order of x, equal ones in the order of the data.
    pub(crate) fn along<'a>(&'a self, series: &'a Series, n: usize) -> Along<'a> {
        Along {
            samples: &series.samples,
            order: self.0.get(n).and_then(|o| o.as_deref()),
        }
    }
}

/// One series seen in the order of x.
#[derive(Clone, Copy)]
pub(crate) struct Along<'a> {
    samples: &'a [Sample],
    order: Option<&'a [u32]>,
}

impl Along<'_> {
    pub(crate) fn len(&self) -> usize {
        self.samples.len()
    }

    /// The position in the data of the sample at place `at` of the order.
    pub(crate) fn index(&self, at: usize) -> usize {
        self.order.map_or(at, |o| o[at] as usize)
    }

    pub(crate) fn sample(&self, at: usize) -> Sample {
        self.samples[self.index(at)]
    }

    /// The place in the order of the sample at `index` of the data.
    pub(crate) fn place(&self, index: usize) -> Option<usize> {
        match self.order {
            None => (index < self.len()).then_some(index),
            Some(o) => o.iter().position(|&i| i as usize == index),
        }
    }

    /// The first place whose x is at least `x`.
    pub(crate) fn from(&self, x: f64) -> usize {
        let (mut low, mut high) = (0, self.len());
        while low < high {
            let middle = low + (high - low) / 2;
            if self.sample(middle).x < x {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low
    }

    /// The places of the two samples nearest to `x`: the first at or after it, and the first of
    /// those at the x before it.
    fn around(&self, x: f64) -> [Option<usize>; 2] {
        let after = self.from(x);
        let before = after.checked_sub(1).map(|p| self.from(self.sample(p).x));
        [before, (after < self.len()).then_some(after)]
    }
}

/// The value of one series at a place.
#[derive(Clone, Debug, PartialEq)]
pub struct SeriesValue {
    /// The series.
    pub series: Id,
    /// Its sample there, as the host gave it; a missing value stays missing. `None` if the
    /// series has no sample that near.
    pub sample: Option<Sample>,
}

/// How x values are matched with a place.
pub(crate) enum Reach {
    /// The same category.
    Category,
    /// The nearest, at most 8 points away along an axis of this length; any without a length.
    Points(Scale, f32),
}

/// For each shown series, the sample nearest to `x` within reach, and its place in the data.
pub(crate) fn values_at(
    spec: &ChartSpec,
    orders: &Orders,
    hidden: &BTreeSet<Id>,
    reach: &Reach,
    x: f64,
) -> Vec<(SeriesValue, Option<usize>)> {
    spec.all_series()
        .iter()
        .enumerate()
        .filter(|(_, s)| !hidden.contains(&s.id))
        .map(|(n, series)| {
            let along = orders.along(series, n);
            let distance = |at: &usize| {
                let sample = along.sample(*at).x;
                match reach {
                    Reach::Category => {
                        let same = sample == x.round();
                        same.then_some(0.0)
                    }
                    Reach::Points(scale, length) if *length > 0.0 => {
                        let points =
                            (scale.position(sample, *length) - scale.position(x, *length)).abs();
                        (points <= NEAR).then_some(f64::from(points))
                    }
                    Reach::Points(..) => Some((sample - x).abs()),
                }
            };
            let sample = along
                .around(match reach {
                    Reach::Category => x.round(),
                    Reach::Points(..) => x,
                })
                .into_iter()
                .flatten()
                .filter_map(|at| distance(&at).map(|d| (d, along.index(at), along.sample(at))))
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let value = SeriesValue {
                series: series.id.clone(),
                sample: sample.map(|(_, _, sample)| sample),
            };
            (value, sample.map(|(_, index, _)| index))
        })
        .collect()
}

/// The facts of one series. Ties go to the earliest sample.
#[derive(Clone, Debug, PartialEq)]
pub struct SeriesSummary {
    /// The series.
    pub id: Id,
    /// Its title.
    pub title: String,
    /// How many of its samples have a value.
    pub count: usize,
    /// How many have none.
    pub missing: usize,
    /// The smallest value.
    pub smallest: Option<Sample>,
    /// The largest value.
    pub largest: Option<Sample>,
    /// The value with the lowest x.
    pub first: Option<Sample>,
    /// The value with the highest x.
    pub last: Option<Sample>,
}

impl SeriesSummary {
    pub(crate) fn of(series: &Series, along: Along<'_>) -> SeriesSummary {
        let mut facts = SeriesSummary {
            id: series.id.clone(),
            title: series.title.clone(),
            count: 0,
            missing: 0,
            smallest: None,
            largest: None,
            first: None,
            last: None,
        };
        if series.samples.is_indexed() {
            // Appended samples have their facts at hand (`LIV-006`).
            let found = series.samples.facts(0..along.len()).0;
            let sample = |at: usize| series.samples.get(at).copied();
            facts.count = found.present;
            facts.missing = found.missing;
            facts.first = found.first.and_then(sample);
            facts.last = found.last.and_then(sample);
            facts.smallest = found.low.and_then(|(_, at)| sample(at));
            facts.largest = found.high.and_then(|(_, at)| sample(at));
            return facts;
        }
        for at in 0..along.len() {
            let sample = along.sample(at);
            let Some(y) = sample.y else {
                facts.missing += 1;
                continue;
            };
            facts.count += 1;
            facts.first = facts.first.or(Some(sample));
            facts.last = Some(sample);
            if facts.smallest.and_then(|s| s.y).is_none_or(|low| y < low) {
                facts.smallest = Some(sample);
            }
            if facts.largest.and_then(|s| s.y).is_none_or(|high| y > high) {
                facts.largest = Some(sample);
            }
        }
        facts
    }
}

/// The facts of the shown series, computed from all their data (`CHT-010`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartSummary {
    /// One for each shown series, in the order of the chart.
    pub series: Vec<SeriesSummary>,
    /// The lowest and highest x of the shown series.
    pub x: Option<(f64, f64)>,
}

impl ChartSummary {
    pub(crate) fn of(spec: &ChartSpec, orders: &Orders, hidden: &BTreeSet<Id>) -> ChartSummary {
        let mut out = ChartSummary::default();
        let shown = spec.all_series().iter().enumerate();
        for (n, series) in shown.filter(|(_, s)| !hidden.contains(&s.id)) {
            let along = orders.along(series, n);
            if along.len() > 0 {
                let (low, high) = (along.sample(0).x, along.sample(along.len() - 1).x);
                let (a, b) = out.x.unwrap_or((low, high));
                out.x = Some((a.min(low), b.max(high)));
            }
            out.series.push(SeriesSummary::of(series, along));
        }
        out
    }
}

/// What a cell of the table holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChartCell {
    /// The series has no sample at this x.
    Absent,
    /// It has one without a value.
    Missing,
    /// Its value.
    Value(f64),
}

/// The data of the shown series as rows of one x value each, in ascending order (`CHT-011`).
/// It keeps positions into the host's samples and copies no value.
#[derive(Clone, Debug, Default)]
pub struct ChartTable {
    columns: Vec<Id>,
    samples: Vec<Samples>,
    /// The x of each row.
    xs: VecDeque<f64>,
    /// Row by row, the position of the sample of each column, counted from the first sample
    /// that the series ever had.
    cells: VecDeque<u64>,
}

impl ChartTable {
    pub(crate) fn of(spec: &ChartSpec, orders: &Orders, hidden: &BTreeSet<Id>) -> ChartTable {
        let shown: Vec<(usize, &Series)> = spec
            .all_series()
            .iter()
            .enumerate()
            .filter(|(_, s)| !hidden.contains(&s.id))
            .collect();
        let columns: Vec<Along<'_>> = shown.iter().map(|&(n, s)| orders.along(s, n)).collect();
        let mut table = ChartTable {
            columns: shown.iter().map(|(_, s)| s.id.clone()).collect(),
            samples: shown.iter().map(|(_, s)| s.samples.clone()).collect(),
            xs: VecDeque::new(),
            cells: VecDeque::new(),
        };
        table.merge(&columns, vec![0; shown.len()]);
        table
    }

    /// Adds rows for the samples of each column from its place in `next` on.
    fn merge(&mut self, columns: &[Along<'_>], mut next: Vec<usize>) {
        let dropped: Vec<u64> = self.samples.iter().map(Samples::dropped).collect();
        loop {
            let x = columns
                .iter()
                .zip(&next)
                .filter(|(c, at)| **at < c.len())
                .map(|(c, &at)| c.sample(at).x)
                .min_by(f64::total_cmp);
            let Some(x) = x else { break };
            self.xs.push_back(x);
            // A series with several samples at one x gives several rows.
            for ((column, at), dropped) in columns.iter().zip(&mut next).zip(&dropped) {
                if *at < column.len() && column.sample(*at).x == x {
                    self.cells.push_back(column.index(*at) as u64 + dropped);
                    *at += 1;
                } else {
                    self.cells.push_back(ABSENT);
                }
            }
        }
    }

    /// Removes the rows from `x` on and lets go of the samples, which are about to change from
    /// there on.
    pub(crate) fn release_from(&mut self, x: f64) {
        let rows = self.xs.partition_point(|&at| at < x);
        self.xs.truncate(rows);
        self.cells.truncate(rows * self.columns.len());
        self.samples.clear();
    }

    /// Takes the samples of the columns again, ordered by x, after [`ChartTable::release_from`]:
    /// rows from `x` on, and none that the history no longer holds. `cut` is the largest first
    /// x of a series that lost samples.
    pub(crate) fn resume(&mut self, series: &[Series], x: f64, cut: Option<f64>) {
        let shown: Vec<&Series> = self
            .columns
            .iter()
            .filter_map(|id| series.iter().find(|s| &s.id == id))
            .collect();
        self.samples = shown.iter().map(|s| s.samples.clone()).collect();
        let orders = Orders::default();
        let columns: Vec<Along<'_>> = shown.iter().map(|s| orders.along(s, 0)).collect();
        let next = shown
            .iter()
            .map(|s| s.samples.partition_point(|v| v.x < x))
            .collect();
        self.merge(&columns, next);
        if let Some(cut) = cut {
            self.forget(cut);
        }
    }

    /// Removes the rows up to `x` whose samples were all dropped.
    fn forget(&mut self, x: f64) {
        let width = self.columns.len();
        let rows = self.xs.partition_point(|&at| at <= x);
        let kept: Vec<usize> = (0..rows)
            .filter(|&row| (0..width).any(|column| self.sample(row, column).is_some()))
            .collect();
        if kept.len() == rows {
            return;
        }
        let xs: Vec<f64> = kept.iter().map(|&row| self.xs[row]).collect();
        let cells: Vec<u64> = kept
            .iter()
            .flat_map(|&row| (0..width).map(move |column| row * width + column))
            .map(|at| self.cells[at])
            .collect();
        self.xs.drain(..rows);
        self.cells.drain(..rows * width);
        xs.into_iter().rev().for_each(|v| self.xs.push_front(v));
        cells
            .into_iter()
            .rev()
            .for_each(|v| self.cells.push_front(v));
    }

    /// The series of the columns.
    pub fn columns(&self) -> &[Id] {
        &self.columns
    }

    /// The number of rows.
    pub fn len(&self) -> usize {
        self.xs.len()
    }

    /// Whether the table has no row.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The place in the data of the sample of a cell.
    pub(crate) fn index(&self, row: usize, column: usize) -> Option<usize> {
        if column >= self.columns.len() || row >= self.len() {
            return None;
        }
        let cell = self.cells[row * self.columns.len() + column];
        let samples = self.samples.get(column)?;
        let at = usize::try_from(cell.checked_sub(samples.dropped())?).ok()?;
        (at < samples.len()).then_some(at)
    }

    fn sample(&self, row: usize, column: usize) -> Option<Sample> {
        let at = self.index(row, column)?;
        self.samples.get(column)?.get(at).copied()
    }

    /// The x value of a row; 0 for a row that the table does not have.
    pub fn x(&self, row: usize) -> f64 {
        self.xs.get(row).copied().unwrap_or(0.0)
    }

    /// The cell of a row and column.
    pub fn cell(&self, row: usize, column: usize) -> ChartCell {
        match self.sample(row, column) {
            None => ChartCell::Absent,
            Some(Sample { y: None, .. }) => ChartCell::Missing,
            Some(Sample { y: Some(y), .. }) => ChartCell::Value(y),
        }
    }
}
