//! Small builders that keep the tests short.

use std::sync::Arc;

use crate::model::base::Id;
use crate::model::plot::{
    Axis, Candle, IntervalItem, Layer, PlotInput, PlotState, Sample, Span, Viewport, Window,
};

pub const HOUR: i64 = 3_600_000;
pub const DAY: i64 = 24 * HOUR;

pub fn window(start: f64, end: f64) -> Window {
    Window::new(start, end).unwrap()
}

pub fn view(x: (f64, f64), y: (f64, f64)) -> Viewport {
    Viewport {
        x: window(x.0, x.1),
        y: window(y.0, y.1),
    }
}

/// A plot that already has a size.
pub fn plot(x: Axis, y: Axis, viewport: Viewport, width: f32, height: f32) -> PlotState {
    let mut state = PlotState::new(x, y, viewport);
    state.apply(PlotInput::Resize {
        width,
        height,
        scale: 1.0,
    });
    state
}

/// A linear plot of 0 to 100 on both axes, 400 x 200 points.
pub fn linear() -> PlotState {
    plot(
        Axis::Linear,
        Axis::Linear,
        view((0.0, 100.0), (0.0, 100.0)),
        400.0,
        200.0,
    )
}

/// A Gantt chart of ten days and four rows, 1000 x 100 points: a day is 100 points, a row 25.
pub fn gantt(items: Vec<IntervalItem>) -> PlotState {
    let viewport = view((0.0, (10 * DAY) as f64), (0.0, 4.0));
    let mut state = plot(Axis::Time, Axis::Band, viewport, 1000.0, 100.0);
    state.add_layer(intervals("tasks", items)).unwrap();
    state
}

pub fn samples(points: &[(f64, Option<f64>)]) -> Arc<[Sample]> {
    points.iter().map(|&(x, y)| Sample { x, y }).collect()
}

pub fn line(id: &str, points: &[(f64, Option<f64>)]) -> Layer {
    Layer::line(Id::new(id), samples(points)).unwrap()
}

pub fn candle(t_ms: i64, open: f64, high: f64, low: f64, close: f64) -> Candle {
    Candle {
        t_ms,
        open,
        high,
        low,
        close,
    }
}

pub fn item(id: &str, row: u32, start_ms: i64, end_ms: i64) -> IntervalItem {
    IntervalItem {
        id: Id::new(id),
        row,
        span: Span { start_ms, end_ms },
    }
}

pub fn intervals(id: &str, items: Vec<IntervalItem>) -> Layer {
    Layer::intervals(Id::new(id), items.into()).unwrap()
}

/// Whether two lists of coordinates agree to a thousandth of a point.
pub fn close(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3)
}
