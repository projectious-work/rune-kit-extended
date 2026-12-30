//! Acceptance tests of `rendering-trial` v1, library part, `PlotSurface` (`view.render`), headless
//! through Rune's public `Runtime`. Colors are read from Rune's CPU painter.
//!
//! | Requirement | Tests |
//! |-------------|-------|
//! | RTR-001 (`PlotSurface`) | every test builds it with its public methods |
//! | RTR-042 | `rtr042_*` |
//! | RTR-044 | `rtr044_*` |
//! | RTR-045 | `rtr045_*` |
//! | RTR-046 | `rtr046_*` |
//! | RTR-047 | `rtr047_*` |
//!
//! The patterns of lines are those of `plot-engine@v2`, which replaced them.
//!
//! The other requirements are in `acceptance_plot_model.rs`.

#![cfg(any(feature = "charts-core", feature = "planning"))]
#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

use std::sync::Arc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plot::{
    Axis, Candle, IntervalItem, Layer, PlotInput, PlotState, Sample, Span, Viewport, Window,
};
use rune_kit_extended::rune::rune_json::Value;
use rune_kit_extended::rune::{
    Color, Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, PaintCommand, Runtime, ScrollSpec,
    WheelEvent, col, el, row,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::render::{LabelPlace, PlotSurface};
use rune_kit_extended::view::tokens::{ChartTokens, Design};

const T0: i64 = 1_772_323_200_000;
const HOUR: i64 = 3_600_000;
const DAY: i64 = 86_400_000;
/// Offset of the plot inside the window, so that element and window coordinates differ.
const AT: [f32; 2] = [40.0, 30.0];
const SIZE: (f32, f32) = (400.0, 300.0);
const SCALE: f32 = 2.0;

type Format = fn(f64, f64, Axis) -> String;

struct App {
    plot: PlotState,
    log: Vec<PlotInput>,
    dark: bool,
    size: (f32, f32),
    format: Option<Format>,
    scrolling: bool,
}

impl App {
    fn new(plot: PlotState) -> App {
        App {
            plot,
            log: Vec::new(),
            dark: false,
            size: SIZE,
            format: None,
            scrolling: false,
        }
    }
}

fn view(app: &App, _cx: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    // The trial's labels lie inside the plot, and its positions are those of the whole surface.
    let mut surface = PlotSurface::new("plot", "Trial", &app.plot)
        .labels(LabelPlace::Inside)
        .on_input(|app: &mut App, input, _tx| {
            app.log.push(input);
            app.plot.apply(input);
        });
    if let Some(format) = app.format {
        surface = surface.tick_format(format);
    }
    let plot = surface.build(&kit);
    let framed = row()
        .child(el().w(AT[0]))
        .child(col().w(app.size.0).h(app.size.1).child(plot));
    let body = col().child(el().h(AT[1])).child(framed);
    if app.scrolling {
        col().key("frame").w(500.0).h(380.0).child(
            col()
                .key("scroller")
                .w(500.0)
                .h(380.0)
                .scroll(ScrollSpec::default())
                .child(body)
                .child(el().h(900.0)),
        )
    } else {
        body.key("frame").w(500.0).h(380.0)
    }
}

// --- helpers ---

fn win(start: f64, end: f64) -> Window {
    Window::new(start, end).expect("window")
}

fn state(x: Axis, y: Axis, xw: (f64, f64), yw: (f64, f64)) -> PlotState {
    let mut plot = PlotState::new(
        x,
        y,
        Viewport {
            x: win(xw.0, xw.1),
            y: win(yw.0, yw.1),
        },
    );
    plot.apply(PlotInput::Resize {
        width: SIZE.0,
        height: SIZE.1,
        scale: SCALE,
    });
    plot
}

fn linear() -> PlotState {
    state(Axis::Linear, Axis::Linear, (0.0, 10.0), (0.0, 10.0))
}

fn samples(points: &[(f64, f64)]) -> Arc<[Sample]> {
    points
        .iter()
        .map(|&(x, y)| Sample { x, y: Some(y) })
        .collect()
}

fn add(plot: &mut PlotState, layer: Layer) {
    plot.add_layer(layer).expect("layer");
}

fn bar(plot: &mut PlotState, id: &str, x: f64, y: f64) {
    add(
        plot,
        Layer::bars(Id::new(id), samples(&[(x, y)]), 1.0).expect("bars"),
    );
}

fn line(plot: &mut PlotState, id: &str, points: &[(f64, f64)]) {
    add(
        plot,
        Layer::line(Id::new(id), samples(points)).expect("line"),
    );
}

/// Twelve hours over 400 points, rows 0..10 over 300 points; one item over hours 3 to 6, row 2.
fn plan() -> PlotState {
    let x = (T0 as f64, (T0 + 12 * HOUR) as f64);
    let mut plot = state(Axis::Time, Axis::Band, x, (0.0, 10.0));
    let span = Span {
        start_ms: T0 + 3 * HOUR,
        end_ms: T0 + 6 * HOUR,
    };
    let items = [IntervalItem {
        id: Id::new("a"),
        row: 2,
        span,
    }];
    add(
        &mut plot,
        Layer::intervals(Id::new("i"), items.into()).expect("intervals"),
    );
    plot
}

fn settle(rt: &mut Runtime<App>) {
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
}

fn runtime(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (500.0, 380.0), Env::new(false, SCALE));
    settle(&mut rt);
    rt
}

fn element(rt: &Runtime<App>, key: &str) -> Option<ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
}

/// 8-bit sRGB with straight alpha.
fn srgb(color: Color) -> [u8; 4] {
    let hex = color.hex();
    let channel = |i: usize| u8::from_str_radix(&hex[1 + 2 * i..3 + 2 * i], 16).expect("hex");
    [channel(0), channel(1), channel(2), channel(3)]
}

/// `top` painted over an opaque `under`, blended in sRGB as Rune does by default.
fn over(top: Color, under: [u8; 4]) -> [u8; 4] {
    let top = srgb(top);
    let alpha = f32::from(top[3]) / 255.0;
    let mix =
        |i: usize| (f32::from(top[i]) * alpha + f32::from(under[i]) * (1.0 - alpha)).round() as u8;
    [mix(0), mix(1), mix(2), 255]
}

fn near(a: [u8; 4], b: [u8; 4]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 3)
}

struct Shot {
    width: u32,
    rgba: Vec<u8>,
}

impl Shot {
    fn of(rt: &mut Runtime<App>, key: &str) -> Shot {
        let pixels = rt.capture_subtree_pixels(key).expect("capture");
        Shot {
            width: pixels.size().0,
            rgba: pixels.rgba(),
        }
    }

    /// The device pixel whose top-left corner is at the point `(x, y)` of the captured element.
    fn at(&self, x: f32, y: f32) -> [u8; 4] {
        let (px, py) = ((x * SCALE) as usize, (y * SCALE) as usize);
        let i = 4 * (py * self.width as usize + px);
        [
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        ]
    }

    fn assert(&self, x: f32, y: f32, expected: [u8; 4], what: &str) {
        let got = self.at(x, y);
        assert!(
            near(got, expected),
            "{what} at ({x}, {y}): {got:?}, expected {expected:?}"
        );
    }
}

// --- RTR-042: elements and colors ---

#[test]
fn rtr042_builds_the_elements_of_surface_in_the_given_size() {
    let mut plot = linear();
    bar(&mut plot, "b", 3.0, 5.0);
    let rt = runtime(App::new(plot));
    for key in ["plot", "plot/base", "plot/overlay"] {
        let found = element(&rt, key).unwrap_or_else(|| panic!("no element {key}"));
        assert_eq!(found.rect, [AT[0], AT[1], SIZE.0, SIZE.1], "{key}");
    }
}

#[test]
fn rtr042_marks_have_the_colors_of_their_roles_in_both_appearances() {
    for dark in [false, true] {
        let kit = Kit::neutral(dark);
        let mut plot = linear();
        // Six series: the five of the tokens, then the first again.
        for (n, x) in [1.0, 2.5, 4.0, 5.5, 7.0, 8.5].into_iter().enumerate() {
            bar(&mut plot, &format!("b{n}"), x, 5.0);
        }
        let mut app = App::new(plot);
        app.dark = dark;
        let shot = Shot::of(&mut runtime(app), "plot");
        let background = srgb(kit.c.bg_base);
        shot.assert(390.0, 20.0, background, "Background");
        let tokens = kit.ext::<ChartTokens>();
        let [s0, s1, s2, s3, s4] = tokens.series;
        let series = [s0, s1, s2, s3, s4, s0];
        for (n, x) in [40.0, 100.0, 160.0, 220.0, 280.0, 340.0]
            .into_iter()
            .enumerate()
        {
            shot.assert(x + 3.0, 200.0, over(series[n], background), "Series");
        }
        // Grid line of x = 2, above the bars; axis line at the left edge.
        let grid = over(tokens.grid_line, background);
        shot.assert(80.0, 20.0, grid, "Grid");
        shot.assert(0.0, 20.0, over(tokens.axis, grid), "Axis");
    }
}

#[test]
fn rtr042_candles_and_intervals_have_their_roles() {
    for dark in [false, true] {
        let kit = Kit::neutral(dark);
        let background = srgb(kit.c.bg_base);
        let mut plot = state(Axis::Linear, Axis::Linear, (0.0, 100.0), (0.0, 10.0));
        let candle = |t_ms, open, close| Candle {
            t_ms,
            open,
            high: 9.0,
            low: 1.0,
            close,
        };
        let list = [candle(30, 3.0, 7.0), candle(70, 7.0, 3.0)];
        add(
            &mut plot,
            Layer::candles(Id::new("c"), list.into()).expect("candles"),
        );
        let mut app = App::new(plot);
        app.dark = dark;
        let shot = Shot::of(&mut runtime(app), "plot");
        // Bodies are 0.7 * 40 * 4 = 112 points wide around x 120 and 280.
        shot.assert(150.0, 140.0, over(kit.c.success.icon, background), "Gain");
        shot.assert(250.0, 140.0, over(kit.c.danger.icon, background), "Loss");

        let mut app = App::new(plan());
        app.dark = dark;
        let shot = Shot::of(&mut runtime(app), "plot");
        // Hours 3 to 6 are x 100 to 200; row 2 is y 63 to 87.
        shot.assert(150.0, 75.0, over(kit.c.bg_accent, background), "Task");
    }
}

#[test]
fn rtr042_the_overlay_is_drawn_above_in_its_colors() {
    let kit = Kit::neutral(false);
    let background = srgb(kit.c.bg_base);
    let mut plot = linear();
    bar(&mut plot, "b", 5.0, 5.0);
    plot.apply(PlotInput::Hover {
        at: Some([210.0, 200.0]),
    });
    let shot = Shot::of(&mut runtime(App::new(plot)), "plot");
    // Marker at the bar's value (200, 150), size 8.
    let tokens = kit.ext::<ChartTokens>();
    shot.assert(198.0, 148.0, over(tokens.selection, background), "Hover");
    // The horizontal crosshair line at y 200 covers 199.5 to 200.5.
    let line_color = over(tokens.crosshair, background);
    shot.assert(20.0, 199.5, line_color, "Crosshair");
    shot.assert(20.0, 200.0, line_color, "Crosshair");

    let mut plot = plan();
    plot.apply(PlotInput::Press { at: [150.0, 75.0] });
    plot.apply(PlotInput::Drag { at: [250.0, 75.0] });
    let shot = Shot::of(&mut runtime(App::new(plot)), "plot");
    // Shifted by 3 hours to x 200 to 300.
    shot.assert(250.0, 75.0, over(kit.c.border_focus, background), "Preview");
}

#[test]
fn rtr042_dashed_and_dotted_lines_follow_the_patterns() {
    let kit = Kit::neutral(false);
    let background = srgb(kit.c.bg_base);
    let mut plot = linear();
    line(&mut plot, "solid", &[(1.0, 8.5), (9.0, 8.5)]);
    line(&mut plot, "dashed", &[(1.0, 5.0), (9.0, 5.0)]);
    line(&mut plot, "dotted", &[(1.0, 1.5), (9.0, 1.5)]);
    let shot = Shot::of(&mut runtime(App::new(plot)), "plot");
    let [s0, s1, s2, ..] = kit.ext::<ChartTokens>().series;
    let solid = over(s0, background);
    let dashed = over(s1, background);
    let dotted = over(s2, background);
    // The lines start at x 40; y is 45, 150 and 255.
    for offset in [2.0, 8.0, 12.0] {
        shot.assert(40.0 + offset, 45.0, solid, "solid");
    }
    // `[pattern]` of `plot-engine@v2`: two units of the axis, 80 points, lie between two anchors,
    // the first inside the lines at 80. Five dashes of 16 points and twelve dots fit between them.
    for on in [80.0, 83.0, 96.0, 112.0, 160.0] {
        shot.assert(on, 150.0, dashed, "dash");
    }
    for off in [88.0, 104.0, 120.0] {
        shot.assert(off, 150.0, background, "gap between dashes");
    }
    let dot = 80.0 / 12.0;
    for n in [0.0, 1.0, 2.0, 12.0] {
        shot.assert(80.0 + n * dot, 255.0, dotted, "dot");
        shot.assert(
            80.0 + (n + 0.5) * dot,
            255.0,
            background,
            "gap between dots",
        );
    }
}

#[test]
fn rtr042_nothing_is_painted_outside_the_element() {
    let mut plot = linear();
    line(&mut plot, "l", &[(-5.0, -20.0), (5.0, 30.0), (15.0, -20.0)]);
    bar(&mut plot, "b", 10.0, 50.0);
    let data = samples(&[(0.0, 10.0), (10.0, 0.0)]);
    add(
        &mut plot,
        Layer::scatter(Id::new("s"), data).expect("scatter"),
    );
    plot.apply(PlotInput::Hover {
        at: Some([0.0, 0.0]),
    });
    let shot = Shot::of(&mut runtime(App::new(plot)), "frame");
    let inside =
        |x: f32, y: f32| x >= AT[0] && x < AT[0] + SIZE.0 && y >= AT[1] && y < AT[1] + SIZE.1;
    for py in 0..760 {
        for px in 0..1000 {
            let (x, y) = (px as f32 / SCALE, py as f32 / SCALE);
            if !inside(x, y) {
                assert_eq!(shot.at(x, y)[3], 0, "painted outside at ({x}, {y})");
            }
        }
    }
}

// --- RTR-044: the cached base layer ---

/// Changes the app and returns the memo hits and misses of the frame that shows it.
fn frame_after(rt: &mut Runtime<App>, change: impl FnOnce(&mut App)) -> (u32, u32) {
    rt.update(|app, _| change(app));
    rt.frame(1.0 / 60.0);
    let counts = rt.frame_cache_counts();
    (counts.memo_hits, counts.memo_misses)
}

#[test]
fn rtr044_an_overlay_change_reuses_the_base_layer() {
    let mut plot = linear();
    bar(&mut plot, "b", 5.0, 5.0);
    let mut rt = runtime(App::new(plot));
    let (hits, misses) = frame_after(&mut rt, |app| {
        app.plot.apply(PlotInput::Hover {
            at: Some([210.0, 200.0]),
        });
    });
    assert_eq!(misses, 0, "hover");
    assert!(hits >= 1, "the base layer is inside memo");
    let kit = Kit::neutral(false);
    let expected = over(kit.ext::<ChartTokens>().selection, srgb(kit.c.bg_base));
    Shot::of(&mut rt, "plot").assert(198.0, 148.0, expected, "the overlay is redrawn");
    assert_eq!(frame_after(&mut rt, |_| {}).1, 0, "nothing changed");
}

#[test]
fn rtr044_primitives_or_colors_rebuild_the_base_layer() {
    let mut plot = linear();
    bar(&mut plot, "b", 5.0, 5.0);
    let mut rt = runtime(App::new(plot));
    let zoomed = frame_after(&mut rt, |app| {
        app.plot.apply(PlotInput::Wheel {
            at: [200.0, 150.0],
            dx: 40.0,
            dy: 0.0,
        });
    });
    assert!(zoomed.1 >= 1, "pan");
    settle(&mut rt);
    assert!(
        frame_after(&mut rt, |app| app.dark = true).1 >= 1,
        "light to dark"
    );
    settle(&mut rt);
    let other = frame_after(&mut rt, |app| {
        let mut plot = linear();
        bar(&mut plot, "b", 5.0, 8.0);
        app.plot = plot;
    });
    assert!(other.1 >= 1, "another state under the same key");
}

// --- RTR-045: input ---

/// The values the handler received since the log was cleared, without layout reports.
fn inputs(rt: &Runtime<App>) -> Vec<PlotInput> {
    let all = rt.state.log.iter().copied();
    all.filter(|i| !matches!(i, PlotInput::Resize { .. }))
        .collect()
}

fn started() -> Runtime<App> {
    let mut rt = runtime(App::new(linear()));
    rt.update(|app, _| app.log.clear());
    settle(&mut rt);
    rt
}

/// A point of the plot in window coordinates.
fn window(x: f32, y: f32) -> (f32, f32) {
    (AT[0] + x, AT[1] + y)
}

#[test]
fn rtr045_the_first_layout_and_a_new_size_report_resize() {
    let mut rt = runtime(App::new(PlotState::new(
        Axis::Linear,
        Axis::Linear,
        Viewport {
            x: win(0.0, 10.0),
            y: win(0.0, 10.0),
        },
    )));
    let first = PlotInput::Resize {
        width: 400.0,
        height: 300.0,
        scale: SCALE,
    };
    assert!(rt.state.log.contains(&first), "{:?}", rt.state.log);
    assert_eq!(rt.state.plot.scene().size(), (400.0, 300.0));
    rt.update(|app, _| app.size = (300.0, 200.0));
    settle(&mut rt);
    let next = PlotInput::Resize {
        width: 300.0,
        height: 200.0,
        scale: SCALE,
    };
    assert_eq!(rt.state.log.last(), Some(&next));
}

#[test]
fn rtr045_hover_moves_and_leaving() {
    let mut rt = started();
    let (x, y) = window(100.0, 50.0);
    rt.pointer_move(x, y);
    settle(&mut rt);
    assert_eq!(
        inputs(&rt).last(),
        Some(&PlotInput::Hover {
            at: Some([100.0, 50.0])
        })
    );
    rt.pointer_leave();
    settle(&mut rt);
    assert_eq!(inputs(&rt).last(), Some(&PlotInput::Hover { at: None }));
}

fn press_and_drag(rt: &mut Runtime<App>) {
    let (x, y) = window(100.0, 100.0);
    rt.pointer_down(x, y);
    settle(rt);
    let (x, y) = window(160.0, 120.0);
    rt.pointer_move(x, y);
    settle(rt);
}

/// Press, drag and end inputs only.
fn gesture(rt: &Runtime<App>) -> Vec<PlotInput> {
    let all = inputs(rt).into_iter();
    all.filter(|i| !matches!(i, PlotInput::Hover { at: None }))
        .collect()
}

#[test]
fn rtr045_press_drag_and_release() {
    let mut rt = started();
    press_and_drag(&mut rt);
    let (x, y) = window(170.0, 120.0);
    rt.pointer_up(x, y);
    settle(&mut rt);
    let got = gesture(&rt);
    assert_eq!(
        got.first(),
        Some(&PlotInput::Press { at: [100.0, 100.0] }),
        "{got:?}"
    );
    assert!(
        got.contains(&PlotInput::Drag { at: [160.0, 120.0] }),
        "{got:?}"
    );
    assert_eq!(
        got.last(),
        Some(&PlotInput::Release { at: [170.0, 120.0] }),
        "{got:?}"
    );
    assert!(
        got[1..got.len() - 1]
            .iter()
            // The button is up again at the point of release, so a hover there is allowed.
            .all(|i| matches!(i, PlotInput::Drag { .. })
                || *i
                    == PlotInput::Hover {
                        at: Some([170.0, 120.0])
                    }),
        "no hover while a button is held: {got:?}"
    );
}

#[test]
fn rtr045_escape_and_a_cancelled_pointer_send_cancel() {
    let escape = |rt: &mut Runtime<App>| {
        rt.key(KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        });
    };
    let cancel = |rt: &mut Runtime<App>| rt.cancel_pointer();
    for end in [escape, cancel as fn(&mut Runtime<App>)] {
        let mut rt = started();
        press_and_drag(&mut rt);
        end(&mut rt);
        settle(&mut rt);
        let got = gesture(&rt);
        assert_eq!(got.last(), Some(&PlotInput::Cancel), "{got:?}");
        assert!(
            !got.iter().any(|i| matches!(i, PlotInput::Release { .. })),
            "{got:?}"
        );
    }
}

#[test]
fn rtr045_wheel_passes_position_and_deltas_and_scrolls_nothing_else() {
    let mut app = App::new(linear());
    app.scrolling = true;
    let mut rt = runtime(app);
    let mut event = WheelEvent::default();
    (event.x, event.y) = window(100.0, 100.0);
    (event.dx, event.dy) = (12.0, -30.0);
    rt.wheel_event(event);
    settle(&mut rt);
    let wheel = PlotInput::Wheel {
        at: [100.0, 100.0],
        dx: 12.0,
        dy: -30.0,
    };
    assert!(inputs(&rt).contains(&wheel), "{:?}", rt.state.log);
    let offset = rt.scroll_offset_f64("scroller").expect("scroller");
    assert_eq!(offset, (0.0, 0.0));
}

// --- RTR-046: tick labels ---

/// Text and rectangle of the labels `plot/<axis>-tick-<i>`, by `i`.
fn labels(rt: &Runtime<App>, axis: char) -> Vec<(usize, String, [f32; 4])> {
    let prefix = format!("plot/{axis}-tick-");
    let mut found: Vec<_> = rt
        .elements()
        .into_iter()
        .filter_map(|e| {
            let i = e.key.as_deref()?.strip_prefix(&prefix)?.parse().ok()?;
            Some((i, e.text.clone().unwrap_or_default(), e.rect))
        })
        .collect();
    found.sort_by_key(|l| l.0);
    found
}

fn texts(rt: &Runtime<App>, axis: char) -> Vec<String> {
    labels(rt, axis).into_iter().map(|l| l.1).collect()
}

#[test]
fn rtr046_linear_labels_have_the_decimals_of_the_step() {
    // Ticks away from the edges, so that no label can be moved or dropped there.
    let show =
        |x: (f64, f64), y: (f64, f64)| runtime(App::new(state(Axis::Linear, Axis::Linear, x, y)));
    let rt = show((-1.0, 9.0), (-0.5, 9.5));
    assert_eq!(texts(&rt, 'x'), ["0", "2", "4", "6", "8"]);
    assert_eq!(texts(&rt, 'y'), ["0", "2", "4", "6", "8"]);
    let rt = show((-0.05, 0.95), (-30.0, 70.0));
    assert_eq!(texts(&rt, 'x'), ["0.0", "0.2", "0.4", "0.6", "0.8"]);
    assert_eq!(texts(&rt, 'y'), ["\u{2212}20", "0", "20", "40", "60"]);
    let rt = show((-1e5, 9e5), (0.5, 10.5));
    assert_eq!(
        texts(&rt, 'x'),
        ["0", "200,000", "400,000", "600,000", "800,000"],
        "groups (PLE-008)"
    );
}

#[test]
fn rtr046_time_labels_depend_on_the_step() {
    let show = |from: i64, to: i64| {
        let x = (from as f64, to as f64);
        runtime(App::new(state(Axis::Time, Axis::Linear, x, (0.0, 10.0))))
    };
    let rt = show(T0 - DAY / 2, T0 + 7 * DAY / 2);
    assert_eq!(
        texts(&rt, 'x'),
        ["1 Mar 2026", "2 Mar", "3 Mar", "4 Mar"],
        "the year once (PLE-007)"
    );
    // The year comes back where it changes, also at the start of months.
    let rt = show(T0 - 62 * DAY, T0 - 57 * DAY);
    assert_eq!(
        texts(&rt, 'x'),
        [
            "29 Dec 2025",
            "30 Dec",
            "31 Dec",
            "1 Jan 2026",
            "2 Jan",
            "3 Jan"
        ]
    );
    let rt = show(T0 - 130 * DAY, T0 + 40 * DAY);
    let found = texts(&rt, 'x');
    assert_eq!(found[0], "Nov 2025", "{found:?}");
    assert!(found.contains(&"Jan 2026".to_owned()), "{found:?}");
    assert!(found.contains(&"Mar".to_owned()), "{found:?}");
    let noon = T0 + 12 * HOUR;
    let rt = show(noon + HOUR / 4, noon + HOUR / 4 + 5 * HOUR / 2);
    assert_eq!(
        texts(&rt, 'x'),
        ["1 Mar 12:30", "13:00", "13:30", "14:00", "14:30"]
    );
    let rt = show(noon + 2_000, noon + 62_000);
    assert_eq!(
        texts(&rt, 'x'),
        [
            "12:00:10", "12:00:20", "12:00:30", "12:00:40", "12:00:50", "12:01:00"
        ]
    );
    // The year 10000 has no text.
    let rt = show(
        253_402_300_800_000 + DAY / 2,
        253_402_300_800_000 + 9 * DAY / 2,
    );
    assert!(labels(&rt, 'x').is_empty(), "{:?}", labels(&rt, 'x'));
}

#[test]
fn rtr046_band_labels_are_the_band_index() {
    let rt = runtime(App::new(state(
        Axis::Linear,
        Axis::Band,
        (0.0, 10.0),
        (0.0, 5.0),
    )));
    assert_eq!(texts(&rt, 'y'), ["0", "1", "2", "3", "4"]);
}

#[test]
fn rtr046_labels_sit_at_their_tick_in_small_muted_text() {
    let mut rt = runtime(App::new(state(
        Axis::Linear,
        Axis::Linear,
        (-1.0, 9.0),
        (-0.5, 9.5),
    )));
    let x_ticks = rt.state.plot.scene().x_ticks().to_vec();
    let y_ticks = rt.state.plot.scene().y_ticks().to_vec();
    for (i, _, rect) in labels(&rt, 'x') {
        let centre = rect[0] + rect[2] / 2.0;
        assert!(
            (centre - AT[0] - x_ticks[i].0).abs() <= 1.0,
            "x {i}: {rect:?}"
        );
        let gap = AT[1] + SIZE.1 - (rect[1] + rect[3]);
        assert!(
            (-0.5..=8.0).contains(&gap),
            "x {i} at the bottom edge: {rect:?}"
        );
    }
    for (i, _, rect) in labels(&rt, 'y') {
        let centre = rect[1] + rect[3] / 2.0;
        assert!(
            (centre - AT[1] - y_ticks[i].0).abs() <= 1.0,
            "y {i}: {rect:?}"
        );
        assert!(
            (-0.5..=8.0).contains(&(rect[0] - AT[0])),
            "y {i} at the left edge: {rect:?}"
        );
    }
    let kit = Kit::neutral(false);
    rt.invalidate();
    let frame = rt.frame_snapshot(1.0 / 60.0);
    let run = frame
        .snapshot
        .commands
        .iter()
        .find_map(|c| match c {
            PaintCommand::Text(run) if run.key.as_deref() == Some("plot/x-tick-1") => Some(run),
            _ => None,
        })
        .expect("label text");
    assert_eq!(run.color, kit.c.text_muted);
    let text = kit.ext::<Design>().text;
    assert_eq!(run.style.size, text.caption.size);
}

#[test]
fn rtr046_tick_format_gets_value_step_and_axis_and_empty_text_is_left_out() {
    let mut app = App::new(state(Axis::Linear, Axis::Linear, (-1.0, 9.0), (-0.5, 9.5)));
    app.format = Some(|value, step, axis| match (axis, value) {
        (Axis::Linear, 4.0) => String::new(),
        (axis, v) => format!("{v}|{step}|{}", matches!(axis, Axis::Linear)),
    });
    let rt = runtime(app);
    let expected = ["0|2|true", "2|2|true", "6|2|true", "8|2|true"];
    assert_eq!(texts(&rt, 'x'), expected);
    assert_eq!(texts(&rt, 'y'), expected);
    let indices: Vec<usize> = labels(&rt, 'x').iter().map(|l| l.0).collect();
    assert_eq!(indices, [0, 1, 3, 4], "i is the position in x_ticks");
}

#[test]
fn rtr046_overlapping_labels_are_left_out_in_tick_order() {
    let mut app = App::new(state(Axis::Linear, Axis::Linear, (-1.0, 9.0), (-0.5, 9.5)));
    app.format = Some(|_, _, _| "MMMMMMMMMMMM".to_owned());
    let rt = runtime(app);
    // The ticks are 80 points apart, the labels are wider than that.
    let shown = labels(&rt, 'x');
    assert!(shown.len() >= 2 && shown.len() < 5, "{shown:?}");
    assert_eq!(shown[0].0, 0, "the first is kept: {shown:?}");
    for pair in shown.windows(2) {
        let (a, b) = (pair[0].2, pair[1].2);
        assert!(
            b[0] - (a[0] + a[2]) >= 3.5,
            "closer than 4 points: {shown:?}"
        );
    }
}

// --- RTR-047: accessibility ---

fn walk<'a>(node: &'a Value, out: &mut Vec<&'a Value>) {
    out.push(node);
    if let Some(children) = node.as_object() {
        for (_, value) in children {
            walk(value, out);
        }
    }
    if let Some(list) = node.as_array() {
        for value in list {
            walk(value, out);
        }
    }
}

#[test]
fn rtr047_one_image_node_with_the_name_and_nothing_inside() {
    let mut plot = state(Axis::Linear, Axis::Linear, (-1.0, 9.0), (-0.5, 9.5));
    bar(&mut plot, "b", 5.0, 5.0);
    let rt = runtime(App::new(plot));
    assert!(!texts(&rt, 'x').is_empty());
    let tree = rt.accessibility_json();
    let mut nodes = Vec::new();
    walk(&tree, &mut nodes);
    let images: Vec<_> = nodes.iter().filter(|n| n["role"] == "image").collect();
    assert_eq!(images.len(), 1, "{tree:?}");
    assert_eq!(images[0]["name"], "Trial");
    assert!(
        images[0]["children"].as_array().is_none_or(<[_]>::is_empty),
        "{tree:?}"
    );
    for label in ["0", "2", "4", "6", "8"] {
        assert!(
            !nodes
                .iter()
                .any(|n| n["name"] == label || n["value"] == label),
            "label {label} in the tree: {tree:?}"
        );
    }
    let canvases = nodes.iter().filter(|n| n["role"] == "canvas").count();
    assert_eq!(canvases, 0);
}
