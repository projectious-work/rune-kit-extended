//! The overlay step: selection, crosshair, markers and drag preview (`overlay`).

use super::hit::{Hit, HitValue};
use super::input::Preview;
use super::marks::IntervalShape;
use super::primitive::{MarkerShape, PaintRole, Primitive};
use super::project::Projection;
use super::types::Window;

/// Where the marker of a hit item goes; `None` if the item has no place in this viewport.
fn anchor(hit: &Hit, p: &Projection) -> Option<[f32; 2]> {
    match &hit.value {
        HitValue::Sample(s) => s.y.map(|y| [p.px(s.x), p.py(y)]),
        HitValue::Candle(c) => Some([p.px(c.t_ms as f64), p.py(c.close)]),
        HitValue::Interval(item) => IntervalShape::of(item.span, item.row, p).map(|s| s.centre()),
    }
}

/// What the overlay shows.
pub(super) struct Marks<'a> {
    pub(super) pointer: Option<[f32; 2]>,
    pub(super) hover: Option<&'a Hit>,
    pub(super) current: Option<&'a Hit>,
    pub(super) selection: Option<Window>,
    pub(super) preview: Option<Preview<'a>>,
    /// The size of the marker, a little larger than those of the points.
    pub(super) size: f32,
}

/// The selected range, or the one that a running drag is about to select.
fn range(p: &Projection, marks: &Marks<'_>) -> Option<Primitive> {
    let (from, to) = match marks.preview {
        Some(Preview::Range(from, to)) => (from, to),
        _ => {
            let window = marks.selection?;
            (p.px(window.start()), p.px(window.end()))
        }
    };
    let (left, right) = (from.min(to).max(0.0), from.max(to).min(p.width));
    (right > left).then_some(Primitive::Rect {
        rect: [left, 0.0, right - left, p.height],
        role: PaintRole::Selection,
    })
}

fn marker(hit: &Hit, p: &Projection, size: f32) -> Option<Primitive> {
    anchor(hit, p).map(|at| Primitive::Marker {
        at,
        size,
        shape: MarkerShape::Circle,
        role: PaintRole::Hover,
    })
}

pub(super) fn build(p: &Projection, marks: &Marks<'_>) -> Vec<Primitive> {
    let mut out = Vec::new();
    if p.is_empty() {
        return out;
    }
    out.extend(range(p, marks));
    if let Some([x, y]) = marks.pointer {
        let line = |from, to| Primitive::Segment {
            from,
            to,
            width: 1.0,
            role: PaintRole::Crosshair,
        };
        out.push(line([x, 0.0], [x, p.height]));
        out.push(line([0.0, y], [p.width, y]));
    }
    // One marker is enough where the current item is also the hovered one.
    let current = marks.current.filter(|&c| marks.hover != Some(c));
    out.extend(current.and_then(|hit| marker(hit, p, marks.size)));
    out.extend(marks.hover.and_then(|hit| marker(hit, p, marks.size)));
    if let Some(Preview::Interval(item, span)) = marks.preview {
        let shape = IntervalShape::of(span, item.row, p);
        out.extend(shape.map(|s| s.primitive(PaintRole::Preview)));
    }
    out
}
