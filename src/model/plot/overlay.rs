//! The overlay step: crosshair, hover marker and drag preview (`overlay`).

use super::hit::{Hit, HitValue};
use super::marks::IntervalShape;
use super::primitive::{MarkerShape, PaintRole, Primitive};
use super::project::Projection;
use super::types::{IntervalItem, Span};

/// Where the marker of a hit item goes; `None` if the item has no place in this viewport.
fn anchor(hit: &Hit, p: &Projection) -> Option<[f32; 2]> {
    match &hit.value {
        HitValue::Sample(s) => s.y.map(|y| [p.px(s.x), p.py(y)]),
        HitValue::Candle(c) => Some([p.px(c.t_ms as f64), p.py(c.close)]),
        HitValue::Interval(item) => IntervalShape::of(item.span, item.row, p).map(|s| s.centre()),
    }
}

pub(super) fn build(
    p: &Projection,
    pointer: Option<[f32; 2]>,
    hit: Option<&Hit>,
    preview: Option<(&IntervalItem, Span)>,
) -> Vec<Primitive> {
    let mut out = Vec::new();
    if p.is_empty() {
        return out;
    }
    if let Some([x, y]) = pointer {
        let line = |from, to| Primitive::Segment {
            from,
            to,
            width: 1.0,
            role: PaintRole::Crosshair,
        };
        out.push(line([x, 0.0], [x, p.height]));
        out.push(line([0.0, y], [p.width, y]));
    }
    out.extend(
        hit.and_then(|hit| anchor(hit, p))
            .map(|at| Primitive::Marker {
                at,
                size: 8.0,
                shape: MarkerShape::Circle,
                role: PaintRole::Hover,
            }),
    );
    out.extend(preview.and_then(|(item, span)| {
        IntervalShape::of(span, item.row, p).map(|s| s.primitive(PaintRole::Preview))
    }));
    out
}
