//! Marks between two values (`stacked-charts`, `point-charts`, `band-charts`, `chart-notes`): bars
//! that start where another ends, also from left to right, the area between two lines, bubbles, and
//! what a layer carries beside its own mark.

use std::sync::Arc;

use super::cut::MARGIN;
use super::layer::{Data, Layer};
use super::marks::series_look;
use super::primitive::{END, JOIN, MARKER, MarkerShape, PaintRole, Primitive, StrokePattern};
use super::project::Projection;
use super::samples::Samples;
use super::select::{Selection, to_anchors};
use super::types::Sample;

/// The room between two bars of a stack, and the least height of a bar that gives some up.
const APART: f32 = 1.0;
const LEAST_APART: f32 = 3.0;
/// Half the width of the end of an error bar, and the width of its lines.
const CAP: f32 = 3.0;
const WHISKER: f32 = 1.5;
/// The size of the middle of a bubble, and the width of its outline.
const MIDDLE: f32 = 3.0;
const OUTLINE: f32 = 1.5;
/// How many corners the outline of a round bubble has.
const CORNERS: u32 = 48;
/// The width of the edges of a band.
const EDGE: f32 = 1.5;

/// The lowest and the highest value of an item, or none.
pub(crate) type Range = Option<(f64, f64)>;

/// Bars from a base of their own to the value.
#[derive(Clone, Debug)]
pub(crate) struct Spans {
    /// The place along the axis of the bars, and the value where each bar ends.
    pub(crate) samples: Samples,
    /// The value where each bar starts.
    pub(crate) base: Arc<[f64]>,
    /// The width of a bar.
    pub(crate) width: f64,
    /// Whether the bars run from left to right; then the places are on the y axis.
    pub(crate) across: bool,
}

/// The area between two lines.
#[derive(Clone, Debug)]
pub(crate) struct Ribbon {
    /// The upper line, whose x does not decrease.
    pub(crate) samples: Samples,
    /// The lower line at the same places.
    pub(crate) base: Arc<[f64]>,
    /// Whether the lower line is drawn too; the area of a stack ends at the line below.
    pub(crate) edged: bool,
}

/// A marker per sample with a size of its own.
#[derive(Clone, Debug)]
pub(crate) struct Bubbles {
    pub(crate) samples: Samples,
    /// The width of each, in points.
    pub(crate) sizes: Arc<[f32]>,
}

/// What a layer shows beside its own mark.
#[derive(Clone, Debug, Default)]
pub(super) struct Extras {
    /// The error bar of each item.
    pub(super) ranges: Option<Arc<[Range]>>,
    /// Whether the values are on the x axis.
    pub(super) across: bool,
    /// The line that the area of the difference reaches to, with the places of the layer.
    pub(super) against: Option<Samples>,
    /// The number of the series layer whose color it has instead of its own.
    pub(super) color: Option<usize>,
    /// Lines below the marks that connect values at one place: the place, the lowest and the
    /// highest value.
    pub(super) joins: Option<Arc<[(f64, f64, f64)]>>,
    /// The values of a line that has more places than values, in the order of x: only they are
    /// items.
    pub(super) values: Option<Samples>,
    /// The values of a line that have a marker, in the order of x.
    pub(super) marked: Option<Samples>,
    /// Whether its points are ends of such lines.
    pub(super) ends: bool,
}

/// Gives what a layer drew the color of another one.
pub(super) fn recolor(layer: &Layer, n: usize, drawn: &mut [Primitive]) {
    let Some(other) = layer.extras.color else {
        return;
    };
    let (own, other) = ((n % 256) as u8, (other % 256) as u8);
    for primitive in drawn {
        let role = match primitive {
            Primitive::Rect { role, .. }
            | Primitive::Polyline { role, .. }
            | Primitive::Segment { role, .. }
            | Primitive::Marker { role, .. }
            | Primitive::Area { role, .. }
            | Primitive::Ribbon { role, .. } => role,
        };
        *role = match *role {
            PaintRole::Series(n) if n == own => PaintRole::Series(other),
            PaintRole::Area(n) if n == own => PaintRole::Area(other),
            role => role,
        };
    }
}

fn within(at: f32, length: f32) -> f32 {
    let margin = MARGIN as f32;
    at.clamp(-margin, length + margin)
}

impl Spans {
    /// The bar at `index`, if it has a value and a place.
    pub(super) fn rect(&self, index: usize, p: &Projection) -> Option<[f32; 4]> {
        let sample = self.samples.get(index)?;
        let (from, to) = (self.base.get(index).copied()?, sample.y?);
        let (low, high) = (sample.x - self.width / 2.0, sample.x + self.width / 2.0);
        let rect = if self.across {
            if !p.x.shows(to) || !p.view.y.meets(low, high) {
                return None;
            }
            let (a, b) = (within(p.px(from), p.width), within(p.px(to), p.width));
            let (top, bottom) = (p.py(low), p.py(high));
            [
                a.min(b),
                top.min(bottom),
                (a - b).abs(),
                (bottom - top).abs(),
            ]
        } else {
            if !p.y.shows(to) || !p.x.shows(sample.x) || !p.view.x.meets(low, high) {
                return None;
            }
            let (a, b) = (within(p.py(from), p.height), within(p.py(to), p.height));
            let (left, right) = (p.px(low), p.px(high));
            [left, a.min(b), right - left, (a - b).abs()]
        };
        Some(rect)
    }

    /// The bar as it is drawn: one that starts at another gives up a point to stand apart.
    fn drawn(&self, index: usize, p: &Projection) -> Option<[f32; 4]> {
        let [x, y, w, h] = self.rect(index, p)?;
        let base = self.base.get(index).copied().unwrap_or(0.0);
        let rises = self.samples.get(index)?.y? >= base;
        let long = if self.across { w } else { h };
        if base == 0.0 || long < LEAST_APART {
            return Some([x, y, w, h]);
        }
        Some(match (self.across, rises) {
            (true, true) => [x + APART, y, w - APART, h],
            (true, false) => [x, y, w - APART, h],
            (false, true) => [x, y, w, h - APART],
            (false, false) => [x, y + APART, w, h - APART],
        })
    }

    /// Where the value of the item is, as x and y of the plot.
    pub(super) fn sample(&self, index: usize) -> Option<Sample> {
        let sample = *self.samples.get(index)?;
        if !self.across {
            return Some(sample);
        }
        sample.y.map(|value| Sample {
            x: value,
            y: Some(sample.x),
        })
    }

    pub(super) fn select(&self, p: &Projection) -> Vec<usize> {
        (0..self.samples.len())
            .filter(|&i| self.rect(i, p).is_some())
            .collect()
    }

    pub(super) fn hit(&self, [x, y]: [f32; 2], p: &Projection) -> Option<usize> {
        (0..self.samples.len()).rev().find(|&i| {
            self.rect(i, p).is_some_and(|[left, top, w, h]| {
                x >= left && x <= left + w && y >= top && y <= top + h
            })
        })
    }
}

impl Bubbles {
    pub(super) fn size(&self, index: usize) -> f32 {
        self.sizes.get(index).copied().unwrap_or(0.0)
    }

    pub(super) fn select(&self, p: &Projection) -> Vec<usize> {
        let mut seen: Vec<usize> = (0..self.samples.len())
            .filter(|&i| {
                let Some(y) = p.shown(&self.samples[i]) else {
                    return false;
                };
                let (x, y, r) = (p.px(self.samples[i].x), p.py(y), self.size(i) / 2.0);
                x + r >= 0.0 && x - r <= p.width && y + r >= 0.0 && y - r <= p.height
            })
            .collect();
        // The largest first, so that no bubble hides a smaller one.
        seen.sort_by(|&a, &b| self.size(b).total_cmp(&self.size(a)));
        seen
    }

    /// The smallest bubble under the point; one smaller than a marker is hit like a marker.
    pub(super) fn hit(&self, at: [f32; 2], p: &Projection) -> Option<usize> {
        let under = |&i: &usize| {
            p.shown(&self.samples[i]).is_some_and(|y| {
                let away = (p.px(self.samples[i].x) - at[0]).hypot(p.py(y) - at[1]);
                away <= (self.size(i) / 2.0).max(7.0)
            })
        };
        (0..self.samples.len())
            .filter(under)
            .min_by(|&a, &b| self.size(a).total_cmp(&self.size(b)))
    }

    fn push(&self, index: usize, n: usize, p: &Projection, out: &mut Vec<Primitive>) {
        let Some(y) = p.shown(&self.samples[index]) else {
            return;
        };
        let (role, _, shape) = series_look(n);
        let at = [p.px(self.samples[index].x), p.py(y)];
        let size = self.size(index);
        if size > MIDDLE {
            out.push(Primitive::Marker {
                at,
                size,
                shape,
                role: PaintRole::Area((n % 256) as u8),
            });
            out.push(Primitive::Polyline {
                points: outline(at, size / 2.0, shape),
                width: OUTLINE,
                pattern: StrokePattern::Solid,
                role,
            });
        }
        out.push(Primitive::Marker {
            at,
            size: MIDDLE,
            shape,
            role,
        });
    }
}

/// The closed outline of a marker of this half width.
fn outline([x, y]: [f32; 2], r: f32, shape: MarkerShape) -> Vec<[f32; 2]> {
    let corners: Vec<[f32; 2]> = match shape {
        MarkerShape::Circle => (0..=CORNERS)
            .map(|i| {
                let turn = std::f32::consts::TAU * i as f32 / CORNERS as f32;
                [turn.cos(), turn.sin()]
            })
            .collect(),
        MarkerShape::Square => vec![
            [-1.0, -1.0],
            [1.0, -1.0],
            [1.0, 1.0],
            [-1.0, 1.0],
            [-1.0, -1.0],
        ],
        MarkerShape::Triangle => vec![[0.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [0.0, -1.0]],
        MarkerShape::Diamond => vec![
            [0.0, -1.0],
            [1.0, 0.0],
            [0.0, 1.0],
            [-1.0, 0.0],
            [0.0, -1.0],
        ],
    };
    corners
        .into_iter()
        .map(|[cx, cy]| [x + cx * r, y + cy * r])
        .collect()
}

/// A place with the upper and the lower line there, in points.
type Rung = [f64; 3];

/// The rungs between the edges around the plot, with one on an edge that lies between two.
fn cut_rungs(rungs: &[Rung], width: f32) -> Vec<Rung> {
    let (left, right) = (-MARGIN, f64::from(width) + MARGIN);
    let inside = |r: &Rung| r[0] >= left && r[0] <= right;
    let mut out: Vec<Rung> = rungs.iter().take(1).copied().filter(inside).collect();
    for pair in rungs.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        for edge in [left, right] {
            if a[0] < edge && edge < b[0] {
                let t = (edge - a[0]) / (b[0] - a[0]);
                out.push([edge, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]);
            }
        }
        if inside(&b) {
            out.push(b);
        }
    }
    out
}

fn rungs(
    samples: &[Sample],
    lower: impl Fn(usize) -> Option<f64>,
    run: &[usize],
    p: &Projection,
) -> Vec<Rung> {
    let all: Vec<Rung> = run
        .iter()
        .filter_map(|&i| {
            let y = p.shown(&samples[i])?;
            let [x, upper] = p.exact(samples[i].x, y);
            let low = lower(i)?;
            // A logarithmic axis has no place for zero: the area reaches its lower edge.
            let low = if p.y.shows(low) {
                p.exact(samples[i].x, low)[1]
            } else {
                f64::from(p.height)
            };
            Some([x, upper, low])
        })
        .collect();
    cut_rungs(&all, p.width)
}

fn ribbon(rungs: &[Rung], role: PaintRole) -> Primitive {
    let line = |which: usize| {
        let far = 1e6;
        rungs
            .iter()
            .map(|r| [r[0] as f32, r[which].clamp(-far, far) as f32])
            .collect()
    };
    Primitive::Ribbon {
        upper: line(1),
        lower: line(2),
        role,
    }
}

fn push_ribbon(
    r: &Ribbon,
    runs: &[Vec<usize>],
    n: usize,
    p: &Projection,
    out: &mut Vec<Primitive>,
) {
    let (role, pattern, _) = series_look(n);
    for run in runs {
        let run = if pattern == StrokePattern::Solid || run.len() < 2 {
            run.clone()
        } else {
            to_anchors(&r.samples, run, p)
        };
        let mut all = rungs(&r.samples, |i| r.base.get(i).copied(), &run, p);
        if let [only] = all[..] {
            // A single value between two gaps is as wide as an edge.
            let half = f64::from(EDGE);
            all = vec![
                [only[0] - half, only[1], only[2]],
                [only[0] + half, only[1], only[2]],
            ];
        }
        if all.is_empty() {
            continue;
        }
        out.push(ribbon(&all, PaintRole::Area((n % 256) as u8)));
        let edges = if r.edged { &[1, 2][..] } else { &[1] };
        for &which in edges {
            out.push(Primitive::Polyline {
                points: all
                    .iter()
                    .map(|r| [r[0] as f32, r[which].clamp(-1e6, 1e6) as f32])
                    .collect(),
                width: if r.edged { EDGE } else { OUTLINE },
                pattern,
                role,
            });
        }
    }
}

/// The area between a line and another one, cut where they cross.
fn push_difference(
    samples: &[Sample],
    against: &[Sample],
    runs: &[Vec<usize>],
    p: &Projection,
    out: &mut Vec<Primitive>,
) {
    let lower = |i: usize| against.get(i).and_then(|s| s.y);
    // Where the other line has no value there is no difference.
    for run in runs
        .iter()
        .flat_map(|run| run.split(|&i| lower(i).is_none()))
    {
        let all = rungs(samples, lower, run, p);
        let mut piece: Vec<Rung> = Vec::new();
        // Points grow downwards, so the line is above where its number is the smaller one.
        let above = |r: &Rung| r[1] <= r[2];
        let mut side = None;
        for rung in all {
            if let Some(before) = piece.last().copied()
                && side.is_some_and(|s| s != above(&rung))
                && rung[1] != rung[2]
            {
                let (a, b) = (before[1] - before[2], rung[1] - rung[2]);
                let t = a / (a - b);
                let y = before[1] + (rung[1] - before[1]) * t;
                let meet = [before[0] + (rung[0] - before[0]) * t, y, y];
                piece.push(meet);
                out.push(ribbon(&piece, side_role(side)));
                piece = vec![meet];
                side = None;
            }
            if side.is_none() && rung[1] != rung[2] {
                side = Some(above(&rung));
            }
            piece.push(rung);
        }
        if piece.len() > 1 {
            out.push(ribbon(&piece, side_role(side)));
        }
    }
}

fn side_role(above: Option<bool>) -> PaintRole {
    if above == Some(false) {
        PaintRole::Below
    } else {
        PaintRole::Above
    }
}

/// The marks of the layers of this file.
pub(super) fn push(
    data: &Data,
    selection: &Selection,
    n: usize,
    p: &Projection,
    out: &mut Vec<Primitive>,
) {
    match (data, selection) {
        (Data::Spans(spans), Selection::Items(items)) => {
            let (role, _, _) = series_look(n);
            let rects = items.iter().filter_map(|&i| spans.drawn(i, p));
            out.extend(rects.map(|rect| Primitive::Rect { rect, role }));
        }
        (Data::Bubbles(bubbles), Selection::Items(items)) => {
            items.iter().for_each(|&i| bubbles.push(i, n, p, out));
        }
        (Data::Ribbon(ribbon), Selection::Runs(runs)) => push_ribbon(ribbon, runs, n, p, out),
        _ => {}
    }
}

/// Makes the points of a layer that are the ends of connections larger.
pub(super) fn enlarge(layer: &Layer, drawn: &mut [Primitive]) {
    if !layer.extras.ends {
        return;
    }
    for primitive in drawn {
        if let Primitive::Marker { size, .. } = primitive {
            *size = END;
        }
    }
}

/// What a layer shows below its own mark: the area of a difference.
pub(super) fn push_under(
    layer: &Layer,
    selection: &Selection,
    p: &Projection,
    out: &mut Vec<Primitive>,
) {
    for &(place, low, high) in layer.extras.joins.iter().flat_map(|j| j.iter()) {
        let at = |value: f64| {
            if layer.extras.across {
                [within(p.px(value), p.width), p.py(place)]
            } else {
                [p.px(place), within(p.py(value), p.height)]
            }
        };
        out.push(Primitive::Segment {
            from: at(low),
            to: at(high),
            width: JOIN,
            role: PaintRole::Join,
        });
    }
    if let (Data::Line(samples), Some(against), Selection::Runs(runs)) =
        (&layer.data, &layer.extras.against, selection)
    {
        push_difference(samples, against, runs, p, out);
    }
}

/// The least distance between the markers of a line, in widths of a marker.
const MARKS_APART: f32 = 1.5;

/// The markers at the values of a line, if they have room beside each other.
fn push_marked(samples: &[Sample], n: usize, p: &Projection, out: &mut Vec<Primitive>) {
    let (role, _, shape) = series_look(n);
    let most = (p.width / (MARKER * MARKS_APART)).max(1.0) as usize + 1;
    let from = samples.partition_point(|s| p.px(s.x) < -MARKER);
    let seen = || {
        let rest = samples[from..].iter();
        rest.take_while(|s| p.px(s.x) <= p.width + MARKER)
    };
    if seen().take(most + 1).count() > most {
        return;
    }
    let point = |sample: &Sample| {
        let at = [p.px(sample.x), p.py(p.shown(sample)?)];
        (-MARKER..=p.height + MARKER).contains(&at[1]).then_some(at)
    };
    out.extend(seen().filter_map(point).map(|at| Primitive::Marker {
        at,
        size: MARKER,
        shape,
        role,
    }));
}

/// What a layer shows above its own mark: the markers of a line and the error bars.
pub(super) fn push_over(
    layer: &Layer,
    selection: &Selection,
    n: usize,
    p: &Projection,
    out: &mut Vec<Primitive>,
) {
    if let Some(samples) = &layer.extras.marked {
        push_marked(samples, n, p, out);
    }
    let Some(ranges) = &layer.extras.ranges else {
        return;
    };
    let samples = match &layer.data {
        Data::Line(s) | Data::Scatter(s) => s,
        Data::Bars(s, _) => s,
        Data::Spans(s) => &s.samples,
        _ => return,
    };
    // The points of bars from left to right hold the value as x and the place as y.
    let turned = matches!(layer.data, Data::Scatter(_));
    let mut whisker = |i: usize| {
        let (Some(sample), Some(Some((low, high)))) = (samples.get(i), ranges.get(i)) else {
            return;
        };
        let place = if layer.extras.across && turned {
            sample.y.unwrap_or(0.0)
        } else {
            sample.x
        };
        out.extend(
            bar_of(place, *low, *high, layer.extras.across, p)
                .into_iter()
                .flatten(),
        );
    };
    match selection {
        Selection::Items(items) => items.iter().for_each(|&i| whisker(i)),
        Selection::Runs(runs) => runs.iter().flatten().for_each(|&i| whisker(i)),
    }
}

fn bar_of(place: f64, low: f64, high: f64, across: bool, p: &Projection) -> Option<[Primitive; 3]> {
    let line = |from, to| Primitive::Segment {
        from,
        to,
        width: WHISKER,
        role: PaintRole::Whisker,
    };
    let scale = if across { p.x } else { p.y };
    if !scale.shows(high) {
        return None;
    }
    if across {
        let y = p.py(place);
        let from = if p.x.shows(low) {
            within(p.px(low), p.width)
        } else {
            0.0
        };
        let to = within(p.px(high), p.width);
        return Some([
            line([from, y], [to, y]),
            line([from, y - CAP], [from, y + CAP]),
            line([to, y - CAP], [to, y + CAP]),
        ]);
    }
    let x = p.px(place);
    let from = if p.y.shows(low) {
        within(p.py(low), p.height)
    } else {
        p.height
    };
    let to = within(p.py(high), p.height);
    Some([
        line([x, from], [x, to]),
        line([x - CAP, from], [x + CAP, from]),
        line([x - CAP, to], [x + CAP, to]),
    ])
}

impl Layer {
    fn unchecked(id: crate::model::base::Id, data: Data) -> Layer {
        Layer {
            id,
            data,
            bridged: false,
            look: super::layer::CandleLook::default(),
            period: None,
            extras: Extras::default(),
        }
    }

    /// Bars from a base of their own. The caller has checked that places, values and bases are
    /// finite and of one number, and that the width is positive.
    pub(crate) fn spans(id: crate::model::base::Id, spans: Spans) -> Layer {
        Layer::unchecked(id, Data::Spans(spans))
    }

    /// The area between two lines. The caller has checked that the places do not decrease and
    /// that all values are finite.
    pub(crate) fn ribbon(id: crate::model::base::Id, ribbon: Ribbon) -> Layer {
        Layer::unchecked(id, Data::Ribbon(ribbon))
    }

    /// Markers with sizes of their own. The caller has checked that all values are finite.
    pub(crate) fn bubbles(id: crate::model::base::Id, bubbles: Bubbles) -> Layer {
        Layer::unchecked(id, Data::Bubbles(bubbles))
    }

    /// The same layer with an error bar per item, along the x axis if `across`.
    pub(crate) fn with_ranges(mut self, ranges: Arc<[Range]>, across: bool) -> Layer {
        self.extras.ranges = Some(ranges);
        self.extras.across = across;
        self
    }

    /// The same layer with its points as the ends of connections.
    pub(crate) fn with_ends(mut self) -> Layer {
        self.extras.ends = true;
        self
    }

    /// The same layer above lines that connect values at one place, along the x axis if
    /// `across`.
    pub(crate) fn joining(mut self, joins: Arc<[(f64, f64, f64)]>, across: bool) -> Layer {
        self.extras.joins = Some(joins);
        self.extras.across = across;
        self
    }

    /// The same line, whose items are these values, in the order of x.
    pub(crate) fn through(mut self, values: Samples) -> Layer {
        self.extras.values = Some(values);
        self
    }

    /// The same line with a marker at each of these values, whose x does not decrease.
    pub(crate) fn marked(mut self, samples: Samples) -> Layer {
        self.extras.marked = Some(samples);
        self
    }

    /// The same layer in the color of the `number`-th series layer.
    pub(crate) fn colored_as(mut self, number: usize) -> Layer {
        self.extras.color = Some(number);
        self
    }

    /// The same line with the area between it and another one that has samples at the same
    /// places.
    pub(crate) fn against(mut self, other: Samples) -> Layer {
        self.extras.against = Some(other);
        self
    }
}
