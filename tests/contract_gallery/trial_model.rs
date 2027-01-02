//! `rendering-trial@v2`: windows, scales, ticks, layers, the scene, hits and input of the plot.
//!
//! `plot-engine@v2` says which of these rules it replaces; where it does, the tests take its value and name
//! it: ticks of time beyond two weeks, the target along x, no grid on a band axis, and the widths of
//! `stroke`. New layers and inputs of that contract have their own tests.
#![allow(clippy::float_cmp)]

use std::sync::Arc;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::plot::{
    Axis, Candle, HitValue, IntervalItem, IntervalProposal, Layer, MarkerShape, PaintRole,
    PlotEvent, PlotInput, PlotState, Primitive, Sample, Scale, Span, StrokePattern, Viewport,
    Window, reduce_line,
};

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
/// 2026-03-01T00:00:00Z: 20,513 days after 1970-01-01.
const MARCH: i64 = 20_513 * DAY;

fn win(start: f64, end: f64) -> Window {
    Window::new(start, end).unwrap()
}

fn view(x: (f64, f64), y: (f64, f64)) -> Viewport {
    Viewport {
        x: win(x.0, x.1),
        y: win(y.0, y.1),
    }
}

fn samples(all: &[(f64, Option<f64>)]) -> Arc<[Sample]> {
    all.iter().map(|(x, y)| Sample { x: *x, y: *y }).collect()
}

fn full(all: &[(f64, f64)]) -> Arc<[Sample]> {
    all.iter()
        .map(|(x, y)| Sample { x: *x, y: Some(*y) })
        .collect()
}

fn item(id: &str, row: u32, start_ms: i64, end_ms: i64) -> IntervalItem {
    IntervalItem {
        id: Id::new(id),
        row,
        span: Span { start_ms, end_ms },
    }
}

fn plot(x: Axis, y: Axis, viewport: Viewport, size: (f32, f32), layers: Vec<Layer>) -> PlotState {
    let mut state = PlotState::new(x, y, viewport);
    layers.into_iter().for_each(|l| state.add_layer(l).unwrap());
    assert_eq!(
        state.apply(PlotInput::Resize {
            width: size.0,
            height: size.1,
            scale: 2.0
        }),
        None
    );
    state
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

fn of_role(state: &PlotState, wanted: PaintRole) -> Vec<Primitive> {
    let role = |p: &Primitive| match p {
        Primitive::Rect { role, .. }
        | Primitive::Polyline { role, .. }
        | Primitive::Segment { role, .. }
        | Primitive::Marker { role, .. } => Some(*role),
        _ => None,
    };
    state
        .scene()
        .primitives()
        .iter()
        .filter(|p| role(p) == Some(wanted))
        .cloned()
        .collect()
}

/// `RTR-001`, J1.1: each error has its code.
#[test]
fn rtr001_each_error_has_its_code() {
    let id = Id::new("a");
    assert_eq!((id.as_str(), id.to_string()), ("a", "a".to_owned()));
    let all = [
        (ModelError::NonFinite { index: 1 }, "non_finite"),
        (ModelError::InvalidDomain, "invalid_domain"),
        (ModelError::OutOfOrder { index: 2 }, "out_of_order"),
        (ModelError::InvalidCandle { index: 0 }, "invalid_candle"),
        (ModelError::InvalidInterval { index: 0 }, "invalid_interval"),
        (ModelError::DuplicateId { id: id.clone() }, "duplicate_id"),
        (ModelError::UnknownId { id }, "unknown_id"),
    ];
    for (error, code) in all {
        assert_eq!(error.code(), code);
        let _: &dyn std::error::Error = &error;
    }
    fn shared<T: Clone + std::fmt::Debug + Send + Sync>() {}
    shared::<Layer>();
    shared::<PlotState>();
}

/// `RTR-006`, J1.2: the errors of a window.
#[test]
fn rtr006_a_window_refuses_what_it_cannot_show() {
    assert_eq!(
        Window::new(f64::NAN, 1.0),
        Err(ModelError::NonFinite { index: 0 })
    );
    assert_eq!(
        Window::new(0.0, f64::INFINITY),
        Err(ModelError::NonFinite { index: 1 })
    );
    assert_eq!(
        Window::new(f64::NAN, f64::NAN),
        Err(ModelError::NonFinite { index: 0 })
    );
    for (start, end) in [(1.0, 1.0), (2.0, 1.0), (-f64::MAX, f64::MAX)] {
        assert_eq!(
            Window::new(start, end),
            Err(ModelError::InvalidDomain),
            "{start} to {end}"
        );
    }
    // 1e-13 * 1e15 = 100: a width of 64 is below it, one of 128 is not.
    assert_eq!(
        Window::new(1e15, 1e15 + 64.0),
        Err(ModelError::InvalidDomain)
    );
    let window = Window::new(1e15, 1e15 + 128.0).unwrap();
    assert_eq!((window.start(), window.end()), (1e15, 1e15 + 128.0));
}

/// `RTR-007`, J1.3: places of values, values of places, and the range of a band.
#[test]
fn rtr007_a_scale_follows_its_formulas() {
    let scale = Scale::new(Axis::Linear, win(-10.0, 30.0));
    for (value, place) in [(-10.0, 0.0), (30.0, 400.0), (50.0, 600.0), (-20.0, -100.0)] {
        assert!(near(scale.position(value, 400.0), place), "{value}");
    }
    for i in 0..=1000_u32 {
        let value = -10.0 + f64::from(i) * 0.04;
        let back = scale.value_at(scale.position(value, 400.0), 400.0);
        // The width times 1e-6 = 40 * 1e-6.
        assert!(
            (back - value).abs() <= 40.0 * 1e-6,
            "{value} comes back as {back}"
        );
    }
    for length in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(
            (scale.position(5.0, length), scale.value_at(5.0, length)),
            (0.0, -10.0),
            "{length}"
        );
    }
    let rows = Scale::new(Axis::Band, win(0.0, 4.0));
    // 1.1 / 4 * 400 = 110 and 1.9 / 4 * 400 = 190.
    let (from, to) = rows.band_range(1, 400.0).unwrap();
    assert!(near(from, 110.0) && near(to, 190.0));
    assert_eq!(rows.band_range(7, 400.0), None);
    assert_eq!(
        rows.band_range(4, 400.0),
        None,
        "band 4 to 5 only touches the window"
    );
    assert_eq!(
        scale.band_range(1, 400.0),
        None,
        "a linear axis has no bands"
    );
}

fn ticks(axis: Axis, start: f64, end: f64, target: u32) -> (f64, Vec<f64>) {
    let found = Scale::new(axis, win(start, end)).ticks(target);
    (found.step, found.values)
}

/// `RTR-009`, J1.4: the steps and values of ticks for each kind of axis.
#[test]
fn rtr009_ticks_stand_at_round_values() {
    let tens: Vec<f64> = (0..10).map(|k| f64::from(k) * 10.0).collect();
    assert_eq!(ticks(Axis::Linear, 0.0, 97.0, 10), (10.0, tens));
    assert_eq!(ticks(Axis::Linear, -0.3, 0.71, 4), (0.5, vec![0.0, 0.5]));
    // Target 0 is read as 1: raw = 7, step 10.
    assert_eq!(ticks(Axis::Linear, 1.0, 8.0, 0), (10.0, vec![]));
    // raw = 2 is a step itself; raw = 2.1 needs 5.
    assert_eq!(ticks(Axis::Linear, 0.0, 10.0, 5).0, 2.0);
    assert_eq!(ticks(Axis::Linear, 0.0, 10.5, 5).0, 5.0);

    let at = MARCH as f64;
    let half = HOUR as f64 / 2.0;
    // 3 h / 8 = 22.5 min: the next step is 30 min.
    let halves: Vec<f64> = (0..=6).map(|k| at + f64::from(k) * half).collect();
    assert_eq!(ticks(Axis::Time, at, at + 6.0 * half, 8), (half, halves));
    // 7 days at target 1 is the longest step of `time_steps_s`.
    assert_eq!(
        ticks(Axis::Time, at, at + 7.0 * DAY as f64, 1).0,
        7.0 * DAY as f64
    );

    assert_eq!(
        ticks(Axis::Band, 1.5, 4.2, 9),
        (1.0, vec![1.5, 2.5, 3.5, 4.5])
    );
    assert_eq!(ticks(Axis::Band, -3.0, 1.0, 9).1, [0.5], "no band below 0");
}

/// `RTR-014`, J1.5: all layers of a plot, and another plot with the same window, place a time at the same x.
#[test]
fn rtr014_all_layers_share_the_scales() {
    let (start, end) = (MARCH - DAY, MARCH + 3 * DAY);
    let x = (start as f64, end as f64);
    let t = MARCH as f64;
    let candle = |t_ms| Candle {
        t_ms,
        open: 2.0,
        high: 8.0,
        low: 1.0,
        close: 4.0,
    };
    let layers = vec![
        Layer::line(Id::new("line"), full(&[(t, 5.0), (t + DAY as f64, 6.0)])).unwrap(),
        Layer::bars(Id::new("bars"), full(&[(t, 5.0)]), HOUR as f64).unwrap(),
        Layer::scatter(Id::new("dots"), full(&[(t, 5.0)])).unwrap(),
        Layer::candles(Id::new("candles"), vec![candle(MARCH)].into()).unwrap(),
    ];
    let chart = plot(
        Axis::Time,
        Axis::Linear,
        view(x, (0.0, 10.0)),
        (400.0, 300.0),
        layers,
    );
    // One of four days: 100 of 400 points.
    let mut places = Vec::new();
    for p in chart.scene().primitives() {
        match p {
            Primitive::Polyline { points, .. } => places.push(points[0][0]),
            Primitive::Marker { at, .. } => places.push(at[0]),
            Primitive::Rect {
                rect,
                role: PaintRole::Series(_) | PaintRole::Gain | PaintRole::Loss,
            } => {
                places.push(rect[0] + rect[2] / 2.0);
            }
            Primitive::Segment {
                from,
                role: PaintRole::Gain | PaintRole::Loss,
                ..
            } => places.push(from[0]),
            _ => {}
        }
    }
    assert!(
        places.len() >= 5 && places.iter().all(|p| near(*p, 100.0)),
        "{places:?}"
    );

    let bar = Layer::intervals(
        Id::new("tasks"),
        vec![item("a", 0, MARCH, MARCH + DAY)].into(),
    )
    .unwrap();
    let rows = plot(
        Axis::Time,
        Axis::Band,
        view(x, (0.0, 5.0)),
        (400.0, 300.0),
        vec![bar],
    );
    let Some(Primitive::Rect { rect, .. }) = of_role(&rows, PaintRole::Task).first().cloned()
    else {
        panic!("no bar");
    };
    assert!(near(rect[0], 100.0));
    // Row 0 is at the top: 0.1 and 0.9 of 300 / 5 = 60 points.
    assert!(near(rect[1], 6.0) && near(rect[3], 48.0), "{rect:?}");
}

/// `RTR-014`, J1.5: larger values are higher.
#[test]
fn rtr014_larger_values_are_higher() {
    let line = Layer::line(Id::new("a"), full(&[(0.0, 0.0), (10.0, 10.0)])).unwrap();
    let state = plot(
        Axis::Linear,
        Axis::Linear,
        view((0.0, 10.0), (0.0, 10.0)),
        (400.0, 300.0),
        vec![line],
    );
    let Some(Primitive::Polyline { points, .. }) =
        of_role(&state, PaintRole::Series(0)).first().cloned()
    else {
        panic!("no line");
    };
    assert!(
        near(points[0][1], 300.0) && near(points[1][1], 0.0),
        "{points:?}"
    );
}

/// `RTR-017`, J2.1: the rules of each layer, with the first wrong index.
#[test]
fn rtr017_a_layer_refuses_wrong_data() {
    let id = || Id::new("a");
    let err = |found: Result<Layer, ModelError>| found.err();
    let (nan, order) = (
        ModelError::NonFinite { index: 1 },
        ModelError::OutOfOrder { index: 2 },
    );
    assert_eq!(
        err(Layer::line(
            id(),
            full(&[(0.0, 1.0), (2.0, 1.0), (1.0, 1.0)])
        )),
        Some(order)
    );
    assert_eq!(
        err(Layer::line(id(), full(&[(0.0, 1.0), (0.0, 1.0)]))),
        None,
        "equal x do not decrease"
    );
    assert_eq!(
        err(Layer::line(
            id(),
            full(&[(0.0, 1.0), (f64::NAN, 1.0), (-5.0, 1.0)])
        )),
        Some(nan.clone())
    );
    assert_eq!(
        err(Layer::scatter(
            id(),
            full(&[(3.0, 1.0), (1.0, f64::INFINITY)])
        )),
        Some(nan.clone())
    );
    assert_eq!(
        err(Layer::scatter(id(), full(&[(3.0, 1.0), (1.0, 1.0)]))),
        None,
        "scatter has any order"
    );
    for width in [0.0, -1.0, f64::NAN] {
        let wrong = Layer::bars(id(), full(&[(f64::NAN, 1.0)]), width);
        assert_eq!(
            err(wrong),
            Some(ModelError::InvalidDomain),
            "the width comes first"
        );
    }
    assert_eq!(
        err(Layer::bars(id(), full(&[(3.0, 1.0), (f64::NAN, 1.0)]), 1.0)),
        Some(nan)
    );

    let c = |t_ms, open, high, low, close| Candle {
        t_ms,
        open,
        high,
        low,
        close,
    };
    let of = |all: Vec<Candle>| err(Layer::candles(id(), all.into()));
    assert_eq!(
        of(vec![c(0, 4.0, 9.0, 5.0, 6.0)]),
        Some(ModelError::InvalidCandle { index: 0 })
    );
    assert_eq!(
        of(vec![c(0, 4.0, 5.0, 1.0, 6.0)]),
        Some(ModelError::InvalidCandle { index: 0 })
    );
    assert_eq!(
        of(vec![c(0, f64::NAN, 5.0, 9.0, 6.0)]),
        Some(ModelError::NonFinite { index: 0 })
    );
    let fine = |t| c(t, 2.0, 3.0, 1.0, 2.0);
    assert_eq!(
        of(vec![fine(0), fine(0)]),
        Some(ModelError::OutOfOrder { index: 1 }),
        "times rise strictly"
    );

    let of = |all: Vec<IntervalItem>| err(Layer::intervals(id(), all.into()));
    let wrong = Some(ModelError::InvalidInterval { index: 1 });
    assert_eq!(of(vec![item("a", 0, 5, 5), item("b", 0, 5, 4)]), wrong);
    let twice = Some(ModelError::DuplicateId { id: Id::new("a") });
    assert_eq!(of(vec![item("a", 0, 0, 1), item("a", 1, 0, 1)]), twice);
}

fn chart() -> PlotState {
    let line = Layer::line(
        Id::new("line"),
        full(&[(0.0, 2.0), (5.0, 4.0), (10.0, 6.0)]),
    )
    .unwrap();
    plot(
        Axis::Linear,
        Axis::Linear,
        view((0.0, 10.0), (0.0, 10.0)),
        (400.0, 300.0),
        vec![line],
    )
}

/// `RTR-017`, J2.1: a layer that is there twice or not at all changes nothing.
#[test]
fn rtr017_a_refused_layer_changes_nothing() {
    let mut state = chart();
    let (scene, stats) = (state.scene().clone(), state.stats());
    let other = |id: &str| Layer::scatter(Id::new(id), full(&[(1.0, 1.0)])).unwrap();
    assert_eq!(
        state.add_layer(other("line")),
        Err(ModelError::DuplicateId {
            id: Id::new("line")
        })
    );
    assert_eq!(
        state.replace_layer(other("no")),
        Err(ModelError::UnknownId { id: Id::new("no") })
    );
    assert!(state.scene() == &scene && state.stats() == stats);
}

/// `RTR-019`, J2.2: a missing value breaks the line and has neither bar nor marker.
#[test]
fn rtr019_a_missing_value_is_not_zero() {
    let data = [
        (1.0, Some(1.0)),
        (2.0, Some(2.0)),
        (3.0, None),
        (4.0, Some(4.0)),
        (5.0, Some(5.0)),
    ];
    let all = |layer| {
        plot(
            Axis::Linear,
            Axis::Linear,
            view((0.0, 6.0), (0.0, 6.0)),
            (600.0, 300.0),
            vec![layer],
        )
    };
    let line = all(Layer::line(Id::new("a"), samples(&data)).unwrap());
    let parts = of_role(&line, PaintRole::Series(0));
    assert_eq!(parts.len(), 2, "{parts:?}");
    assert!(
        parts
            .iter()
            .all(|p| matches!(p, Primitive::Polyline { points, .. } if points.len() == 2))
    );
    let bars = all(Layer::bars(Id::new("a"), samples(&data), 0.5).unwrap());
    assert_eq!(of_role(&bars, PaintRole::Series(0)).len(), 4);
    let dots = all(Layer::scatter(Id::new("a"), samples(&data)).unwrap());
    assert_eq!(of_role(&dots, PaintRole::Series(0)).len(), 4);
}

/// `RTR-020`, J3.3: each operation runs the steps that `steps` lists, and none when it changes nothing.
#[test]
fn rtr020_each_operation_runs_its_steps() {
    let mut state = chart();
    let other = Layer::scatter(Id::new("dots"), full(&[(1.0, 1.0)])).unwrap();
    state.add_layer(other.clone()).unwrap();
    let mut last = state.stats();
    // data, scale, transform, scene, overlay
    let mut ran = |state: &PlotState| {
        let now = state.stats();
        let steps = [
            now.data - last.data,
            now.scale - last.scale,
            now.transform - last.transform,
            now.scene - last.scene,
            now.overlay - last.overlay,
        ];
        last = now;
        steps
    };
    state.replace_layer(other).unwrap();
    assert_eq!(ran(&state), [1, 0, 1, 1, 1], "replace_layer");
    state.apply(PlotInput::Hover {
        at: Some([200.0, 180.0]),
    });
    assert_eq!(ran(&state), [0, 0, 0, 0, 1], "hover");
    state.apply(PlotInput::Wheel {
        at: [200.0, 150.0],
        dx: 0.0,
        dy: 100.0,
    });
    assert_eq!(
        ran(&state),
        [0, 1, 2, 1, 1],
        "zoom: transform for both layers"
    );
    state.apply(PlotInput::Resize {
        width: 500.0,
        height: 300.0,
        scale: 2.0,
    });
    assert_eq!(ran(&state), [0, 1, 2, 1, 1], "resize");
    state.apply(PlotInput::Resize {
        width: 500.0,
        height: 300.0,
        scale: 2.0,
    });
    assert_eq!(ran(&state), [0; 5], "the same size");
    let same = state.viewport();
    assert!(state.set_viewport(same));
    assert_eq!(ran(&state), [0; 5], "the same viewport");
    let _ = (
        state.hit([1.0, 1.0]),
        state.hover(),
        state.scene(),
        state.overlay(),
    );
    assert_eq!(ran(&state), [0; 5], "reading");
}

/// `RTR-022`, J2.3: background, grid, layers and axes in this order; widths are those of `plot-engine@v2`:
/// 1 for the grid, 2.25 for lines and 1.25 for axes.
#[test]
fn rtr022_the_scene_has_its_order() {
    let mut state = chart();
    state
        .add_layer(Layer::bars(Id::new("bars"), full(&[(2.0, 3.0), (6.0, 5.0)]), 1.0).unwrap())
        .unwrap();
    let (found, scene) = (state.scene().primitives().to_vec(), state.scene());
    assert_eq!(
        found[0],
        Primitive::Rect {
            rect: [0.0, 0.0, 400.0, 300.0],
            role: PaintRole::Background
        }
    );
    let lines = scene.x_ticks().len() + scene.y_ticks().len();
    for (i, p) in found[1..=lines].iter().enumerate() {
        let Primitive::Segment {
            from,
            to,
            width,
            role: PaintRole::Grid,
        } = p
        else {
            panic!("{p:?}")
        };
        assert_eq!(*width, 1.0);
        let wanted = match scene.x_ticks().get(i) {
            Some((x, _)) => [[*x, 0.0], [*x, 300.0]],
            None => {
                let y = scene.y_ticks()[i - scene.x_ticks().len()].0;
                [[0.0, y], [400.0, y]]
            }
        };
        let mut ends = [*from, *to];
        ends.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        assert_eq!(ends, wanted, "line {i}");
    }
    let rest = &found[lines + 1..];
    assert!(
        matches!(&rest[0], Primitive::Polyline { width, pattern: StrokePattern::Solid, role: PaintRole::Series(0), .. } if *width == 2.25)
    );
    // x 1.5 to 2.5 of 10 on 400 points; y 0 is at 300, y 3 at 210.
    let Primitive::Rect {
        rect,
        role: PaintRole::Series(1),
    } = &rest[1]
    else {
        panic!("{:?}", rest[1])
    };
    assert!(
        rect.iter()
            .zip([60.0, 210.0, 40.0, 90.0])
            .all(|(a, b)| near(*a, b)),
        "{rect:?}"
    );
    let axes = &rest[rest.len() - 2..];
    let wanted = [([0.0, 0.0], [0.0, 300.0]), ([0.0, 300.0], [400.0, 300.0])];
    for (p, (a, b)) in axes.iter().zip(wanted) {
        let Primitive::Segment {
            from,
            to,
            width,
            role: PaintRole::Axis,
        } = p
        else {
            panic!("{p:?}")
        };
        assert!(
            *width == 1.25 && ((*from, *to) == (a, b) || (*to, *from) == (a, b)),
            "{p:?}"
        );
    }
}

/// `RTR-022`, `mark.series`: numbers, patterns and shapes of the series by their order.
#[test]
fn rtr022_series_have_patterns_and_shapes() {
    let mut layers = Vec::new();
    for i in 0..5_u8 {
        layers
            .push(Layer::line(Id::new(format!("l{i}")), full(&[(0.0, 1.0), (10.0, 2.0)])).unwrap());
    }
    for i in 0..4_u8 {
        layers.push(Layer::scatter(Id::new(format!("s{i}")), full(&[(5.0, 5.0)])).unwrap());
    }
    let state = plot(
        Axis::Linear,
        Axis::Linear,
        view((0.0, 10.0), (0.0, 10.0)),
        (400.0, 300.0),
        layers,
    );
    let patterns = [
        StrokePattern::Solid,
        StrokePattern::Dashed,
        StrokePattern::Dotted,
    ];
    let shapes = [
        MarkerShape::Circle,
        MarkerShape::Square,
        MarkerShape::Triangle,
        MarkerShape::Diamond,
    ];
    for n in 0..9_u8 {
        let found = of_role(&state, PaintRole::Series(n));
        match &found[..] {
            [Primitive::Polyline { pattern, .. }] => {
                assert_eq!(*pattern, patterns[usize::from(n) % 3], "{n}")
            }
            // plot-engine@v2, `stroke.marker`: 7 points.
            [Primitive::Marker { shape, size, .. }] => {
                assert_eq!((*shape, *size), (shapes[usize::from(n) % 4], 7.0), "{n}");
            }
            other => panic!("series {n}: {other:?}"),
        }
    }
}

/// `RTR-022`, `mark.candles`: a line from high to low and a body, colored by gain or loss.
#[test]
fn rtr022_candles_have_line_and_body() {
    let c = |t_ms, open, high, low, close| Candle {
        t_ms,
        open,
        high,
        low,
        close,
    };
    let all = vec![
        c(DAY, 4.0, 8.0, 2.0, 6.0),
        c(2 * DAY, 6.0, 7.0, 1.0, 3.0),
        c(4 * DAY, 5.0, 6.0, 4.0, 5.0),
    ];
    let layer = Layer::candles(Id::new("c"), all.into()).unwrap();
    let day = DAY as f64;
    let state = plot(
        Axis::Time,
        Axis::Linear,
        view((0.0, 5.0 * day), (0.0, 10.0)),
        (500.0, 100.0),
        vec![layer],
    );
    let (gain, loss) = (
        of_role(&state, PaintRole::Gain),
        of_role(&state, PaintRole::Loss),
    );
    assert_eq!((gain.len(), loss.len()), (4, 2), "close = open is a gain");
    let Primitive::Segment { from, to, .. } = &gain[0] else {
        panic!("{gain:?}")
    };
    assert!(
        near(from[1].min(to[1]), 20.0) && near(from[1].max(to[1]), 80.0),
        "high 8 and low 2"
    );
    // The smallest distance is one day = 100 points: the body is 70 wide, around 100.
    let Primitive::Rect { rect, .. } = &gain[1] else {
        panic!("{gain:?}")
    };
    assert!(
        rect.iter()
            .zip([65.0, 40.0, 70.0, 20.0])
            .all(|(a, b)| near(*a, b)),
        "{rect:?}"
    );
    let Primitive::Rect { rect, .. } = &gain[3] else {
        panic!("{gain:?}")
    };
    assert!(rect[3] >= 1.0, "a body is at least one point high");
}

/// `RTR-022`, `mark.intervals`, `mark.line`: a milestone is a diamond of 0.6 times the band, and a run of
/// one sample is a circle of twice the width of the line (`plot-engine@v2`).
#[test]
fn rtr022_single_points_are_markers() {
    let tasks =
        Layer::intervals(Id::new("t"), vec![item("m", 1, 2 * DAY, 2 * DAY)].into()).unwrap();
    let days = (0.0, 4.0 * DAY as f64);
    let state = plot(
        Axis::Time,
        Axis::Band,
        view(days, (0.0, 4.0)),
        (400.0, 400.0),
        vec![tasks],
    );
    // The height of the band is 0.8 * 100 = 80, so the diamond has 48 points, at 200 and row 1.5 = 150.
    let found = of_role(&state, PaintRole::Task);
    let [
        Primitive::Marker {
            at,
            size,
            shape: MarkerShape::Diamond,
            ..
        },
    ] = &found[..]
    else {
        panic!("{found:?}")
    };
    assert!(
        near(at[0], 200.0) && near(at[1], 150.0) && near(*size, 48.0),
        "{at:?} {size}"
    );

    let data = [
        (1.0, Some(1.0)),
        (2.0, None),
        (3.0, Some(3.0)),
        (4.0, None),
        (5.0, Some(2.0)),
        (6.0, Some(2.0)),
    ];
    let line = Layer::line(Id::new("l"), samples(&data)).unwrap();
    let state = plot(
        Axis::Linear,
        Axis::Linear,
        view((0.0, 10.0), (0.0, 10.0)),
        (400.0, 300.0),
        vec![line],
    );
    let found = of_role(&state, PaintRole::Series(0));
    let sizes: Vec<f32> = found
        .iter()
        .filter_map(|p| match p {
            Primitive::Marker { size, .. } => Some(*size),
            _ => None,
        })
        .collect();
    assert_eq!((found.len(), sizes), (3, vec![4.5, 4.5]));
}

/// `RTR-026`, J2.4: what is not in view makes no primitives; a line goes on to the nearest sample outside.
#[test]
fn rtr026_only_what_is_in_view_is_drawn() {
    let count = |total: u32| {
        let all: Vec<_> = (0..total)
            .map(|i| item(&format!("t{i}"), i, 0, DAY))
            .collect();
        let layer = Layer::intervals(Id::new("t"), all.into()).unwrap();
        let size = (400.0, 400.0);
        let state = plot(
            Axis::Time,
            Axis::Band,
            view((0.0, DAY as f64), (0.0, 40.0)),
            size,
            vec![layer],
        );
        assert_eq!(of_role(&state, PaintRole::Task).len(), 40);
        state.scene().primitives().len()
    };
    assert_eq!(count(10_000), count(100_000));

    let steps: Vec<(f64, f64)> = (0..20).map(|i| (f64::from(i), 5.0)).collect();
    let line = Layer::line(Id::new("l"), full(&steps)).unwrap();
    let state = plot(
        Axis::Linear,
        Axis::Linear,
        view((4.5, 8.5), (0.0, 10.0)),
        (400.0, 300.0),
        vec![line],
    );
    let found = of_role(&state, PaintRole::Series(0));
    let [Primitive::Polyline { points, .. }] = &found[..] else {
        panic!("{found:?}")
    };
    // 5 to 8 and the edge samples 4 and 9, at 100 points for each unit.
    let xs: Vec<f32> = points.iter().map(|p| p[0].round()).collect();
    assert_eq!(xs, [-50.0, 50.0, 150.0, 250.0, 350.0, 450.0]);
}

/// The rules of `reduction`, written down a second time from the contract.
fn reduced(all: &[Sample], window: Window, columns: u32) -> Vec<usize> {
    if columns == 0 {
        return Vec::new();
    }
    let width = window.end() - window.start();
    let column =
        |x: f64| (((x - window.start()) / width * f64::from(columns)) as u32).min(columns - 1);
    let inside = |s: &Sample| s.x >= window.start() && s.x <= window.end();
    let mut kept = Vec::new();
    for wanted in 0..columns {
        let of: Vec<usize> = (0..all.len())
            .filter(|i| all[*i].y.is_some() && inside(&all[*i]) && column(all[*i].x) == wanted)
            .collect();
        if of.len() <= 4 {
            kept.extend(of);
            continue;
        }
        let y = |i: &usize| all[*i].y.unwrap();
        let least = *of
            .iter()
            .reduce(|a, b| if y(b) < y(a) { b } else { a })
            .unwrap();
        let most = *of
            .iter()
            .reduce(|a, b| if y(b) > y(a) { b } else { a })
            .unwrap();
        let mut four = vec![of[0], least, most, *of.last().unwrap()];
        four.sort_unstable();
        four.dedup();
        kept.extend(four);
    }
    let gaps: Vec<usize> = kept
        .windows(2)
        .filter_map(|pair| (pair[0] + 1..pair[1]).find(|i| all[*i].y.is_none()))
        .collect();
    kept.extend(gaps);
    kept.sort_unstable();
    kept
}

/// A series from a fixed rule (a linear congruence), with every `hole`-th value missing.
fn series(length: usize, hole: usize, seed: u64) -> Vec<Sample> {
    let mut state = seed;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 40) as f64 / 16_777_216.0
    };
    let mut x = 0.0;
    (0..length)
        .map(|i| {
            x += next();
            let y = (next() * 20.0).round();
            Sample {
                x,
                y: (hole == 0 || i % hole != 0).then_some(y),
            }
        })
        .collect()
}

/// `RTR-028`, J2.5: the indices of `reduction` for many series, with and without missing samples.
#[test]
fn rtr028_a_line_is_reduced_by_the_rules() {
    for (seed, length, hole, columns) in [
        (1, 400, 0, 10),
        (2, 400, 7, 10),
        (3, 90, 2, 5),
        (4, 1000, 31, 33),
        (5, 50, 1, 4),
    ] {
        let all = series(length, hole, seed);
        let end = all.last().unwrap().x;
        for window in [
            win(0.0, end),
            win(end * 0.25, end * 0.6),
            win(end + 1.0, end + 2.0),
        ] {
            assert_eq!(
                reduce_line(&all, window, columns),
                reduced(&all, window, columns),
                "series {seed}, {window:?}"
            );
        }
        assert!(reduce_line(&all, win(0.0, end), 0).is_empty());
    }
    let few: Vec<Sample> = (0..30)
        .map(|i| Sample {
            x: f64::from(i),
            y: Some(1.0),
        })
        .collect();
    assert_eq!(
        reduce_line(&few, win(0.0, 29.0), 100),
        (0..30).collect::<Vec<_>>()
    );
    // Five equal values in one column: first, last, and the earliest for least and most, which is the first.
    let equal = [1.0; 5].map(|y| Sample { x: 0.5, y: Some(y) });
    assert_eq!(reduce_line(&equal, win(0.0, 1.0), 1), [0, 4]);
}

/// `RTR-030`, J2.6: a plot 500 points wide at scale 2 has 1,000 columns with four samples at most, and two
/// samples at the edges.
#[test]
fn rtr030_a_long_line_has_four_samples_per_pixel() {
    for length in [100_000_u32, 1_000_000] {
        let all: Vec<Sample> = (0..length)
            .map(|i| Sample {
                x: f64::from(i),
                y: Some(f64::from(i % 1000 * 919 % 1000)),
            })
            .collect();
        let line = Layer::line(Id::new("l"), all.into()).unwrap();
        let x = (f64::from(length) * 0.1, f64::from(length) * 0.9);
        let state = plot(
            Axis::Linear,
            Axis::Linear,
            view(x, (0.0, 1000.0)),
            (500.0, 300.0),
            vec![line],
        );
        let found = of_role(&state, PaintRole::Series(0));
        let [Primitive::Polyline { points, .. }] = &found[..] else {
            panic!("no line")
        };
        assert!(
            points.len() <= 4_002 && points.len() > 2_000,
            "{}",
            points.len()
        );
    }
}

fn hit(state: &PlotState, x: f32, y: f32) -> Option<(String, usize)> {
    state
        .hit([x, y])
        .map(|h| (h.layer.as_str().to_owned(), h.index))
}

/// `RTR-032`, J3.4: the last layer with a hit wins; the hit has the index and the value of the data.
#[test]
fn rtr032_a_hit_has_the_original_value() {
    let bars = Layer::bars(Id::new("bars"), full(&[(2.0, 8.0), (6.0, 3.0)]), 2.0).unwrap();
    let line = Layer::line(Id::new("line"), full(&[(2.5, 5.0), (9.0, 5.0)])).unwrap();
    let state = plot(
        Axis::Linear,
        Axis::Linear,
        view((0.0, 10.0), (0.0, 10.0)),
        (400.0, 300.0),
        vec![bars, line],
    );
    let of = |name: &str, i| Some((name.to_owned(), i));
    // The bar at 2 covers x 40 to 120 and y 60 to 300; the sample 2.5 of the line is at 100, 8 points around.
    assert_eq!(hit(&state, 60.0, 200.0), of("bars", 0));
    assert_eq!(hit(&state, 107.9, 200.0), of("line", 0));
    assert_eq!(hit(&state, 108.5, 200.0), of("bars", 0));
    assert_eq!(hit(&state, 200.0, 10.0), None);
    assert_eq!(
        state.hit([60.0, 200.0]).unwrap().value,
        HitValue::Sample(Sample {
            x: 2.0,
            y: Some(8.0)
        })
    );
    for (x, y) in [(-0.5, 200.0), (400.5, 200.0), (60.0, -0.5), (60.0, 300.5)] {
        assert_eq!(hit(&state, x, y), None, "{x}, {y} is outside");
    }
}

/// `RTR-032`: points within 7 points, candles, and a line that is reduced.
#[test]
fn rtr032_each_layer_has_its_reach() {
    let dots = Layer::scatter(Id::new("d"), full(&[(5.0, 5.0), (5.0, 5.0)])).unwrap();
    let state = plot(
        Axis::Linear,
        Axis::Linear,
        view((0.0, 10.0), (0.0, 10.0)),
        (400.0, 300.0),
        vec![dots],
    );
    assert_eq!(
        hit(&state, 206.9, 150.0),
        Some(("d".to_owned(), 0)),
        "equal distances: the lower index"
    );
    assert_eq!(hit(&state, 207.5, 150.0), None);

    let many: Vec<Sample> = (0..100_000)
        .map(|i| Sample {
            x: f64::from(i),
            y: Some(f64::from(i % 13)),
        })
        .collect();
    let line = Layer::line(Id::new("l"), many.into()).unwrap();
    let state = plot(
        Axis::Linear,
        Axis::Linear,
        view((0.0, 100_000.0), (0.0, 13.0)),
        (500.0, 300.0),
        vec![line],
    );
    let found = state.hit([250.0, 100.0]).unwrap();
    // 250 of 500 points is x = 50,000, which is a sample; 50,000 % 13 = 2.
    assert_eq!(
        (found.index, found.value),
        (
            50_000,
            HitValue::Sample(Sample {
                x: 50_000.0,
                y: Some(2.0)
            })
        )
    );

    let c = Candle {
        t_ms: DAY,
        open: 4.0,
        high: 8.0,
        low: 2.0,
        close: 6.0,
    };
    let layer = Layer::candles(Id::new("c"), vec![c].into()).unwrap();
    let days = (0.0, 2.0 * DAY as f64);
    let state = plot(
        Axis::Time,
        Axis::Linear,
        view(days, (0.0, 10.0)),
        (200.0, 100.0),
        vec![layer],
    );
    // One candle has a body of 1 point, so 4 points count: 98 to 102, and 20 to 80 from high to low.
    assert_eq!(hit(&state, 101.5, 30.0), Some(("c".to_owned(), 0)));
    assert_eq!(
        (hit(&state, 103.0, 30.0), hit(&state, 100.0, 15.0)),
        (None, None)
    );
}

fn x_of(state: &PlotState) -> (f64, f64) {
    (state.viewport().x.start(), state.viewport().x.end())
}

fn about(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
}

/// `RTR-035`, `RTR-037`, J3.1: the wheel zooms a chart about the pointer and moves it, as one change.
#[test]
fn rtr035_the_wheel_zooms_about_the_pointer() {
    let mut state = chart();
    // f = 2; a = 2.5: 2.5 - 2.5 / 2 = 1.25 and 2.5 + 7.5 / 2 = 6.25.
    let event = state.apply(PlotInput::Wheel {
        at: [100.0, 150.0],
        dx: 0.0,
        dy: 100.0,
    });
    assert!(about(x_of(&state), (1.25, 6.25)), "{:?}", x_of(&state));
    assert_eq!(event, Some(PlotEvent::Viewport(state.viewport())));
    assert_eq!(
        (state.viewport().y.start(), state.viewport().y.end()),
        (0.0, 10.0)
    );
    // Back with f = 1/2, and 40 of 400 points to the right of the width 10 after it: 1 less.
    state.apply(PlotInput::Wheel {
        at: [100.0, 150.0],
        dx: 40.0,
        dy: -100.0,
    });
    assert!(about(x_of(&state), (-1.0, 9.0)), "{:?}", x_of(&state));
}

fn rows() -> PlotState {
    let all: Vec<_> = (0..100)
        .map(|i| item(&format!("t{i:05}"), i, MARCH, MARCH + DAY))
        .collect();
    let layer = Layer::intervals(Id::new("tasks"), all.into()).unwrap();
    let x = ((MARCH - DAY) as f64, (MARCH + 3 * DAY) as f64);
    plot(
        Axis::Time,
        Axis::Band,
        view(x, (40.0, 50.0)),
        (400.0, 400.0),
        vec![layer],
    )
}

/// `RTR-035`, J3.1: on rows the wheel scrolls: `dy` of minus a quarter of the height goes down a quarter.
#[test]
fn rtr035_the_wheel_scrolls_rows() {
    let mut state = rows();
    let before = x_of(&state);
    let event = state.apply(PlotInput::Wheel {
        at: [10.0, 10.0],
        dx: 0.0,
        dy: -100.0,
    });
    assert_eq!(event, Some(PlotEvent::Viewport(state.viewport())));
    let y = (state.viewport().y.start(), state.viewport().y.end());
    assert!(
        about(y, (42.5, 52.5)) && about(x_of(&state), before),
        "{y:?}"
    );
}

/// `RTR-035`, J3.1: a drag on an empty place pans; on rows it pans up and down too.
#[test]
fn rtr035_a_drag_pans() {
    let mut state = chart();
    assert_eq!(state.apply(PlotInput::Press { at: [200.0, 20.0] }), None);
    let event = state.apply(PlotInput::Drag { at: [240.0, 50.0] });
    assert!(
        about(x_of(&state), (-1.0, 9.0)),
        "40 of 400 points are 1: {:?}",
        x_of(&state)
    );
    assert_eq!(event, Some(PlotEvent::Viewport(state.viewport())));
    assert_eq!(state.viewport().y.start(), 0.0);
    state.apply(PlotInput::Release { at: [280.0, 50.0] });
    assert!(
        about(x_of(&state), (-2.0, 8.0)),
        "Release goes as a Drag first"
    );
    for idle in [
        PlotInput::Drag { at: [0.0, 0.0] },
        PlotInput::Release { at: [0.0, 0.0] },
        PlotInput::Cancel,
    ] {
        assert_eq!(state.apply(idle), None, "nothing is dragged");
    }
    assert!(about(x_of(&state), (-2.0, 8.0)));
    state.apply(PlotInput::Press { at: [-5.0, 20.0] });
    assert_eq!(
        state.apply(PlotInput::Drag { at: [100.0, 20.0] }),
        None,
        "a press outside starts nothing"
    );

    let mut state = rows();
    // 2026-02-28 is empty: x below 100.
    state.apply(PlotInput::Press { at: [20.0, 200.0] });
    state.apply(PlotInput::Drag { at: [20.0, 160.0] });
    let y = (state.viewport().y.start(), state.viewport().y.end());
    assert!(
        about(y, (41.0, 51.0)),
        "40 of 400 points are one of ten rows: {y:?}"
    );
}

/// `RTR-013`, `RTR-035`, J3.2: what cannot be shown changes nothing: no viewport, no step, no event.
#[test]
fn rtr013_a_wrong_viewport_is_refused() {
    let minute = 60_000.0;
    let mut state = PlotState::new(Axis::Time, Axis::Linear, view((0.0, minute), (0.0, 1.0)));
    state.apply(PlotInput::Resize {
        width: 400.0,
        height: 300.0,
        scale: 1.0,
    });
    let (before, stats) = (state.viewport(), state.stats());
    assert_eq!(
        state.apply(PlotInput::Wheel {
            at: [200.0, 100.0],
            dx: 0.0,
            dy: 1.0
        }),
        None
    );
    assert!(
        !state.set_viewport(view((0.0, minute - 1.0), (0.0, 1.0))),
        "narrower than a minute"
    );
    let wrong = [
        PlotInput::Resize {
            width: f32::NAN,
            height: 300.0,
            scale: 1.0,
        },
        PlotInput::Resize {
            width: 0.0,
            height: 300.0,
            scale: 1.0,
        },
        PlotInput::Resize {
            width: 400.0,
            height: 300.0,
            scale: 0.0,
        },
        PlotInput::Hover {
            at: Some([f32::INFINITY, 0.0]),
        },
        PlotInput::Wheel {
            at: [0.0, 0.0],
            dx: f32::NAN,
            dy: 0.0,
        },
        PlotInput::Press {
            at: [f32::NAN, 0.0],
        },
    ];
    for input in wrong {
        assert_eq!(state.apply(input), None, "{input:?}");
        assert_eq!(
            (state.viewport(), state.stats()),
            (before, stats),
            "{input:?}"
        );
    }
    assert!(state.set_viewport(view((0.0, minute), (0.0, 2.0))));
    let mut lines = PlotState::new(Axis::Linear, Axis::Band, view((0.0, 1.0), (0.0, 2.0)));
    assert!(
        lines.set_viewport(view((0.0, 1e-9), (0.0, 1.0))),
        "the least widths are allowed"
    );
    assert!(!lines.set_viewport(view((0.0, 0.9e-9), (0.0, 1.0))));
    assert!(!lines.set_viewport(view((0.0, 1.0), (0.0, 0.9))));
}

/// `RTR-022`, `RTR-037`, J3.3: crosshair and marker are in the overlay, nothing is reported, and both go.
#[test]
fn rtr037_hovering_is_drawn_and_not_reported() {
    let mut state = chart();
    let scene = state.scene().clone();
    assert_eq!(
        state.apply(PlotInput::Hover {
            at: Some([203.0, 40.0])
        }),
        None
    );
    let found = state.overlay().to_vec();
    assert_eq!(found.len(), 3, "{found:?}");
    for (p, same) in found[..2].iter().zip([0_usize, 1]) {
        let Primitive::Segment {
            from,
            to,
            role: PaintRole::Crosshair,
            ..
        } = p
        else {
            panic!("{p:?}")
        };
        let at = [203.0, 40.0][same];
        assert!(from[same] == at && to[same] == at, "{p:?}");
    }
    // The sample (5, 4) is at 200 and 300 - 120 = 180.
    let Primitive::Marker {
        at,
        size,
        shape: MarkerShape::Circle,
        role: PaintRole::Hover,
    } = &found[2]
    else {
        panic!("{:?}", found[2]);
    };
    assert!(near(at[0], 200.0) && near(at[1], 180.0) && *size == 8.0);
    assert_eq!(state.hover().map(|h| h.index), Some(1));
    assert_eq!(state.apply(PlotInput::Hover { at: None }), None);
    assert!(state.overlay().is_empty() && state.hover().is_none() && state.scene() == &scene);
}

/// Presses the task in row 42 in the middle and drags it by this many hours; a day is 100 points wide.
fn dragged(hours: f32) -> PlotState {
    let mut state = rows();
    // Row 42 is the third of ten on 400 points: its middle is at 100.
    assert_eq!(state.apply(PlotInput::Press { at: [150.0, 100.0] }), None);
    assert_eq!(
        state.apply(PlotInput::Drag {
            at: [150.0 + hours * 100.0 / 24.0, 100.0]
        }),
        None
    );
    state
}

fn end(state: &mut PlotState, hours: f32) -> Option<PlotEvent> {
    state.apply(PlotInput::Release {
        at: [150.0 + hours * 100.0 / 24.0, 100.0],
    })
}

fn proposal(hours: i64) -> IntervalProposal {
    let before = Span {
        start_ms: MARCH,
        end_ms: MARCH + DAY,
    };
    let after = Span {
        start_ms: MARCH + hours * HOUR,
        end_ms: MARCH + DAY + hours * HOUR,
    };
    IntervalProposal {
        layer: Id::new("tasks"),
        id: Id::new("t00042"),
        before,
        after,
    }
}

/// `RTR-038`, `RTR-039`, J3.5: a drag by 3.4 hours shows the task three hours later; the release proposes
/// that, once.
#[test]
fn rtr038_a_drag_shows_whole_hours() {
    let fresh = rows();
    let mut state = dragged(3.4);
    assert!(
        state.scene() == fresh.scene(),
        "the scene changes during the drag"
    );
    let shown: Vec<&Primitive> = state
        .overlay()
        .iter()
        .filter(|p| {
            matches!(
                p,
                Primitive::Rect {
                    role: PaintRole::Preview,
                    ..
                }
            )
        })
        .collect();
    let [Primitive::Rect { rect, .. }] = shown[..] else {
        panic!("{:?}", state.overlay())
    };
    // 100 + 3 / 24 * 100 = 112.5
    assert!(near(rect[0], 112.5) && near(rect[2], 100.0), "{rect:?}");
    assert_eq!(end(&mut state, 3.4), Some(PlotEvent::Proposal(proposal(3))));
    assert!(state.overlay().iter().all(|p| !matches!(
        p,
        Primitive::Rect {
            role: PaintRole::Preview,
            ..
        }
    )));
    assert_eq!(end(&mut state, 3.4), None, "a second proposal");
    assert!(
        state.scene() == fresh.scene(),
        "RTR-041: the host did nothing"
    );
}

/// `RTR-038`: halves are rounded away from zero, in both directions.
#[test]
fn rtr038_halves_go_away_from_zero() {
    // 64 hours on 1,024 points: 16 points an hour, and the task from 256 to 640. All places are exact
    // parts of the width, so that no rounding of the computer decides.
    let layer = Layer::intervals(
        Id::new("tasks"),
        vec![item("t00042", 0, MARCH, MARCH + DAY)].into(),
    )
    .unwrap();
    let x = ((MARCH - 16 * HOUR) as f64, (MARCH + 48 * HOUR) as f64);
    for (points, hours) in [(8.0, 1), (-8.0, -1), (7.0, 0)] {
        let size = (1024.0, 100.0);
        let mut state = plot(
            Axis::Time,
            Axis::Band,
            view(x, (0.0, 1.0)),
            size,
            vec![layer.clone()],
        );
        state.apply(PlotInput::Press { at: [384.0, 50.0] });
        let event = state.apply(PlotInput::Release {
            at: [384.0 + points, 50.0],
        });
        let wanted = (hours != 0).then(|| PlotEvent::Proposal(proposal(hours)));
        assert_eq!(event, wanted, "{points} points");
    }
}

/// `RTR-039`, J3.6: a short drag, one that is cancelled and one whose layer is replaced propose nothing.
#[test]
fn rtr039_a_cancelled_drag_proposes_nothing() {
    let layer = || {
        let all: Vec<_> = (0..100)
            .map(|i| item(&format!("t{i:05}"), i, MARCH, MARCH + DAY))
            .collect();
        Layer::intervals(Id::new("tasks"), all.into()).unwrap()
    };
    let mut state = dragged(1.0 / 3.0);
    assert_eq!(end(&mut state, 1.0 / 3.0), None, "20 minutes are no hour");
    let mut state = dragged(3.0);
    assert_eq!(state.apply(PlotInput::Cancel), None);
    assert!(state.overlay().is_empty());
    assert_eq!(end(&mut state, 3.0), None);
    let mut state = dragged(3.0);
    state.replace_layer(layer()).unwrap();
    assert!(state.overlay().is_empty(), "the preview stays");
    assert_eq!(end(&mut state, 3.0), None);
    let mut state = dragged(3.0);
    state.apply(PlotInput::Press { at: [20.0, 20.0] });
    assert!(
        state.overlay().is_empty(),
        "a second press cancels the first drag"
    );
}

/// `RTR-041`, J3.7: after the host takes the proposal, the task is drawn three hours later.
#[test]
fn rtr041_an_accepted_proposal_is_drawn() {
    let mut state = dragged(3.0);
    let Some(PlotEvent::Proposal(change)) = end(&mut state, 3.0) else {
        panic!("no proposal")
    };
    let all: Vec<_> = (0..100_u32)
        .map(|i| {
            let mut task = item(&format!("t{i:05}"), i, MARCH, MARCH + DAY);
            if task.id == change.id {
                task.span = change.after;
            }
            task
        })
        .collect();
    state
        .replace_layer(Layer::intervals(Id::new("tasks"), all.into()).unwrap())
        .unwrap();
    let lefts: Vec<f32> = of_role(&state, PaintRole::Task)
        .iter()
        .filter_map(|p| match p {
            Primitive::Rect { rect, .. } => Some(rect[0]),
            _ => None,
        })
        .collect();
    assert_eq!(lefts.iter().filter(|x| near(**x, 112.5)).count(), 1);
    assert_eq!(lefts.iter().filter(|x| near(**x, 100.0)).count(), 9);
}

/// `scene.empty`, `scene.bounds`: without a size nothing is drawn, and far values stay in bounds.
#[test]
fn rtr022_nothing_is_drawn_without_a_size() {
    let mut state = PlotState::new(Axis::Linear, Axis::Linear, view((0.0, 1e-6), (0.0, 1e-6)));
    state
        .add_layer(Layer::line(Id::new("a"), full(&[(-1e9, -1e9), (1e9, 1e9)])).unwrap())
        .unwrap();
    assert!(state.scene().primitives().is_empty() && state.scene().x_ticks().is_empty());
    assert!(state.hit([0.0, 0.0]).is_none());
    state.apply(PlotInput::Resize {
        width: 400.0,
        height: 300.0,
        scale: 1.0,
    });
    for p in of_role(&state, PaintRole::Series(0)) {
        let Primitive::Polyline { points, .. } = p else {
            continue;
        };
        assert!(
            points.iter().flatten().all(|v| v.abs() <= 1_000_000.0),
            "{points:?}"
        );
    }
}
