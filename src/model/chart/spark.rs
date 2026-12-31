//! The geometry of a sparkline (`CHT-050`).

use super::spec::Mark;
use crate::model::plot::{MarkerShape, PaintRole, Primitive, Sample, StrokePattern};

/// A little finer than in a chart, since the whole picture is as high as a line of text.
const LINE: f32 = 1.75;
/// The size of a point, and of the mark at the last value.
const POINT: f32 = 3.0;
const LAST: f32 = 5.0;

/// The shapes of `samples` in `size` points: the samples fill the width and the values the
/// height, with the width of a line kept free. Samples out of order or not finite give nothing.
pub(crate) fn sparkline_primitives(
    samples: &[Sample],
    mark: Mark,
    mark_last: bool,
    role: PaintRole,
    [width, height]: [f32; 2],
) -> Vec<Primitive> {
    let usable = samples
        .iter()
        .all(|s| s.x.is_finite() && s.y.is_none_or(f64::is_finite))
        && (mark == Mark::Bars
            || mark == Mark::Points
            || samples.windows(2).all(|p| p[0].x <= p[1].x));
    let values = || samples.iter().filter_map(|s| s.y);
    if !usable || values().next().is_none() || width <= 0.0 || height <= 0.0 {
        return Vec::new();
    }
    let zero = matches!(mark, Mark::Bars | Mark::Area);
    let mut low = values().fold(f64::INFINITY, f64::min);
    let mut high = values().fold(f64::NEG_INFINITY, f64::max);
    if zero {
        (low, high) = (low.min(0.0), high.max(0.0));
    }
    let left = samples.iter().map(|s| s.x).fold(f64::INFINITY, f64::min);
    let right = samples
        .iter()
        .map(|s| s.x)
        .fold(f64::NEG_INFINITY, f64::max);
    // Halves, so that no difference of the largest numbers overflows.
    let share = |value: f64, from: f64, to: f64| {
        let all = to / 2.0 - from / 2.0;
        if all > 0.0 {
            ((value / 2.0 - from / 2.0) / all) as f32
        } else {
            0.5
        }
    };
    let slot = width / samples.len().max(1) as f32;
    let inset = match mark {
        Mark::Bars => slot / 2.0,
        _ if mark_last => LAST / 2.0,
        _ => LINE / 2.0,
    };
    let edge = if mark_last { LAST / 2.0 } else { LINE };
    let x = |value: f64| inset + share(value, left, right) * (width - 2.0 * inset).max(0.0);
    let y = |value: f64| height - edge - share(value, low, high) * (height - 2.0 * edge).max(0.0);
    let mut out = Vec::new();
    match mark {
        Mark::Bars => {
            let base = y(0.0);
            for s in samples {
                let Some(value) = s.y else { continue };
                let top = y(value);
                out.push(Primitive::Rect {
                    rect: [
                        x(s.x) - slot * 0.4,
                        top.min(base),
                        slot * 0.8,
                        (top - base).abs().max(1.0),
                    ],
                    role,
                });
            }
        }
        Mark::Points | Mark::Bubbles => {
            out.extend(
                samples
                    .iter()
                    .filter_map(|s| s.y.map(|v| dot([x(s.x), y(v)], POINT, role))),
            );
        }
        Mark::Line | Mark::Step | Mark::Area | Mark::Band => {
            for run in samples.split(|s| s.y.is_none()) {
                let at = |s: &Sample| [x(s.x), y(s.y.unwrap_or(0.0))];
                push_run(mark, role, run.iter().map(at), y(0.0), &mut out);
            }
        }
    }
    let last = samples.iter().rev().find_map(|s| s.y.map(|v| (s.x, v)));
    if let (true, Some((at, value))) = (mark_last, last) {
        out.push(dot([x(at), y(value)], LAST, role));
    }
    out
}

/// The line through one run of present samples, with its area above `base` where the mark is one.
fn push_run(
    mark: Mark,
    role: PaintRole,
    run: impl Iterator<Item = [f32; 2]>,
    base: f32,
    out: &mut Vec<Primitive>,
) {
    let mut points: Vec<[f32; 2]> = Vec::new();
    for at in run {
        if let (Mark::Step, Some(&[_, before])) = (mark, points.last()) {
            points.push([at[0], before]);
        }
        points.push(at);
    }
    match points[..] {
        [] => {}
        [only] => out.push(dot(only, POINT, role)),
        _ => {
            if let (Mark::Area, PaintRole::Series(n)) = (mark, role) {
                out.push(Primitive::Area {
                    points: points.clone(),
                    base,
                    role: PaintRole::Area(n),
                });
            }
            out.push(Primitive::Polyline {
                points,
                width: LINE,
                pattern: StrokePattern::Solid,
                role,
            });
        }
    }
}

fn dot(at: [f32; 2], size: f32, role: PaintRole) -> Primitive {
    Primitive::Marker {
        at,
        size,
        shape: MarkerShape::Circle,
        role,
    }
}
