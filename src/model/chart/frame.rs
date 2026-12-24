//! The layout of a chart in the values of the plot engine: its layers, and the viewport that
//! shows everything (`CHT-003`, `CHT-004`).
//!
//! The layers may hold other positions than the data: on an axis of categories the band `i`
//! covers `i` to `i + 1`, several bar series stand side by side in it, and a step has a corner
//! before each sample. Nothing reports a value from a layer (`CHT-008`).

use std::collections::BTreeSet;

use super::spec::{ChartSpec, Mark, Series};
use crate::model::base::{Id, ModelError};
use crate::model::plot::{Along, Axis, Layer, Sample, Samples, Viewport, Window};

/// The part of a category that its bars take, and of the distance between samples.
pub(super) const BAR_SHARE: f64 = 0.8;
pub(super) const DAY_MS: f64 = 86_400_000.0;
/// The room above and below the data, as a part of their height.
const HEADROOM: f64 = 0.05;
/// The room beside points, as a part of the width, so that the edge cuts none.
pub(super) const BESIDE_POINTS: f64 = 0.02;

/// The width of the bars of a series and how far they stand from the middle of their place.
pub(super) fn bar(spec: &ChartSpec, series: &Series) -> (f64, f64) {
    if spec.categories().is_some() {
        // Hidden series keep their place, so that the others do not move.
        let bars = || spec.all_series().iter().filter(|s| s.mark == Mark::Bars);
        let count = bars().count().max(1);
        let slot = bars().position(|s| s.id == series.id).unwrap_or(0);
        let width = BAR_SHARE / count as f64;
        return (width, -BAR_SHARE / 2.0 + width * (slot as f64 + 0.5));
    }
    let mut at: Vec<f64> = series.samples.iter().map(|s| s.x).collect();
    at.sort_by(f64::total_cmp);
    let least = at
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .filter(|&d| d > 0.0 && d.is_finite())
        .fold(f64::INFINITY, f64::min);
    let unit = if spec.x().plot_axis() == Axis::Time {
        DAY_MS
    } else {
        1.0
    };
    let least = if least.is_finite() { least } else { unit };
    (BAR_SHARE * least, 0.0)
}

/// Where the sample at `x` of a series is drawn.
pub(crate) fn drawn_x(spec: &ChartSpec, series: &Series, x: f64) -> f64 {
    match spec.categories() {
        Some(_) if series.mark == Mark::Bars => x + 0.5 + bar(spec, series).1,
        Some(_) => x + 0.5,
        None => x,
    }
}

/// The corners of a step: before each sample one with the value that held until then.
pub(super) fn stepped(samples: &[Sample], bridged: bool) -> Vec<Sample> {
    let mut out = Vec::with_capacity(samples.len() * 2);
    let mut held = None;
    for &sample in samples.iter().filter(|s| !bridged || s.y.is_some()) {
        if held.is_some() {
            out.push(Sample {
                x: sample.x,
                y: held,
            });
        }
        out.push(sample);
        held = sample.y;
    }
    out
}

fn series_layer(spec: &ChartSpec, series: &Series, shown: bool) -> Result<Layer, ModelError> {
    let categories = spec.categories().is_some();
    let (width, offset) = match series.mark {
        Mark::Bars => bar(spec, series),
        _ => (1.0, 0.0),
    };
    let samples: Samples = if !shown {
        // An empty layer keeps the number of the series, and so its look.
        Samples::from(Vec::new())
    } else {
        let samples = match series.mark {
            Mark::Step => stepped(&series.samples, series.bridged).into(),
            _ => series.samples.clone(),
        };
        if categories {
            samples
                .iter()
                .map(|s| Sample {
                    x: s.x + 0.5 + offset,
                    y: s.y,
                })
                .collect()
        } else {
            samples
        }
    };
    series.layer(samples, width)
}

/// The layers of a chart from the bottom up: the references, then the series.
///
/// The caller has checked the description.
pub(crate) fn layers(spec: &ChartSpec, hidden: &BTreeSet<Id>) -> Result<Vec<Layer>, ModelError> {
    let shift = if spec.categories().is_some() {
        0.5
    } else {
        0.0
    };
    let references = spec.references().iter().map(|r| {
        let by = if r.along == Along::X { shift } else { 0.0 };
        Layer::reference(r.id.clone(), r.along, r.from + by, r.to + by)
    });
    let series = spec
        .all_series()
        .iter()
        .map(|s| series_layer(spec, s, !hidden.contains(&s.id)));
    references.chain(series).collect()
}

/// A range of values, or none yet.
type Range = Option<(f64, f64)>;

pub(super) fn add(range: &mut Range, value: f64, axis: Axis) {
    if value.is_finite() && (axis != Axis::Log || value > 0.0) {
        let (low, high) = range.unwrap_or((value, value));
        *range = Some((low.min(value), high.max(value)));
    }
}

/// The window from `low` to `high`, wider where they are one value.
pub(super) fn window(axis: Axis, (low, high): (f64, f64)) -> Option<Window> {
    if high > low {
        return Window::new(low, high).ok();
    }
    let (low, high) = match axis {
        Axis::Log => (low / 2.0, low * 2.0),
        Axis::Time => (low - DAY_MS / 2.0, low + DAY_MS / 2.0),
        _ => {
            let half = (low.abs() * 1e-12).max(0.5);
            (low - half, low + half)
        }
    };
    Window::new(low, high).ok()
}

/// The window of an axis without data.
fn no_data(axis: Axis) -> (f64, f64) {
    match axis {
        Axis::Log => (1.0, 10.0),
        Axis::Time => (0.0, DAY_MS),
        _ => (0.0, 1.0),
    }
}

pub(super) fn or_no_data(axis: Axis, window: Option<Window>) -> Option<Window> {
    let (start, end) = no_data(axis);
    window.or_else(|| Window::new(start, end).ok())
}

fn x_window(spec: &ChartSpec, shown: &[&Series]) -> Option<Window> {
    let axis = spec.x().plot_axis();
    if let Some(names) = spec.categories() {
        return Window::new(0.0, names.len().max(1) as f64).ok();
    }
    let mut range = None;
    for series in shown {
        let half = match series.mark {
            Mark::Bars => bar(spec, series).0 / 2.0,
            _ => 0.0,
        };
        for sample in series.samples.iter() {
            add(&mut range, sample.x - half, axis);
            add(&mut range, sample.x + half, axis);
        }
    }
    for r in spec.references().iter().filter(|r| r.along == Along::X) {
        add(&mut range, r.from, axis);
        add(&mut range, r.to, axis);
    }
    if shown.iter().any(|s| s.mark == Mark::Points) {
        range = range.map(|r| wider(axis, r, BESIDE_POINTS));
    }
    or_no_data(axis, range.and_then(|r| window(axis, r)))
}

/// The range with a part of its width more on each side, as wide as the axis shows it.
pub(super) fn wider(axis: Axis, (low, high): (f64, f64), part: f64) -> (f64, f64) {
    if axis == Axis::Log {
        let pad = (high.log10() - low.log10()) * part;
        return (
            10f64.powf(low.log10() - pad),
            10f64.powf(high.log10() + pad),
        );
    }
    let pad = (high - low) * part;
    (low - pad, high + pad)
}

fn y_window(spec: &ChartSpec, shown: &[&Series]) -> Option<Window> {
    let axis = spec.y().plot_axis();
    let mut range = None;
    for series in shown {
        for y in series.samples.iter().filter_map(|s| s.y) {
            add(&mut range, y, axis);
        }
    }
    for r in spec.references().iter().filter(|r| r.along == Along::Y) {
        add(&mut range, r.from, axis);
        add(&mut range, r.to, axis);
    }
    let Some((mut low, mut high)) = range else {
        return or_no_data(axis, None);
    };
    let zero = shown
        .iter()
        .any(|s| matches!(s.mark, Mark::Bars | Mark::Area));
    if axis == Axis::Log {
        if high > low {
            (low, high) = wider(axis, (low, high), HEADROOM);
        }
    } else {
        if zero {
            low = low.min(0.0);
            high = high.max(0.0);
        }
        let pad = (high - low) * HEADROOM;
        // The bars and areas stand on the edge where the data do not cross zero.
        if !(zero && low == 0.0) {
            low -= pad;
        }
        if !(zero && high == 0.0) {
            high += pad;
        }
    }
    or_no_data(axis, window(axis, (low, high)))
}

/// The viewport that shows all data of the shown series and all reference marks; `None` only for
/// values too far apart for one window on either axis and no window without data either.
pub(crate) fn home(spec: &ChartSpec, hidden: &BTreeSet<Id>) -> Option<Viewport> {
    let shown: Vec<&Series> = spec
        .all_series()
        .iter()
        .filter(|s| !hidden.contains(&s.id))
        .collect();
    Some(Viewport {
        x: x_window(spec, &shown)?,
        y: y_window(spec, &shown)?,
    })
}
