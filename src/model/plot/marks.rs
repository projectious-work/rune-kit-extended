//! The look of every item (`mark`), shared by the scene, the overlay and the hit test.

use super::cut::cut;
use super::layer::{CandleLook, Data};
use super::primitive::{AXIS, LINE, MARKER, MarkerShape, PaintRole, Primitive, StrokePattern};
use super::project::Projection;
use super::select::{Selection, to_anchors};
use super::spread;
use super::types::{Along, Candle, Sample, Span};

/// The smallest time between two candles of a layer, found in the data step; `None` with fewer
/// than two.
pub(super) type BodyWidth = Option<i64>;

pub(super) fn body_width(data: &Data) -> BodyWidth {
    let Data::Candles(candles) = data else {
        return None;
    };
    candles
        .windows(2)
        .map(|pair| pair[1].t_ms.saturating_sub(pair[0].t_ms))
        .min()
}

/// How far in x units the body of the candle at `t` reaches to each side of its time: half of
/// 0.7 times the smallest time between two candles, and half a point at least.
pub(super) fn candle_reach(body: BodyWidth, p: &Projection, t: f64) -> f64 {
    let time = body.map_or(0.0, |ms| 0.7 * ms as f64);
    time.max(p.x_units_at(1.0, t)) / 2.0
}

/// The rectangle from `left` to `right` and between two heights, in any order.
fn between(left: f32, right: f32, a: f32, b: f32) -> [f32; 4] {
    [left, a.min(b), right - left, (a - b).abs()]
}

pub(super) fn bar_rect(x: f64, y: f64, width: f64, p: &Projection) -> [f32; 4] {
    let baseline = p.py(0.0).clamp(0.0, p.height);
    between(
        p.px(x - width / 2.0),
        p.px(x + width / 2.0),
        baseline,
        p.py(y),
    )
}

/// The body of a candle that reaches `reach` x units to each side. Each edge is placed by itself,
/// so that a body far wider than the plot still covers it.
pub(super) fn candle_body(c: &Candle, reach: f64, p: &Projection) -> [f32; 4] {
    let t = c.t_ms as f64;
    let [_, top, _, height] = between(0.0, 0.0, p.py(c.open), p.py(c.close));
    // A candle that opened and closed alike stays visible, centred on its value.
    let tall = height.max(1.0);
    let top = top - (tall - height) / 2.0;
    between(p.px(t - reach), p.px(t + reach), top, top + tall)
}

/// Where an interval is drawn: its bar, or for a milestone the square around its marker.
#[derive(Clone, Copy, Debug)]
pub(super) struct IntervalShape {
    pub(super) rect: [f32; 4],
    pub(super) milestone: bool,
}

impl IntervalShape {
    /// `None` if the row is not visible.
    pub(super) fn of(span: Span, row: u32, p: &Projection) -> Option<IntervalShape> {
        let (top, bottom) = p.row(row)?;
        let start = p.px(span.start_ms as f64);
        let milestone = span.start_ms == span.end_ms;
        let rect = if milestone {
            let size = 0.6 * (bottom - top);
            [
                start - size / 2.0,
                (top + bottom) / 2.0 - size / 2.0,
                size,
                size,
            ]
        } else {
            between(start, p.px(span.end_ms as f64), top, bottom)
        };
        Some(IntervalShape { rect, milestone })
    }

    pub(super) fn centre(&self) -> [f32; 2] {
        let [x, y, w, h] = self.rect;
        [x + w / 2.0, y + h / 2.0]
    }

    pub(super) fn primitive(&self, role: PaintRole) -> Primitive {
        if self.milestone {
            Primitive::Marker {
                at: self.centre(),
                size: self.rect[2],
                shape: MarkerShape::Diamond,
                role,
            }
        } else {
            Primitive::Rect {
                rect: self.rect,
                role,
            }
        }
    }
}

/// The look of the n-th series layer.
pub(crate) fn series_look(n: usize) -> (PaintRole, StrokePattern, MarkerShape) {
    const PATTERNS: [StrokePattern; 3] = [
        StrokePattern::Solid,
        StrokePattern::Dashed,
        StrokePattern::Dotted,
    ];
    const SHAPES: [MarkerShape; 4] = [
        MarkerShape::Circle,
        MarkerShape::Square,
        MarkerShape::Triangle,
        MarkerShape::Diamond,
    ];
    (
        PaintRole::Series((n % 256) as u8),
        PATTERNS[n % 3],
        SHAPES[n % 4],
    )
}

fn point(s: &Sample, p: &Projection) -> Option<[f32; 2]> {
    p.shown(s).map(|y| [p.px(s.x), p.py(y)])
}

/// Where the area of a base value ends. A logarithm has no place for zero and below, which is
/// then the lower edge of the plot.
fn base_line(base: f64, p: &Projection) -> f32 {
    if p.y.shows(base) {
        p.py(base).clamp(-1_000.0, p.height + 1_000.0)
    } else {
        p.height
    }
}

/// One run of a line, above its area if it has a `base`.
fn push_run(
    samples: &[Sample],
    run: &[usize],
    base: Option<f64>,
    n: usize,
    p: &Projection,
    out: &mut Vec<Primitive>,
) {
    let (role, pattern, shape) = series_look(n);
    if let &[only] = run {
        out.extend(point(&samples[only], p).map(|at| Primitive::Marker {
            at,
            size: 2.0 * LINE,
            shape,
            role,
        }));
        return;
    }
    let drawn = |run: &[usize]| {
        let exact: Vec<[f64; 2]> = run
            .iter()
            .filter_map(|&i| p.shown(&samples[i]).map(|y| p.exact(samples[i].x, y)))
            .collect();
        cut(&exact, p.width, p.height)
    };
    let points = drawn(run);
    if points.len() > 1 {
        if let Some(base) = base {
            out.push(Primitive::Area {
                points: points.clone(),
                base: base_line(base, p),
                role: PaintRole::Area((n % 256) as u8),
            });
        }
        let points = if pattern == StrokePattern::Solid {
            points
        } else {
            drawn(&to_anchors(samples, run, p))
        };
        out.push(Primitive::Polyline {
            points,
            width: LINE,
            pattern,
            role,
        });
    }
}

fn push_candle(c: &Candle, reach: f64, p: &Projection, out: &mut Vec<Primitive>) {
    let role = if c.close >= c.open {
        PaintRole::Gain
    } else {
        PaintRole::Loss
    };
    let x = p.px(c.t_ms as f64);
    out.push(Primitive::Segment {
        from: [x, p.py(c.high)],
        to: [x, p.py(c.low)],
        width: AXIS,
        role,
    });
    out.push(Primitive::Rect {
        rect: candle_body(c, reach, p),
        role,
    });
}

/// The width of the outline of a hollow body, and the least side of one that can be hollow.
const OUTLINE: f32 = 1.25;
const LEAST_HOLLOW: f32 = 3.5;

fn line(from: [f32; 2], to: [f32; 2], width: f32, role: PaintRole) -> Primitive {
    Primitive::Segment {
        from,
        to,
        width,
        role,
    }
}

/// A candle as an outline or as an OHLC bar (`FIN-014`). The wick of an outline ends at the body,
/// so that the inside stays empty.
fn push_look(c: &Candle, look: CandleLook, reach: f64, p: &Projection, out: &mut Vec<Primitive>) {
    let rising = c.close >= c.open;
    let role = match look {
        CandleLook::Closes => PaintRole::Summary,
        CandleLook::Plain => PaintRole::Axis,
        _ if rising => PaintRole::Gain,
        _ => PaintRole::Loss,
    };
    let x = p.px(c.t_ms as f64);
    let (high, low) = (p.py(c.high), p.py(c.low));
    let [left, mut top, wide, mut tall] = candle_body(c, reach, p);
    // A small rise would look filled, like a fall. A candle with a wick, which a bar from zero
    // has not, is given the height that an outline needs.
    let wick = c.high > c.open.max(c.close) || c.low < c.open.min(c.close);
    let hollow = look == CandleLook::Hollow && c.close > c.open && wide >= LEAST_HOLLOW;
    if hollow && wick && tall < LEAST_HOLLOW {
        top -= (LEAST_HOLLOW - tall) / 2.0;
        tall = LEAST_HOLLOW;
    }
    let body = [left, top, wide, tall];
    if matches!(look, CandleLook::Ohlc | CandleLook::Closes) {
        let stroke = (wide / 4.0).clamp(1.0, 2.0);
        let (open, close) = (p.py(c.open), p.py(c.close));
        out.push(line([x, high], [x, low], stroke, role));
        if look == CandleLook::Ohlc {
            out.push(line([left, open], [x, open], stroke, role));
        }
        out.push(line([x, close], [left + wide, close], stroke, role));
        return;
    }
    if !(hollow && tall >= LEAST_HOLLOW) {
        out.push(line([x, high], [x, low], AXIS, role));
        out.push(Primitive::Rect { rect: body, role });
        return;
    }
    if high < top {
        out.push(line([x, high], [x, top], AXIS, role));
    }
    if low > top + tall {
        out.push(line([x, top + tall], [x, low], AXIS, role));
    }
    out.push(Primitive::Rect { rect: body, role });
    out.push(Primitive::Rect {
        rect: [
            left + OUTLINE,
            top + OUTLINE,
            wide - 2.0 * OUTLINE,
            tall - 2.0 * OUTLINE,
        ],
        role: PaintRole::Background,
    });
}

/// The visible candles of a layer that is not drawn in the plain way.
pub(super) fn push_styled(
    candles: &[Candle],
    look: CandleLook,
    selection: &Selection,
    body: BodyWidth,
    p: &Projection,
    out: &mut Vec<Primitive>,
) {
    let Selection::Items(items) = selection else {
        return;
    };
    for candle in items.iter().filter_map(|&i| candles.get(i)) {
        let reach = candle_reach(body, p, candle.t_ms as f64);
        push_look(candle, look, reach, p, out);
    }
}

/// A line of 1 point where `from` equals `to`, otherwise a band, both as far as they are inside
/// the plot. A value that the axis has no place for counts as its lower edge.
fn push_reference(along: Along, from: f64, to: f64, p: &Projection, out: &mut Vec<Primitive>) {
    let (scale, length) = match along {
        Along::X => (p.x, p.width),
        Along::Y => (p.y, p.height),
    };
    if !scale.shows(to) {
        return;
    }
    let at = |value: f64| match along {
        Along::X => p.px(value),
        Along::Y if scale.shows(value) => p.py(value),
        Along::Y => p.height,
    };
    let role = PaintRole::Annotation;
    if from == to {
        let at = at(from);
        if (0.0..=length).contains(&at) {
            let (from, to) = match along {
                Along::X => ([at, 0.0], [at, p.height]),
                Along::Y => ([0.0, at], [p.width, at]),
            };
            out.push(Primitive::Segment {
                from,
                to,
                width: AXIS,
                role,
            });
        }
        return;
    }
    let (a, b) = (at(from), at(to));
    let (low, high) = (a.min(b).max(0.0), a.max(b).min(length));
    if high > low {
        let rect = match along {
            Along::X => [low, 0.0, high - low, p.height],
            Along::Y => [0.0, low, p.width, high - low],
        };
        out.push(Primitive::Rect { rect, role });
    }
}

/// Appends the primitives of one layer; `n` is its number among the series layers.
pub(super) fn push_marks(
    data: &Data,
    selection: &Selection,
    body: BodyWidth,
    n: usize,
    p: &Projection,
    out: &mut Vec<Primitive>,
) {
    if let &Data::Reference(along, from, to) = data {
        push_reference(along, from, to, p, out);
        return;
    }
    if matches!(data, Data::Spans(_) | Data::Ribbon(_) | Data::Bubbles(_)) {
        spread::push(data, selection, n, p, out);
        return;
    }
    let items = match selection {
        Selection::Items(items) => items.as_slice(),
        Selection::Runs(runs) => {
            let (samples, base) = match data {
                Data::Line(samples) => (samples, None),
                Data::Area(samples, base) => (samples, Some(*base)),
                _ => return,
            };
            for run in runs {
                push_run(samples, run, base, n, p, out);
            }
            return;
        }
    };
    let (role, _, shape) = series_look(n);
    for &i in items {
        match data {
            Data::Line(_)
            | Data::Area(..)
            | Data::Reference(..)
            | Data::Spans(_)
            | Data::Ribbon(_)
            | Data::Bubbles(_) => {}
            Data::Scatter(samples) => {
                out.extend(point(&samples[i], p).map(|at| Primitive::Marker {
                    at,
                    size: MARKER,
                    shape,
                    role,
                }));
            }
            Data::Bars(samples, width) => {
                out.extend(p.shown(&samples[i]).map(|y| Primitive::Rect {
                    rect: bar_rect(samples[i].x, y, *width, p),
                    role,
                }));
            }
            Data::Candles(candles) => {
                let candle = &candles[i];
                let reach = candle_reach(body, p, candle.t_ms as f64);
                push_candle(candle, reach, p, out);
            }
            Data::Intervals(list) => {
                let item = &list[i];
                let shape = IntervalShape::of(item.span, item.row, p);
                out.extend(shape.map(|s| s.primitive(PaintRole::Task)));
            }
        }
    }
}
