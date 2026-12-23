//! Headless tests of `PlotSurface` (journey J4) and of its labels.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use rune::{Cx, El, Env, Key, KeyEvent, Runtime, Shape, WheelEvent, canvas, col, memo};
use rune_kit::Kit;

use super::PlotSurface;
use super::labels::{Edge, Label, default_text, place};
use super::paint::Paints;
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
    let mut surface =
        PlotSurface::new("plot", "Trial", &app.plot).on_input(|app: &mut App, input, _| {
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
        let expected = [
            (PaintRole::Background, kit.c.bg_base),
            (PaintRole::Grid, kit.c.border_muted),
            (PaintRole::Axis, kit.c.border_strong),
            (PaintRole::Series(0), kit.c.text_accent),
            (PaintRole::Series(1), kit.c.info.icon),
            (PaintRole::Series(2), kit.c.success.icon),
            (PaintRole::Series(3), kit.c.warning.icon),
            (PaintRole::Series(4), kit.c.danger.icon),
            (PaintRole::Series(5), kit.c.text_accent),
            (PaintRole::Gain, kit.c.success.icon),
            (PaintRole::Loss, kit.c.danger.icon),
            (PaintRole::Task, kit.c.bg_accent),
            (PaintRole::Crosshair, kit.c.text_muted),
            (PaintRole::Hover, kit.c.text_base),
            (PaintRole::Preview, kit.c.border_focus),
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
    assert!(rt.find("plot/x-tick-2").is_some());
    rt.update(|s, _| s.format = true);
    settle(&mut rt);
    assert!(rt.find("plot/x-tick-1").is_some());
    assert!(rt.find("plot/x-tick-2").is_none());
}

#[test]
fn default_texts() {
    let day = 86_400_000.0;
    let march = 1_772_323_200_000.0;
    let text = |v, step| default_text(v, step, Axis::Time);
    assert_eq!(text(march, day), "2026-03-01");
    assert_eq!(text(march + 45_000_000.0, 1_800_000.0), "12:30");
    assert_eq!(text(march + 45_005_000.0, 5000.0), "12:30:05");
    assert_eq!(text(-1000.0, 1000.0), "23:59:59");
    assert_eq!(text(1e18, day), "");
    assert_eq!(text(-70_000_000_000_000.0, day), "");
    assert_eq!(default_text(30.0, 10.0, Axis::Linear), "30");
    assert_eq!(default_text(0.5, 0.5, Axis::Linear), "0.5");
    assert_eq!(default_text(0.02, 0.02, Axis::Linear), "0.02");
    assert_eq!(default_text(1500.0, 500.0, Axis::Linear), "1500");
    assert_eq!(default_text(3.5, 1.0, Axis::Band), "3");
}

#[test]
fn overlapping_and_empty_labels_are_left_out() {
    let ticks = |positions: &'static [f32]| positions.iter().map(|&p| (p, f64::from(p)));
    let text = |_: f64| "label".to_string();
    let measure = |_: &str| (30.0, 10.0);
    let kept = |labels: Vec<Label>| labels.into_iter().map(|l| l.tick).collect::<Vec<_>>();
    let bottom = Edge::Bottom {
        width: 200.0,
        height: 100.0,
    };
    let left = Edge::Left {
        line: 10.0,
        height: 120.0,
    };
    // 34 points apart leaves exactly 4 between the labels.
    let x = place(
        ticks(&[15.0, 48.0, 49.0, 75.0, 83.0]),
        text,
        bottom,
        measure,
    );
    assert_eq!(x[0].at, [0.0, 90.0]);
    assert_eq!(kept(x), [0, 2, 4]);
    // Falling positions, as on a y axis.
    let y = place(ticks(&[110.0, 100.0, 96.0, 10.0]), text, left, measure);
    assert_eq!(y[1].at, [0.0, 91.0]);
    assert_eq!(kept(y), [0, 2, 3]);
    let odd = |v: f64| if v > 50.0 { "a".into() } else { String::new() };
    assert_eq!(kept(place(ticks(&[50.0, 51.0]), odd, left, measure)), [1]);
}

/// A label stands inside the plot (`tick_label`): one that reaches over an end would be cut off.
#[test]
fn labels_that_reach_over_the_end_are_left_out() {
    let ticks = |positions: &'static [f32]| positions.iter().map(|&p| (p, f64::from(p)));
    let text = |_: f64| "label".to_string();
    let measure = |_: &str| (30.0, 10.0);
    let kept = |labels: Vec<Label>| labels.into_iter().map(|l| l.tick).collect::<Vec<_>>();
    let bottom = Edge::Bottom {
        width: 100.0,
        height: 50.0,
    };
    // The first label that fits is not pushed out by one that is left out before it.
    let x = ticks(&[14.0, 15.0, 85.0, 86.0]);
    assert_eq!(kept(place(x, text, bottom, measure)), [1, 2]);
    let left = Edge::Left {
        line: 10.0,
        height: 50.0,
    };
    let y = ticks(&[46.0, 45.0, 5.0, 4.0]);
    assert_eq!(kept(place(y, text, left, measure)), [1, 2]);
}

/// Skipping ticks before their text is made keeps the labels that asking for all would keep.
#[test]
fn skipping_keeps_the_same_labels() {
    for spacing in [0.3, 1.0, 3.7, 9.0, 40.0] {
        for direction in [1.0_f32, -1.0] {
            // Far from both ends, which this test is not about.
            let positions = (0..300).map(|i| 20_000.0 + direction * spacing * i as f32);
            let width = |s: &str| (s.len() as f32 * 7.0, 11.0);
            let text = |v: f64| "x".repeat(1 + v as usize % 5);
            for left in [false, true] {
                let (edge, length): (_, fn(usize) -> f32) = if left {
                    let edge = Edge::Left {
                        line: 11.0,
                        height: 40_000.0,
                    };
                    (edge, |_| 11.0)
                } else {
                    let width = |i: usize| (1 + i % 5) as f32 * 7.0;
                    let edge = Edge::Bottom {
                        width: 40_000.0,
                        height: 0.0,
                    };
                    (edge, width)
                };
                let ticks = positions.clone().zip((0..300).map(f64::from));
                let kept = place(ticks, text, edge, width);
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
