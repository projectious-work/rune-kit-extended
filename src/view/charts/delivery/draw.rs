//! The bands of the cumulative flow, in points of the plot area. Each day is a column; where
//! days are narrower than a point, one day stands for each point, so that a frame costs what is
//! visible.

use super::state::FlowState;
use crate::model::chart::FlowDay;
use crate::model::plot::{Axis, PaintRole, Primitive, Scale, StrokePattern};
use crate::view::tokens::Design;

/// The bands from the bottom, each with its place among the series looks.
pub(super) const BANDS: [(u8, StrokePattern); 3] = [
    (0, StrokePattern::Solid),
    (1, StrokePattern::Dashed),
    (2, StrokePattern::Dotted),
];

/// The values at the top of each band, from the bottom.
fn tops(day: &FlowDay) -> [f64; 3] {
    [day.done, day.done + day.progress, day.total()]
}

/// The fills of the bands, their edges and the mark of the current day.
pub(super) fn drawn(state: &FlowState, design: &Design) -> Vec<Primitive> {
    let days = state.days();
    let (width, height) = state.plot().scene().size();
    if days.is_empty() || width <= 0.0 || height <= 0.0 {
        return Vec::new();
    }
    let view = state.plot().viewport();
    let (x, y) = (
        Scale::new(Axis::Linear, view.x),
        Scale::new(Axis::Linear, view.y),
    );
    let columns = days.len().min(width.ceil() as usize).max(1);
    let mut fills = Vec::with_capacity(columns * 3);
    let mut edges: [Vec<[f32; 2]>; 3] = Default::default();
    for column in 0..columns {
        let (first, end) = (
            column * days.len() / columns,
            (column + 1) * days.len() / columns,
        );
        // The last day that the column covers, so that the last column shows the last day.
        let day = &days[end - 1];
        let left = x.position(first as f64, width);
        let right = x.position(end as f64, width);
        let mut below = height;
        for ((band, top), edge) in (0..).zip(tops(day)).zip(&mut edges) {
            let at = height - y.position(top, height);
            fills.push(Primitive::Rect {
                rect: [left, at, right - left, below - at],
                role: PaintRole::Area(band),
            });
            edge.extend([[left, at], [right, at]]);
            below = at;
        }
    }
    let lines = edges
        .into_iter()
        .zip(BANDS)
        // From the top, so that where a band has no height the edge below it stays on top.
        .rev()
        .map(|(points, (band, pattern))| Primitive::Polyline {
            points,
            width: design.shape.line_strong,
            pattern,
            role: PaintRole::Series(band),
        });
    fills.extend(lines);
    if let Some(at) = state.current {
        let middle = x.position(at as f64 + 0.5, width);
        fills.push(Primitive::Segment {
            from: [middle, 0.0],
            to: [middle, height],
            width: design.shape.line,
            role: PaintRole::Crosshair,
        });
    }
    fills
}
