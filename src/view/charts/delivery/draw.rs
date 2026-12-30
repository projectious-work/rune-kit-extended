//! The bands of the cumulative flow, in points of the plot area. Their edges run straight from day to
//! day, as in every flow diagram; where days are narrower than a point, one day stands for each
//! point, so that a frame costs what is visible.

use super::state::FlowState;
use crate::model::chart::FlowDay;
use crate::model::plot::{Axis, LINE, PaintRole, Primitive, Scale, StrokePattern};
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
    // Along the middles of the days, and level to the edges of the first and of the last one.
    let mut across = Vec::with_capacity(columns + 2);
    let mut heights: [Vec<f32>; 3] = Default::default();
    let mut add = |at: f64, day: &FlowDay| {
        across.push(x.position(at, width));
        for (line, top) in heights.iter_mut().zip(tops(day)) {
            line.push(height - y.position(top, height));
        }
    };
    add(0.0, &days[0]);
    for column in 0..columns {
        let (first, end) = (
            column * days.len() / columns,
            (column + 1) * days.len() / columns,
        );
        // The last day that the column covers, so that the last column shows the last day.
        add(f64::midpoint(first as f64, end as f64), &days[end - 1]);
    }
    add(days.len() as f64, &days[days.len() - 1]);
    let line = |heights: &[f32]| -> Vec<[f32; 2]> {
        across.iter().zip(heights).map(|(&x, &y)| [x, y]).collect()
    };
    let mut fills = Vec::with_capacity(BANDS.len() * 2 + 1);
    let mut below = line(&vec![height; across.len()]);
    let mut edges = Vec::with_capacity(BANDS.len());
    for ((band, pattern), heights) in BANDS.into_iter().zip(&heights) {
        let edge = line(heights);
        fills.push(Primitive::Ribbon {
            upper: edge.clone(),
            lower: std::mem::replace(&mut below, edge.clone()),
            role: PaintRole::Area(band),
        });
        edges.push(Primitive::Polyline {
            points: edge,
            width: LINE,
            pattern,
            role: PaintRole::Series(band),
        });
    }
    // From the top, so that where a band has no height the edge below it stays on top.
    fills.extend(edges.into_iter().rev());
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

#[cfg(test)]
mod tests {
    use crate::model::time::Date;
    use rune_kit::Kit;

    use super::*;

    #[test]
    fn the_edges_run_straight_from_day_to_day() {
        let day = |i: i8| FlowDay {
            date: Date::new(2026, 3, i + 1).unwrap(),
            waiting: 4.0,
            progress: 2.0,
            done: f64::from(i),
        };
        let mut state = FlowState::new("flow", (0..10).map(day).collect()).unwrap();
        state.resize(300.0, 200.0, 1.0);
        let drawn = drawn(&state, &Kit::neutral(false).ext::<Design>());
        let edges: Vec<_> = drawn
            .iter()
            .filter_map(|p| match p {
                Primitive::Polyline { points, .. } => Some(points),
                _ => None,
            })
            .collect();
        assert_eq!(edges.len(), 3);
        for edge in edges {
            // Level only from the borders to the middles of the first and last day.
            let level = edge.windows(2).filter(|p| p[0][1] == p[1][1]).count();
            assert_eq!(level, 2);
            assert!(edge.windows(2).all(|p| p[1][0] > p[0][0]), "no steps");
        }
        // The bands lie on each other without a gap.
        let bands: Vec<_> = drawn
            .iter()
            .filter_map(|p| match p {
                Primitive::Ribbon { upper, lower, .. } => Some((upper, lower)),
                _ => None,
            })
            .collect();
        assert_eq!(bands[0].0, bands[1].1);
        assert_eq!(bands[1].0, bands[2].1);
    }
}
