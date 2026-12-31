//! Appending to the series of a chart, and where a chart that follows its data looks
//! (`live-charts`).

use std::collections::BTreeSet;

use super::frame::{BAR_SHARE, DAY_MS, or_no_data, wider};
use super::spec::{ChartSpec, Mark, Series};
use crate::model::base::{Id, ModelError};
use crate::model::plot::{Along, Axis, Put, Sample, Samples, Viewport, Window};

/// The room that a y window gets on each side when it has to move (`LIV-021`).
const ROOM: f64 = 0.1;
/// The least share of a y window that the values take before it moves (`LIV-021`).
const LEAST_FILL: f64 = 0.5;
/// The room beside the points of a live chart, as a part of the width. A chart that follows its data
/// ends at the newest value, so it has no more.
const BESIDE_POINTS: f64 = 0.02;
/// The narrowest window of a time axis.
const MINUTE_MS: f64 = 60_000.0;

/// How a live chart keeps its data and follows them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Live {
    /// The most samples that each series keeps (`LIV-004`); all without it.
    pub history: Option<usize>,
    /// How much of x is in view while following: in x units, in decades on a logarithmic axis.
    /// All data without it (`LIV-010`).
    pub span: Option<f64>,
}

impl Live {
    /// No history limit and all data in view.
    pub fn new() -> Live {
        Live::default()
    }

    /// Keeps at most `samples` in each series.
    #[must_use]
    pub fn history(mut self, samples: usize) -> Live {
        self.history = Some(samples);
        self
    }

    /// Shows the last `width` of x while following.
    #[must_use]
    pub fn span(mut self, width: f64) -> Live {
        self.span = Some(width);
        self
    }

    fn check(self) -> Result<(), ModelError> {
        let span = self.span.is_none_or(|w| w.is_finite() && w > 0.0);
        let ok = self.history != Some(0) && span;
        ok.then_some(()).ok_or(ModelError::InvalidDomain)
    }
}

/// What one call of appending did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Appended {
    /// Samples at an x that was not there.
    pub added: usize,
    /// Samples that replaced one at their x.
    pub replaced: usize,
    /// Samples that the history limit dropped, old ones and late ones.
    pub dropped: usize,
}

/// What a call changed, beside the samples.
#[derive(Clone, Debug, Default)]
pub(crate) struct Change {
    pub(crate) appended: Appended,
    /// The samples added to each series.
    pub(crate) added: Vec<usize>,
    /// The largest first x of a series that lost samples.
    pub(crate) cut: Option<f64>,
}

/// What a chart keeps to be appended to.
#[derive(Clone, Debug)]
pub(crate) struct Feed {
    pub(crate) live: Live,
    /// The smallest distance between two samples of each series so far, for bars.
    least: Vec<f64>,
    /// The corners and samples of each step series.
    steps: Vec<Option<Samples>>,
    /// Samples read and written by all calls.
    pub(crate) work: u64,
}

/// The smallest positive distance of the sample at `at` to its neighbours, at most `least`.
fn nearer(samples: &[Sample], at: usize, least: f64) -> f64 {
    let around = samples.get(at.saturating_sub(1)..(at + 2).min(samples.len()));
    let pairs = around.unwrap_or_default().windows(2);
    pairs
        .map(|p| p[1].x - p[0].x)
        .filter(|&d| d > 0.0 && d.is_finite())
        .fold(least, f64::min)
}

impl Feed {
    /// Makes the series of `spec` ready to be appended to.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for categories and for settings that are not positive,
    /// [`ModelError::OutOfOrder`] for a series whose x decreases. Then nothing changes.
    pub(crate) fn new(spec: &mut ChartSpec, live: Live) -> Result<Feed, ModelError> {
        live.check()?;
        if spec.categories().is_some() || !spec.is_plain() {
            return Err(ModelError::InvalidDomain);
        }
        for series in spec.all_series() {
            if let Some(at) = series.samples.windows(2).position(|p| p[1].x < p[0].x) {
                return Err(ModelError::OutOfOrder { index: at + 1 });
            }
        }
        let mut feed = Feed {
            live,
            least: Vec::new(),
            steps: Vec::new(),
            work: 0,
        };
        for series in spec.series_mut() {
            feed.work += series.samples.grow() as u64;
            let least = match series.mark {
                Mark::Bars => (0..series.samples.len()).fold(f64::INFINITY, |least, at| {
                    nearer(&series.samples, at, least)
                }),
                _ => f64::INFINITY,
            };
            feed.least.push(least);
            let corners = (series.mark == Mark::Step).then(|| {
                let mut corners = Samples::from(Vec::new());
                corners.grow();
                feed.work += restep(&mut corners, series, f64::NEG_INFINITY);
                corners
            });
            feed.steps.push(corners);
        }
        let all = spec.series_mut().iter_mut();
        for (series, gone) in all.map(|s| (s, live.history)) {
            if let Some(keep) = gone {
                series.samples.trim(keep);
            }
        }
        for (number, corners) in feed.steps.iter_mut().enumerate() {
            if let Some(corners) = corners {
                trim_corners(corners, &spec.all_series()[number]);
            }
        }
        Ok(feed)
    }

    /// The samples that the plot draws for the series at `number`, and the width of its bars.
    pub(crate) fn drawn(&self, spec: &ChartSpec, number: usize) -> (Samples, Option<f64>) {
        let series = &spec.all_series()[number];
        let samples = match self.steps.get(number) {
            Some(Some(corners)) => corners.clone(),
            _ => series.samples.clone(),
        };
        let width = (series.mark == Mark::Bars).then(|| BAR_SHARE * self.distance(spec, number));
        (samples, width)
    }

    /// The distance that the bars of a series are made for.
    fn distance(&self, spec: &ChartSpec, number: usize) -> f64 {
        let least = self.least.get(number).copied().unwrap_or(f64::INFINITY);
        match spec.x().plot_axis() {
            _ if least.is_finite() => least,
            Axis::Time => DAY_MS,
            _ => 1.0,
        }
    }

    /// Puts the samples of the batch, by the number of their series, into `spec` and applies the
    /// history limit. `current` is an item that moves with its sample. The caller has checked the
    /// batch and released the layers of the plot.
    pub(crate) fn append(
        &mut self,
        spec: &mut ChartSpec,
        batch: &[(usize, &[Sample])],
        mut current: Option<(usize, &mut Option<usize>)>,
    ) -> Change {
        let mut change = Change::default();
        let mut added = vec![0; spec.all_series().len()];
        for &(number, samples) in batch {
            let series = &mut spec.series_mut()[number];
            let mut from = f64::INFINITY;
            for &sample in samples {
                let Some(put) = series.samples.put(sample) else {
                    continue;
                };
                from = from.min(sample.x);
                self.work += 1;
                match put {
                    Put::Replaced(_) => change.appended.replaced += 1,
                    Put::Added(at) => {
                        change.appended.added += 1;
                        added[number] += 1;
                        if let Some((of, index)) = &mut current
                            && *of == number
                            && let Some(index) = index.as_mut().filter(|i| at <= **i)
                        {
                            *index += 1;
                        }
                        if series.mark == Mark::Bars {
                            self.least[number] = nearer(&series.samples, at, self.least[number]);
                        }
                    }
                }
            }
            self.work += series.samples.settle() as u64;
            if let Some(Some(corners)) = self.steps.get_mut(number) {
                self.work += restep(corners, series, from);
            }
        }
        self.trim(spec, &mut change, current);
        change.added = added;
        change
    }

    /// Applies the history limit and moves or clears the current item with its sample.
    fn trim(
        &mut self,
        spec: &mut ChartSpec,
        change: &mut Change,
        mut current: Option<(usize, &mut Option<usize>)>,
    ) {
        let Some(keep) = self.live.history else {
            return;
        };
        for (number, series) in spec.series_mut().iter_mut().enumerate() {
            let gone = series.samples.trim(keep);
            if gone == 0 {
                continue;
            }
            change.appended.dropped += gone;
            let first = series.samples.first().map_or(f64::INFINITY, |s| s.x);
            change.cut = Some(change.cut.map_or(first, |cut| cut.max(first)));
            if let Some((of, index)) = &mut current
                && *of == number
            {
                **index = index.and_then(|i| i.checked_sub(gone));
            }
            if let Some(Some(corners)) = self.steps.get_mut(number) {
                trim_corners(corners, series);
            }
        }
    }
}

/// Makes the corners of a step again from the x `from` on. Returns the samples written.
fn restep(corners: &mut Samples, series: &Series, from: f64) -> u64 {
    let samples = &series.samples;
    let start = samples.partition_point(|s| s.x < from);
    // The value that held until then; across a gap, the last present one.
    let before = samples[..start].iter().rev();
    let mut held = if series.bridged {
        before.filter_map(|s| s.y).next()
    } else {
        samples[..start].last().and_then(|s| s.y)
    };
    corners.cut(from);
    let mut written = 0;
    let kept = samples[start..]
        .iter()
        .filter(|s| !series.bridged || s.y.is_some());
    for &sample in kept {
        if held.is_some() {
            corners.push(Sample {
                x: sample.x,
                y: held,
            });
        }
        corners.push(sample);
        held = sample.y;
        written += 2;
    }
    written + corners.settle() as u64
}

/// Drops the corners before the first sample that the series still has.
fn trim_corners(corners: &mut Samples, series: &Series) {
    let first = series.samples.first().map_or(f64::INFINITY, |s| s.x);
    let mut gone = corners.partition_point(|s| s.x < first);
    // The corner before the first sample holds a value that is gone.
    if corners.get(gone + 1).is_some_and(|next| next.x == first) {
        gone += 1;
    }
    corners.trim(corners.len() - gone);
}

/// How wide a window is, as `Live::span` counts it.
pub(crate) fn width_of(axis: Axis, window: Window) -> f64 {
    if axis == Axis::Log {
        window.end().log10() - window.start().log10()
    } else {
        window.end() - window.start()
    }
}

/// Half the width of the bars of a series, and 0 for other marks.
fn half_bar(feed: &Feed, spec: &ChartSpec, number: usize) -> f64 {
    match spec.all_series()[number].mark {
        Mark::Bars => BAR_SHARE * feed.distance(spec, number) / 2.0,
        _ => 0.0,
    }
}

fn shown<'a>(
    spec: &'a ChartSpec,
    hidden: &'a BTreeSet<Id>,
) -> impl Iterator<Item = (usize, &'a Series)> {
    let all = spec.all_series().iter().enumerate();
    all.filter(|(_, s)| !hidden.contains(&s.id))
}

/// The x window of all data of the shown series and the x references, found from the ends of the
/// series; `None` without any.
pub(crate) fn extent_x(feed: &Feed, spec: &ChartSpec, hidden: &BTreeSet<Id>) -> Option<Window> {
    let axis = spec.x().plot_axis();
    let mut range: Option<(f64, f64)> = None;
    let mut add = |v: f64| {
        if v.is_finite() && (axis != Axis::Log || v > 0.0) {
            let (low, high) = range.unwrap_or((v, v));
            range = Some((low.min(v), high.max(v)));
        }
    };
    for (number, series) in shown(spec, hidden) {
        let half = half_bar(feed, spec, number);
        // A logarithmic axis has no place for samples at zero or below.
        let low = match axis {
            Axis::Log => series.samples.partition_point(|s| s.x <= 0.0),
            _ => 0,
        };
        let ends = [series.samples.get(low), series.samples.last()];
        for sample in ends.into_iter().flatten() {
            add(sample.x - half);
            add(sample.x + half);
        }
    }
    for r in spec.references().iter().filter(|r| r.along == Along::X) {
        add(r.from);
        add(r.to);
    }
    if shown(spec, hidden).any(|(_, s)| s.mark == Mark::Points) {
        range = range.map(|r| wider(axis, r, BESIDE_POINTS));
    }
    let (low, high) = range?;
    Window::readable(axis, low, high)
}

/// The x window while following: all data, or the last `width` of it.
pub(crate) fn follow_x(axis: Axis, all: Window, width: Option<f64>) -> Window {
    let whole = width_of(axis, all);
    let least = if axis == Axis::Time { MINUTE_MS } else { 0.0 };
    let Some(width) = width.or((whole < least).then_some(whole)) else {
        return all;
    };
    let start = match axis {
        Axis::Log => all.end() / 10f64.powf(width),
        _ => all.end() - width,
    };
    // A time axis shows a minute at least.
    let start = match axis {
        Axis::Time => start.min(all.end() - MINUTE_MS),
        _ => start,
    };
    Window::new(start, all.end()).unwrap_or(all)
}

/// The x window of the same width that begins where the data do, for a paused view that the
/// history limit has passed: it began inside the data, which began at `was`, or it holds none of
/// them any more (`LIV-016`). `None` for any other view.
pub(crate) fn back_x(axis: Axis, was: f64, all: Window, view: Window) -> Option<Window> {
    let passed = view.start() >= was || view.end() < all.start();
    if view.start() >= all.start() || !passed {
        return None;
    }
    let width = width_of(axis, view);
    let end = match axis {
        Axis::Log => all.start() * 10f64.powf(width),
        _ => all.start() + width,
    };
    if end >= all.end() {
        return Some(all);
    }
    Window::new(all.start(), end).ok()
}

/// The values in `x` of the shown series and the y references, with whether zero belongs to them.
/// Returns also the samples and blocks read.
fn needed(
    feed: &Feed,
    spec: &ChartSpec,
    hidden: &BTreeSet<Id>,
    x: Window,
) -> (Option<(f64, f64)>, bool, usize) {
    let log = spec.y().plot_axis() == Axis::Log;
    let mut range: Option<(f64, f64)> = None;
    let mut add = |v: f64| {
        if !log || v > 0.0 {
            let (low, high) = range.unwrap_or((v, v));
            range = Some((low.min(v), high.max(v)));
        }
    };
    let (mut zero, mut read) = (false, 0);
    for (number, series) in shown(spec, hidden) {
        let half = half_bar(feed, spec, number);
        let inside = series.samples.between(x.start() - half, x.end() + half);
        // With the neighbours that a line enters and leaves the window from.
        let (facts, cost) = series
            .samples
            .facts(inside.start.saturating_sub(1)..inside.end + 1);
        read += cost;
        let low = if log {
            facts.least_positive
        } else {
            facts.low.map(|l| l.0)
        };
        if let (Some(low), Some((high, _))) = (low, facts.high) {
            add(low);
            add(high);
            zero |= !log && matches!(series.mark, Mark::Bars | Mark::Area);
        }
    }
    for r in spec.references().iter().filter(|r| r.along == Along::Y) {
        add(r.from);
        add(r.to);
    }
    if zero {
        add(0.0);
    }
    (range, zero, read)
}

/// The y window for the values in `x`: `held` while they fit it well, unless `fresh`
/// (`LIV-020`, `LIV-021`).
pub(crate) fn follow_y(
    feed: &mut Feed,
    spec: &ChartSpec,
    hidden: &BTreeSet<Id>,
    x: Window,
    held: Window,
    fresh: bool,
) -> Window {
    let axis = spec.y().plot_axis();
    let (range, zero, read) = needed(feed, spec, hidden, x);
    feed.work += read as u64;
    let Some((low, high)) = range else {
        return held;
    };
    let log = axis == Axis::Log;
    let to = |v: f64| if log { v.log10() } else { v };
    let (a, b) = (to(low), to(high));
    let height = width_of(axis, held);
    let inside = held.start() <= low && high <= held.end();
    if !fresh && inside && b - a >= LEAST_FILL * height {
        return held;
    }
    let pad = (b - a) * ROOM;
    let start = if zero && low == 0.0 { a } else { a - pad };
    let end = if zero && high == 0.0 { b } else { b + pad };
    let from = |v: f64| if log { 10f64.powf(v) } else { v };
    or_no_data(axis, Window::readable(axis, from(start), from(end))).unwrap_or(held)
}

/// The viewport of a chart that follows its data, from the one it has.
pub(crate) fn follow(
    feed: &mut Feed,
    spec: &ChartSpec,
    hidden: &BTreeSet<Id>,
    now: Viewport,
    width: Option<f64>,
    fresh: bool,
) -> Viewport {
    let Some(all) = extent_x(feed, spec, hidden) else {
        return now;
    };
    let x = follow_x(spec.x().plot_axis(), all, width);
    let y = follow_y(feed, spec, hidden, x, now.y, fresh);
    Viewport { x, y }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::chart::{AxisKind, AxisSpec};

    fn at(x: f64, y: f64) -> Sample {
        Sample { x, y: Some(y) }
    }

    fn spec(mark: Mark, samples: Vec<Sample>) -> ChartSpec {
        let axis = || AxisSpec::new("", AxisKind::Linear);
        ChartSpec::new("c", axis(), axis()).series(Series::new(Id::new("a"), "A", mark, samples))
    }

    #[test]
    fn liv002_step_corners_and_bar_width_are_those_of_a_new_chart() {
        let mut live = spec(Mark::Step, vec![at(0.0, 1.0), at(4.0, 2.0)]);
        let mut feed = Feed::new(&mut live, Live::new().history(4)).unwrap();
        let more = [at(8.0, 3.0), at(2.0, 5.0), at(4.0, 7.0), at(10.0, 1.0)];
        feed.append(&mut live, &[(0, &more)], None);
        // 0 is dropped; the corners start at the first sample that is left.
        let corners = feed.drawn(&live, 0).0;
        let want = [
            at(2.0, 5.0),
            at(4.0, 5.0),
            at(4.0, 7.0),
            at(8.0, 7.0),
            at(8.0, 3.0),
            at(10.0, 3.0),
            at(10.0, 1.0),
        ];
        assert_eq!(&*corners, &want);

        let mut bars = spec(Mark::Bars, vec![at(0.0, 1.0), at(10.0, 1.0)]);
        let mut feed = Feed::new(&mut bars, Live::new()).unwrap();
        assert_eq!(feed.drawn(&bars, 0).1, Some(8.0));
        feed.append(&mut bars, &[(0, &[at(5.0, 1.0)])], None);
        assert_eq!(feed.drawn(&bars, 0).1, Some(4.0));
    }

    #[test]
    fn liv021_bars_keep_zero_as_an_edge_and_a_log_axis_is_padded_in_decades() {
        let mut bars = spec(Mark::Bars, vec![at(0.0, 100.0)]);
        let mut feed = Feed::new(&mut bars, Live::new()).unwrap();
        let none = BTreeSet::new();
        let x = Window::new(-1.0, 1.0).unwrap();
        let held = Window::new(0.0, 1.0).unwrap();
        let y = follow_y(&mut feed, &bars, &none, x, held, false);
        assert_eq!((y.start(), y.end()), (0.0, 110.0));

        let axis = |kind| AxisSpec::new("", kind);
        let mut log =
            ChartSpec::new("c", axis(AxisKind::Linear), axis(AxisKind::Log)).series(Series::new(
                Id::new("a"),
                "A",
                Mark::Line,
                vec![at(0.0, 1.0), at(1.0, 100.0)],
            ));
        let mut feed = Feed::new(&mut log, Live::new()).unwrap();
        let held = Window::new(5.0, 6.0).unwrap();
        let y = follow_y(&mut feed, &log, &none, x, held, false);
        assert!((y.start().log10() + 0.2).abs() < 1e-9);
        assert!((y.end().log10() - 2.2).abs() < 1e-9);
    }
}
