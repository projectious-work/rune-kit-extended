//! Touch in charts and plans (`touch-input@v1`) without a window, along the journeys.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "support/phone.rs"]
#[allow(dead_code)]
mod phone;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Series};
use rune_kit_extended::model::plan::{Dependency, Plan, Task};
use rune_kit_extended::model::plot::{Sample, Window};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::{
    Cx, El, Env, GesturePhase, MagnifyEvent, Runtime, ScrollSpec, TouchPhase, WheelEvent, col, el,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{ChartEvent, ChartState, ChartView};
use rune_kit_extended::view::planning::{
    GanttEvent, GanttState, GanttView, NetworkState, NetworkView, RoadmapState, RoadmapView, Zoom,
};

/// A phone held upright.
const SIZE: (f32, f32) = (390.0, 700.0);

#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Chart,
    Gantt,
    Network,
    Roadmap,
}

struct App {
    shown: Shown,
    chart: ChartState,
    gantt: GanttState,
    network: NetworkState,
    roadmap: RoadmapState,
    charted: Vec<ChartEvent>,
    planned: Vec<GanttEvent>,
}

/// The view in a page that scrolls, with much room below it.
fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(false).with_touch_controls(true);
    let shown = match app.shown {
        Shown::Chart => ChartView::new(|a: &App| &a.chart, |a: &mut App| &mut a.chart)
            .on_event(|a: &mut App, event, _| a.charted.push(event))
            .build(app, &kit),
        Shown::Gantt => GanttView::new("Plan", |a: &App| &a.gantt, |a| &mut a.gantt)
            .tree_width(120.0)
            .editable(true)
            .on_event(|a: &mut App, event, _| a.planned.push(event))
            .build(app, &kit),
        Shown::Network => {
            NetworkView::new("Plan", |a: &App| &a.network, |a| &mut a.network).build(app, &kit)
        }
        Shown::Roadmap => {
            RoadmapView::new("Plan", |a: &App| &a.roadmap, |a| &mut a.roadmap).build(app, &kit)
        }
    };
    col()
        .key("page")
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .scroll(ScrollSpec::default())
        .child(col().w_full().h(500.0).child(shown))
        .child(el().h(900.0))
}

fn day(day: i64) -> Date {
    let first = Date::new(2026, 3, 1).unwrap().day_number();
    Date::from_day_number(first + day).unwrap()
}

fn plan() -> Plan {
    let tasks: Vec<Task> = (0..40)
        .map(|n| {
            let name = Id::new(format!("t{n}"));
            Task::days(name, format!("Task {n}"), day(n * 3), day(n * 3 + 5))
        })
        .collect();
    let links = (1..40).map(|n| {
        let from = Id::new(format!("t{}", (n - 1) / 3));
        Dependency::new(Id::new(format!("d{n}")), from, Id::new(format!("t{n}")))
    });
    let links = links.collect();
    Plan::new(tasks, links).unwrap()
}

fn chart() -> ChartSpec {
    let axis = |title: &str| AxisSpec::new(title, AxisKind::Linear);
    let samples = (0..=100).map(|x| Sample {
        x: f64::from(x),
        y: Some(f64::from(x % 7)),
    });
    let series = Series::new(
        Id::new("one"),
        "One",
        Mark::Line,
        samples.collect::<Vec<_>>(),
    );
    ChartSpec::new("Values", axis("Step"), axis("Value")).series(series)
}

fn run(shown: Shown) -> Runtime<App> {
    run_at(shown, 1.0)
}

fn run_at(shown: Shown, scale: f32) -> Runtime<App> {
    let zone = Zone::utc;
    let app = App {
        shown,
        chart: ChartState::new("chart", chart()).unwrap(),
        gantt: GanttState::new("gantt", plan(), zone()),
        network: NetworkState::new("network", plan(), zone()).unwrap(),
        roadmap: RoadmapState::new("roadmap", plan(), zone()),
        charted: Vec::new(),
        planned: Vec::new(),
    };
    let mut rt = Runtime::new(app, view, SIZE, Env::new(false, scale));
    phone::with_text(&mut rt);
    rt.set_touch_controls(true);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..8 {
        rt.frame(1.0 / 60.0);
    }
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0
}

fn area(rt: &Runtime<App>) -> [f32; 4] {
    rect(rt, "chart/surface/area")
}

fn window(rt: &Runtime<App>) -> Window {
    rt.state.chart.plot().viewport().x
}

/// The value of the chart at a place in the window.
fn value_at(rt: &Runtime<App>, x: f32) -> f64 {
    let [left, _, width, _] = area(rt);
    let shown = window(rt);
    shown.start() + f64::from((x - left) / width) * (shown.end() - shown.start())
}

/// One finger from `from` to `to` in small moves, which then lifts.
fn swipe(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2]) {
    rt.touch(1, TouchPhase::Started, from[0], from[1], 0.0);
    for step in 1..=10_u8 {
        let part = f32::from(step) / 10.0;
        let at = [0, 1].map(|i| from[i] + (to[i] - from[i]) * part);
        rt.touch(1, TouchPhase::Moved, at[0], at[1], 0.02 * f64::from(step));
        rt.frame(1.0 / 60.0);
    }
    // At rest before it lifts, so that nothing flies on.
    rt.touch(1, TouchPhase::Moved, to[0], to[1], 0.6);
    rt.touch(1, TouchPhase::Ended, to[0], to[1], 0.8);
    settle(rt);
}

/// Two fingers beside each other around `at`, whose distance grows from `from` to `to`.
fn pinch(rt: &mut Runtime<App>, at: [f32; 2], from: f32, to: f32) {
    let fingers = |apart: f32| [at[0] - apart / 2.0, at[0] + apart / 2.0];
    for (id, x) in [1, 2].into_iter().zip(fingers(from)) {
        rt.touch(id, TouchPhase::Started, x, at[1], 0.0);
    }
    for step in 1..=10_u8 {
        let apart = from + (to - from) * f32::from(step) / 10.0;
        for (id, x) in [1, 2].into_iter().zip(fingers(apart)) {
            rt.touch(id, TouchPhase::Moved, x, at[1], 0.02 * f64::from(step));
        }
        rt.frame(1.0 / 60.0);
    }
    for (id, x) in [1, 2].into_iter().zip(fingers(to)) {
        rt.touch(id, TouchPhase::Ended, x, at[1], 0.8);
    }
    settle(rt);
}

fn hold(rt: &mut Runtime<App>, at: [f32; 2]) {
    rt.touch(1, TouchPhase::Started, at[0], at[1], 0.0);
    for _ in 0..45 {
        rt.frame(1.0 / 60.0);
    }
}

fn tooltip(rt: &Runtime<App>) -> Vec<String> {
    let inside = rt.elements().into_iter();
    inside
        .filter(|e| e.path.contains("chart%2Ftooltip/"))
        .filter_map(|e| {
            let details = rt.element_details(&e.path)?;
            details.displayed_text().map(str::to_owned)
        })
        .collect()
}

fn page(rt: &Runtime<App>) -> f64 {
    rt.scroll_offset_f64("page").unwrap().1
}

fn middle([left, top, width, height]: [f32; 4]) -> [f32; 2] {
    [left + width / 2.0, top + height / 2.0]
}

// --- J1: a chart on a phone ---

#[test]
fn tch001_two_fingers_zoom_a_chart_and_what_is_between_them_stays() {
    let mut rt = run(Shown::Chart);
    let [x, y] = middle(area(&rt));
    let at = [x - 40.0, y];
    let (before, value) = (window(&rt), value_at(&rt, at[0]));
    pinch(&mut rt, at, 80.0, 200.0);
    let after = window(&rt);
    let ratio = (before.end() - before.start()) / (after.end() - after.start());
    assert!((1.8..2.7).contains(&ratio), "{ratio}");
    assert!((value_at(&rt, at[0]) - value).abs() < 1.5);
    assert_eq!(page(&rt), 0.0);

    pinch(&mut rt, at, 200.0, 60.0);
    let back = window(&rt);
    assert!(back.end() - back.start() > after.end() - after.start());
}

#[test]
fn tch001_a_trackpad_zooms_with_two_fingers_too() {
    let mut rt = run(Shown::Chart);
    let [x, y] = middle(area(&rt));
    let before = window(&rt);
    let event = |delta, phase| MagnifyEvent::new(delta).at(x, y).phase(phase);
    rt.magnify_event(event(0.0, GesturePhase::Began));
    assert_eq!(window(&rt), before);
    rt.magnify_event(event(1.0, GesturePhase::Moved));
    rt.magnify_event(event(0.0, GesturePhase::Ended));
    settle(&mut rt);
    let after = window(&rt);
    let ratio = (before.end() - before.start()) / (after.end() - after.start());
    assert!((ratio - 2.0).abs() < 0.01, "{ratio}");
}

#[test]
fn tch010_tch011_a_held_finger_tells_the_value_follows_and_leaves_it_there() {
    let mut rt = run(Shown::Chart);
    let [x, y] = middle(area(&rt));
    let shown = window(&rt);
    hold(&mut rt, [x, y]);
    settle(&mut rt);
    let first = tooltip(&rt);
    assert!(!first.is_empty());
    for step in 1..=8_u8 {
        let to = x + 10.0 * f32::from(step);
        rt.touch(1, TouchPhase::Moved, to, y, 0.8 + 0.02 * f64::from(step));
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    let second = tooltip(&rt);
    assert!(!second.is_empty());
    assert_ne!(second, first);
    rt.touch(1, TouchPhase::Ended, x + 80.0, y, 1.5);
    settle(&mut rt);
    assert_eq!(tooltip(&rt), second, "it stays to be read");
    assert_eq!(window(&rt), shown, "and moves nothing");
    assert_eq!(page(&rt), 0.0);
}

#[test]
fn tch010_the_picture_of_a_held_finger() {
    let mut rt = run_at(Shown::Chart, 2.0);
    let at = middle(area(&rt));
    hold(&mut rt, at);
    settle(&mut rt);
    assert!(!tooltip(&rt).is_empty());
    phone::save(&mut rt, SIZE, "touch-input", "hold");
}

#[test]
fn tch020_a_finger_up_scrolls_the_page_and_one_aside_the_chart() {
    let mut rt = run(Shown::Chart);
    let at = middle(area(&rt));
    pinch(&mut rt, at, 60.0, 240.0);
    let zoomed = window(&rt);
    swipe(&mut rt, at, [at[0], at[1] - 120.0]);
    assert!(page(&rt) > 60.0, "{}", page(&rt));
    assert_eq!(window(&rt), zoomed);

    let mut rt = run(Shown::Chart);
    pinch(&mut rt, at, 60.0, 240.0);
    let zoomed = window(&rt);
    swipe(&mut rt, at, [at[0] - 80.0, at[1]]);
    assert!(window(&rt).start() > zoomed.start());
    assert_eq!(page(&rt), 0.0);
}

#[test]
fn tch002_two_fingers_move_the_chart_without_the_focus() {
    let mut rt = run(Shown::Chart);
    let at = middle(area(&rt));
    pinch(&mut rt, at, 60.0, 240.0);
    let zoomed = window(&rt);
    rt.wheel_event(WheelEvent::new(-60.0, -40.0).at(at[0], at[1]).touch(true));
    settle(&mut rt);
    let moved = window(&rt);
    assert!((moved.start() - zoomed.start()).abs() > 1.0);
    let widths = [zoomed, moved].map(|w| w.end() - w.start());
    assert!((widths[0] - widths[1]).abs() < 1e-6, "it does not zoom");
    assert_eq!(page(&rt), 0.0);
}

// --- J2: a plan on a phone ---

fn plan_area(rt: &Runtime<App>) -> [f32; 2] {
    middle(rect(rt, "gantt/axis"))
}

#[test]
fn tch003_two_fingers_step_the_scale_of_a_plan() {
    let mut rt = run(Shown::Gantt);
    let at = plan_area(&rt);
    assert_eq!(rt.state.gantt.zoom(), Zoom::Week);
    pinch(&mut rt, at, 80.0, 145.0);
    assert_eq!(rt.state.gantt.zoom(), Zoom::Day);
    pinch(&mut rt, at, 145.0, 80.0);
    assert_eq!(rt.state.gantt.zoom(), Zoom::Week);
    let told = |e: &GanttEvent| matches!(e, GanttEvent::Zoomed(_));
    assert_eq!(rt.state.planned.iter().filter(|e| told(e)).count(), 2);
}

#[test]
fn tch003_fingers_that_stop_for_a_moment_keep_what_they_spread() {
    let mut rt = run(Shown::Gantt);
    let [x, y] = plan_area(&rt);
    let mut spread = |apart: f32, phase, time| {
        for (id, side) in [(1, -0.5), (2, 0.5)] {
            rt.touch(id, phase, x + side * apart, y, time);
        }
        rt.frame(1.0 / 60.0);
    };
    spread(80.0, TouchPhase::Started, 0.0);
    for (step, apart) in [90.0, 100.0, 105.0, 105.0, 105.0, 118.0, 118.0, 132.0, 145.0]
        .into_iter()
        .enumerate()
    {
        spread(apart, TouchPhase::Moved, 0.02 * (step + 1) as f64);
    }
    spread(145.0, TouchPhase::Ended, 0.8);
    settle(&mut rt);
    assert_eq!(rt.state.gantt.zoom(), Zoom::Day);
}

#[test]
fn tch003_two_fingers_step_the_size_of_a_network() {
    let mut rt = run(Shown::Network);
    let at = middle(rect(&rt, "network/graph"));
    let before = rt.state.network.zoom();
    pinch(&mut rt, at, 80.0, 180.0);
    assert!(rt.state.network.zoom() > before);
}

#[test]
fn tch021_one_finger_scrolls_the_roadmap() {
    let mut rt = run(Shown::Roadmap);
    let places = |rt: &Runtime<App>| -> Vec<[f32; 4]> {
        let all = rt.elements().into_iter();
        all.filter(|e| e.path.contains("roadmap%2Fmark"))
            .map(|e| e.rect)
            .collect()
    };
    let before = places(&rt);
    let at = middle(rect(&rt, "roadmap/grid"));
    swipe(&mut rt, [at[0] + 60.0, at[1]], [at[0] - 40.0, at[1]]);
    assert_ne!(places(&rt), before);
}

#[test]
fn tch030_a_grip_is_as_large_as_a_finger() {
    let mut rt = run(Shown::Gantt);
    let [left, top, width, height] = rect(&rt, "gantt/axis");
    let view = rt.state.gantt.viewport();
    let x = |day: Date| {
        let at = (day.day_number() * 86_400_000) as f64;
        left + ((at - view.x.start()) / (view.x.end() - view.x.start())) as f32 * width
    };
    let row = height / (view.y.end() - view.y.start()) as f32;
    assert!(row >= 44.0, "{row}");
    let y = top + row * 1.5;
    // A tap on the second task makes it the current one, whose grips show.
    let end = x(day(8));
    let bar = [(x(day(3)) + end) / 2.0, y];
    rt.touch(1, TouchPhase::Started, bar[0], bar[1], 0.0);
    rt.touch(1, TouchPhase::Ended, bar[0], bar[1], 0.05);
    settle(&mut rt);
    swipe(&mut rt, [end + 40.0, y], [end + 90.0, y]);
    let proposed = |e: &GanttEvent| matches!(e, GanttEvent::Proposed(_));
    assert!(
        rt.state.planned.iter().any(proposed),
        "{:?}",
        rt.state.planned
    );
}
