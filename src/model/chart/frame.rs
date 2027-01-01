//! The layout of a chart in the values of the plot engine: its layers, and the viewport that
//! shows everything (`CHT-003`, `CHT-004`).
//!
//! The layers may hold other positions than the data: on an axis of categories the band `i`
//! covers `i` to `i + 1`, several bar series stand side by side in it, and a step has a corner
//! before each sample. Nothing reports a value from a layer (`CHT-008`).

use std::collections::BTreeSet;
use std::sync::Arc;

use super::second::from_zero;
use super::smooth::smooth;
use super::spec::{ChartSpec, Mark, Series, Stacking};
use super::stack::{Placed, Places};
use crate::model::base::{Id, ModelError};
use crate::model::plot::{
    Along, Axis, Bubbles, Layer, Ribbon, Sample, Samples, Spans, Viewport, Window,
};

/// The part of a category that its bars take, and of the distance between samples.
pub(super) const BAR_SHARE: f64 = 0.8;
pub(super) const DAY_MS: f64 = 86_400_000.0;
/// The room above and below the data, as a part of their height.
const HEADROOM: f64 = 0.05;
/// The room beside the data on an axis of numbers or times, as a part of their width: a line that
/// begins on the axis is hard to tell from it, and the edge would cut a point.
pub(crate) const BESIDE: f64 = 0.05;
/// The same beside bubbles, and above and below them, where a plot is mostly shorter.
const BESIDE_BUBBLES: f64 = 0.08;
const ABOVE_BUBBLES: f64 = 0.15;

/// The width of the bars of a series and how far they stand from the middle of their place.
pub(super) fn bar(spec: &ChartSpec, series: &Series) -> (f64, f64) {
    if spec.categories().is_some() {
        // Hidden series keep their place, so that the others do not move.
        if spec.stacks(Mark::Bars) {
            // The stacks of both value axes stand side by side.
            let bars = || spec.all_series().iter().filter(|s| s.mark == Mark::Bars);
            if bars().all(|s| s.second == series.second) {
                return (BAR_SHARE, 0.0);
            }
            let side = if series.second { 0.25 } else { -0.25 };
            return (BAR_SHARE / 2.0, BAR_SHARE * side);
        }
        let bars = || spec.all_series().iter().filter(|s| s.mark == Mark::Bars);
        let count = bars().count().max(1);
        let slot = bars().position(|s| s.id == series.id).unwrap_or(0);
        let width = BAR_SHARE / count as f64;
        return (width, -BAR_SHARE / 2.0 + width * (slot as f64 + 0.5));
    }
    // The bars of a stack are as wide as the narrowest of them needs.
    let stacked = spec.stacks(Mark::Bars);
    let of = |s: &&Series| s.id == series.id || (stacked && s.mark == Mark::Bars);
    let mut at: Vec<f64> = spec
        .all_series()
        .iter()
        .filter(of)
        .flat_map(|s| s.samples.iter().map(|s| s.x))
        .collect();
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

/// The width of the bars of a series, in the values of the axis that they stand on.
pub(crate) fn bar_width(spec: &ChartSpec, series: &Series) -> f64 {
    bar(spec, series).0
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

/// The width of the largest bubble of a chart, and the least of any, in points.
const LARGEST: f64 = 44.0;
const LEAST: f64 = 4.0;

/// The width of each bubble, whose area is in proportion to its value over all bubbles of the
/// chart, so that hiding a series changes no other one.
fn bubble_sizes(spec: &ChartSpec, series: &Series) -> Arc<[f32]> {
    let all = spec.all_series().iter().filter_map(|s| s.sizes.as_ref());
    let most = all.flat_map(|s| s.iter().copied()).fold(0.0, f64::max);
    let size = |v: &f64| {
        let part = if most > 0.0 { v / most } else { 0.0 };
        (LARGEST * part.sqrt()).max(LEAST) as f32
    };
    series
        .sizes
        .iter()
        .flat_map(|s| s.iter().map(size))
        .collect()
}

/// Where the values of one series are drawn.
struct Drawn<'a> {
    spec: &'a ChartSpec,
    series: &'a Series,
    places: &'a Places,
}

impl Drawn<'_> {
    /// Whether the values are drawn as they are.
    fn same(&self) -> bool {
        !self.spec.is_leftward() && !self.series.second
    }

    fn value(&self, value: f64) -> f64 {
        self.places.drawn(self.series, value)
    }

    /// The samples at the middle of their category, moved by `offset`, at the scale of their
    /// value axis; as they are where nothing of that applies.
    fn samples(&self, samples: &Samples, offset: f64) -> Samples {
        let shift = match self.spec.categories() {
            Some(_) => 0.5 + offset,
            None if self.same() => return samples.clone(),
            None => 0.0,
        };
        let place = |s: &Sample| Sample {
            x: s.x + shift,
            y: s.y.map(|y| self.value(y)),
        };
        samples.iter().map(place).collect()
    }

    fn base(&self, base: &Arc<[f64]>) -> Arc<[f64]> {
        if self.same() {
            return Arc::clone(base);
        }
        base.iter().map(|&v| self.value(v)).collect()
    }

    /// The lowest and the highest value of each sample.
    fn ranges(&self, ranges: &Arc<[Range]>) -> Arc<[Range]> {
        if self.same() {
            return Arc::clone(ranges);
        }
        let turned = |&(low, high): &(f64, f64)| {
            let (a, b) = (self.value(low), self.value(high));
            (a.min(b), a.max(b))
        };
        ranges.iter().map(|r| r.as_ref().map(turned)).collect()
    }
}

/// The layer of a series that is not drawn from zero or has more than one value per sample.
fn spread_layer(drawn: &Drawn<'_>, placed: Option<&Placed>) -> Option<Layer> {
    let (spec, series) = (drawn.spec, drawn.series);
    let id = series.id.clone();
    let zeros = || series.samples.iter().map(|_| 0.0).collect::<Arc<[f64]>>();
    let layer = match (series.mark, placed) {
        (Mark::Bars, placed) if placed.is_some() || spec.is_horizontal() => {
            let (width, offset) = bar(spec, series);
            let (tops, base) = placed.map_or_else(
                || (&series.samples, zeros()),
                |p| (&p.tops, drawn.base(&p.base)),
            );
            let spans = Spans {
                samples: drawn.samples(tops, offset),
                base,
                width,
                across: spec.is_horizontal(),
            };
            Layer::spans(id, spans)
        }
        (Mark::Area, Some(p)) => {
            let ribbon = Ribbon {
                samples: drawn.samples(&p.tops, 0.0),
                base: drawn.base(&p.base),
                edged: false,
            };
            Layer::ribbon(id, ribbon)
        }
        (Mark::Band, _) => {
            let lows = series.ranges.iter().flat_map(|r| r.iter());
            let ribbon = Ribbon {
                samples: drawn.samples(&series.samples, 0.0),
                base: lows
                    .map(|r| r.map_or(0.0, |(low, _)| drawn.value(low)))
                    .collect(),
                edged: true,
            };
            Layer::ribbon(id, ribbon)
        }
        (Mark::Bubbles, _) => {
            let bubbles = Bubbles {
                samples: drawn.samples(&series.samples, 0.0),
                sizes: bubble_sizes(spec, series),
            };
            Layer::bubbles(id, bubbles)
        }
        (Mark::Points, _) if spec.is_horizontal() => {
            let turned = |s: &Sample| Sample {
                x: drawn.value(s.y.unwrap_or(0.0)),
                y: s.y.map(|_| s.x + 0.5),
            };
            Layer::scatter(id, series.samples.iter().map(turned).collect()).ok()?
        }
        _ => return None,
    };
    Some(layer)
}

fn series_layer(
    drawn: &Drawn<'_>,
    placed: Option<&Placed>,
    hidden: &BTreeSet<Id>,
) -> Result<Layer, ModelError> {
    let (spec, series) = (drawn.spec, drawn.series);
    if hidden.contains(&series.id) {
        // An empty layer keeps the number of the series, and so its look.
        return series.layer(Samples::from(Vec::new()), 1.0);
    }
    let (width, offset) = match series.mark {
        Mark::Bars => bar(spec, series),
        _ => (1.0, 0.0),
    };
    let layer = match spread_layer(drawn, placed) {
        Some(layer) => layer,
        None if series.mark == Mark::Step => {
            let corners = stepped(&series.samples, series.bridged).into();
            series.layer(drawn.samples(&corners, offset), width)?
        }
        None => {
            // The end of a part of a stack instead of its value.
            let samples = placed.map_or(&series.samples, |p| &p.tops);
            let course = match &series.course {
                Some(course) => Some(course.clone()),
                None => series
                    .smooth
                    .then(|| smooth(samples, series.bridged).into()),
            };
            let line = course.as_ref().unwrap_or(samples);
            let mut layer = series.layer(drawn.samples(line, offset), width)?;
            if course.is_some() {
                layer = layer.through(drawn.samples(samples, offset));
            }
            match series.marked {
                true => layer.marked(drawn.samples(samples, offset)),
                false => layer,
            }
        }
    };
    let layer = match &series.ranges {
        Some(ranges) if series.mark != Mark::Band => {
            layer.with_ranges(drawn.ranges(ranges), spec.is_horizontal())
        }
        _ => layer,
    };
    let layer = match spec.color_of(series) {
        Some(number) => layer.colored_as(number),
        None => layer,
    };
    Ok(match spec.compared_lines() {
        Some((of, to)) if of.id == series.id && !hidden.contains(&to.id) => {
            layer.against(to.samples.clone())
        }
        _ => layer,
    })
}

/// For each category the lowest and the highest of the shown points, if the chart connects them.
fn joins(spec: &ChartSpec, hidden: &BTreeSet<Id>) -> Option<Arc<[(f64, f64, f64)]>> {
    if !spec.is_connected() {
        return None;
    }
    let count = spec.categories()?.len();
    let mut ends: Vec<Range> = vec![None; count];
    let shown = spec.all_series().iter().filter(|s| !hidden.contains(&s.id));
    for sample in shown.flat_map(|s| s.samples.iter()) {
        if let (Some(y), Some(end)) = (sample.y, ends.get_mut(sample.x as usize)) {
            add(end, y, spec.y().plot_axis());
        }
    }
    let placed = (0_u32..).zip(ends);
    let join = placed.filter_map(|(i, end)| end.map(|(a, b)| (f64::from(i) + 0.5, a, b)));
    let join = join.filter(|(_, a, b)| a < b);
    let turned = |(at, a, b): (f64, f64, f64)| {
        if spec.is_leftward() {
            (at, -b, -a)
        } else {
            (at, a, b)
        }
    };
    Some(join.map(turned).collect())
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
    let places = Places::of(spec, hidden);
    let references = spec.references().iter().map(|r| {
        let by = if r.along == Along::X { shift } else { 0.0 };
        let along = match (r.along, spec.is_horizontal()) {
            (Along::X, false) | (Along::Y, true) => Along::X,
            _ => Along::Y,
        };
        if r.along == Along::Y {
            let (a, b) = (places.drawn_first(r.from), places.drawn_first(r.to));
            return Layer::reference(r.id.clone(), along, a.min(b), a.max(b));
        }
        Layer::reference(r.id.clone(), along, r.from + by, r.to + by)
    });
    // The lines between the points of a category lie below all of them.
    let joins = joins(spec, hidden);
    let series = spec.all_series().iter().enumerate().map(|(n, s)| {
        let drawn = Drawn {
            spec,
            series: s,
            places: &places,
        };
        let layer = series_layer(&drawn, places.get(n), hidden)?;
        Ok(match &joins {
            Some(joins) if n == 0 => layer
                .with_ends()
                .joining(Arc::clone(joins), spec.is_horizontal()),
            Some(_) => layer.with_ends(),
            None => layer,
        })
    });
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
    let bubbles = shown.iter().any(|s| s.mark == Mark::Bubbles);
    let beside = if bubbles { BESIDE_BUBBLES } else { BESIDE };
    let range = range.map(|(low, high)| match high > low {
        true => wider(axis, (low, high), beside),
        false => (low, high),
    });
    or_no_data(axis, range.and_then(|(a, b)| Window::readable(axis, a, b)))
}

/// The range with a part of its width more on each side, as wide as the axis shows it. At the end
/// of the numbers there is only the room that is left, or none where no window would be as wide.
pub(crate) fn wider(axis: Axis, (low, high): (f64, f64), part: f64) -> (f64, f64) {
    let (from, to) = if axis == Axis::Log {
        let pad = (high.log10() - low.log10()) * part;
        (
            10f64.powf(low.log10() - pad).max(f64::MIN_POSITIVE),
            10f64.powf(high.log10() + pad).min(f64::MAX),
        )
    } else {
        let pad = (high - low) * part;
        ((low - pad).max(-f64::MAX), (high + pad).min(f64::MAX))
    };
    if (to - from).is_finite() {
        (from, to)
    } else {
        (low, high)
    }
}

/// The upper end of an axis of shares whose last line lies at 100.
const ABOVE_LINES: f64 = 103.0;

fn y_window(spec: &ChartSpec, shown: &[&Series], places: &Places) -> Option<Window> {
    let axis = spec.y().plot_axis();
    let shares = |(number, series): (usize, &Series)| {
        // The values of a second axis lie within the steps of the first, unless they fall below
        // zero.
        let above = || {
            let mut ends = series.samples.iter().filter_map(|s| s.y);
            ends.all(|y| y >= 0.0) && places.get(number).is_none()
        };
        !shown.iter().any(|s| s.id == series.id)
            || (!series.second && spec.stacks(series.mark))
            || (series.second && series.ranges.is_none() && above())
    };
    let all = || spec.all_series().iter().enumerate();
    if spec.stacking() == Stacking::Shares && !shown.is_empty() && all().all(shares) {
        // The last line lies at the whole; half of it and of its markers would be cut off there.
        let lines = shown.iter().any(|s| s.mark == Mark::Line && !s.second);
        let top = if lines { ABOVE_LINES } else { 100.0 };
        let (from, to) = (places.drawn_first(0.0), places.drawn_first(top));
        return Window::new(from.min(to), from.max(to)).ok();
    }
    let mut range = None;
    for (number, series) in spec.all_series().iter().enumerate() {
        if !shown.iter().any(|s| s.id == series.id) {
            continue;
        }
        let samples = places.get(number).map_or(&series.samples, |p| &p.tops);
        for y in samples.iter().filter_map(|s| s.y) {
            add(&mut range, places.drawn(series, y), axis);
        }
        for y in series
            .course
            .iter()
            .flat_map(|c| c.iter())
            .filter_map(|s| s.y)
        {
            add(&mut range, places.drawn(series, y), axis);
        }
        for &(low, high) in series.ranges.iter().flat_map(|r| r.iter().flatten()) {
            add(&mut range, places.drawn(series, low), axis);
            add(&mut range, places.drawn(series, high), axis);
        }
    }
    let headroom = if shown.iter().any(|s| s.mark == Mark::Bubbles) {
        ABOVE_BUBBLES
    } else {
        HEADROOM
    };
    for r in spec.references().iter().filter(|r| r.along == Along::Y) {
        add(&mut range, places.drawn_first(r.from), axis);
        add(&mut range, places.drawn_first(r.to), axis);
    }
    let Some((mut low, mut high)) = range else {
        return or_no_data(axis, None);
    };
    let zero = shown.iter().any(|s| from_zero(spec, s));
    if axis == Axis::Log {
        if high > low {
            (low, high) = wider(axis, (low, high), headroom);
        }
    } else {
        if zero {
            low = low.min(0.0);
            high = high.max(0.0);
        }
        let pad = (high - low) * headroom;
        // The bars and areas stand on the edge where the data do not cross zero.
        if !(zero && low == 0.0) {
            low -= pad;
        }
        if !(zero && high == 0.0) {
            high += pad;
        }
    }
    // The room beside values at the end of the numbers stays within them.
    let (low, high) = (low.max(-f64::MAX), high.min(f64::MAX));
    or_no_data(axis, Window::readable(axis, low, high))
}

/// The viewport that shows all data of the shown series and all reference marks; `None` only for
/// values too far apart for one window on either axis and no window without data either.
pub(crate) fn home(spec: &ChartSpec, hidden: &BTreeSet<Id>) -> Option<Viewport> {
    let shown: Vec<&Series> = spec
        .all_series()
        .iter()
        .filter(|s| !hidden.contains(&s.id))
        .collect();
    let x = x_window(spec, &shown)?;
    let y = y_window(spec, &shown, &Places::of(spec, hidden))?;
    Some(if spec.is_horizontal() {
        Viewport { x: y, y: x }
    } else {
        Viewport { x, y }
    })
}
