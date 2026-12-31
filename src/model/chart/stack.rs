//! Where the values of stacked series stand (`STK-001` to `STK-006`): each bar or area starts where
//! the one below it ends, as values or as shares of their sum.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use super::second::Placing;
use super::spec::{ChartSpec, Mark, Series, Stacking, stack_of};
use crate::model::base::{Id, ModelError};
use crate::model::plot::{Sample, Samples};

/// The place of each value of one series.
#[derive(Clone, Debug)]
pub(crate) struct Placed {
    /// Where each value ends, at the x of the host's sample.
    pub(crate) tops: Samples,
    /// Where it starts.
    pub(crate) base: Arc<[f64]>,
}

/// The places of the stacked series of a chart, by their number; `None` for the others.
#[derive(Clone, Debug, Default)]
pub(crate) struct Places {
    series: Vec<Option<Placed>>,
    /// The sum of the values at each x, for each group of [`group`].
    totals: [HashMap<u64, f64>; GROUPS],
    /// Where the values of each value axis stand on the scale that is drawn.
    placing: Placing,
}

/// Bars, areas and lines, each at the first and at the second value axis.
const GROUPS: usize = 6;

/// The bits of an x, the same for both zeros.
fn key(x: f64) -> u64 {
    (x + 0.0).to_bits()
}

/// The stack that a series belongs to, where the chart has one for its mark.
fn group(spec: &ChartSpec, series: &Series) -> Option<usize> {
    let mark = stack_of(series.mark).filter(|_| spec.stacks(series.mark))?;
    Some(2 * mark + usize::from(series.second))
}

impl Places {
    /// The places of the shown series. A missing value takes no room.
    pub(crate) fn of(spec: &ChartSpec, hidden: &BTreeSet<Id>) -> Places {
        let mut places = Places::stacked(spec, hidden);
        places.placing = if spec.is_leftward() {
            Placing::turned()
        } else if spec.second_axis().is_none() {
            Placing::default()
        } else if hidden.is_empty() {
            Placing::of(spec, &places)
        } else {
            // From all series, so that hiding one moves no other (`CHT-006`).
            Placing::of(spec, &Places::stacked(spec, &BTreeSet::new()))
        };
        places
    }

    fn stacked(spec: &ChartSpec, hidden: &BTreeSet<Id>) -> Places {
        let all = spec.all_series();
        let mut places = Places {
            series: vec![None; all.len()],
            ..Places::default()
        };
        if spec.stacking() == Stacking::None {
            return places;
        }
        let stacked = || {
            let shown = all
                .iter()
                .enumerate()
                .filter(|(_, s)| !hidden.contains(&s.id));
            shown.filter_map(|(n, s)| group(spec, s).map(|g| (n, g, s)))
        };
        for (_, g, series) in stacked() {
            for s in series.samples.iter() {
                *places.totals[g].entry(key(s.x)).or_default() += s.y.unwrap_or(0.0);
            }
        }
        // How far each stack reaches up and down.
        let mut reached: [HashMap<u64, [f64; 2]>; GROUPS] = Default::default();
        for (n, g, series) in stacked() {
            let mut base = Vec::with_capacity(series.samples.len());
            let mut tops = Vec::with_capacity(series.samples.len());
            for s in series.samples.iter() {
                let ends = reached[g].entry(key(s.x)).or_default();
                let value = s.y.unwrap_or(0.0);
                let end = &mut ends[usize::from(value < 0.0)];
                let from = *end;
                *end += value;
                let scaled = |v: f64| match spec.stacking() {
                    Stacking::Shares => share(v, places.totals[g].get(&key(s.x)).copied()),
                    _ => v,
                };
                base.push(scaled(from));
                tops.push(Sample {
                    x: s.x,
                    y: s.y.map(|_| scaled(*end)),
                });
            }
            places.series[n] = Some(Placed {
                tops: tops.into(),
                base: base.into(),
            });
        }
        places
    }

    pub(crate) fn get(&self, number: usize) -> Option<&Placed> {
        self.series.get(number)?.as_ref()
    }

    /// The sum of the stack that the sample of this series belongs to.
    pub(crate) fn total(&self, spec: &ChartSpec, series: &Series, x: f64) -> Option<f64> {
        self.totals[group(spec, series)?].get(&key(x)).copied()
    }

    /// The sums of all stacks at this place.
    pub(crate) fn all_totals(&self, x: f64) -> impl Iterator<Item = f64> + '_ {
        self.totals
            .iter()
            .filter_map(move |t| t.get(&key(x)).copied())
    }

    /// Where a value of a series, or the end of its part of a stack, is on the scale that is
    /// drawn.
    pub(crate) fn drawn(&self, series: &Series, value: f64) -> f64 {
        self.placing.drawn(series.second, value)
    }

    /// The same for a value at the first axis, such as that of a reference mark.
    pub(crate) fn drawn_first(&self, value: f64) -> f64 {
        self.placing.drawn(false, value)
    }

    /// The scales of the value axes.
    pub(crate) fn placing(&self) -> Placing {
        self.placing
    }

    /// Whether every sum and place is a number that can be drawn.
    fn finite(&self) -> bool {
        let sums = self.totals.iter().flat_map(HashMap::values);
        let ends = self.series.iter().flatten().flat_map(|p| p.tops.iter());
        sums.copied()
            .chain(ends.filter_map(|s| s.y))
            .all(f64::is_finite)
    }
}

/// `value` as a percentage of `total`; nothing of nothing is nothing.
pub(crate) fn share(value: f64, total: Option<f64>) -> f64 {
    match total {
        Some(total) if total > 0.0 => (value / total * 100.0).clamp(0.0, 100.0),
        _ => 0.0,
    }
}

/// Whether two series have samples at the same places, each after the one before.
pub(super) fn same_places(a: &Series, b: &Series) -> Result<(), ModelError> {
    let rises = |s: &Samples| s.windows(2).position(|p| p[0].x >= p[1].x);
    if let Some(at) = rises(&a.samples) {
        return Err(ModelError::OutOfOrder { index: at + 1 });
    }
    let differs = a
        .samples
        .iter()
        .zip(b.samples.iter())
        .position(|(a, b)| a.x != b.x);
    let short = a.samples.len().min(b.samples.len());
    match differs.or((a.samples.len() != b.samples.len()).then_some(short)) {
        Some(index) => Err(ModelError::OutOfOrder { index }),
        None => Ok(()),
    }
}

/// The rules of a stack (`errors` of `stacked-charts`).
pub(super) fn check(spec: &ChartSpec) -> Result<(), ModelError> {
    if spec.stacking() == Stacking::None {
        return Ok(());
    }
    if spec.y().kind == super::spec::AxisKind::Log {
        return Err(ModelError::InvalidDomain);
    }
    let of = |mark: Mark| {
        let all = spec.all_series().iter();
        all.filter(move |s| s.mark == mark && spec.stacks(mark))
    };
    let flat = [Mark::Area, Mark::Line];
    let negative = |s: &Series| s.samples.iter().any(|s| s.y.is_some_and(|y| y < 0.0));
    let no_negative = spec.stacking() == Stacking::Shares;
    if flat
        .iter()
        .any(|&m| of(m).any(|s| s.bridged || negative(s)))
        || (no_negative && of(Mark::Bars).any(negative))
        || of(Mark::Bars)
            .chain(flat.into_iter().flat_map(of))
            .any(|s| s.ranges.is_some() || s.smooth || s.course.is_some())
    {
        return Err(ModelError::InvalidDomain);
    }
    for (mark, second) in flat.into_iter().flat_map(|m| [(m, false), (m, true)]) {
        let of = || of(mark).filter(|s| s.second == second);
        if let Some(first) = of().next() {
            of().try_for_each(|other| same_places(first, other))?;
        }
    }
    if Places::of(spec, &BTreeSet::new()).finite() {
        Ok(())
    } else {
        Err(ModelError::Overflow)
    }
}
