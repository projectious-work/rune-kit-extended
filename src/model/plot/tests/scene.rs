//! Primitives, their order and the marks of every layer (J2, RTR-022 to RTR-030).

use std::sync::Arc;

use super::support::{DAY, HOUR, candle, close, item, line, linear, plot, samples, view, window};
use crate::model::base::Id;
use crate::model::plot::{
    Axis, Layer, MarkerShape, PaintRole, PlotInput, PlotState, Primitive, Sample, StrokePattern,
    Viewport,
};

fn role(p: &Primitive) -> PaintRole {
    match p {
        Primitive::Rect { role, .. }
        | Primitive::Polyline { role, .. }
        | Primitive::Segment { role, .. }
        | Primitive::Marker { role, .. }
        | Primitive::Area { role, .. }
        | Primitive::Ribbon { role, .. } => *role,
    }
}

/// The primitives of the layers: everything but background, grid and axes.
fn marks(state: &PlotState) -> Vec<Primitive> {
    let frame = [PaintRole::Background, PaintRole::Grid, PaintRole::Axis];
    state
        .scene()
        .primitives()
        .iter()
        .filter(|p| !frame.contains(&role(p)))
        .cloned()
        .collect()
}

fn rects(state: &PlotState) -> Vec<[f32; 4]> {
    marks(state)
        .iter()
        .filter_map(|p| match p {
            Primitive::Rect { rect, .. } => Some(*rect),
            _ => None,
        })
        .collect()
}

#[test]
fn order_of_background_grid_layers_and_axes() {
    let mut state = linear();
    let data = [(0.0, Some(0.0)), (50.0, Some(50.0))];
    state.add_layer(line("line", &data)).unwrap();
    state
        .add_layer(Layer::bars(Id::new("bars"), samples(&data), 2.0).unwrap())
        .unwrap();
    let p = state.scene().primitives();
    assert_eq!(
        p[0],
        Primitive::Rect {
            rect: [0.0, 0.0, 400.0, 200.0],
            role: PaintRole::Background
        }
    );
    // Five x ticks (step 20) come before the y ticks (step 20).
    let (x_ticks, y_ticks) = (state.scene().x_ticks(), state.scene().y_ticks());
    assert_eq!(x_ticks.len(), 6);
    assert_eq!(y_ticks.len(), 6);
    assert_eq!(
        p[2],
        Primitive::Segment {
            from: [80.0, 0.0],
            to: [80.0, 200.0],
            width: 1.0,
            role: PaintRole::Grid
        }
    );
    assert_eq!(
        p[8],
        Primitive::Segment {
            from: [0.0, 160.0],
            to: [400.0, 160.0],
            width: 1.0,
            role: PaintRole::Grid
        }
    );
    assert_eq!(
        p[13],
        Primitive::Polyline {
            points: vec![[0.0, 200.0], [200.0, 100.0]],
            width: 2.25,
            pattern: StrokePattern::Solid,
            role: PaintRole::Series(0)
        }
    );
    assert_eq!(role(&p[14]), PaintRole::Series(1));
    assert_eq!(role(&p[15]), PaintRole::Series(1));
    assert_eq!(
        p[16],
        Primitive::Segment {
            from: [0.0, 0.0],
            to: [0.0, 200.0],
            width: 2.5,
            role: PaintRole::Axis
        }
    );
    assert_eq!(
        p[17],
        Primitive::Segment {
            from: [0.0, 200.0],
            to: [400.0, 200.0],
            width: 2.5,
            role: PaintRole::Axis
        }
    );
    assert_eq!(p.len(), 18);
    assert_eq!(state.scene().size(), (400.0, 200.0));
    assert!(state.overlay().is_empty());
}

#[test]
fn nothing_without_a_size() {
    let mut state = PlotState::new(Axis::Linear, Axis::Linear, view((0.0, 1.0), (0.0, 1.0)));
    state.add_layer(line("a", &[(0.5, Some(0.5))])).unwrap();
    state.apply(PlotInput::Hover {
        at: Some([0.0, 0.0]),
    });
    assert!(state.scene().primitives().is_empty());
    assert!(state.scene().x_ticks().is_empty());
    assert!(state.overlay().is_empty());
    assert_eq!(state.hit([0.0, 0.0]), None);
}

#[test]
fn missing_samples_break_lines_and_leave_out_bars_and_markers() {
    let data = [
        (10.0, Some(1.0)),
        (20.0, Some(2.0)),
        (30.0, None),
        (40.0, Some(4.0)),
        (50.0, Some(5.0)),
    ];
    let mut state = linear();
    state.add_layer(line("a", &data)).unwrap();
    assert_eq!(marks(&state).len(), 2);
    let mut state = linear();
    state
        .add_layer(Layer::bars(Id::new("a"), samples(&data), 2.0).unwrap())
        .unwrap();
    assert_eq!(rects(&state).len(), 4);
    let mut state = linear();
    state
        .add_layer(Layer::scatter(Id::new("a"), samples(&data)).unwrap())
        .unwrap();
    assert_eq!(marks(&state).len(), 4);
}

#[test]
fn a_run_of_one_sample_is_a_marker_and_edges_are_kept() {
    let mut state = linear();
    state
        .add_layer(line(
            "a",
            &[
                (-60.0, Some(0.0)),
                (-10.0, Some(0.0)),
                (25.0, Some(0.0)),
                (50.0, None),
                (75.0, Some(100.0)),
                (80.0, None),
                (110.0, Some(0.0)),
            ],
        ))
        .unwrap();
    assert_eq!(
        marks(&state),
        vec![
            Primitive::Polyline {
                points: vec![[-40.0, 200.0], [100.0, 200.0]],
                width: 2.25,
                pattern: StrokePattern::Solid,
                role: PaintRole::Series(0)
            },
            Primitive::Marker {
                at: [300.0, 0.0],
                size: 4.5,
                shape: MarkerShape::Circle,
                role: PaintRole::Series(0)
            },
        ]
    );
}

#[test]
fn a_line_crosses_a_window_without_samples() {
    let mut state = linear();
    state
        .add_layer(line("a", &[(-50.0, Some(0.0)), (150.0, Some(100.0))]))
        .unwrap();
    assert!(
        matches!(&marks(&state)[..], [Primitive::Polyline { points, .. }]
        if points.len() == 2)
    );
}

#[test]
fn series_cycle_pattern_and_shape() {
    let mut state = linear();
    for n in 0..5 {
        let data = samples(&[(10.0, Some(10.0)), (20.0, Some(20.0))]);
        let id = Id::new(n.to_string());
        let layer = match n {
            0..=2 => Layer::line(id, data),
            _ => Layer::scatter(id, data),
        };
        state.add_layer(layer.unwrap()).unwrap();
    }
    let p = marks(&state);
    let patterns: Vec<_> = p
        .iter()
        .filter_map(|p| match p {
            Primitive::Polyline { pattern, .. } => Some(*pattern),
            _ => None,
        })
        .collect();
    assert_eq!(
        patterns,
        [
            StrokePattern::Solid,
            StrokePattern::Dashed,
            StrokePattern::Dotted
        ]
    );
    assert!(matches!(
        p[3],
        Primitive::Marker {
            shape: MarkerShape::Diamond,
            size,
            role: PaintRole::Series(3),
            ..
        } if size == 7.0
    ));
    assert!(matches!(
        p[5],
        Primitive::Marker {
            shape: MarkerShape::Circle,
            role: PaintRole::Series(4),
            ..
        }
    ));
}

#[test]
fn bars_run_from_zero_kept_inside_the_plot() {
    let mut state = plot(
        Axis::Linear,
        Axis::Linear,
        view((0.0, 100.0), (-100.0, 100.0)),
        400.0,
        200.0,
    );
    let data = samples(&[(10.0, Some(50.0)), (20.0, Some(-50.0)), (200.0, Some(1.0))]);
    state
        .add_layer(Layer::bars(Id::new("a"), data, 4.0).unwrap())
        .unwrap();
    assert_eq!(
        rects(&state),
        [[32.0, 50.0, 16.0, 50.0], [72.0, 100.0, 16.0, 50.0]]
    );
    // With 0 below the window, a bar starts at the plot's edge.
    state.set_viewport(view((0.0, 100.0), (10.0, 110.0)));
    assert_eq!(rects(&state), [[32.0, 120.0, 16.0, 80.0]]);
}

#[test]
fn candles_have_a_wick_and_a_body() {
    let mut state = plot(
        Axis::Time,
        Axis::Linear,
        view((0.0, 600_000.0), (0.0, 100.0)),
        600.0,
        100.0,
    );
    let data = [
        candle(60_000, 20.0, 90.0, 10.0, 60.0),
        candle(120_000, 50.0, 50.0, 50.0, 50.0),
        candle(300_000, 60.0, 90.0, 10.0, 20.0),
    ];
    state
        .add_layer(Layer::candles(Id::new("c"), Arc::from(data)).unwrap())
        .unwrap();
    let p = marks(&state);
    assert_eq!(p.len(), 6);
    assert_eq!(
        p[0],
        Primitive::Segment {
            from: [60.0, 10.0],
            to: [60.0, 90.0],
            width: 1.25,
            role: PaintRole::Gain
        }
    );
    // 0.7 of the smallest time between two candles: 42 points.
    let [first, flat, last] = rects(&state)[..] else {
        panic!("three bodies")
    };
    assert!(close(&first, &[39.0, 40.0, 42.0, 40.0]), "{first:?}");
    assert!(close(&flat, &[99.0, 49.5, 42.0, 1.0]), "{flat:?}");
    assert!(close(&last, &[279.0, 40.0, 42.0, 40.0]), "{last:?}");
    assert_eq!(role(&p[5]), PaintRole::Loss);
}

#[test]
fn a_single_candle_is_one_point_wide() {
    let mut state = linear();
    let data = [candle(50, 1.0, 2.0, 0.0, 1.0)];
    state
        .add_layer(Layer::candles(Id::new("c"), Arc::from(data)).unwrap())
        .unwrap();
    assert!(close(&rects(&state)[0], &[199.5, 197.5, 1.0, 1.0]));
}

#[test]
fn intervals_fill_their_band_and_milestones_are_diamonds() {
    let state = super::support::gantt(vec![
        item("a", 1, DAY, 3 * DAY),
        item("m", 2, 5 * DAY, 5 * DAY),
        item("later", 0, 20 * DAY, 21 * DAY),
        item("below", 9, DAY, 2 * DAY),
    ]);
    let p = marks(&state);
    assert_eq!(p.len(), 2);
    assert!(close(&rects(&state)[0], &[100.0, 27.5, 200.0, 20.0]));
    assert!(matches!(
        p[1],
        Primitive::Marker { at, size, shape: MarkerShape::Diamond, role: PaintRole::Task }
            if close(&at, &[500.0, 62.5]) && close(&[size], &[12.0])
    ));
}

#[test]
fn primitives_depend_on_the_visible_rows_only() {
    let count = |n: i64| {
        let items = (0..n)
            .map(|i| item(&i.to_string(), i as u32, 0, HOUR))
            .collect();
        let mut state = super::support::gantt(items);
        state.set_viewport(view((0.0, (10 * DAY) as f64), (0.0, 40.0)));
        state.scene().primitives().len()
    };
    assert_eq!(count(10_000), count(100_000));
}

#[test]
fn a_long_line_draws_at_most_four_samples_per_device_pixel() {
    for n in [100_000_u32, 1_000_000] {
        let data: Arc<[Sample]> = (0..n)
            .map(|i| Sample {
                x: f64::from(i),
                y: Some(f64::from(i % 97)),
            })
            .collect();
        let mut state = PlotState::new(
            Axis::Linear,
            Axis::Linear,
            view((1000.0, f64::from(n) - 1000.0), (0.0, 100.0)),
        );
        state.apply(PlotInput::Resize {
            width: 500.0,
            height: 100.0,
            scale: 2.0,
        });
        state
            .add_layer(Layer::line(Id::new("a"), data).unwrap())
            .unwrap();
        let [Primitive::Polyline { points, .. }] = &marks(&state)[..] else {
            panic!("one polyline")
        };
        assert!(
            points.len() <= 4002 && points.len() > 1000,
            "{}",
            points.len()
        );
    }
}

#[test]
fn positions_are_bounded() {
    let mut state = linear();
    state
        .add_layer(line("a", &[(0.0, Some(f64::MAX)), (1.0, Some(-f64::MAX))]))
        .unwrap();
    let [Primitive::Polyline { points, .. }] = &marks(&state)[..] else {
        panic!("one polyline")
    };
    assert!(points.iter().flatten().all(|v| v.abs() <= 1_000_000.0));
}

#[test]
fn every_layer_kind_shares_the_x_scale() {
    // RTR-014: the same instant is at the same place in every layer and in a second plot.
    let t = 1_772_323_200_000_i64; // 2026-03-01
    let x = t as f64;
    let viewport = view((x - DAY as f64, x + 3.0 * DAY as f64), (0.0, 10.0));
    let mut state = plot(Axis::Time, Axis::Linear, viewport, 400.0, 300.0);
    let one = samples(&[(x, Some(10.0))]);
    state.add_layer(line("l", &[(x, Some(10.0))])).unwrap();
    state
        .add_layer(Layer::scatter(Id::new("s"), one.clone()).unwrap())
        .unwrap();
    state
        .add_layer(Layer::bars(Id::new("b"), one, (2 * HOUR) as f64).unwrap())
        .unwrap();
    let p = marks(&state);
    let Primitive::Marker { at: line_at, .. } = p[0] else {
        panic!("marker")
    };
    let Primitive::Marker { at: dot_at, .. } = p[1] else {
        panic!("marker")
    };
    let [bar] = rects(&state)[..] else {
        panic!("bar")
    };
    assert_eq!(line_at, [100.0, 0.0]);
    assert_eq!(dot_at, line_at);
    assert!(close(&[bar[0] + bar[2] / 2.0], &[100.0]));
    let gantt = plot(Axis::Time, Axis::Band, viewport, 400.0, 300.0);
    let mut gantt = gantt;
    gantt
        .add_layer(super::support::intervals("i", vec![item("m", 0, t, t)]))
        .unwrap();
    assert!(
        matches!(marks(&gantt)[0], Primitive::Marker { at, .. } if at[0] == 100.0 && at[1] < 30.0)
    );
}

#[test]
fn ple045_a_band_axis_has_no_grid_lines_and_draws_nothing_into_the_data() {
    let viewport = Viewport {
        x: window(0.0, 4.0),
        y: window(0.0, 100.0),
    };
    let state = plot(Axis::Band, Axis::Linear, viewport, 400.0, 200.0);
    for primitive in state.scene().primitives() {
        if let Primitive::Segment { from, to, role, .. } = primitive {
            let upright = from[0] == to[0];
            assert!(!upright || from[0] == 0.0, "{primitive:?}");
            assert!(!(upright && *role == PaintRole::Grid), "{primitive:?}");
        }
    }
}

/// The middles of the visible marks of the broken line, in values of the x axis.
fn marks_at(state: &PlotState) -> Vec<f64> {
    let scene = state.scene();
    let (width, _) = scene.size();
    let view = state.viewport().x;
    let per_point = (view.end() - view.start()) / f64::from(width);
    let line = scene.primitives().iter().find_map(|p| match p {
        Primitive::Polyline {
            points,
            width,
            pattern,
            ..
        } if *pattern != StrokePattern::Solid => Some((points, *width, *pattern)),
        _ => None,
    });
    let Some((points, thick, pattern)) = line else {
        return Vec::new();
    };
    crate::model::plot::broken(points, thick, pattern, scene.anchors())
        .iter()
        .map(|mark| f32::midpoint(mark[0][0], mark[mark.len() - 1][0]))
        .filter(|at| (0.0..=width).contains(at))
        .map(|at| view.start() + f64::from(at) * per_point)
        .collect()
}

#[test]
fn ple048_patterns_stay_at_the_data_while_the_plot_moves() {
    // Samples 14 and 0.4 points apart.
    for (each, wave) in [(7.0, 40.0), (0.2, 3.0)] {
        let data: Vec<(f64, Option<f64>)> = (0..(1_000.0 / each) as u32)
            .map(|i| f64::from(i) * each)
            .map(|x| (x, Some(50.0 + 30.0 * (x / wave).sin())))
            .collect();
        let mut state = PlotState::new(
            Axis::Linear,
            Axis::Linear,
            view((300.0, 500.0), (0.0, 100.0)),
        );
        state.apply(PlotInput::Resize {
            width: 400.0,
            height: 200.0,
            scale: 1.0,
        });
        for id in ["first", "second"] {
            state.add_layer(line(id, &data)).unwrap();
        }
        let still = marks_at(&state);
        assert!(still.len() > 20, "{}", still.len());
        for by in [0.3, 2.9, 11.0, 26.1] {
            state.set_viewport(view((300.0 + by, 500.0 + by), (0.0, 100.0)));
            let moved = marks_at(&state);
            // Those that were and are inside have not moved along the line.
            let inside = still.iter().filter(|&&x| x > 303.0 + by && x < 497.0);
            for x in inside {
                let near = moved.iter().map(|m| (m - x).abs()).fold(f64::MAX, f64::min);
                assert!(near < 0.3, "the mark at {x} moved by {near}");
            }
        }
    }
}
