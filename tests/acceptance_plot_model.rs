//! Acceptance tests of `rendering-trial` v1, library part, model layer (`model.plot`).
//! Expected values are computed by hand from `interfaces.toml` and `journeys.md`.
//! The widths of lines and markers are those of `plot-engine@v2` (`PLE-048`), which replaced them.
//!
//! | Requirement | Tests |
//! |-------------|-------|
//! | RTR-001 | `rtr001_*` |
//! | RTR-006 | `rtr006_*` |
//! | RTR-007 | `rtr007_*` |
//! | RTR-009 | `rtr009_*` |
//! | RTR-013 | `rtr013_*` |
//! | RTR-014 | `rtr014_*` |
//! | RTR-017 | `rtr017_*` |
//! | RTR-019 | `rtr019_*` |
//! | RTR-020 | `rtr020_*` |
//! | RTR-022 | `rtr022_*` |
//! | RTR-026 | `rtr026_*` |
//! | RTR-028 | `rtr028_*` |
//! | RTR-030 | `rtr030_*` |
//! | RTR-032 | `rtr032_*` |
//! | RTR-035, RTR-037 | `rtr035_*`, `rtr037_*` |
//! | RTR-038, RTR-039, RTR-041 | `rtr038_*`, `rtr039_*`, `rtr041_*` |
//!
//! RTR-042 to RTR-047 are in `acceptance_plot_view.rs`.

#![cfg(any(feature = "charts-core", feature = "planning"))]
#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

use std::sync::Arc;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::plot::{
    Axis, Candle, EngineStats, Hit, HitValue, IntervalItem, IntervalProposal, Layer, MarkerShape,
    PaintRole, PlotEvent, PlotInput, PlotState, Primitive, Sample, Scale, Scene, Span,
    StrokePattern, Ticks, Viewport, Window, reduce_line,
};

/// 2026-03-01T00:00:00Z in milliseconds.
const T0: i64 = 1_772_323_200_000;
const MIN: i64 = 60_000;
const HOUR: i64 = 3_600_000;
const DAY: i64 = 86_400_000;

// --- helpers ---

fn win(start: f64, end: f64) -> Window {
    Window::new(start, end).expect("valid window")
}

fn vp(x: (f64, f64), y: (f64, f64)) -> Viewport {
    Viewport {
        x: win(x.0, x.1),
        y: win(y.0, y.1),
    }
}

fn resize(plot: &mut PlotState, width: f32, height: f32) {
    plot.apply(PlotInput::Resize {
        width,
        height,
        scale: 1.0,
    });
}

fn state(x: Axis, y: Axis, view: Viewport, width: f32, height: f32) -> PlotState {
    let mut plot = PlotState::new(x, y, view);
    resize(&mut plot, width, height);
    plot
}

fn linear(x: (f64, f64), y: (f64, f64), width: f32, height: f32) -> PlotState {
    state(Axis::Linear, Axis::Linear, vp(x, y), width, height)
}

/// Time x from `T0` over `minutes`, band y over `rows`.
fn gantt(minutes: i64, rows: f64, width: f32, height: f32) -> PlotState {
    let x = (T0 as f64, (T0 + minutes * MIN) as f64);
    state(Axis::Time, Axis::Band, vp(x, (0.0, rows)), width, height)
}

fn samples(points: &[(f64, f64)]) -> Arc<[Sample]> {
    points
        .iter()
        .map(|&(x, y)| Sample { x, y: Some(y) })
        .collect()
}

fn gappy(points: &[(f64, Option<f64>)]) -> Arc<[Sample]> {
    points.iter().map(|&(x, y)| Sample { x, y }).collect()
}

fn line(id: &str, points: &[(f64, f64)]) -> Layer {
    Layer::line(Id::new(id), samples(points)).expect("line")
}

fn scatter(id: &str, points: &[(f64, f64)]) -> Layer {
    Layer::scatter(Id::new(id), samples(points)).expect("scatter")
}

fn bars(id: &str, points: &[(f64, f64)], width: f64) -> Layer {
    Layer::bars(Id::new(id), samples(points), width).expect("bars")
}

fn candle(t_ms: i64, open: f64, high: f64, low: f64, close: f64) -> Candle {
    Candle {
        t_ms,
        open,
        high,
        low,
        close,
    }
}

fn candles(id: &str, list: &[Candle]) -> Layer {
    Layer::candles(Id::new(id), list.into()).expect("candles")
}

fn item(id: &str, row: u32, start_ms: i64, end_ms: i64) -> IntervalItem {
    IntervalItem {
        id: Id::new(id),
        row,
        span: Span { start_ms, end_ms },
    }
}

fn intervals(id: &str, items: &[IntervalItem]) -> Layer {
    Layer::intervals(Id::new(id), items.into()).expect("intervals")
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.01
}

fn close_all(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| close(*a, *b))
}

/// Rectangles of one role, as `[x, y, width, height]`.
fn rects(list: &[Primitive], wanted: PaintRole) -> Vec<[f32; 4]> {
    list.iter()
        .filter_map(|p| match p {
            Primitive::Rect { rect, role } if *role == wanted => Some(*rect),
            _ => None,
        })
        .collect()
}

fn polylines(list: &[Primitive]) -> Vec<(Vec<[f32; 2]>, StrokePattern, PaintRole)> {
    list.iter()
        .filter_map(|p| match p {
            Primitive::Polyline {
                points,
                pattern,
                role,
                width,
            } => {
                assert!(close(*width, 2.25), "line width {width}");
                Some((points.clone(), *pattern, *role))
            }
            _ => None,
        })
        .collect()
}

fn markers(list: &[Primitive]) -> Vec<([f32; 2], f32, MarkerShape, PaintRole)> {
    list.iter()
        .filter_map(|p| match p {
            Primitive::Marker {
                at,
                size,
                shape,
                role,
            } => Some((*at, *size, *shape, *role)),
            _ => None,
        })
        .collect()
}

fn segments(list: &[Primitive], wanted: PaintRole) -> Vec<([f32; 2], [f32; 2], f32)> {
    list.iter()
        .filter_map(|p| match p {
            Primitive::Segment {
                from,
                to,
                width,
                role,
            } if *role == wanted => Some((*from, *to, *width)),
            _ => None,
        })
        .collect()
}

fn assert_points(actual: &[[f32; 2]], expected: &[[f32; 2]]) {
    assert_eq!(actual.len(), expected.len(), "{actual:?} vs {expected:?}");
    for (a, e) in actual.iter().zip(expected) {
        assert!(close_all(a, e), "{actual:?} vs {expected:?}");
    }
}

/// Increase of every counter since `before`, as data, transform, scale, scene, overlay.
fn delta(plot: &PlotState, before: EngineStats) -> [u64; 5] {
    let now = plot.stats();
    [
        now.data - before.data,
        now.transform - before.transform,
        now.scale - before.scale,
        now.scene - before.scene,
        now.overlay - before.overlay,
    ]
}

fn assert_viewport(actual: Viewport, x: (f64, f64), y: (f64, f64)) {
    let got = [
        actual.x.start(),
        actual.x.end(),
        actual.y.start(),
        actual.y.end(),
    ];
    for (g, e) in got.iter().zip([x.0, x.1, y.0, y.1]) {
        assert!(
            (g - e).abs() <= 1e-3,
            "viewport {got:?}, expected {x:?} {y:?}"
        );
    }
}

/// The viewport of the one event the input returned.
fn viewport_event(event: Option<PlotEvent>, plot: &PlotState) -> Viewport {
    match event {
        Some(PlotEvent::Viewport(v)) => {
            assert_eq!(
                v,
                plot.viewport(),
                "RTR-037: event carries the new viewport"
            );
            v
        }
        other => panic!("expected a viewport event, got {other:?}"),
    }
}

fn proposal(event: Option<PlotEvent>) -> IntervalProposal {
    match event {
        Some(PlotEvent::Proposal(p)) => p,
        other => panic!("expected a proposal, got {other:?}"),
    }
}

/// Deterministic generator (SplitMix64) for the property tests.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

// --- RTR-001: items, traits, errors ---

#[test]
fn rtr001_items_have_the_given_signatures_and_traits() {
    fn value<T: Clone + Copy + std::fmt::Debug + PartialEq>() {}
    fn shared<T: Clone + std::fmt::Debug + Send + Sync>() {}
    fn data<T: Clone + std::fmt::Debug + PartialEq>() {}
    fn key<T: Clone + std::fmt::Debug + Ord + std::hash::Hash + std::fmt::Display>() {}
    fn error<T: Clone + PartialEq + std::error::Error>() {}
    fn eq<T: Eq + std::hash::Hash>() {}
    fn eq_only<T: Eq>() {}
    fn default<T: Default + Eq>() {}

    key::<Id>();
    error::<ModelError>();
    value::<Axis>();
    value::<Window>();
    value::<Viewport>();
    value::<Sample>();
    value::<Candle>();
    value::<Span>();
    value::<PlotInput>();
    value::<Scale>();
    value::<PaintRole>();
    value::<StrokePattern>();
    value::<MarkerShape>();
    value::<EngineStats>();
    eq::<PaintRole>();
    eq_only::<Axis>();
    eq_only::<Span>();
    eq_only::<IntervalItem>();
    eq_only::<IntervalProposal>();
    default::<EngineStats>();
    shared::<Layer>();
    shared::<PlotState>();
    data::<IntervalItem>();
    data::<PlotEvent>();
    data::<IntervalProposal>();
    data::<Hit>();
    data::<HitValue>();
    data::<Ticks>();
    data::<Scene>();
    data::<Primitive>();

    let _: fn(f64, f64) -> Result<Window, ModelError> = Window::new;
    let _: fn(Axis, Window) -> Scale = Scale::new;
    let _: fn(&Scale, f64, f32) -> f32 = Scale::position;
    let _: fn(&Scale, f32, f32) -> f64 = Scale::value_at;
    let _: fn(&Scale, u32, f32) -> Option<(f32, f32)> = Scale::band_range;
    let _: fn(&Scale, u32) -> Ticks = Scale::ticks;
    let _: fn(&[Sample], Window, u32) -> Vec<usize> = reduce_line;
    let _: fn(Id, Arc<[Sample]>) -> Result<Layer, ModelError> = Layer::line;
    type Bars = fn(Id, Arc<[Sample]>, f64) -> Result<Layer, ModelError>;
    let _: Bars = Layer::bars;
    let _: fn(Id, Arc<[Sample]>) -> Result<Layer, ModelError> = Layer::scatter;
    let _: fn(Id, Arc<[Candle]>) -> Result<Layer, ModelError> = Layer::candles;
    let _: fn(Id, Arc<[IntervalItem]>) -> Result<Layer, ModelError> = Layer::intervals;
    let _: fn(Axis, Axis, Viewport) -> PlotState = PlotState::new;
    let _: fn(&mut PlotState, Layer) -> Result<(), ModelError> = PlotState::add_layer;
    let _: fn(&mut PlotState, Layer) -> Result<(), ModelError> = PlotState::replace_layer;
    let _: fn(&PlotState) -> Viewport = PlotState::viewport;
    let _: fn(&mut PlotState, Viewport) -> bool = PlotState::set_viewport;
    let _: fn(&mut PlotState, PlotInput) -> Option<PlotEvent> = PlotState::apply;
    let _: fn(&PlotState) -> Option<&Hit> = PlotState::hover;
    let _: fn(&PlotState, [f32; 2]) -> Option<Hit> = PlotState::hit;
    let _: fn(&PlotState) -> &Scene = PlotState::scene;
    let _: fn(&PlotState) -> &[Primitive] = PlotState::overlay;
    let _: fn(&PlotState) -> EngineStats = PlotState::stats;
    let _: fn(&Scene) -> &[Primitive] = Scene::primitives;
    let _: fn(&Scene) -> &[(f32, f64)] = Scene::x_ticks;
    let _: fn(&Scene) -> &[(f32, f64)] = Scene::y_ticks;
    let _: fn(&Scene) -> (f32, f32) = Scene::size;

    let id = Id::new(String::from("a b"));
    assert_eq!(id.as_str(), "a b");
    assert_eq!(id.to_string(), "a b", "Display is the text unchanged");
}

#[test]
fn rtr001_each_error_has_its_code() {
    let id = Id::new("a");
    let cases = [
        (ModelError::NonFinite { index: 0 }, "non_finite"),
        (ModelError::InvalidDomain, "invalid_domain"),
        (ModelError::OutOfOrder { index: 0 }, "out_of_order"),
        (ModelError::InvalidCandle { index: 0 }, "invalid_candle"),
        (ModelError::InvalidInterval { index: 0 }, "invalid_interval"),
        (ModelError::DuplicateId { id: id.clone() }, "duplicate_id"),
        (ModelError::UnknownId { id }, "unknown_id"),
    ];
    for (error, code) in cases {
        assert_eq!(error.code(), code);
        assert!(!error.to_string().is_empty());
    }
}

// --- RTR-006: windows ---

#[test]
fn rtr006_window_reports_the_non_finite_argument() {
    assert_eq!(
        Window::new(0.0, f64::INFINITY),
        Err(ModelError::NonFinite { index: 1 })
    );
    assert_eq!(
        Window::new(0.0, f64::NAN),
        Err(ModelError::NonFinite { index: 1 })
    );
    assert_eq!(
        Window::new(f64::NAN, 1.0),
        Err(ModelError::NonFinite { index: 0 })
    );
    assert_eq!(
        Window::new(f64::NEG_INFINITY, 1.0),
        Err(ModelError::NonFinite { index: 0 })
    );
}

#[test]
fn rtr006_window_rejects_an_invalid_domain() {
    let invalid = [
        (1.0, 1.0),
        (2.0, 1.0),
        (-f64::MAX, f64::MAX), // the width is not finite
        (1e13, 1e13 + 0.5),    // below 1e-13 * 1e13 = 1
        (-1e13 - 0.5, -1e13),
    ];
    for (start, end) in invalid {
        assert_eq!(
            Window::new(start, end),
            Err(ModelError::InvalidDomain),
            "{start} {end}"
        );
    }
}

#[test]
fn rtr006_window_keeps_valid_bounds() {
    for (start, end) in [(-10.0, 30.0), (0.0, 1e-300), (1e13, 1e13 + 2.0)] {
        let window = win(start, end);
        assert_eq!((window.start(), window.end()), (start, end));
    }
}

// --- RTR-007: scales ---

#[test]
fn rtr007_position_and_value_follow_the_formulas() {
    let scale = Scale::new(Axis::Linear, win(-10.0, 30.0));
    for (value, position) in [(-10.0, 0.0), (30.0, 400.0), (50.0, 600.0), (-20.0, -100.0)] {
        assert!(close(scale.position(value, 400.0), position), "{value}");
        assert!(
            (scale.value_at(position, 400.0) - value).abs() < 1e-6,
            "{position}"
        );
    }
    for length in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(scale.position(20.0, length), 0.0, "length {length}");
        assert_eq!(scale.value_at(20.0, length), -10.0, "length {length}");
    }
}

#[test]
fn rtr007_values_survive_the_round_trip() {
    let mut rng = Rng(7);
    let scale = Scale::new(Axis::Linear, win(-10.0, 30.0));
    for _ in 0..2_000 {
        let value = -10.0 + 40.0 * rng.unit();
        let length = 1.0 + (rng.below(4_000)) as f32;
        let back = scale.value_at(scale.position(value, length), length);
        assert!(
            (back - value).abs() <= 40.0 * 1e-6,
            "{value} -> {back} at {length}"
        );
    }
}

#[test]
fn rtr007_band_range_covers_eight_tenths_of_a_visible_band() {
    let band = Scale::new(Axis::Band, win(0.0, 4.0));
    let (from, to) = band.band_range(1, 400.0).expect("band 1 is visible");
    assert!(close(from, 110.0) && close(to, 190.0), "{from} {to}");
    assert_eq!(band.band_range(7, 400.0), None);
    let partly = Scale::new(Axis::Band, win(1.5, 3.5));
    let (from, to) = partly.band_range(1, 200.0).expect("band 1 intersects");
    assert!(close(from, -40.0) && close(to, 40.0), "{from} {to}");
    assert_eq!(partly.band_range(0, 200.0), None);
    for axis in [Axis::Linear, Axis::Time] {
        assert_eq!(Scale::new(axis, win(0.0, 4.0)).band_range(1, 400.0), None);
    }
}

// --- RTR-009: ticks ---

fn ticks(axis: Axis, start: f64, end: f64, target: u32) -> Ticks {
    Scale::new(axis, win(start, end)).ticks(target)
}

fn assert_ticks(actual: &Ticks, step: f64, values: &[f64]) {
    assert!(
        (actual.step - step).abs() <= step * 1e-12,
        "step {} vs {step}",
        actual.step
    );
    assert_eq!(
        actual.values.len(),
        values.len(),
        "{:?} vs {values:?}",
        actual.values
    );
    for (a, e) in actual.values.iter().zip(values) {
        assert!(
            (a - e).abs() <= step * 1e-9,
            "{:?} vs {values:?}",
            actual.values
        );
    }
}

#[test]
fn rtr009_linear_ticks_use_steps_of_1_2_5() {
    let tens: Vec<f64> = (0..10).map(|k| f64::from(k) * 10.0).collect();
    assert_ticks(&ticks(Axis::Linear, 0.0, 97.0, 10), 10.0, &tens);
    assert_ticks(&ticks(Axis::Linear, -0.3, 0.71, 4), 0.5, &[0.0, 0.5]);
    assert_ticks(
        &ticks(Axis::Linear, -25.0, 25.0, 5),
        10.0,
        &[-20.0, -10.0, 0.0, 10.0, 20.0],
    );
    // raw 20 is itself a step; both ends are ticks.
    assert_ticks(
        &ticks(Axis::Linear, 0.0, 100.0, 5),
        20.0,
        &[0.0, 20.0, 40.0, 60.0, 80.0, 100.0],
    );
    // Target 0 is read as 1.
    assert_ticks(&ticks(Axis::Linear, 0.0, 97.0, 0), 100.0, &[0.0]);
    assert_ticks(
        &ticks(Axis::Linear, 0.0, 0.35, 4),
        0.1,
        &[0.0, 0.1, 0.2, 0.3],
    );
}

/// Multiples of `step` inside `start ..= end`, all in milliseconds.
fn multiples(start: i64, end: i64, step: i64) -> Vec<f64> {
    let first = start.div_euclid(step) + i64::from(start.rem_euclid(step) != 0);
    (first..=end.div_euclid(step))
        .map(|k| (k * step) as f64)
        .collect()
}

#[test]
fn rtr009_time_ticks_are_utc_multiples_of_a_listed_step() {
    // 3 hours from 00:07 with target 8: raw 1350 s, step 30 min, on the half hour in UTC.
    let (from, to) = (T0 + 7 * MIN, T0 + 7 * MIN + 3 * HOUR);
    let half = ticks(Axis::Time, from as f64, to as f64, 8);
    assert_ticks(&half, (30 * MIN) as f64, &multiples(from, to, 30 * MIN));
    assert_eq!(half.values.first(), Some(&((T0 + 30 * MIN) as f64)));

    // 10 days, target 10: exactly one day.
    let day = ticks(Axis::Time, T0 as f64, (T0 + 10 * DAY) as f64, 10);
    assert_ticks(&day, DAY as f64, &multiples(T0, T0 + 10 * DAY, DAY));

    // 70 days, target 10: exactly the largest listed step, 7 days.
    let week = ticks(Axis::Time, T0 as f64, (T0 + 70 * DAY) as f64, 10);
    assert_ticks(
        &week,
        (7 * DAY) as f64,
        &multiples(T0, T0 + 70 * DAY, 7 * DAY),
    );

    // One minute, target 100: raw 0.6 s, the smallest step is 1 s.
    let second = ticks(Axis::Time, T0 as f64, (T0 + MIN) as f64, 100);
    assert_ticks(&second, 1000.0, &multiples(T0, T0 + MIN, 1000));
}

#[test]
fn ple006_time_ticks_beyond_two_weeks_stand_at_the_start_of_months_and_years() {
    // raw 8 days: two weeks.
    let weeks = ticks(Axis::Time, T0 as f64, (T0 + 80 * DAY) as f64, 10);
    let step = 14 * DAY;
    assert_ticks(&weeks, step as f64, &multiples(T0, T0 + 80 * DAY, step));
    let days = |all: &[i64]| {
        all.iter()
            .map(|d| (T0 + d * DAY) as f64)
            .collect::<Vec<_>>()
    };
    // 150 days from 2026-03-01, target 5: raw 30 days, each month.
    let months = ticks(Axis::Time, T0 as f64, (T0 + 150 * DAY) as f64, 5);
    let starts = days(&[0, 31, 61, 92, 122]);
    assert_ticks(&months, (30 * DAY) as f64, &starts);
    // Three years, target 4: raw 274 days, each year; 2028 is a leap year.
    let years = ticks(Axis::Time, T0 as f64, (T0 + 1_100 * DAY) as f64, 4);
    let starts = days(&[306, 671, 1_037]);
    assert_ticks(&years, (365 * DAY) as f64, &starts);
}

#[test]
fn rtr009_band_ticks_are_band_centres() {
    assert_ticks(&ticks(Axis::Band, 1.5, 4.2, 3), 1.0, &[1.5, 2.5, 3.5, 4.5]);
    // There is no band below 0.
    assert_ticks(&ticks(Axis::Band, -2.0, 1.5, 3), 1.0, &[0.5, 1.5]);
}

#[test]
fn rtr009_plot_uses_its_size_for_the_tick_target() {
    // Width 800: target 10, step 10. Height 100: target max(2, 2) = 2, step 50.
    let plot = linear((0.0, 97.0), (0.0, 97.0), 800.0, 100.0);
    let xs: Vec<f64> = plot.scene().x_ticks().iter().map(|t| t.1).collect();
    let ys: Vec<f64> = plot.scene().y_ticks().iter().map(|t| t.1).collect();
    assert_eq!(xs, (0..10).map(|k| f64::from(k) * 10.0).collect::<Vec<_>>());
    assert_eq!(ys, vec![0.0, 50.0]);
    // Small plots keep a target of 2.
    let small = linear((0.0, 97.0), (0.0, 97.0), 60.0, 30.0);
    let xs: Vec<f64> = small.scene().x_ticks().iter().map(|t| t.1).collect();
    assert_eq!(xs, vec![0.0, 50.0]);
}

// --- RTR-014: one pair of scales ---

#[test]
fn rtr014_all_layer_kinds_place_the_same_time_at_the_same_x() {
    let at = T0 + 12 * HOUR;
    let x = (T0 as f64, (T0 + DAY) as f64);
    let view = vp(x, (0.0, 10.0));
    let t = at as f64;
    let layers = [
        line("l", &[(t, 5.0), ((at + HOUR) as f64, 5.0)]),
        bars("b", &[(t, 5.0)], HOUR as f64),
        scatter("s", &[(t, 5.0)]),
        candles("c", &[candle(at, 1.0, 9.0, 1.0, 9.0)]),
    ];
    let mut found = Vec::new();
    for layer in layers {
        let mut plot = state(Axis::Time, Axis::Linear, view, 480.0, 300.0);
        plot.add_layer(layer).expect("layer");
        let list = plot.scene().primitives();
        if let Some((points, _, _)) = polylines(list).first() {
            found.push(points[0][0]);
        }
        if let Some(rect) = rects(list, PaintRole::Series(0)).first() {
            found.push(rect[0] + rect[2] / 2.0);
        }
        if let Some(marker) = markers(list).first() {
            found.push(marker.0[0]);
        }
        if let Some(wick) = segments(list, PaintRole::Gain).first() {
            found.push(wick.0[0]);
        }
    }
    let mut plan = state(Axis::Time, Axis::Band, vp(x, (0.0, 4.0)), 480.0, 120.0);
    plan.add_layer(intervals("i", &[item("a", 0, at, at + HOUR)]))
        .expect("intervals");
    found.push(rects(plan.scene().primitives(), PaintRole::Task)[0][0]);
    assert_eq!(found.len(), 5);
    assert!(found.iter().all(|x| close(*x, 240.0)), "{found:?}");
}

#[test]
fn rtr014_larger_values_are_higher_and_row_zero_is_on_top() {
    let mut plot = linear((0.0, 10.0), (0.0, 10.0), 400.0, 300.0);
    plot.add_layer(scatter("s", &[(5.0, 10.0), (5.0, 0.0)]))
        .expect("scatter");
    let ys: Vec<f32> = markers(plot.scene().primitives())
        .iter()
        .map(|m| m.0[1])
        .collect();
    assert!(close_all(&ys, &[0.0, 300.0]), "{ys:?}");

    let mut plan = gantt(720, 4.0, 720.0, 400.0);
    plan.add_layer(intervals("i", &[item("a", 0, T0, T0 + HOUR)]))
        .expect("intervals");
    assert!(close_all(
        &rects(plan.scene().primitives(), PaintRole::Task)[0],
        &[0.0, 10.0, 60.0, 80.0]
    ));
}

// --- RTR-017: constructors and layer identities ---

#[test]
fn rtr017_line_rules_report_the_first_error_by_index() {
    let build = |p: &[(f64, Option<f64>)]| Layer::line(Id::new("l"), gappy(p)).map(|_| ());
    let ok = Ok(());
    assert_eq!(build(&[]), ok);
    assert_eq!(
        build(&[(0.0, Some(1.0)), (0.0, None), (1.0, Some(2.0))]),
        ok,
        "equal x is allowed"
    );
    assert_eq!(
        build(&[(0.0, Some(1.0)), (2.0, Some(1.0)), (1.0, Some(1.0))]),
        Err(ModelError::OutOfOrder { index: 2 })
    );
    assert_eq!(
        build(&[(0.0, None), (f64::NAN, None)]),
        Err(ModelError::NonFinite { index: 1 })
    );
    assert_eq!(
        build(&[(0.0, Some(f64::INFINITY))]),
        Err(ModelError::NonFinite { index: 0 })
    );
    assert_eq!(
        build(&[(2.0, None), (1.0, None), (f64::NAN, None)]),
        Err(ModelError::OutOfOrder { index: 1 }),
        "the lower index wins"
    );
    // For one index, "finite" comes before "not decreasing".
    assert_eq!(
        build(&[(2.0, None), (1.0, Some(f64::NAN))]),
        Err(ModelError::NonFinite { index: 1 })
    );
}

#[test]
fn rtr017_scatter_takes_any_order_and_bars_check_the_width_first() {
    let unordered = samples(&[(2.0, 1.0), (1.0, 1.0)]);
    assert!(Layer::scatter(Id::new("s"), unordered.clone()).is_ok());
    assert!(Layer::bars(Id::new("b"), unordered.clone(), 0.5).is_ok());
    let bad = gappy(&[(f64::NAN, Some(1.0))]);
    assert_eq!(
        Layer::scatter(Id::new("s"), bad.clone()).map(|_| ()),
        Err(ModelError::NonFinite { index: 0 })
    );
    for width in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            Layer::bars(Id::new("b"), bad.clone(), width).map(|_| ()),
            Err(ModelError::InvalidDomain),
            "width {width}"
        );
    }
    assert_eq!(
        Layer::bars(Id::new("b"), bad, 1.0).map(|_| ()),
        Err(ModelError::NonFinite { index: 0 })
    );
}

#[test]
fn rtr017_candle_rules_and_their_precedence() {
    let build = |list: &[Candle]| Layer::candles(Id::new("c"), list.into()).map(|_| ());
    let good = candle(0, 2.0, 3.0, 1.0, 2.0);
    let flat = candle(1, 2.0, 2.0, 2.0, 2.0);
    assert_eq!(build(&[good, flat]), Ok(()));
    let invalid = [
        candle(1, 4.0, 9.0, 5.0, 6.0), // low above open
        candle(1, 6.0, 9.0, 5.0, 4.0), // low above close
        candle(1, 10.0, 9.0, 5.0, 6.0),
        candle(1, 6.0, 9.0, 5.0, 10.0),
    ];
    for bad in invalid {
        assert_eq!(
            build(&[good, bad]),
            Err(ModelError::InvalidCandle { index: 1 }),
            "{bad:?}"
        );
    }
    for bad in [
        candle(1, f64::NAN, 3.0, 1.0, 2.0),
        candle(1, 2.0, f64::INFINITY, 1.0, 2.0),
        candle(1, 2.0, 3.0, f64::NEG_INFINITY, 2.0),
        candle(1, 2.0, 3.0, 1.0, f64::NAN),
    ] {
        assert_eq!(
            build(&[good, bad]),
            Err(ModelError::NonFinite { index: 1 }),
            "{bad:?}"
        );
    }
    assert_eq!(
        build(&[good, good]),
        Err(ModelError::OutOfOrder { index: 1 }),
        "t strictly increases"
    );
    // Same index: NonFinite before InvalidCandle before OutOfOrder.
    assert_eq!(
        build(&[good, candle(0, 2.0, 3.0, 9.0, f64::NAN)]),
        Err(ModelError::NonFinite { index: 1 })
    );
    assert_eq!(
        build(&[good, candle(0, 2.0, 3.0, 9.0, 2.0)]),
        Err(ModelError::InvalidCandle { index: 1 })
    );
}

#[test]
fn rtr017_interval_rules_and_their_precedence() {
    let build = |list: &[IntervalItem]| Layer::intervals(Id::new("i"), list.into()).map(|_| ());
    assert_eq!(build(&[item("a", 0, 5, 5)]), Ok(()), "a milestone");
    assert_eq!(
        build(&[item("a", 0, 0, 1), item("b", 0, 5, 4)]),
        Err(ModelError::InvalidInterval { index: 1 })
    );
    assert_eq!(
        build(&[item("a", 0, 0, 1), item("a", 1, 2, 3)]),
        Err(ModelError::DuplicateId { id: Id::new("a") })
    );
    assert_eq!(
        build(&[item("a", 0, 0, 1), item("a", 1, 5, 4)]),
        Err(ModelError::InvalidInterval { index: 1 })
    );
}

#[test]
fn rtr017_duplicate_or_unknown_layer_leaves_the_state_unchanged() {
    let mut plot = linear((0.0, 10.0), (0.0, 10.0), 400.0, 300.0);
    plot.add_layer(line("a", &[(1.0, 1.0), (2.0, 2.0)]))
        .expect("first");
    let (scene, stats) = (plot.scene().clone(), plot.stats());
    assert_eq!(
        plot.add_layer(scatter("a", &[(5.0, 5.0)])),
        Err(ModelError::DuplicateId { id: Id::new("a") })
    );
    assert_eq!(
        plot.replace_layer(scatter("b", &[(5.0, 5.0)])),
        Err(ModelError::UnknownId { id: Id::new("b") })
    );
    assert_eq!(plot.scene(), &scene);
    assert_eq!(plot.stats(), stats);
}

// --- RTR-019: missing samples ---

#[test]
fn rtr019_a_missing_sample_breaks_the_line_and_is_left_out_elsewhere() {
    let data = gappy(&[
        (1.0, Some(1.0)),
        (2.0, Some(2.0)),
        (3.0, None),
        (4.0, Some(4.0)),
        (5.0, Some(5.0)),
    ]);
    let layers = [
        Layer::line(Id::new("l"), data.clone()).expect("line"),
        Layer::bars(Id::new("b"), data.clone(), 0.5).expect("bars"),
        Layer::scatter(Id::new("s"), data).expect("scatter"),
    ];
    for (n, layer) in layers.into_iter().enumerate() {
        let mut plot = linear((0.0, 10.0), (0.0, 10.0), 100.0, 100.0);
        plot.add_layer(layer).expect("add");
        let list = plot.scene().primitives();
        match n {
            0 => {
                let runs = polylines(list);
                assert_eq!(runs.len(), 2);
                assert_points(&runs[0].0, &[[10.0, 90.0], [20.0, 80.0]]);
                assert_points(&runs[1].0, &[[40.0, 60.0], [50.0, 50.0]]);
            }
            1 => assert_eq!(rects(list, PaintRole::Series(0)).len(), 4),
            _ => assert_eq!(markers(list).len(), 4),
        }
    }
}

// --- RTR-020: steps ---

#[test]
fn rtr020_each_operation_runs_exactly_its_steps() {
    let mut plot = linear((0.0, 100.0), (0.0, 10.0), 400.0, 300.0);
    let before = plot.stats();
    plot.add_layer(line("a", &[(10.0, 1.0), (90.0, 9.0)]))
        .expect("a");
    assert_eq!(delta(&plot, before), [1, 1, 0, 1, 1]);
    plot.add_layer(scatter("b", &[(50.0, 5.0)])).expect("b");
    assert_eq!(delta(&plot, before), [2, 2, 0, 2, 2]);

    let before = plot.stats();
    plot.replace_layer(line("a", &[(10.0, 2.0), (90.0, 8.0)]))
        .expect("replace");
    assert_eq!(delta(&plot, before), [1, 1, 0, 1, 1]);

    let before = plot.stats();
    resize(&mut plot, 500.0, 300.0);
    assert_eq!(delta(&plot, before), [0, 2, 1, 1, 1], "resize");

    let before = plot.stats();
    assert!(plot.set_viewport(vp((0.0, 50.0), (0.0, 10.0))));
    assert_eq!(delta(&plot, before), [0, 2, 1, 1, 1], "set_viewport");

    let before = plot.stats();
    plot.apply(PlotInput::Wheel {
        at: [10.0, 10.0],
        dx: 25.0,
        dy: 0.0,
    });
    assert_eq!(delta(&plot, before), [0, 2, 1, 1, 1], "wheel");

    let before = plot.stats();
    plot.apply(PlotInput::Hover {
        at: Some([10.0, 10.0]),
    });
    assert_eq!(delta(&plot, before), [0, 0, 0, 0, 1], "hover");
}

#[test]
fn rtr020_an_operation_that_changes_nothing_runs_no_step() {
    let mut plot = linear((0.0, 100.0), (0.0, 10.0), 400.0, 300.0);
    plot.add_layer(line("a", &[(10.0, 1.0), (90.0, 9.0)]))
        .expect("a");
    let before = plot.stats();
    resize(&mut plot, 400.0, 300.0);
    assert!(plot.set_viewport(plot.viewport()));
    plot.apply(PlotInput::Hover { at: None });
    plot.apply(PlotInput::Cancel);
    plot.apply(PlotInput::Drag { at: [5.0, 5.0] });
    plot.apply(PlotInput::Release { at: [5.0, 5.0] });
    plot.apply(PlotInput::Wheel {
        at: [5.0, 5.0],
        dx: 0.0,
        dy: 0.0,
    });
    let _ = (
        plot.hit([1.0, 1.0]),
        plot.hover(),
        plot.scene(),
        plot.overlay(),
        plot.viewport(),
    );
    assert_eq!(delta(&plot, before), [0; 5]);
}

// --- RTR-022: scene and overlay ---

/// Line `Series(0)` and one bar `Series(1)` on a 400 x 300 plot of 0..10 by 0..10.
fn line_and_bar() -> PlotState {
    let mut plot = linear((0.0, 10.0), (0.0, 10.0), 400.0, 300.0);
    plot.add_layer(line("l", &[(1.0, 1.0), (2.0, 2.0), (3.0, 4.0)]))
        .expect("line");
    plot.add_layer(bars("b", &[(5.0, 5.0)], 1.0)).expect("bars");
    plot
}

#[test]
fn rtr022_scene_has_the_primitives_in_order() {
    let plot = line_and_bar();
    let scene = plot.scene();
    assert_eq!(scene.size(), (400.0, 300.0));
    // Both targets give step 2: x ticks every 80 points, y ticks every 60.
    let xs: Vec<f32> = scene.x_ticks().iter().map(|t| t.0).collect();
    let ys: Vec<f32> = scene.y_ticks().iter().map(|t| t.0).collect();
    assert!(
        close_all(&xs, &[0.0, 80.0, 160.0, 240.0, 320.0, 400.0]),
        "{xs:?}"
    );
    assert!(
        close_all(&ys, &[300.0, 240.0, 180.0, 120.0, 60.0, 0.0]),
        "{ys:?}"
    );

    let list = scene.primitives();
    assert_eq!(list.len(), 1 + 6 + 6 + 2 + 2, "{list:#?}");
    assert!(
        matches!(&list[0], Primitive::Rect { rect, role: PaintRole::Background }
            if close_all(rect, &[0.0, 0.0, 400.0, 300.0]))
    );
    for (primitive, x) in list[1..7].iter().zip(&xs) {
        let grid = segments(std::slice::from_ref(primitive), PaintRole::Grid);
        let [(from, to, width)] = grid[..] else {
            panic!("vertical grid: {primitive:?}")
        };
        assert!(close(from[0], *x) && close(to[0], *x) && close(width, 1.0));
        assert!(close(from[1].min(to[1]), 0.0) && close(from[1].max(to[1]), 300.0));
    }
    for (primitive, y) in list[7..13].iter().zip(&ys) {
        let grid = segments(std::slice::from_ref(primitive), PaintRole::Grid);
        let [(from, to, width)] = grid[..] else {
            panic!("horizontal grid: {primitive:?}")
        };
        assert!(close(from[1], *y) && close(to[1], *y) && close(width, 1.0));
        assert!(close(from[0].min(to[0]), 0.0) && close(from[0].max(to[0]), 400.0));
    }
    let runs = polylines(&list[13..14]);
    assert_eq!(
        (runs[0].1, runs[0].2),
        (StrokePattern::Solid, PaintRole::Series(0))
    );
    assert_points(&runs[0].0, &[[40.0, 270.0], [80.0, 240.0], [120.0, 180.0]]);
    let bar = rects(&list[14..15], PaintRole::Series(1));
    assert!(close_all(&bar[0], &[180.0, 150.0, 40.0, 150.0]), "{bar:?}");
    let axes = segments(&list[15..], PaintRole::Axis);
    assert_eq!(axes.len(), 2);
    let (left, bottom) = (axes[0], axes[1]);
    assert!(close(left.0[0], 0.0) && close(left.1[0], 0.0) && close(left.2, 2.5));
    assert!(close((left.0[1] - left.1[1]).abs(), 300.0));
    assert!(close(bottom.0[1], 300.0) && close(bottom.1[1], 300.0) && close(bottom.2, 2.5));
    assert!(close((bottom.0[0] - bottom.1[0]).abs(), 400.0));
}

#[test]
fn rtr022_series_cycle_through_roles_patterns_and_shapes() {
    let patterns = [
        StrokePattern::Solid,
        StrokePattern::Dashed,
        StrokePattern::Dotted,
    ];
    let mut plot = linear((0.0, 10.0), (0.0, 10.0), 400.0, 300.0);
    // A candle layer takes no series number.
    plot.add_layer(candles("c", &[candle(5, 1.0, 2.0, 1.0, 2.0)]))
        .expect("candles");
    for n in 0..4u8 {
        let name = format!("l{n}");
        plot.add_layer(line(&name, &[(1.0, 1.0), (2.0, 2.0)]))
            .expect("line");
    }
    let runs = polylines(plot.scene().primitives());
    for (n, run) in runs.iter().enumerate() {
        assert_eq!(run.2, PaintRole::Series(n as u8));
        assert_eq!(run.1, patterns[n % 3]);
    }

    let mut plot = linear((0.0, 10.0), (0.0, 10.0), 400.0, 300.0);
    for n in 0..5u8 {
        let name = format!("s{n}");
        plot.add_layer(scatter(&name, &[(f64::from(n) + 1.0, 5.0)]))
            .expect("scatter");
    }
    let shapes = [
        MarkerShape::Circle,
        MarkerShape::Square,
        MarkerShape::Triangle,
        MarkerShape::Diamond,
    ];
    for (n, marker) in markers(plot.scene().primitives()).iter().enumerate() {
        assert_eq!(
            (marker.2, marker.3),
            (shapes[n % 4], PaintRole::Series(n as u8))
        );
        assert!(close(marker.1, 7.0));
    }
}

#[test]
fn rtr022_a_run_of_one_sample_is_a_small_marker() {
    let mut plot = linear((0.0, 10.0), (0.0, 10.0), 100.0, 100.0);
    let data = gappy(&[(1.0, Some(1.0)), (2.0, None), (3.0, Some(3.0)), (4.0, None)]);
    plot.add_layer(Layer::line(Id::new("l"), data).expect("line"))
        .expect("add");
    let list = plot.scene().primitives();
    assert!(polylines(list).is_empty());
    let found = markers(list);
    assert_eq!(found.len(), 2);
    assert!(
        found
            .iter()
            .all(|m| close(m.1, 4.5) && m.3 == PaintRole::Series(0))
    );
}

#[test]
fn rtr022_bars_start_at_zero_kept_inside_the_plot() {
    let mut plot = linear((0.0, 10.0), (-10.0, 10.0), 100.0, 100.0);
    plot.add_layer(bars("b", &[(2.0, -5.0)], 1.0))
        .expect("bars");
    let found = rects(plot.scene().primitives(), PaintRole::Series(0));
    assert!(close_all(&found[0], &[15.0, 50.0, 10.0, 25.0]), "{found:?}");

    let mut plot = linear((0.0, 10.0), (5.0, 15.0), 100.0, 100.0);
    plot.add_layer(bars("b", &[(2.0, 10.0)], 1.0))
        .expect("bars");
    let found = rects(plot.scene().primitives(), PaintRole::Series(0));
    assert!(close_all(&found[0], &[15.0, 50.0, 10.0, 50.0]), "{found:?}");
}

/// 10 points per minute; 0..100 over 200 points.
fn candle_plot(list: &[Candle]) -> PlotState {
    let x = ((T0 - 10 * MIN) as f64, (T0 + 62 * MIN) as f64);
    let mut plot = state(Axis::Time, Axis::Linear, vp(x, (0.0, 100.0)), 720.0, 200.0);
    plot.add_layer(candles("c", list)).expect("candles");
    plot
}

#[test]
fn rtr022_candles_have_wick_body_and_role() {
    let plot = candle_plot(&[
        candle(T0, 20.0, 50.0, 10.0, 40.0),
        candle(T0 + MIN, 40.0, 50.0, 10.0, 20.0),
        candle(T0 + 3 * MIN, 30.0, 35.0, 25.0, 30.0),
    ]);
    let list = plot.scene().primitives();
    let gains = rects(list, PaintRole::Gain);
    let losses = rects(list, PaintRole::Loss);
    assert_eq!(
        (gains.len(), losses.len()),
        (2, 1),
        "close >= open is a gain"
    );
    // Width 0.7 * the smallest distance of 10 points.
    assert!(close_all(&gains[0], &[96.5, 120.0, 7.0, 40.0]), "{gains:?}");
    assert!(
        close_all(&losses[0], &[106.5, 120.0, 7.0, 40.0]),
        "{losses:?}"
    );
    assert!(close(gains[1][3], 1.0), "at least 1 point high: {gains:?}");
    assert!(gains[1][1] >= 138.9 && gains[1][1] <= 140.1, "{gains:?}");
    let wick = segments(list, PaintRole::Loss);
    assert_eq!(wick.len(), 1);
    let (from, to, width) = wick[0];
    assert!(close(from[0], 110.0) && close(to[0], 110.0) && close(width, 1.25));
    assert!(close(from[1].min(to[1]), 100.0) && close(from[1].max(to[1]), 180.0));
    // Wick before body.
    let first = list.iter().position(|p| {
        matches!(
            p,
            Primitive::Segment {
                role: PaintRole::Loss,
                ..
            }
        )
    });
    let body = list.iter().position(|p| {
        matches!(
            p,
            Primitive::Rect {
                role: PaintRole::Loss,
                ..
            }
        )
    });
    assert!(first < body);
}

#[test]
fn rtr022_one_candle_is_one_point_wide() {
    let plot = candle_plot(&[candle(T0, 20.0, 50.0, 10.0, 40.0)]);
    let body = rects(plot.scene().primitives(), PaintRole::Gain);
    assert!(close(body[0][2], 1.0), "{body:?}");
}

#[test]
fn rtr022_intervals_are_task_bars_and_diamonds() {
    let mut plan = gantt(720, 10.0, 720.0, 400.0);
    let items = [
        item("a", 2, T0 + HOUR, T0 + 3 * HOUR),
        item("m", 4, T0 + 6 * HOUR, T0 + 6 * HOUR),
    ];
    plan.add_layer(intervals("i", &items)).expect("intervals");
    let list = plan.scene().primitives();
    let bar = rects(list, PaintRole::Task);
    assert_eq!(bar.len(), 1);
    assert!(close_all(&bar[0], &[60.0, 84.0, 120.0, 32.0]), "{bar:?}");
    let [(at, size, shape, _)] = markers(list)[..] else {
        panic!("one milestone")
    };
    assert!(close(at[0], 360.0) && close(at[1], 180.0));
    assert_eq!(shape, MarkerShape::Diamond);
    // "0.6 times the band's height": the band (32) or the whole row (40), see the report.
    assert!(close(size, 19.2) || close(size, 24.0), "{size}");
}

#[test]
fn rtr022_without_size_there_is_nothing() {
    let mut plot = PlotState::new(Axis::Linear, Axis::Linear, vp((0.0, 10.0), (0.0, 10.0)));
    plot.add_layer(scatter("s", &[(5.0, 5.0)]))
        .expect("scatter");
    assert!(plot.scene().primitives().is_empty());
    assert!(plot.scene().x_ticks().is_empty() && plot.scene().y_ticks().is_empty());
    assert_eq!(plot.scene().size(), (0.0, 0.0));
    assert_eq!(plot.hit([0.0, 0.0]), None);
    assert!(plot.overlay().is_empty());
}

#[test]
fn rtr022_positions_are_bounded() {
    let mut plan = gantt(720, 4.0, 720.0, 100.0);
    plan.add_layer(intervals("i", &[item("a", 0, i64::MIN, i64::MAX)]))
        .expect("intervals");
    let bar = rects(plan.scene().primitives(), PaintRole::Task)[0];
    assert!(
        bar[0] >= -1_000_000.0 && bar[0] + bar[2] <= 1_000_001.0,
        "{bar:?}"
    );
}

fn assert_crosshair(overlay: &[Primitive], at: [f32; 2]) {
    let cross: Vec<_> = segments(overlay, PaintRole::Crosshair);
    assert_eq!(cross.len(), 2, "{overlay:?}");
    let (v, h) = (cross[0], cross[1]);
    assert!(
        close(v.0[0], at[0]) && close(v.1[0], at[0]) && close(v.2, 1.0),
        "vertical first"
    );
    assert!(v.0[1].min(v.1[1]) <= at[1] && v.0[1].max(v.1[1]) >= at[1]);
    assert!(close(h.0[1], at[1]) && close(h.1[1], at[1]) && close(h.2, 1.0));
    assert!(h.0[0].min(h.1[0]) <= at[0] && h.0[0].max(h.1[0]) >= at[0]);
}

/// Crosshair first, then the hover marker of size 8 at `at`.
fn assert_hover_marker(plot: &PlotState, pointer: [f32; 2], at: [f32; 2]) {
    let overlay = plot.overlay();
    assert_eq!(overlay.len(), 3, "{overlay:?}");
    assert_crosshair(&overlay[..2], pointer);
    let [(centre, size, shape, role)] = markers(&overlay[2..])[..] else {
        panic!("{overlay:?}")
    };
    assert_eq!((shape, role), (MarkerShape::Circle, PaintRole::Hover));
    assert!(
        close(size, 8.0) && close_all(&centre, &at),
        "{centre:?} vs {at:?}"
    );
}

#[test]
fn rtr022_hover_shows_crosshair_and_marker() {
    let mut plot = line_and_bar();
    plot.apply(PlotInput::Hover {
        at: Some([83.0, 20.0]),
    });
    assert_hover_marker(&plot, [83.0, 20.0], [80.0, 240.0]);
    // Over the bar: the marker is at the bar's value.
    plot.apply(PlotInput::Hover {
        at: Some([185.0, 200.0]),
    });
    assert_hover_marker(&plot, [185.0, 200.0], [200.0, 150.0]);
    // No hit: the crosshair alone.
    plot.apply(PlotInput::Hover {
        at: Some([350.0, 20.0]),
    });
    assert_eq!(plot.hover(), None);
    assert_eq!(plot.overlay().len(), 2);
    assert_crosshair(plot.overlay(), [350.0, 20.0]);
    plot.apply(PlotInput::Hover { at: None });
    assert!(plot.overlay().is_empty());
}

#[test]
fn rtr022_hover_marker_of_candle_and_interval() {
    let mut plot = candle_plot(&[
        candle(T0, 20.0, 50.0, 10.0, 40.0),
        candle(T0 + MIN, 40.0, 50.0, 10.0, 20.0),
    ]);
    plot.apply(PlotInput::Hover {
        at: Some([101.0, 150.0]),
    });
    assert_hover_marker(&plot, [101.0, 150.0], [100.0, 120.0]);

    let mut plan = gantt(720, 10.0, 720.0, 400.0);
    plan.add_layer(intervals("i", &[item("a", 2, T0 + HOUR, T0 + 3 * HOUR)]))
        .expect("i");
    plan.apply(PlotInput::Hover {
        at: Some([70.0, 90.0]),
    });
    assert_hover_marker(&plan, [70.0, 90.0], [120.0, 100.0]);
}

// --- RTR-026: only visible data ---

#[test]
fn rtr026_primitive_count_does_not_grow_with_hidden_rows() {
    let count = |n: u32| {
        let items: Vec<_> = (0..n)
            .map(|i| item(&format!("t{i}"), i, T0, T0 + HOUR))
            .collect();
        let mut plan = gantt(720, 40.0, 720.0, 400.0);
        plan.add_layer(intervals("i", &items)).expect("intervals");
        plan.scene().primitives().len()
    };
    let (small, large) = (count(10_000), count(100_000));
    assert_eq!(small, large);
    assert!((40..200).contains(&small), "{small}");
}

#[test]
fn rtr026_data_outside_the_viewport_is_left_out() {
    let mut plot = linear((10.0, 20.0), (0.0, 10.0), 100.0, 100.0);
    plot.add_layer(scatter(
        "s",
        &[(1.0, 5.0), (15.0, 5.0), (15.0, 50.0), (30.0, 5.0)],
    ))
    .expect("s");
    plot.add_layer(bars("b", &[(1.0, 5.0), (15.0, 5.0), (30.0, 5.0)], 1.0))
        .expect("b");
    plot.add_layer(candles(
        "c",
        &[
            // Bodies are 0.7 times the smallest distance wide: 0.7 here, so none reaches the window.
            candle(1, 1.0, 2.0, 1.0, 2.0),
            candle(2, 1.0, 2.0, 1.0, 2.0),
            candle(30, 1.0, 2.0, 1.0, 2.0),
        ],
    ))
    .expect("c");
    let list = plot.scene().primitives();
    assert_eq!(markers(list).len(), 1);
    assert_eq!(rects(list, PaintRole::Series(1)).len(), 1);
    assert!(rects(list, PaintRole::Gain).is_empty());

    let mut plan = gantt(60, 4.0, 60.0, 100.0);
    let items = [
        item("past", 0, T0 - 2 * DAY, T0 - DAY),
        item("below", 30, T0, T0 + HOUR),
    ];
    plan.add_layer(intervals("i", &items)).expect("i");
    assert!(rects(plan.scene().primitives(), PaintRole::Task).is_empty());
}

/// Window 10..20 on 500 points: x = (v - 10) * 50.
fn edge_line(data: Arc<[Sample]>) -> Vec<Vec<f32>> {
    let mut plot = linear((10.0, 20.0), (0.0, 100.0), 500.0, 100.0);
    plot.add_layer(Layer::line(Id::new("l"), data).expect("line"))
        .expect("add");
    let runs = polylines(plot.scene().primitives());
    runs.iter()
        .map(|r| r.0.iter().map(|p| p[0]).collect())
        .collect()
}

#[test]
fn rtr026_a_line_keeps_the_nearest_sample_beyond_each_edge() {
    let all: Vec<(f64, f64)> = (0..=30).map(|i| (f64::from(i), 1.0)).collect();
    let runs = edge_line(samples(&all));
    let expected: Vec<f32> = (9..=21).map(|i| (i - 10) as f32 * 50.0).collect();
    assert!(
        runs.len() == 1 && close_all(&runs[0], &expected),
        "{runs:?}"
    );

    // The window lies between two samples.
    let runs = edge_line(samples(&[(0.0, 1.0), (30.0, 1.0)]));
    assert!(
        runs.len() == 1 && close_all(&runs[0], &[-500.0, 1000.0]),
        "{runs:?}"
    );

    // A missing sample between the outside sample and the window cuts it off.
    let data = gappy(&[
        (8.0, Some(1.0)),
        (9.0, None),
        (12.0, Some(1.0)),
        (15.0, Some(1.0)),
    ]);
    let runs = edge_line(data);
    assert!(
        runs.len() == 1 && close_all(&runs[0], &[100.0, 250.0]),
        "{runs:?}"
    );
}

// --- RTR-028: reduction ---

/// The rules of `reduction`, written out for windows that start at 0 and end at `end`.
fn expected_reduction(data: &[Sample], end: f64, columns: u32) -> Vec<usize> {
    if columns == 0 {
        return Vec::new();
    }
    let width = end / f64::from(columns);
    let mut picked = Vec::new();
    for column in 0..columns {
        let inside: Vec<usize> = (0..data.len())
            .filter(|&i| data[i].y.is_some() && data[i].x >= 0.0 && data[i].x <= end)
            .filter(|&i| ((data[i].x / width) as u32).min(columns - 1) == column)
            .collect();
        if inside.len() <= 4 {
            picked.extend(inside);
            continue;
        }
        let y = |i: usize| data[i].y.unwrap_or_default();
        let (mut low, mut high) = (inside[0], inside[0]);
        for &i in &inside {
            if y(i) < y(low) {
                low = i;
            }
            if y(i) > y(high) {
                high = i;
            }
        }
        let mut four = vec![inside[0], inside[inside.len() - 1], low, high];
        four.sort_unstable();
        four.dedup();
        picked.extend(four);
    }
    let mut out = Vec::new();
    for (n, &i) in picked.iter().enumerate() {
        out.push(i);
        if let Some(&next) = picked.get(n + 1) {
            out.extend((i + 1..next).find(|&gap| data[gap].y.is_none()));
        }
    }
    out
}

#[test]
fn rtr028_random_series_follow_every_rule() {
    let mut rng = Rng(28);
    for case in 0..400 {
        let columns = 1 + rng.below(20) as u32;
        let end = f64::from(columns) * 8.0; // boundaries at multiples of 8
        let missing = if case % 2 == 0 { 0 } else { 1 + rng.below(6) };
        // Every x is at a half, so none lies on a column boundary, except the window's end.
        let mut xs: Vec<f64> = (0..rng.below(300))
            .map(|_| rng.below(end as u64 + 16) as f64 - 7.5)
            .collect();
        if case % 3 == 0 {
            xs.push(end);
        }
        xs.sort_by(f64::total_cmp);
        let data: Vec<Sample> = xs
            .into_iter()
            .map(|x| {
                let y = (rng.below(10) >= missing).then(|| rng.below(5) as f64);
                Sample { x, y }
            })
            .collect();
        assert_eq!(
            reduce_line(&data, win(0.0, end), columns),
            expected_reduction(&data, end, columns),
            "case {case}: columns {columns}, {data:?}"
        );
    }
}

#[test]
fn rtr028_boundaries() {
    let data: Vec<Sample> = (0..30)
        .map(|i| Sample {
            x: f64::from(i),
            y: Some(1.0),
        })
        .collect();
    assert_eq!(
        reduce_line(&data, win(0.0, 29.0), 100),
        (0..30).collect::<Vec<_>>()
    );
    assert!(reduce_line(&data, win(0.0, 29.0), 0).is_empty());
    assert!(reduce_line(&[], win(0.0, 1.0), 10).is_empty());
    // One column of equal values: first and last; the earliest holds min and max.
    assert_eq!(reduce_line(&data, win(0.0, 29.0), 1), vec![0, 29]);
}

// --- RTR-030: reduced lines in the scene ---

fn wave(n: usize) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| (i as f64, ((i * 7919) % 1009) as f64))
        .collect()
}

#[test]
fn rtr030_long_lines_draw_at_most_four_samples_per_device_pixel_column() {
    for n in [100_000, 1_000_000] {
        let data = samples(&wave(n));
        let end = (n - 1) as f64;
        let mut plot = PlotState::new(Axis::Linear, Axis::Linear, vp((0.0, end), (0.0, 1009.0)));
        plot.apply(PlotInput::Resize {
            width: 500.0,
            height: 300.0,
            scale: 2.0,
        });
        plot.add_layer(Layer::line(Id::new("l"), data.clone()).expect("line"))
            .expect("add");
        let runs = polylines(plot.scene().primitives());
        let drawn: usize = runs.iter().map(|r| r.0.len()).sum();
        assert!(drawn <= 4_002, "{n}: {drawn}");
        assert_eq!(drawn, reduce_line(&data, win(0.0, end), 1_000).len(), "{n}");
    }
}

#[test]
fn rtr030_the_column_count_is_rounded_up() {
    let data = samples(&wave(10_000));
    let mut plot = PlotState::new(
        Axis::Linear,
        Axis::Linear,
        vp((0.0, 9_999.0), (0.0, 1009.0)),
    );
    plot.apply(PlotInput::Resize {
        width: 100.3,
        height: 100.0,
        scale: 2.0,
    });
    plot.add_layer(Layer::line(Id::new("l"), data.clone()).expect("line"))
        .expect("add");
    let drawn: usize = polylines(plot.scene().primitives())
        .iter()
        .map(|r| r.0.len())
        .sum();
    assert_eq!(drawn, reduce_line(&data, win(0.0, 9_999.0), 201).len());
}

// --- RTR-032: hit test ---

fn hit_of(plot: &PlotState, at: [f32; 2]) -> Option<(String, usize)> {
    plot.hit(at).map(|h| (h.layer.as_str().to_owned(), h.index))
}

fn found(layer: &str, index: usize) -> Option<(String, usize)> {
    Some((layer.to_owned(), index))
}

#[test]
fn rtr032_line_hits_the_nearest_sample_in_x_within_8_points() {
    let mut plot = linear((0.0, 100.0), (0.0, 10.0), 500.0, 300.0);
    plot.add_layer(line("l", &[(0.0, 1.0), (50.0, 5.0), (100.0, 9.0)]))
        .expect("line");
    assert_eq!(
        hit_of(&plot, [257.0, 5.0]),
        found("l", 1),
        "y does not count"
    );
    assert_eq!(hit_of(&plot, [243.0, 295.0]), found("l", 1));
    assert_eq!(hit_of(&plot, [259.0, 150.0]), None);
    assert_eq!(
        hit_of(&plot, [500.0, 300.0]),
        found("l", 2),
        "the edge is inside"
    );
    for outside in [[-0.5, 150.0], [500.5, 150.0], [250.0, -0.5], [250.0, 300.5]] {
        assert_eq!(hit_of(&plot, outside), None, "{outside:?}");
    }
}

#[test]
fn rtr032_equal_distances_give_the_lower_index_and_missing_samples_no_hit() {
    let mut plot = linear((0.0, 100.0), (0.0, 10.0), 100.0, 100.0);
    let data = gappy(&[
        (20.0, Some(1.0)),
        (30.0, Some(1.0)),
        (60.0, None),
        (90.0, Some(1.0)),
    ]);
    plot.add_layer(Layer::line(Id::new("l"), data).expect("line"))
        .expect("add");
    assert_eq!(hit_of(&plot, [25.0, 50.0]), found("l", 0));
    assert_eq!(hit_of(&plot, [60.0, 50.0]), None);
}

#[test]
fn rtr032_scatter_hits_within_7_points() {
    let mut plot = linear((0.0, 100.0), (0.0, 10.0), 500.0, 300.0);
    plot.add_layer(scatter("s", &[(90.0, 1.0), (50.0, 5.0)]))
        .expect("scatter");
    assert_eq!(hit_of(&plot, [256.9, 150.0]), found("s", 1));
    assert_eq!(hit_of(&plot, [257.1, 150.0]), None);
    assert_eq!(hit_of(&plot, [255.0, 155.0]), None, "distance 7.07");
}

#[test]
fn rtr032_rectangles_hit_inside_and_the_one_drawn_last_wins() {
    let mut plot = linear((0.0, 10.0), (0.0, 10.0), 400.0, 300.0);
    // Rectangles x 180..220 and 200..240.
    plot.add_layer(bars("b", &[(5.0, 5.0), (5.5, 5.0)], 1.0))
        .expect("bars");
    assert_eq!(hit_of(&plot, [181.0, 299.0]), found("b", 0));
    assert_eq!(hit_of(&plot, [210.0, 200.0]), found("b", 1));
    assert_eq!(hit_of(&plot, [181.0, 140.0]), None, "above the bar");
}

#[test]
fn rtr032_the_last_added_layer_wins() {
    let mut plot = linear((0.0, 10.0), (0.0, 10.0), 400.0, 300.0);
    plot.add_layer(bars("b", &[(5.0, 5.0)], 1.0)).expect("bars");
    plot.add_layer(line("l", &[(5.0, 8.0)])).expect("line");
    assert_eq!(
        hit_of(&plot, [204.0, 250.0]),
        found("l", 0),
        "near the line, in the bar"
    );
    assert_eq!(hit_of(&plot, [182.0, 250.0]), found("b", 0));
}

#[test]
fn rtr032_candle_hits_its_body_width_between_high_and_low() {
    let list = [
        candle(T0, 20.0, 50.0, 10.0, 40.0),
        candle(T0 + MIN, 40.0, 50.0, 10.0, 20.0),
    ];
    let plot = candle_plot(&list);
    assert_eq!(hit_of(&plot, [103.0, 110.0]), found("c", 0));
    assert_eq!(hit_of(&plot, [100.0, 95.0]), None);
    assert_eq!(hit_of(&plot, [100.0, 185.0]), None);
    assert_eq!(hit_of(&plot, [95.0, 150.0]), None);
    // A thin body is hit over 4 points.
    let thin = candle_plot(&list[..1]);
    assert_eq!(hit_of(&thin, [101.9, 150.0]), found("c", 0));
    assert_eq!(hit_of(&thin, [102.5, 150.0]), None);
    let hit = plot.hit([100.0, 150.0]).expect("hit");
    assert_eq!(hit.value, HitValue::Candle(list[0]));
}

#[test]
fn rtr032_intervals_and_milestones() {
    let mut plan = gantt(720, 10.0, 720.0, 400.0);
    let items = [
        item("a", 2, T0 + HOUR, T0 + 3 * HOUR),
        item("m", 4, T0 + 6 * HOUR, T0 + 6 * HOUR),
    ];
    plan.add_layer(intervals("i", &items)).expect("intervals");
    let hit = plan.hit([61.0, 115.0]).expect("in the bar");
    assert_eq!(hit.value, HitValue::Interval(items[0].clone()));
    assert_eq!(hit_of(&plan, [61.0, 118.0]), None, "below the bar");
    assert_eq!(
        hit_of(&plan, [366.0, 186.0]),
        found("i", 1),
        "the square around the diamond"
    );
    assert_eq!(hit_of(&plan, [373.0, 180.0]), None);
}

#[test]
fn rtr032_a_hit_on_a_reduced_line_has_the_original_sample() {
    let data = wave(100_000);
    let mut plot = linear((0.0, 99_999.0), (0.0, 1009.0), 500.0, 300.0);
    plot.add_layer(line("l", &data)).expect("line");
    let at = Scale::new(Axis::Linear, plot.viewport().x).position(data[40_000].0, 500.0);
    let hit = plot.hit([at, 100.0]).expect("hit");
    assert_eq!(hit.index, 40_000);
    assert_eq!(
        hit.value,
        HitValue::Sample(Sample {
            x: data[40_000].0,
            y: Some(data[40_000].1)
        })
    );
}

// --- RTR-035, RTR-037: inputs ---

fn chart() -> PlotState {
    let mut plot = linear((0.0, 100.0), (0.0, 10.0), 400.0, 200.0);
    plot.add_layer(line("l", &[(0.0, 1.0), (100.0, 9.0)]))
        .expect("line");
    plot
}

#[test]
fn rtr035_wheel_zooms_x_about_the_pointer() {
    for (dy, x) in [(100.0, (12.5, 62.5)), (-100.0, (-25.0, 175.0))] {
        let mut plot = chart();
        let event = plot.apply(PlotInput::Wheel {
            at: [100.0, 50.0],
            dx: 0.0,
            dy,
        });
        assert_viewport(viewport_event(event, &plot), x, (0.0, 10.0));
    }
}

#[test]
fn rtr035_wheel_dx_pans_a_chart() {
    let mut plot = chart();
    let event = plot.apply(PlotInput::Wheel {
        at: [100.0, 50.0],
        dx: 40.0,
        dy: 0.0,
    });
    assert_viewport(viewport_event(event, &plot), (-10.0, 90.0), (0.0, 10.0));
}

fn rows() -> PlotState {
    state(
        Axis::Linear,
        Axis::Band,
        vp((0.0, 100.0), (0.0, 40.0)),
        400.0,
        400.0,
    )
}

#[test]
fn rtr035_wheel_scrolls_rows() {
    let mut plot = rows();
    let event = plot.apply(PlotInput::Wheel {
        at: [1.0, 1.0],
        dx: 40.0,
        dy: -100.0,
    });
    assert_viewport(viewport_event(event, &plot), (-10.0, 90.0), (10.0, 50.0));
}

#[test]
fn rtr035_drag_pans_from_the_previous_point() {
    let mut plot = chart();
    assert_eq!(plot.apply(PlotInput::Press { at: [200.0, 100.0] }), None);
    let event = plot.apply(PlotInput::Drag { at: [240.0, 130.0] });
    assert_viewport(viewport_event(event, &plot), (-10.0, 90.0), (0.0, 10.0));
    let event = plot.apply(PlotInput::Drag { at: [260.0, 130.0] });
    assert_viewport(viewport_event(event, &plot), (-15.0, 85.0), (0.0, 10.0));
    // Release moves like a Drag, then ends it.
    let event = plot.apply(PlotInput::Release { at: [220.0, 130.0] });
    assert_viewport(viewport_event(event, &plot), (-5.0, 95.0), (0.0, 10.0));
    assert_eq!(plot.apply(PlotInput::Drag { at: [0.0, 0.0] }), None);
    assert_viewport(plot.viewport(), (-5.0, 95.0), (0.0, 10.0));
}

#[test]
fn rtr035_drag_pans_rows_too() {
    let mut plot = rows();
    plot.apply(PlotInput::Press { at: [200.0, 100.0] });
    let event = plot.apply(PlotInput::Drag { at: [240.0, 130.0] });
    assert_viewport(viewport_event(event, &plot), (-10.0, 90.0), (-3.0, 37.0));
}

#[test]
fn rtr035_press_outside_and_idle_inputs_do_nothing() {
    let mut plot = chart();
    let before = (plot.viewport(), plot.stats());
    for input in [
        PlotInput::Drag { at: [10.0, 10.0] },
        PlotInput::Release { at: [10.0, 10.0] },
        PlotInput::Cancel,
        PlotInput::Press { at: [401.0, 10.0] },
        PlotInput::Drag { at: [10.0, 10.0] },
        PlotInput::Release { at: [30.0, 10.0] },
    ] {
        assert_eq!(plot.apply(input), None, "{input:?}");
    }
    assert_eq!((plot.viewport(), plot.stats()), before);
}

#[test]
fn rtr035_a_cancelled_pan_keeps_the_viewport_it_reached() {
    let mut plot = chart();
    plot.apply(PlotInput::Press { at: [200.0, 100.0] });
    plot.apply(PlotInput::Drag { at: [240.0, 100.0] });
    assert_eq!(plot.apply(PlotInput::Cancel), None);
    assert_eq!(plot.apply(PlotInput::Drag { at: [300.0, 100.0] }), None);
    assert_viewport(plot.viewport(), (-10.0, 90.0), (0.0, 10.0));
}

#[test]
fn rtr035_inputs_with_bad_numbers_are_ignored() {
    let nan = f32::NAN;
    let inf = f32::INFINITY;
    let resize = |width, height, scale| PlotInput::Resize {
        width,
        height,
        scale,
    };
    let inputs = [
        resize(nan, 200.0, 1.0),
        resize(400.0, inf, 1.0),
        resize(400.0, 200.0, nan),
        resize(0.0, 200.0, 1.0),
        resize(400.0, -1.0, 1.0),
        resize(400.0, 200.0, 0.0),
        PlotInput::Hover {
            at: Some([nan, 1.0]),
        },
        PlotInput::Wheel {
            at: [1.0, nan],
            dx: 1.0,
            dy: 1.0,
        },
        PlotInput::Wheel {
            at: [1.0, 1.0],
            dx: inf,
            dy: 0.0,
        },
        PlotInput::Wheel {
            at: [1.0, 1.0],
            dx: 0.0,
            dy: nan,
        },
        PlotInput::Press { at: [nan, 1.0] },
        PlotInput::Drag { at: [50.0, 50.0] },
    ];
    let mut plot = chart();
    let before = (plot.viewport(), plot.stats(), plot.scene().clone());
    for input in inputs {
        assert_eq!(plot.apply(input), None, "{input:?}");
    }
    assert_eq!(
        (plot.viewport(), plot.stats(), plot.scene().clone()),
        before
    );
    assert_eq!(plot.hover(), None);
}

#[test]
fn rtr037_hover_returns_no_event() {
    let mut plot = chart();
    assert_eq!(
        plot.apply(PlotInput::Hover {
            at: Some([1.0, 100.0])
        }),
        None
    );
    assert_eq!(plot.hover().map(|h| h.index), Some(0));
    assert_eq!(plot.apply(PlotInput::Hover { at: None }), None);
    assert_eq!(plot.hover(), None);
}

// --- RTR-013: refused viewports ---

#[test]
fn rtr013_set_viewport_refuses_windows_below_the_minimum_width() {
    let cases = [
        (Axis::Linear, 1e-9, 5e-10),
        (Axis::Time, 60_000.0, 59_999.0),
        (Axis::Band, 1.0, 0.5),
    ];
    for (axis, minimum, below) in cases {
        let mut plot = state(
            axis,
            Axis::Linear,
            vp((0.0, 1000.0), (0.0, 1.0)),
            100.0,
            100.0,
        );
        assert!(
            plot.set_viewport(vp((0.0, minimum), (0.0, 1.0))),
            "{axis:?} at the minimum"
        );
        let before = (plot.viewport(), plot.stats());
        assert!(
            !plot.set_viewport(vp((0.0, below), (0.0, 1.0))),
            "{axis:?} below"
        );
        assert_eq!((plot.viewport(), plot.stats()), before);
    }
    // new accepts every viewport.
    let narrow = vp((0.0, 1.0), (0.0, 1.0));
    assert_eq!(
        PlotState::new(Axis::Time, Axis::Linear, narrow).viewport(),
        narrow
    );
}

#[test]
fn rtr013_a_zoom_below_the_minimum_or_to_nothing_changes_nothing() {
    let x = (T0 as f64, (T0 + 2 * MIN) as f64);
    let mut plot = state(Axis::Time, Axis::Linear, vp(x, (0.0, 10.0)), 400.0, 200.0);
    let before = (plot.viewport(), plot.stats());
    // f = 4: half a minute. f = 2^10000: no width at all.
    for dy in [200.0, 1e6] {
        assert_eq!(
            plot.apply(PlotInput::Wheel {
                at: [200.0, 100.0],
                dx: 0.0,
                dy
            }),
            None
        );
        assert_eq!((plot.viewport(), plot.stats()), before, "dy {dy}");
    }
}

// --- RTR-038, RTR-039, RTR-041: interval drag ---

/// One point per minute over 12 hours; `t00042` spans minutes 120 to 240 in row 2.
fn draggable() -> PlotState {
    let mut plan = gantt(720, 10.0, 720.0, 400.0);
    let items = [item("t00042", 2, T0 + 2 * HOUR, T0 + 4 * HOUR)];
    plan.add_layer(intervals("plan", &items))
        .expect("intervals");
    plan
}

const PRESS: [f32; 2] = [150.0, 100.0];

fn drag_by(plan: &mut PlotState, points: f32) -> Option<PlotEvent> {
    plan.apply(PlotInput::Press { at: PRESS });
    plan.apply(PlotInput::Drag {
        at: [PRESS[0] + points, PRESS[1] + 90.0],
    })
}

fn release(plan: &mut PlotState, points: f32) -> Option<PlotEvent> {
    plan.apply(PlotInput::Release {
        at: [PRESS[0] + points, PRESS[1] + 90.0],
    })
}

fn preview(plan: &PlotState) -> Vec<[f32; 4]> {
    rects(plan.overlay(), PaintRole::Preview)
}

#[test]
fn rtr038_preview_moves_by_whole_hours_and_leaves_the_scene() {
    let mut plan = draggable();
    let (scene, viewport) = (plan.scene().clone(), plan.viewport());
    plan.apply(PlotInput::Press { at: PRESS });
    let before = plan.stats();
    // 204 points = 3.4 hours, shown as 3 hours; the row stays.
    assert_eq!(plan.apply(PlotInput::Drag { at: [354.0, 300.0] }), None);
    assert_eq!(
        delta(&plan, before),
        [0, 0, 0, 0, 1],
        "RTR-020: only the overlay"
    );
    let shown = preview(&plan);
    assert!(
        shown.len() == 1 && close_all(&shown[0], &[300.0, 84.0, 120.0, 32.0]),
        "{shown:?}"
    );
    assert_eq!(plan.scene(), &scene);
    assert_eq!(plan.viewport(), viewport);
}

#[test]
fn rtr038_halves_round_away_from_zero() {
    // 90 points = 1.5 hours.
    for (points, x) in [(90.0, 240.0), (-90.0, 0.0), (89.0, 180.0), (-29.0, 120.0)] {
        let mut plan = draggable();
        drag_by(&mut plan, points);
        let shown = preview(&plan);
        assert!(close(shown[0][0], x), "{points}: {shown:?}");
    }
}

#[test]
fn rtr039_release_returns_exactly_one_proposal() {
    let mut plan = draggable();
    drag_by(&mut plan, 204.0);
    let proposed = proposal(release(&mut plan, 204.0));
    assert_eq!(
        proposed,
        IntervalProposal {
            layer: Id::new("plan"),
            id: Id::new("t00042"),
            before: Span {
                start_ms: T0 + 2 * HOUR,
                end_ms: T0 + 4 * HOUR
            },
            after: Span {
                start_ms: T0 + 5 * HOUR,
                end_ms: T0 + 7 * HOUR
            },
        }
    );
    assert!(preview(&plan).is_empty());
    assert_eq!(release(&mut plan, 204.0), None, "only once");
}

#[test]
fn rtr039_release_uses_its_own_point() {
    let mut plan = draggable();
    plan.apply(PlotInput::Press { at: PRESS });
    let proposed = proposal(release(&mut plan, 60.0));
    assert_eq!(proposed.after.start_ms, T0 + 3 * HOUR);
}

#[test]
fn rtr039_a_short_or_cancelled_drag_returns_nothing() {
    let mut plan = draggable();
    drag_by(&mut plan, 20.0); // 20 minutes: a shift of zero
    assert_eq!(release(&mut plan, 20.0), None);
    assert!(preview(&plan).is_empty());

    drag_by(&mut plan, 204.0);
    assert_eq!(plan.apply(PlotInput::Cancel), None);
    assert!(preview(&plan).is_empty());
    assert_eq!(release(&mut plan, 204.0), None);

    drag_by(&mut plan, 204.0);
    let same = intervals("plan", &[item("t00042", 2, T0 + 2 * HOUR, T0 + 4 * HOUR)]);
    plan.replace_layer(same).expect("replace");
    assert!(preview(&plan).is_empty());
    assert_eq!(release(&mut plan, 204.0), None);
}

#[test]
fn rtr039_replacing_another_layer_keeps_the_drag_and_a_new_press_cancels_it() {
    let mut plan = draggable();
    plan.add_layer(intervals("other", &[item("o", 8, T0, T0 + HOUR)]))
        .expect("other");
    drag_by(&mut plan, 60.0);
    plan.replace_layer(intervals("other", &[item("o", 9, T0, T0 + HOUR)]))
        .expect("replace");
    assert_eq!(proposal(release(&mut plan, 60.0)).id, Id::new("t00042"));

    drag_by(&mut plan, 204.0);
    assert_eq!(plan.apply(PlotInput::Press { at: [700.0, 20.0] }), None);
    assert!(preview(&plan).is_empty());
    assert_eq!(plan.apply(PlotInput::Release { at: [700.0, 20.0] }), None);
}

#[test]
fn rtr039_a_shift_saturates_at_the_limits_of_i64() {
    let end = i64::MAX as f64;
    let x = (end - (12 * HOUR) as f64, end);
    let mut plan = state(Axis::Time, Axis::Band, vp(x, (0.0, 10.0)), 720.0, 400.0);
    let items = [item("a", 0, i64::MAX - 2 * HOUR, i64::MAX)];
    plan.add_layer(intervals("plan", &items))
        .expect("intervals");
    plan.apply(PlotInput::Press { at: [660.0, 20.0] });
    let proposed = proposal(plan.apply(PlotInput::Release { at: [720.0, 20.0] }));
    assert_eq!(
        proposed.after,
        Span {
            start_ms: i64::MAX - HOUR,
            end_ms: i64::MAX
        }
    );
}

#[test]
fn rtr041_the_host_rejects_or_applies_a_proposal() {
    let mut plan = draggable();
    let original = plan.scene().clone();
    drag_by(&mut plan, 204.0);
    let proposed = proposal(release(&mut plan, 204.0));
    assert_eq!(plan.scene(), &original, "not applied by the plot itself");

    let after = IntervalItem {
        id: proposed.id,
        row: 2,
        span: proposed.after,
    };
    plan.replace_layer(intervals("plan", &[after]))
        .expect("replace");
    let bar = rects(plan.scene().primitives(), PaintRole::Task);
    assert!(close_all(&bar[0], &[300.0, 84.0, 120.0, 32.0]), "{bar:?}");
}
