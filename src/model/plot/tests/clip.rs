//! Lines and candle bodies that reach far beyond the plot stay where they belong.

use std::sync::Arc;

use super::support::{DAY, candle, line, plot, view};
use crate::model::base::Id;
use crate::model::plot::{Axis, Layer, PlotState, Primitive, StrokePattern};

/// Rune drops a dashed stroke whose extent is beyond this many device pixels.
const RUNE_SPAN: f32 = 262_144.0;

fn polylines(state: &PlotState) -> Vec<(Vec<[f32; 2]>, StrokePattern)> {
    state
        .scene()
        .primitives()
        .iter()
        .filter_map(|p| match p {
            Primitive::Polyline {
                points, pattern, ..
            } => Some((points.clone(), *pattern)),
            _ => None,
        })
        .collect()
}

/// The height of a line with increasing x at `x`.
fn height_at(points: &[[f32; 2]], x: f32) -> f32 {
    let pair = points
        .windows(2)
        .find(|p| p[0][0] <= x && x <= p[1][0])
        .unwrap();
    let [[ax, ay], [bx, by]] = [pair[0], pair[1]];
    ay + (by - ay) * ((x - ax) / (bx - ax))
}

#[test]
fn a_line_zoomed_far_into_sparse_data_keeps_its_value_and_its_dashes() {
    // Daily samples from 0 to 10; one minute of the second half of a morning.
    let start = 0.42 * DAY as f64;
    let viewport = view((start, start + 60_000.0), (0.0, 10.0));
    let mut state = plot(Axis::Time, Axis::Linear, viewport, 1280.0, 1000.0);
    let data = [(0.0, Some(0.0)), (DAY as f64, Some(10.0))];
    state.add_layer(line("solid", &data)).unwrap();
    state.add_layer(line("dashed", &data)).unwrap();
    let lines = polylines(&state);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1].1, StrokePattern::Dashed);
    let value = 10.0 * (start + 30_000.0) / DAY as f64;
    for (points, _) in &lines {
        let y = height_at(points, 640.0);
        assert!((y - (1000.0 - 100.0 * value as f32)).abs() < 0.01, "{y}");
        let span = points[points.len() - 1][0] - points[0][0];
        // Twice, for a screen with two device pixels per point.
        assert!(2.0 * span <= RUNE_SPAN, "{span}");
    }
}

#[test]
fn a_steep_line_is_cut_above_and_below_where_it_leaves_the_plot() {
    let viewport = view((0.0, 100.0), (-1.0, 1.0));
    let mut state = plot(Axis::Linear, Axis::Linear, viewport, 400.0, 200.0);
    let data = [(0.0, Some(-1e4)), (100.0, Some(3e4))];
    state.add_layer(line("a", &data)).unwrap();
    let [(points, _)] = &polylines(&state)[..] else {
        panic!("one line")
    };
    assert!(
        points.iter().all(|p| (-1100.0..=1300.0).contains(&p[1])),
        "{points:?}"
    );
    // The line crosses the middle of the plot a quarter of the way along.
    let y = height_at(points, 100.0);
    assert!((y - 100.0).abs() < 0.5, "{points:?}");
}

#[test]
fn a_candle_body_far_wider_than_the_plot_still_covers_it() {
    // The window lies at 0.34 days: inside the body of the first candle, which is 0.7 days wide.
    let start = 0.34 * DAY as f64;
    let viewport = view((start, start + 60_000.0), (0.0, 100.0));
    let mut state = plot(Axis::Time, Axis::Linear, viewport, 1280.0, 100.0);
    let data = [
        candle(0, 20.0, 80.0, 20.0, 80.0),
        candle(DAY, 20.0, 80.0, 20.0, 80.0),
    ];
    state
        .add_layer(Layer::candles(Id::new("c"), Arc::from(data)).unwrap())
        .unwrap();
    let covers = state.scene().primitives().iter().any(|p| {
        matches!(p, Primitive::Rect { rect, .. }
            if rect[1] == 20.0 && rect[0] <= 0.0 && rect[0] + rect[2] >= 1280.0)
    });
    assert!(covers, "{:?}", state.scene().primitives());
    assert_eq!(state.hit([640.0, 50.0]).map(|h| h.index), Some(0));
}
