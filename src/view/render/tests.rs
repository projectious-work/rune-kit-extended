//! Headless tests of `PlotSurface` (journey J4) and of its labels.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use rune::{Cx, El, Env, Key, KeyEvent, Runtime, Shape, WheelEvent, canvas, col, memo};
use rune_kit::Kit;

use super::labels::{Edge, Label, Numbers, place};
use super::paint::Paints;
use super::{LabelPlace, PlotSurface};
use crate::model::base::Id;
use crate::model::plot::{Axis, Layer, PaintRole, PlotInput, PlotState, Sample, Viewport, Window};

struct App {
    plot: PlotState,
    inputs: Vec<PlotInput>,
    dark: bool,
    size: (f32, f32),
    format: bool,
}

/// The surface sits 50 points from the window's top-left corner.
fn view(app: &App, _: &mut Cx<App>) -> El {
    // The trial's labels lie inside the plot, and its positions are those of the whole surface.
    let mut surface = PlotSurface::new("plot", "Trial", &app.plot)
        .labels(LabelPlace::Inside)
        .on_input(|app: &mut App, input, _| {
            app.inputs.push(input);
            app.plot.apply(input);
        });
    if app.format {
        surface = surface.tick_format(|value, _, _| format!("a long label for {value}"));
    }
    let frame = col()
        .size(app.size.0, app.size.1)
        .child(surface.build(&Kit::neutral(app.dark)));
    col().padding(50.0).child(frame)
}

fn linear_plot(y: f64) -> Option<PlotState> {
    let window = Window::new(0.0, 100.0).ok()?;
    let viewport = Viewport {
        x: window,
        y: window,
    };
    let mut plot = PlotState::new(Axis::Linear, Axis::Linear, viewport);
    let samples: Arc<[Sample]> = [(20.0, y), (80.0, 80.0)]
        .into_iter()
        .map(|(x, y)| Sample { x, y: Some(y) })
        .collect();
    let layer = Layer::line(Id::new("a"), samples).ok()?;
    plot.add_layer(layer).ok()?;
    Some(plot)
}

fn run(plot: PlotState) -> Runtime<App> {
    let app = App {
        plot,
        inputs: Vec::new(),
        dark: false,
        size: (400.0, 200.0),
        format: false,
    };
    let mut rt = Runtime::new(app, view, (600.0, 400.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn start() -> Runtime<App> {
    run(linear_plot(20.0).unwrap())
}

/// The first frame lays out and reports the size; the next ones draw with it.
fn settle(rt: &mut Runtime<App>) {
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
}

fn taken(rt: &mut Runtime<App>) -> Vec<PlotInput> {
    std::mem::take(&mut rt.state.inputs)
}

#[test]
fn the_surface_learns_its_size_and_has_its_elements() {
    let rt = start();
    assert_eq!(rt.state.plot.scene().size(), (400.0, 200.0));
    assert!(rt.state.inputs.contains(&PlotInput::Resize {
        width: 400.0,
        height: 200.0,
        scale: 1.0
    }));
    for key in [
        "plot",
        "plot/base",
        "plot/overlay",
        "plot/x-tick-1",
        "plot/y-tick-1",
    ] {
        assert!(rt.find(key).is_some(), "{key}");
    }
    assert_eq!(rt.find("plot"), Some((250.0, 150.0)));
}

#[test]
fn pointer_wheel_drag_and_size_reach_the_handler() {
    let mut rt = start();
    taken(&mut rt);

    rt.pointer_move(150.0, 90.0);
    rt.frame(0.0);
    assert_eq!(
        taken(&mut rt),
        [PlotInput::Hover {
            at: Some([100.0, 40.0])
        }]
    );
    rt.pointer_leave();
    rt.frame(0.0);
    assert_eq!(taken(&mut rt), [PlotInput::Hover { at: None }]);

    rt.wheel_event(WheelEvent::new(3.0, 7.0).at(150.0, 90.0));
    rt.frame(0.0);
    assert!(taken(&mut rt).contains(&PlotInput::Wheel {
        at: [100.0, 40.0],
        dx: 3.0,
        dy: 7.0
    }));

    rt.pointer_move(150.0, 90.0);
    taken(&mut rt);
    rt.pointer_down(150.0, 90.0);
    rt.pointer_move(170.0, 95.0);
    rt.pointer_up(170.0, 95.0);
    rt.frame(0.0);
    let inputs = taken(&mut rt);
    let gesture: Vec<PlotInput> = inputs
        .into_iter()
        .filter(|i| !matches!(i, PlotInput::Hover { .. } | PlotInput::Resize { .. }))
        .collect();
    assert_eq!(
        gesture,
        [
            PlotInput::Press { at: [100.0, 40.0] },
            PlotInput::Drag { at: [120.0, 45.0] },
            PlotInput::Release { at: [120.0, 45.0] },
        ]
    );

    for cancel in [
        |rt: &mut Runtime<App>| rt.key(KeyEvent::from(Key::Escape)),
        |rt: &mut Runtime<App>| rt.cancel_pointer(),
    ] {
        rt.pointer_down(150.0, 90.0);
        rt.pointer_move(170.0, 95.0);
        taken(&mut rt);
        cancel(&mut rt);
        rt.frame(0.0);
        let inputs = taken(&mut rt);
        assert!(inputs.contains(&PlotInput::Cancel), "{inputs:?}");
        assert!(
            !inputs
                .iter()
                .any(|i| matches!(i, PlotInput::Release { .. })),
            "{inputs:?}"
        );
        rt.pointer_up(170.0, 95.0);
        rt.frame(0.0);
    }

    taken(&mut rt);
    rt.update(|s, _| s.size = (300.0, 100.0));
    settle(&mut rt);
    assert!(taken(&mut rt).contains(&PlotInput::Resize {
        width: 300.0,
        height: 100.0,
        scale: 1.0
    }));
    assert_eq!(rt.state.plot.scene().size(), (300.0, 100.0));
}

/// Misses of the frame after a change, and then of the one after that.
fn misses_after(rt: &mut Runtime<App>, change: impl FnOnce(&mut Runtime<App>)) -> u64 {
    settle(rt);
    change(rt);
    rt.frame(1.0 / 60.0);
    rt.frame_cache_counts().memo_misses as u64
}

#[test]
fn the_base_is_cached_until_the_scene_or_the_colors_differ() {
    let mut rt = start();
    assert_eq!(misses_after(&mut rt, |_| {}), 0);
    assert_eq!(misses_after(&mut rt, |rt| rt.pointer_move(150.0, 90.0)), 0);
    assert!(!rt.state.plot.overlay().is_empty());
    let zoomed = misses_after(&mut rt, |rt| {
        rt.wheel_event(WheelEvent::new(0.0, 100.0).at(150.0, 90.0));
    });
    assert!(zoomed > 0);
    assert!(misses_after(&mut rt, |rt| rt.update(|s, _| s.dark = true)) > 0);
    let other = misses_after(&mut rt, |rt| {
        let mut plot = linear_plot(50.0).unwrap();
        plot.apply(PlotInput::Resize {
            width: 400.0,
            height: 200.0,
            scale: 1.0,
        });
        rt.update(|s, _| s.plot = plot);
    });
    assert!(other > 0);
}

fn swatch(dark: &bool, _: &mut Cx<bool>) -> El {
    let kit = Kit::neutral(*dark);
    let paints = Paints::of(&kit);
    let shape = [
        PaintRole::Background,
        PaintRole::Grid,
        PaintRole::Axis,
        PaintRole::Series(0),
        PaintRole::Series(5),
        PaintRole::Series(1),
    ]
    .into_iter()
    .fold(Shape::new(), |s, role| {
        s.rect([0.0, 0.0, 10.0, 10.0], paints.color(role))
    });
    memo("swatch", *dark, move || canvas(shape).size(10.0, 10.0))
}

fn fills<S>(rt: &Runtime<S>) -> Vec<[u32; 4]> {
    rt.instances()
        .iter()
        .map(|i| i.fill.map(f32::to_bits))
        .collect()
}

#[test]
fn roles_take_the_colors_of_the_kit_and_stay_inside_the_element() {
    for dark in [false, true] {
        let kit = Kit::neutral(dark);
        let paints = Paints::of(&kit);
        let c = &kit.c;
        let series = kit.ext::<crate::view::tokens::ChartTokens>().series;
        let expected = [
            (PaintRole::Background, c.bg_base),
            (
                PaintRole::Grid,
                c.border_muted.alpha(c.border_muted.a * 0.5),
            ),
            (PaintRole::Axis, c.text_muted),
            (PaintRole::Series(0), c.text_accent),
            (PaintRole::Series(1), series[1]),
            (PaintRole::Series(2), series[2]),
            (PaintRole::Series(3), series[3]),
            (PaintRole::Series(4), series[4]),
            (PaintRole::Series(5), c.text_accent),
            (
                PaintRole::Area(0),
                c.text_accent.alpha(c.text_accent.a * 0.2),
            ),
            (PaintRole::Gain, c.success.icon),
            (PaintRole::Loss, c.danger.icon),
            (PaintRole::Task, c.bg_accent),
            (PaintRole::Crosshair, c.icon_muted),
            (PaintRole::Hover, c.border_focus),
            (
                PaintRole::Selection,
                c.border_focus.alpha(c.border_focus.a * 0.2),
            ),
            (PaintRole::Annotation, c.warning.icon),
            (PaintRole::Preview, c.border_focus),
        ];
        for (role, color) in expected {
            assert_eq!(paints.color(role), color, "{role:?}");
        }

        // What a rectangle of each color looks like to the renderer, against the surface.
        let mut reference = Runtime::new(dark, swatch, (100.0, 100.0), Env::new(dark, 1.0));
        reference.frame(0.0);
        let mut rt = start();
        rt.update(|s, _| s.dark = dark);
        rt.pointer_move(150.0, 90.0);
        settle(&mut rt);
        let drawn = fills(&rt);
        for color in fills(&reference).iter().take(4) {
            assert!(drawn.contains(color), "{color:?}");
        }
        // Every instance is clipped to the surface at (50, 50), 400 x 200.
        assert!(rt.instances().len() > 10);
        for i in rt.instances() {
            let [x, y, w, h] = i.rect;
            let [left, top, right, bottom] = i.clip;
            let seen = [
                x.max(left),
                y.max(top),
                (x + w).min(right),
                (y + h).min(bottom),
            ];
            let visible = seen[2] > seen[0] && seen[3] > seen[1] && i.fill[3] > 0.0;
            if visible {
                assert!(
                    seen[0] >= 49.0 && seen[1] >= 49.0 && seen[2] <= 451.0 && seen[3] <= 251.0,
                    "{seen:?}"
                );
            }
        }
    }
}

#[test]
fn accessibility_has_one_image_with_the_name() {
    let rt = start();
    let json = rt.accessibility_json().to_string();
    assert_eq!(json.matches("\"image\"").count(), 1, "{json}");
    assert!(json.contains("Trial"), "{json}");
    assert!(!json.contains("plot/"), "{json}");
}

#[test]
fn tick_format_replaces_the_default_labels() {
    let mut rt = start();
    // Every other default label would fit, so a long text leaves fewer of them.
    assert!(rt.find("plot/x-tick-1").is_some());
    rt.update(|s, _| s.format = true);
    settle(&mut rt);
    assert!(rt.find("plot/x-tick-0").is_some());
    assert!(rt.find("plot/x-tick-1").is_none());
}

#[test]
fn default_texts() {
    let day = 86_400_000.0;
    let march = 1_772_323_200_000.0;
    let numbers = Numbers::of(&Kit::neutral(false));
    let text = |v, step| numbers.axis(v, step, Axis::Time, None);
    assert_eq!(text(march, day), "1 Mar 2026");
    // The year stands at the first label and where it changes.
    let after = |before, v, step| numbers.axis(v, step, Axis::Time, Some(before));
    let april = march + 31.0 * day;
    assert_eq!(after(march, april, day), "1 Apr");
    assert_eq!(after(march - 60.0 * day, march, day), "1 Mar 2026");
    assert_eq!(text(march, 30.0 * day), "Mar 2026");
    assert_eq!(after(march, april, 30.0 * day), "Apr");
    assert_eq!(text(march, 365.0 * day), "2026");
    assert_eq!(text(march + 45_000_000.0, 1_800_000.0), "1 Mar 12:30");
    assert_eq!(text(march + 45_005_000.0, 5000.0), "12:30:05");
    assert_eq!(text(-1000.0, 1000.0), "23:59:59");
    assert_eq!(text(1e18, day), "");
    assert_eq!(text(-70_000_000_000_000.0, day), "");
    let default_text = |v, step, axis| numbers.axis(v, step, axis, None);
    assert_eq!(default_text(30.0, 10.0, Axis::Linear), "30");
    assert_eq!(default_text(0.5, 0.5, Axis::Linear), "0.5");
    assert_eq!(default_text(0.02, 0.02, Axis::Linear), "0.02");
    assert_eq!(default_text(1500.0, 500.0, Axis::Linear), "1,500");
    // What can be a year stays as it is.
    let place = |v, step| numbers.places().axis(v, step, Axis::Linear, None);
    assert_eq!(place(2026.0, 1.0), "2026");
    assert_eq!(place(20_000.0, 5000.0), "20,000");
    assert_eq!(default_text(3.5, 1.0, Axis::Band), "3");
    assert_eq!(default_text(300_000.0, 100_000.0, Axis::Linear), "300,000");
}

#[test]
fn overlapping_and_empty_labels_are_left_out() {
    let ticks = |positions: &'static [f32]| positions.iter().map(|&p| (p, f64::from(p)));
    let text = |_: f64, _: Option<f64>| "label".to_string();
    let measure = |_: &str| (30.0, 10.0);
    let kept = |labels: Vec<Label>| labels.into_iter().map(|l| l.tick).collect::<Vec<_>>();
    let bottom = Edge::Bottom {
        height: 100.0,
        within: [-15.0, 70.0],
        slack: 4.0,
    };
    // 34 points apart leaves exactly 4 between the labels.
    let x = place(
        ticks(&[0.0, 33.0, 34.0, 60.0, 68.0]),
        text,
        bottom,
        measure,
        4.0,
    );
    assert_eq!(x[0].at, [-15.0, 90.0]);
    assert_eq!(kept(x), [0, 2]);
    // The last one ends 13 points too far; one that ends 3 points too far is moved by them.
    let x = place(ticks(&[0.0, 58.0]), text, bottom, measure, 4.0);
    assert_eq!(x[1].at, [40.0, 90.0]);
    // Falling positions, as on a y axis.
    let y = place(
        ticks(&[100.0, 90.0, 86.0, 0.0]),
        text,
        Edge::Left { line: 10.0 },
        measure,
        4.0,
    );
    assert_eq!(y[1].at, [0.0, 81.0]);
    assert_eq!(kept(y), [0, 2, 3]);
    let odd = |v: f64, _: Option<f64>| if v > 0.0 { "a".into() } else { String::new() };
    assert_eq!(
        kept(place(
            ticks(&[0.0, 1.0]),
            odd,
            Edge::Left { line: 10.0 },
            measure,
            4.0
        )),
        [1]
    );
}

/// Skipping ticks before their text is made keeps the labels that asking for all would keep.
#[test]
fn skipping_keeps_the_same_labels() {
    for spacing in [0.3, 1.0, 3.7, 9.0, 40.0] {
        for direction in [1.0_f32, -1.0] {
            let positions = (0..300).map(|i| direction * spacing * i as f32);
            let width = |s: &str| (s.len() as f32 * 7.0, 11.0);
            let text = |v: f64, _: Option<f64>| "x".repeat(1 + v as usize % 5);
            for left in [false, true] {
                let (edge, length): (_, fn(usize) -> f32) = if left {
                    (Edge::Left { line: 11.0 }, |_| 11.0)
                } else {
                    let width = |i: usize| (1 + i % 5) as f32 * 7.0;
                    (
                        Edge::Bottom {
                            height: 0.0,
                            within: [f32::NEG_INFINITY, f32::INFINITY],
                            slack: 0.0,
                        },
                        width,
                    )
                };
                let ticks = positions.clone().zip((0..300).map(f64::from));
                let kept = place(ticks, text, edge, width, 4.0);
                let mut last: Option<(f32, f32)> = None;
                let expected: Vec<usize> = positions
                    .clone()
                    .enumerate()
                    .filter(|&(i, p)| {
                        let half = length(i) / 2.0;
                        let fits =
                            last.is_none_or(|(a, b)| (p - half - b).max(a - p - half) >= 4.0);
                        if fits {
                            last = Some((p - half, p + half));
                        }
                        fits
                    })
                    .map(|(i, _)| i)
                    .collect();
                assert_eq!(kept.iter().map(|l| l.tick).collect::<Vec<_>>(), expected);
            }
        }
    }
}

/// The labels a plot of `rows` bands keeps, and how many texts were asked for to find them.
fn band_labels(rows: f64) -> usize {
    let viewport = Viewport {
        x: Window::new(0.0, 100.0).unwrap(),
        y: Window::new(0.0, rows).unwrap(),
    };
    let mut plot = PlotState::new(Axis::Linear, Axis::Band, viewport);
    plot.apply(PlotInput::Resize {
        width: 400.0,
        height: 200.0,
        scale: 1.0,
    });
    let asked = Rc::new(Cell::new(0));
    let counter = Rc::clone(&asked);
    let _element = PlotSurface::new("plot", "Rows", &plot)
        .tick_format(move |value, _, _| {
            counter.set(counter.get() + 1);
            format!("{value}")
        })
        .build(&Kit::neutral(false));
    asked.get()
}

#[test]
fn label_work_is_limited_by_the_pixels() {
    // Six x ticks, and at most one y label for every four points of height.
    let asked = band_labels(100_000.0);
    assert!(asked <= 6 + 52, "{asked}");
    // A plot with room for every label asks for every one.
    assert_eq!(band_labels(5.0), 6 + 5);
}

#[cfg(feature = "charts-base")]
#[test]
fn cht008_reported_numbers_keep_their_digits() {
    let numbers = Numbers::of(&Kit::neutral(false));
    let text = |v| numbers.number(v);
    assert_eq!(text(1_234_567_890_123.0), "1,234,567,890,123");
    assert_eq!(
        text(-9_007_199_254_740_992.0),
        "\u{2212}9,007,199,254,740,992"
    );
    assert_eq!(text(1_234_567.890_123_4), "1,234,567.8901234");
    assert_eq!(text(0.1), "0.1");
    assert_eq!(text(0.0), "0");
    assert_eq!(text(1e21), "1e21");
    assert_eq!(text(2.5e-9), "2.5e-9");
}

#[cfg(feature = "charts-base")]
#[test]
fn cht008_instants_show_the_milliseconds_they_have() {
    let numbers = Numbers::of(&Kit::neutral(false));
    let text = |v| numbers.instant(v).unwrap_or_default();
    assert_eq!(text(100.0), "1 Jan 1970 00:00:00.100");
    assert_eq!(text(61_007.0), "1 Jan 1970 00:01:01.007");
    assert_eq!(text(61_000.0), "1 Jan 1970 00:01:01");
    assert_eq!(text(60_000.0), "1 Jan 1970 00:01");
}

/// The model draws the plots and may not read the tokens, so it has the widths a second time.
#[cfg(feature = "charts-base")]
#[test]
fn the_widths_of_the_model_are_those_of_the_tokens() {
    use crate::model::plot::{AXIS, LINE, MARKER};
    let kit = Kit::neutral(false);
    let chart = kit.ext::<crate::view::tokens::ChartTokens>();
    assert_eq!(
        [chart.axis_width, chart.line_width, chart.marker_size],
        [AXIS, LINE, MARKER]
    );
}
