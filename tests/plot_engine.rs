//! The plot engine (`plot-engine@v1`) without a window: journeys J1 to J5. It also writes
//! pictures to `target/gallery/plot-engine/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "charts-core")]

use std::path::Path;
use std::sync::Arc;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::plot::{
    Axis, DragMode, EngineStats, HitValue, IntervalItem, Layer, PaintRole, PlotEvent, PlotInput,
    PlotState, Primitive, Sample, Scale, Span, Step, Viewport, Window,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Color, Cx, El, Env, Runtime, col, el, row};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::render::{LabelPlace, PlotSurface};
use rune_kit_extended::view::tokens::ChartTokens;

const WIDTH: f32 = 400.0;
const HEIGHT: f32 = 300.0;
const DAY: i64 = 86_400_000;
const T0: i64 = 1_772_323_200_000;

fn win(start: f64, end: f64) -> Window {
    Window::new(start, end).unwrap()
}

fn viewport(x: (f64, f64), y: (f64, f64)) -> Viewport {
    Viewport {
        x: win(x.0, x.1),
        y: win(y.0, y.1),
    }
}

fn plot(x: Axis, y: Axis, xw: (f64, f64), yw: (f64, f64)) -> PlotState {
    let mut plot = PlotState::new(x, y, viewport(xw, yw));
    resize(&mut plot, WIDTH, HEIGHT);
    plot
}

fn linear() -> PlotState {
    plot(Axis::Linear, Axis::Linear, (0.0, 10.0), (0.0, 10.0))
}

fn resize(plot: &mut PlotState, width: f32, height: f32) {
    plot.apply(PlotInput::Resize {
        width,
        height,
        scale: 1.0,
    });
}

fn samples(values: &[(f64, Option<f64>)]) -> Arc<[Sample]> {
    values.iter().map(|&(x, y)| Sample { x, y }).collect()
}

/// Samples at x 0, 1, 2 and so on.
fn series(values: &[Option<f64>]) -> Arc<[Sample]> {
    values
        .iter()
        .enumerate()
        .map(|(i, &y)| Sample { x: i as f64, y })
        .collect()
}

fn line(id: &str, data: Arc<[Sample]>) -> Layer {
    Layer::line(Id::new(id), data).unwrap()
}

fn area(id: &str, data: Arc<[Sample]>) -> Layer {
    Layer::area(Id::new(id), data, 0.0).unwrap()
}

fn lines(plot: &PlotState) -> Vec<Vec<[f32; 2]>> {
    let primitives = plot.scene().primitives().iter();
    primitives
        .filter_map(|p| match p {
            Primitive::Polyline { points, .. } => Some(points.clone()),
            _ => None,
        })
        .collect()
}

/// The corners and base of every area.
fn areas(plot: &PlotState) -> Vec<(Vec<[f32; 2]>, f32)> {
    let primitives = plot.scene().primitives().iter();
    primitives
        .filter_map(|p| match p {
            Primitive::Area { points, base, .. } => Some((points.clone(), *base)),
            _ => None,
        })
        .collect()
}

/// The left edge and width of the selected range in the overlay.
fn selected(plot: &PlotState) -> Option<[f32; 2]> {
    plot.overlay().iter().find_map(|p| match p {
        Primitive::Rect {
            rect,
            role: PaintRole::Selection,
        } => Some([rect[0], rect[2]]),
        _ => None,
    })
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-3 * b.abs().max(1.0)
}

// --- J1: logarithmic axis ---

#[test]
fn ple001_equal_ratios_lie_at_equal_distances_and_turn_back() {
    let scale = Scale::new(Axis::Log, win(1.0, 1000.0));
    for (i, value) in [1.0, 10.0, 100.0, 1000.0].into_iter().enumerate() {
        let at = scale.position(value, 300.0);
        assert!((at - 100.0 * i as f32).abs() < 1e-3, "{value}: {at}");
        assert!(near(scale.value_at(at, 300.0), value), "{value}");
    }
}

#[test]
fn ple002_ticks_are_powers_of_ten_and_a_narrow_window_has_at_least_two() {
    let ticks = |a, b, target| Scale::new(Axis::Log, win(a, b)).ticks(target).values;
    assert_eq!(ticks(1.0, 1000.0, 7), [1.0, 10.0, 100.0, 1000.0]);
    // Room for 2 and 5 times each power as well.
    assert_eq!(
        ticks(1.0, 100.0, 7),
        [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0]
    );
    // Too many powers: every 2nd, 5th, 10th and so on.
    assert_eq!(ticks(1.0, 1e8, 5), [1.0, 1e2, 1e4, 1e6, 1e8]);
    assert_eq!(ticks(1.0, 1e40, 5), [1.0, 1e10, 1e20, 1e30, 1e40]);
    let narrow = ticks(2.0, 3.0, 7);
    assert!(narrow.len() >= 2, "{narrow:?}");
    assert!(narrow.iter().all(|v| (2.0..=3.0).contains(v)), "{narrow:?}");
}

fn log_line() -> PlotState {
    let mut plot = plot(Axis::Linear, Axis::Log, (0.0, 5.0), (1.0, 1000.0));
    let values = [
        Some(1.0),
        Some(10.0),
        Some(0.0),
        Some(-5.0),
        Some(100.0),
        Some(1000.0),
    ];
    plot.add_layer(line("a", series(&values))).unwrap();
    plot
}

#[test]
fn ple004_zero_and_below_are_a_gap_and_are_counted() {
    let plot = log_line();
    assert_eq!(plot.left_out(&Id::new("a")), Some(2));
    assert_eq!(plot.left_out(&Id::new("other")), None);
    let drawn = lines(&plot);
    assert_eq!(drawn.len(), 2, "{drawn:?}");
    assert_eq!(drawn[0].len(), 2);
    assert_eq!(drawn[1].len(), 2);
    // Neither is ever hit.
    for x in [160.0, 240.0] {
        for y in [0.0, 150.0, HEIGHT] {
            let hit = plot.hit([x, y]);
            let value = hit.map(|h| h.value);
            assert!(!matches!(value, Some(HitValue::Sample(s)) if s.y.is_some_and(|y| y <= 0.0)));
        }
    }
}

#[test]
fn ple004_bars_candles_and_areas_on_a_logarithmic_axis_start_at_the_lower_edge() {
    let mut plot = plot(Axis::Linear, Axis::Log, (0.0, 4.0), (1.0, 100.0));
    let data = series(&[Some(10.0), Some(0.0), Some(10.0)]);
    plot.add_layer(Layer::bars(Id::new("b"), data.clone(), 0.5).unwrap())
        .unwrap();
    plot.add_layer(area("c", series(&[Some(10.0), Some(10.0)])))
        .unwrap();
    assert_eq!(plot.left_out(&Id::new("b")), Some(1));
    let bars: Vec<[f32; 4]> = plot
        .scene()
        .primitives()
        .iter()
        .filter_map(|p| match p {
            Primitive::Rect {
                rect,
                role: PaintRole::Series(_),
            } => Some(*rect),
            _ => None,
        })
        .collect();
    assert_eq!(bars.len(), 2, "{bars:?}");
    for [_, top, _, height] in bars {
        assert!((top - 150.0).abs() < 1e-3 && (top + height - HEIGHT).abs() < 1e-3);
    }
    assert!((areas(&plot)[0].1 - HEIGHT).abs() < 1e-3);
}

#[test]
fn ple003_a_window_from_zero_is_refused_and_draws_nothing() {
    let mut plot = log_line();
    let before = plot.viewport();
    assert!(!plot.set_viewport(viewport((0.0, 5.0), (0.0, 1000.0))));
    assert!(!plot.set_viewport(viewport((0.0, 5.0), (5.0, 5.000_001))));
    assert_eq!(plot.viewport(), before);
    assert_eq!(plot.check(), Ok(()));

    let mut bad = PlotState::new(Axis::Linear, Axis::Log, viewport((0.0, 5.0), (0.0, 1000.0)));
    resize(&mut bad, WIDTH, HEIGHT);
    bad.add_layer(line("a", series(&[Some(1.0), Some(2.0)])))
        .unwrap();
    bad.apply(PlotInput::Hover {
        at: Some([1.0, 1.0]),
    });
    assert_eq!(bad.check(), Err(ModelError::InvalidDomain));
    assert!(bad.scene().primitives().is_empty());
    assert!(bad.overlay().is_empty());
    assert_eq!(bad.hit([1.0, 1.0]), None);
}

#[test]
fn ple005_zoom_and_pan_are_computed_in_logarithms() {
    let mut plot = plot(Axis::Log, Axis::Linear, (1.0, 10_000.0), (0.0, 10.0));
    let value = |plot: &PlotState| Scale::new(Axis::Log, plot.viewport().x).value_at(100.0, WIDTH);
    let under = value(&plot);
    assert!(near(under, 10.0));
    plot.apply(PlotInput::Wheel {
        at: [100.0, 50.0],
        dx: 0.0,
        dy: 100.0,
    });
    let x = plot.viewport().x;
    assert!(near(value(&plot), under), "{x:?}");
    // Twice as close is half as many decades.
    assert!(near((x.end() / x.start()).log10(), 2.0), "{x:?}");
    // A pan by a quarter of the width moves both ends by the same factor.
    plot.apply(PlotInput::Wheel {
        at: [100.0, 50.0],
        dx: -100.0,
        dy: 0.0,
    });
    let moved = plot.viewport().x;
    assert!(near(moved.start() / x.start(), 10f64.sqrt()), "{moved:?}");
    assert!(near(moved.end() / x.end(), 10f64.sqrt()), "{moved:?}");
}

// --- J2: areas and gaps ---

fn gapped() -> Arc<[Sample]> {
    // The gap is narrow enough that a neighbour is within 8 points of it.
    samples(&[
        (0.0, Some(2.0)),
        (4.9, Some(5.0)),
        (5.0, None),
        (5.1, Some(6.0)),
        (9.0, Some(3.0)),
    ])
}

#[test]
fn ple010_a_missing_value_interrupts_an_area() {
    let mut plot = linear();
    plot.add_layer(area("a", gapped())).unwrap();
    let drawn = areas(&plot);
    assert_eq!(drawn.len(), 2);
    assert!(drawn.iter().all(|(_, base)| (base - HEIGHT).abs() < 1e-3));
    assert_eq!(lines(&plot).len(), 2);
    assert_eq!(
        Layer::area(Id::new("b"), gapped(), f64::NAN).unwrap_err(),
        ModelError::NonFinite { index: 0 }
    );
}

#[test]
fn ple011_a_bridged_layer_connects_but_never_reports_the_missing_value() {
    let mut plot = linear();
    plot.add_layer(area("a", gapped()).bridged()).unwrap();
    assert_eq!(areas(&plot).len(), 1);
    assert_eq!(lines(&plot).len(), 1);
    let hit = plot.hit([200.0, 100.0]).unwrap();
    assert!(matches!(hit.value, HitValue::Sample(s) if s.y.is_some()));
    // Also where the samples beside the window lie across a gap.
    let mut zoomed = linear();
    zoomed
        .add_layer(line("a", series(&[Some(1.0), None, None, Some(4.0)])).bridged())
        .unwrap();
    assert!(zoomed.set_viewport(viewport((1.2, 1.8), (0.0, 10.0))));
    assert_eq!(lines(&zoomed).len(), 1);
}

#[test]
fn ple012_an_area_is_reduced_like_a_line() {
    let values: Vec<Option<f64>> = (0..100_000).map(|i| Some(f64::from(i % 97))).collect();
    let mut plot = plot(Axis::Linear, Axis::Linear, (0.0, 99_999.0), (0.0, 100.0));
    plot.add_layer(area("a", series(&values))).unwrap();
    let drawn = areas(&plot);
    assert_eq!(drawn.len(), 1);
    assert!(
        drawn[0].0.len() <= 4 * WIDTH as usize,
        "{}",
        drawn[0].0.len()
    );
    assert_eq!(drawn[0].0, lines(&plot)[0]);
}

// --- J3: new data and the viewport ---

fn upto(n: usize) -> Layer {
    line("a", series(&vec![Some(5.0); n + 1]))
}

#[test]
fn ple021_ple022_ple023_following_moves_the_window_until_the_user_does() {
    let mut plot = linear();
    plot.add_layer(upto(10)).unwrap();
    plot.replace_layer(upto(12)).unwrap();
    assert_eq!(plot.viewport().x, win(0.0, 10.0), "not following");

    assert!(!plot.follows_latest());
    plot.set_follow_latest(true);
    plot.replace_layer(upto(15)).unwrap();
    assert_eq!(plot.viewport().x, win(3.0, 13.0));
    // A replacement with the same end moves nothing.
    plot.replace_layer(upto(15)).unwrap();
    assert_eq!(plot.viewport().x, win(3.0, 13.0));
    // An added layer that ends later moves it too.
    plot.add_layer(line("b", series(&[Some(1.0); 18]))).unwrap();
    assert_eq!(plot.viewport().x, win(5.0, 15.0));

    plot.apply(PlotInput::Wheel {
        at: [1.0, 1.0],
        dx: 40.0,
        dy: 0.0,
    });
    assert!(!plot.follows_latest());
    let kept = plot.viewport();
    plot.replace_layer(upto(30)).unwrap();
    assert_eq!(plot.viewport(), kept);
}

#[test]
fn ple020_the_extent_shows_all_data_with_the_base_of_bars_and_areas() {
    let mut empty = linear();
    assert_eq!(empty.extent(), None);
    empty.add_layer(line("a", series(&[None, None]))).unwrap();
    assert_eq!(empty.extent(), None);

    let mut one = linear();
    one.add_layer(line("a", series(&[Some(7.0)]))).unwrap();
    assert_eq!(one.extent(), Some(viewport((-0.5, 0.5), (6.5, 7.5))));

    let mut bars = linear();
    bars.add_layer(Layer::bars(Id::new("b"), series(&[Some(4.0), Some(6.0)]), 1.0).unwrap())
        .unwrap();
    assert_eq!(bars.extent(), Some(viewport((-0.5, 1.5), (0.0, 6.0))));
    let base = Layer::area(Id::new("c"), series(&[Some(4.0), Some(9.0)]), -2.0).unwrap();
    bars.add_layer(base).unwrap();
    assert_eq!(bars.extent(), Some(viewport((-0.5, 1.5), (-2.0, 9.0))));

    let mut log = plot(Axis::Time, Axis::Log, (0.0, 1e9), (1.0, 10.0));
    let data = samples(&[(T0 as f64, Some(8.0))]);
    log.add_layer(Layer::bars(Id::new("b"), data, 1.0).unwrap())
        .unwrap();
    let extent = log.extent().unwrap();
    assert_eq!(extent.y, win(4.0, 16.0));
    assert_eq!(extent.x.end() - extent.x.start(), DAY as f64);
    assert!(log.set_viewport(extent));
}

#[test]
fn ple024_a_linked_x_window_leaves_y_and_gives_no_event() {
    let mut plot = plot(Axis::Linear, Axis::Linear, (0.0, 10.0), (2.0, 4.0));
    assert!(plot.set_x_window(win(3.0, 5.0)));
    assert_eq!(plot.viewport(), viewport((3.0, 5.0), (2.0, 4.0)));
    assert!(!plot.set_x_window(win(1.0, 1.0 + 1e-10)));
}

// --- J4: range and current item ---

fn drag(plot: &mut PlotState, from: f32, to: f32) -> Option<PlotEvent> {
    assert_eq!(plot.apply(PlotInput::Press { at: [from, 50.0] }), None);
    assert_eq!(plot.apply(PlotInput::Drag { at: [to, 60.0] }), None);
    plot.apply(PlotInput::Release { at: [to, 60.0] })
}

fn selecting() -> PlotState {
    let mut plot = linear();
    plot.add_layer(upto(10)).unwrap();
    plot.set_drag_mode(DragMode::Select);
    plot
}

#[test]
fn ple030_a_drag_selects_the_same_range_in_both_directions() {
    let mut plot = selecting();
    let range = Some(PlotEvent::Range(Some(win(2.0, 5.0))));
    assert_eq!(drag(&mut plot, 80.0, 200.0), range);
    assert_eq!(selected(&plot), Some([80.0, 120.0]));
    plot.set_selection(None);
    assert_eq!(drag(&mut plot, 200.0, 80.0), range);
    assert_eq!(plot.viewport(), viewport((0.0, 10.0), (0.0, 10.0)));
    // A click, or any drag under 3 points, clears it.
    assert_eq!(drag(&mut plot, 100.0, 102.0), Some(PlotEvent::Range(None)));
    assert_eq!(plot.selection(), None);
    assert_eq!(selected(&plot), None);
    // With nothing selected, a click says nothing, and a drag back to its start leaves no preview.
    assert_eq!(drag(&mut plot, 100.0, 102.0), None);
    plot.apply(PlotInput::Press { at: [80.0, 50.0] });
    plot.apply(PlotInput::Drag { at: [200.0, 50.0] });
    assert!(selected(&plot).is_some());
    assert_eq!(plot.apply(PlotInput::Release { at: [81.0, 50.0] }), None);
    assert_eq!(selected(&plot), None);
    // Beyond the edge the range ends at the edge.
    assert_eq!(
        drag(&mut plot, 200.0, 900.0),
        Some(PlotEvent::Range(Some(win(5.0, 10.0))))
    );
}

#[test]
fn ple031_a_cancelled_drag_keeps_the_earlier_selection() {
    let mut plot = selecting();
    drag(&mut plot, 80.0, 200.0);
    plot.apply(PlotInput::Press { at: [240.0, 50.0] });
    plot.apply(PlotInput::Drag { at: [320.0, 50.0] });
    assert_eq!(selected(&plot), Some([240.0, 80.0]));
    assert_eq!(plot.apply(PlotInput::Cancel), None);
    assert_eq!(plot.selection(), Some(win(2.0, 5.0)));
    assert_eq!(selected(&plot), Some([80.0, 120.0]));
}

#[test]
fn ple032_the_selection_keeps_its_values_while_the_plot_zooms_and_pans() {
    let mut plot = selecting();
    drag(&mut plot, 80.0, 200.0);
    plot.apply(PlotInput::Wheel {
        at: [0.0, 50.0],
        dx: 0.0,
        dy: 100.0,
    });
    assert_eq!(plot.selection(), Some(win(2.0, 5.0)));
    assert_eq!(selected(&plot), Some([160.0, 240.0]));
}

#[test]
fn ple033_selecting_runs_only_the_overlay_step() {
    let mut plot = selecting();
    let before = plot.stats();
    drag(&mut plot, 80.0, 200.0);
    plot.set_selection(Some(win(1.0, 2.0)));
    drag(&mut plot, 10.0, 10.0);
    let after = plot.stats();
    assert!(after.overlay > before.overlay);
    assert_eq!(
        EngineStats {
            overlay: before.overlay,
            ..after
        },
        before
    );
}

fn stepping() -> PlotState {
    let mut plot = linear();
    let first = series(&[Some(1.0), None, Some(3.0), Some(4.0)]);
    plot.add_layer(line("a", first)).unwrap();
    plot.add_layer(line("b", samples(&[(0.5, Some(9.0)), (2.2, Some(8.0))])))
        .unwrap();
    plot
}

fn at(hit: Option<rune_kit_extended::model::plot::Hit>) -> (String, usize) {
    let hit = hit.unwrap();
    (hit.layer.to_string(), hit.index)
}

#[test]
fn ple035_steps_go_over_present_items_and_layers() {
    let mut plot = stepping();
    let a = |i| ("a".to_owned(), i);
    let b = |i| ("b".to_owned(), i);
    let steps = [
        (Step::Next, a(0)),
        (Step::Next, a(2)),
        (Step::Next, a(3)),
        (Step::Next, a(3)),
        (Step::Previous, a(2)),
        (Step::First, a(0)),
        (Step::Previous, a(0)),
        (Step::Last, a(3)),
        (Step::NextLayer, b(1)),
        (Step::NextLayer, b(1)),
        (Step::PreviousLayer, a(2)),
        (Step::PreviousLayer, a(2)),
    ];
    for (step, expected) in steps {
        assert_eq!(at(plot.step(step)), expected, "{step:?}");
    }
    let hit = plot.current().unwrap();
    assert_eq!(
        hit.value,
        HitValue::Sample(Sample {
            x: 2.0,
            y: Some(3.0)
        })
    );
    assert_eq!(linear().step(Step::Next), None);
}

#[test]
fn ple036_the_viewport_moves_by_the_least_distance_that_shows_the_item() {
    let mut plot = linear();
    plot.add_layer(upto(30)).unwrap();
    plot.set_follow_latest(true);
    // The first step starts inside the viewport.
    plot.step(Step::Next);
    plot.step(Step::Last);
    assert_eq!(plot.viewport(), viewport((20.0, 30.0), (0.0, 10.0)));
    assert!(!plot.follows_latest());
    plot.step(Step::Previous);
    assert_eq!(plot.viewport().x, win(20.0, 30.0));
    plot.step(Step::First);
    assert_eq!(plot.viewport().x, win(0.0, 10.0));
    // The first step starts inside the viewport.
    let mut later = linear();
    later.add_layer(upto(30)).unwrap();
    assert!(later.set_x_window(win(12.0, 22.0)));
    assert_eq!(at(later.step(Step::Last)).1, 12);
}

#[test]
fn ple036_an_interval_is_brought_into_view_in_time_and_rows() {
    let x = (T0 as f64, (T0 + 4 * DAY) as f64);
    let mut plot = plot(Axis::Time, Axis::Band, x, (0.0, 3.0));
    let item = |id: &str, row, day: i64| IntervalItem {
        id: Id::new(id),
        row,
        span: Span {
            start_ms: T0 + day * DAY,
            end_ms: T0 + (day + 2) * DAY,
        },
    };
    let items = [item("a", 0, 0), item("b", 9, 20)];
    plot.add_layer(Layer::intervals(Id::new("i"), items.into()).unwrap())
        .unwrap();
    plot.step(Step::Next);
    plot.step(Step::Last);
    let view = plot.viewport();
    assert_eq!(view.x, win((T0 + 18 * DAY) as f64, (T0 + 22 * DAY) as f64));
    assert_eq!(view.y, win(7.0, 10.0));
}

#[test]
fn ple037_the_current_item_is_marked_and_stays_while_the_data_has_it() {
    let mut plot = stepping();
    let before = plot.stats();
    plot.step(Step::Next);
    plot.step(Step::Next);
    let marker = |plot: &PlotState| {
        plot.overlay().iter().find_map(|p| match p {
            Primitive::Marker {
                at,
                role: PaintRole::Hover,
                ..
            } => Some(*at),
            _ => None,
        })
    };
    assert_eq!(marker(&plot), Some([80.0, 210.0]));
    assert_eq!(
        EngineStats {
            overlay: before.overlay,
            ..plot.stats()
        },
        before
    );
    // The same x at another index, with another value.
    let data = samples(&[(1.0, Some(1.0)), (2.0, Some(5.0))]);
    plot.replace_layer(line("a", data)).unwrap();
    assert_eq!(at(plot.current().cloned()), ("a".to_owned(), 1));
    assert_eq!(marker(&plot), Some([80.0, 150.0]));
    plot.replace_layer(line("a", series(&[Some(1.0)]))).unwrap();
    assert_eq!(plot.current(), None);
    assert_eq!(marker(&plot), None);
    plot.step(Step::Next);
    plot.clear_current();
    assert_eq!(marker(&plot), None);
}

// --- J5: drawing ---

struct App {
    plot: PlotState,
    dark: bool,
    size: (f32, f32),
    series: Option<Color>,
    place: LabelPlace,
    log: Vec<PlotInput>,
}

const AT: [f32; 2] = [40.0, 30.0];
const SIZE: (u32, u32) = (520, 380);

fn kit(app: &App) -> Kit {
    let kit = Kit::neutral(app.dark);
    match app.series {
        Some(color) => {
            let mut tokens = kit.ext::<ChartTokens>().into_owned();
            tokens.series[0] = color;
            kit.with_ext(tokens)
        }
        None => kit,
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = kit(app);
    let surface = PlotSurface::new("plot", "Sales", &app.plot)
        .labels(app.place)
        .on_input(|app: &mut App, input, _| {
            app.log.push(input);
            app.plot.apply(input);
        });
    let frame = col()
        .size(app.size.0, app.size.1)
        .child(surface.build(&kit));
    col()
        .size(SIZE.0 as f32, SIZE.1 as f32)
        .fill(kit.c.bg_base)
        .child(el().h(AT[1]))
        .child(row().child(el().w(AT[0])).child(frame))
}

fn settle(rt: &mut Runtime<App>) {
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn run(plot: PlotState) -> Runtime<App> {
    let app = App {
        plot,
        dark: false,
        size: (440.0, 320.0),
        series: None,
        place: LabelPlace::default(),
        log: Vec::new(),
    };
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn rect(rt: &Runtime<App>, key: &str) -> Option<[f32; 4]> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .map(|e| e.rect)
}

/// The rectangles of all tick labels.
fn labels(rt: &Runtime<App>) -> Vec<[f32; 4]> {
    rt.elements()
        .into_iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k.contains("-tick-")))
        .map(|e| e.rect)
        .collect()
}

fn overlap([x, y, w, h]: [f32; 4], [a, b, c, d]: [f32; 4]) -> bool {
    x < a + c - 0.01 && a < x + w - 0.01 && y < b + d - 0.01 && b < y + h - 0.01
}

fn wavy() -> PlotState {
    let mut plot = plot(Axis::Linear, Axis::Linear, (0.0, 40.0), (0.0, 1000.0));
    let value = |i: usize, phase: f64| 500.0 + 350.0 * ((i as f64) / 6.0 + phase).sin();
    let under: Vec<Option<f64>> = (0..=40)
        .map(|i| (!(18..22).contains(&i)).then(|| value(i, 0.0) / 2.0))
        .collect();
    let over: Vec<Option<f64>> = (0..=40).map(|i| Some(value(i, 2.0))).collect();
    plot.add_layer(area("area", series(&under))).unwrap();
    plot.add_layer(line("line", series(&over))).unwrap();
    plot
}

#[test]
fn ple041_no_label_covers_the_plot_area() {
    let rt = run(wavy());
    let surface = rect(&rt, "plot").unwrap();
    let area = rect(&rt, "plot/area").unwrap();
    assert!(area[0] > surface[0] && area[3] < surface[3], "{area:?}");
    assert!((area[0] - surface[0]) % 8.0 == 0.0, "{area:?}");
    assert_eq!(rt.state.plot.scene().size(), (area[2], area[3]));
    assert_eq!(rect(&rt, "plot/base"), Some(area));
    let labels = labels(&rt);
    assert!(labels.len() > 8, "{labels:?}");
    for label in &labels {
        assert!(!overlap(*label, area), "{label:?} on {area:?}");
        assert!(label[0] >= surface[0] && label[0] + label[2] <= surface[0] + surface[2] + 0.5);
        assert!(label[1] >= surface[1] && label[1] + label[3] <= surface[1] + surface[3] + 0.5);
    }
    for (i, a) in labels.iter().enumerate() {
        assert!(!labels[..i].iter().any(|b| overlap(*a, *b)), "{labels:?}");
    }
}

#[test]
fn ple041_the_host_may_put_the_labels_inside() {
    let mut rt = run(wavy());
    rt.update(|app, _| app.place = LabelPlace::Inside);
    settle(&mut rt);
    let area = rect(&rt, "plot/area").unwrap();
    assert_eq!(rect(&rt, "plot"), Some(area));
    assert!(labels(&rt).iter().all(|l| overlap(*l, area)));
}

#[test]
fn ple042_positions_are_relative_to_the_plot_area() {
    let mut rt = run(wavy());
    let area = rect(&rt, "plot/area").unwrap();
    rt.state.log.clear();
    rt.pointer_down(area[0] + 0.0, area[1] + 40.0);
    rt.pointer_up(area[0] + 0.0, area[1] + 40.0);
    rt.frame(1.0 / 60.0);
    assert!(
        rt.state.log.contains(&PlotInput::Press { at: [0.0, 40.0] }),
        "{:?}",
        rt.state.log
    );
    // The room of the labels is not the plot.
    rt.state.log.clear();
    rt.pointer_down(area[0] - 10.0, area[1] + 40.0);
    rt.pointer_up(area[0] - 10.0, area[1] + 40.0);
    rt.frame(1.0 / 60.0);
    assert!(
        !rt.state
            .log
            .iter()
            .any(|i| matches!(i, PlotInput::Press { .. })),
        "{:?}",
        rt.state.log
    );
}

#[test]
fn ple043_the_plot_keeps_its_size_while_the_numbers_keep_their_length() {
    let mut rt = run(wavy());
    let mut before = None;
    for start in [200.0, 201.0, 300.0, 700.0] {
        rt.update(|app, _| {
            assert!(
                app.plot
                    .set_viewport(viewport((0.0, 40.0), (start - 100.0, start + 100.0)))
            );
        });
        settle(&mut rt);
        let area = rect(&rt, "plot/area");
        assert_eq!(area, before.or(area), "{start}");
        before = area;
    }
}

#[test]
fn ple043_the_room_settles_without_a_loop() {
    let mut rt = run(wavy());
    for size in [(440.0, 320.0), (300.0, 120.0), (90.0, 90.0), (61.0, 57.0)] {
        rt.update(|app, _| app.size = size);
        settle(&mut rt);
        rt.state.log.clear();
        let before = rect(&rt, "plot/area");
        for _ in 0..20 {
            rt.invalidate();
            rt.frame(1.0 / 60.0);
            assert_eq!(rect(&rt, "plot/area"), before, "{size:?}");
        }
        let resized = rt.state.log.iter();
        let sizes: Vec<_> = resized
            .filter(|i| matches!(i, PlotInput::Resize { .. }))
            .collect();
        assert!(
            sizes.windows(2).all(|w| w[0] == w[1]),
            "{size:?}: {sizes:?}"
        );
    }
}

#[test]
fn ple041_ple051_a_very_small_surface_draws_the_plot_without_labels() {
    let mut rt = run(wavy());
    for size in [(50.0, 200.0), (200.0, 45.0), (30.0, 30.0), (1.0, 1.0)] {
        rt.update(|app, _| app.size = size);
        settle(&mut rt);
        assert!(labels(&rt).is_empty(), "{size:?}: {:?}", labels(&rt));
        if size.0 >= 30.0 {
            let surface = rect(&rt, "plot").unwrap();
            let area = rect(&rt, "plot/area").unwrap();
            assert!(
                area[2] >= size.0.min(40.0) - 1.0,
                "{size:?}: {area:?} {surface:?}"
            );
            assert!(
                area[3] >= size.1.min(40.0) - 1.0,
                "{size:?}: {area:?} {surface:?}"
            );
        }
    }
}

#[test]
fn ple041_assistive_technology_still_sees_one_image() {
    let rt = run(wavy());
    let json = rt.accessibility_json().to_string();
    assert_eq!(json.matches("\"image\"").count(), 1, "{json}");
    assert!(json.contains("Sales"), "{json}");
    assert!(!json.contains("plot/"), "{json}");
}

fn count(pixels: &[u8], color: Color) -> usize {
    let hex = color.hex();
    let part = |i: usize| u8::from_str_radix(&hex[1 + 2 * i..3 + 2 * i], 16).unwrap();
    let wanted = [part(0), part(1), part(2)];
    let (pixels, _) = pixels.as_chunks::<4>();
    pixels
        .iter()
        .filter(|p| (0..3).all(|i| p[i].abs_diff(wanted[i]) <= 2))
        .count()
}

#[test]
fn ple040_ple044_a_changed_series_token_changes_line_area_and_markers() {
    let mut state = wavy();
    state
        .add_layer(Layer::scatter(Id::new("s"), series(&[Some(900.0); 5])).unwrap())
        .unwrap();
    // Only the area layer is the first series.
    let mut rt = run(state);
    let kit = Kit::neutral(false);
    let custom = rune_kit_extended::rune::hex("#ff00ff").unwrap();
    assert_eq!(count(&picture(&mut rt), custom), 0);
    rt.update(|app, _| app.series = Some(custom));
    settle(&mut rt);
    let pixels = picture(&mut rt);
    assert!(count(&pixels, custom) > 100, "the line above the area");
    // A quarter of the color over the white ground.
    let faded = rune_kit_extended::rune::hex("#ffbfff").unwrap();
    assert!(
        count(&pixels, faded) > 1_000,
        "the area {}",
        count(&pixels, faded)
    );
    assert!(count(&pixels, kit.ext::<ChartTokens>().series[0]) == 0);
}

#[test]
fn ple051_odd_data_and_inputs_neither_panic_nor_grow() {
    let odd = [f64::MIN, -1e300, -1.0, 0.0, 5e-324, 1.0, 1e300, f64::MAX];
    for x in [Axis::Linear, Axis::Time, Axis::Log] {
        for y in [Axis::Linear, Axis::Log, Axis::Band] {
            let mut plot = plot(x, y, (1.0, 100.0), (1.0, 100.0));
            let data: Vec<(f64, Option<f64>)> = odd.iter().map(|&v| (v, Some(v))).collect();
            plot.add_layer(area("a", samples(&data))).unwrap();
            plot.add_layer(line("l", samples(&data)).bridged()).unwrap();
            plot.add_layer(Layer::bars(Id::new("b"), samples(&data), 1e300).unwrap())
                .unwrap();
            plot.set_drag_mode(DragMode::Select);
            plot.set_follow_latest(true);
            let _ = plot.extent();
            for step in [Step::Next, Step::Last, Step::First, Step::NextLayer] {
                plot.step(step);
            }
            drag(&mut plot, -1e30, 1e30);
            drag(&mut plot, 0.0, WIDTH);
            plot.apply(PlotInput::Wheel {
                at: [1.0, 1.0],
                dx: 1e30,
                dy: 1e30,
            });
            plot.apply(PlotInput::Hover {
                at: Some([WIDTH, HEIGHT]),
            });
            assert!(plot.scene().primitives().len() < 1_000);
        }
    }
}

// --- pictures ---

fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        SIZE,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Runtime<App>, name: &str) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/plot-engine");
    std::fs::create_dir_all(&folder).unwrap();
    let pixels = picture(rt);
    let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels).unwrap();
    std::fs::write(folder.join(name), png).unwrap();
}

#[test]
fn pictures_in_light_and_dark() {
    for (dark, name) in [(false, "light"), (true, "dark")] {
        // A logarithmic line with a gap.
        let mut log = plot(Axis::Linear, Axis::Log, (0.0, 40.0), (1.0, 10_000.0));
        let values: Vec<Option<f64>> = (0..=40)
            .map(|i| match i {
                19..=21 => Some(0.0),
                _ => Some(2.0 * 1.21_f64.powi(i)),
            })
            .collect();
        log.add_layer(line("a", series(&values))).unwrap();
        let mut rt = run(log);
        rt.update(|app, _| app.dark = dark);
        settle(&mut rt);
        save(&mut rt, &format!("log-{name}.png"));

        // An area with a gap, a second line, a selection, the current item and a crosshair.
        let mut state = wavy();
        state.set_selection(Some(win(8.0, 14.0)));
        for _ in 0..30 {
            state.step(Step::Next);
        }
        state.step(Step::NextLayer);
        let mut rt = run(state);
        rt.update(|app, _| app.dark = dark);
        settle(&mut rt);
        let area = rect(&rt, "plot/area").unwrap();
        rt.pointer_move(area[0] + 250.0, area[1] + 100.0);
        settle(&mut rt);
        save(&mut rt, &format!("area-{name}.png"));

        rt.update(|app, _| app.size = (160.0, 90.0));
        settle(&mut rt);
        save(&mut rt, &format!("small-{name}.png"));
    }
}
