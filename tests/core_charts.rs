//! Core charts (`core-charts@v2`) without a window: journeys J1 to J6. It also writes pictures to
//! `target/gallery/core-charts/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "charts-core")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, Loadable, ModelError};
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, ChartCell, ChartSpec, Mark, Reference, Series,
};
use rune_kit_extended::model::plot::{
    Along, Axis, EngineStats, PaintRole, Primitive, Sample, Scale, Viewport, Window,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{
    Cx, El, Env, Key, KeyEvent, Mods, Runtime, ScrollSpec, TouchPhase, WheelEvent, col, el,
};
use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::charts::{ChartEvent, ChartState, ChartView, Sparkline};
use rune_kit_extended::view::messages::Messages;
use serde_json::Value;

const SIZE: (u32, u32) = (800, 600);
const DAY: f64 = 86_400_000.0;
/// 2026-03-01 UTC.
const T0: f64 = 1_772_323_200_000.0;

struct App {
    chart: ChartState,
    events: Vec<ChartEvent>,
    data: Loadable<()>,
    dark: bool,
    /// The size of the chart in the page.
    size: [f32; 2],
    /// Whether the host replaces every text and format.
    own: bool,
    bare: bool,
}

/// A page that scrolls, with the chart in a box of its size above much room.
fn view(app: &App, cx: &mut Cx<App>) -> El {
    let mut kit = Kit::neutral(app.dark).with_touch_controls(cx.touch_controls());
    if app.own {
        kit = kit.with_ext(german(&Messages::derive(&kit)));
    }
    let mut chart = ChartView::new(|a: &App| &a.chart, |a: &mut App| &mut a.chart)
        .data(app.data.clone())
        .on_event(|a: &mut App, event, _| a.events.push(event));
    if app.own {
        chart = chart
            .format_x(|x| format!("Tag {x}"))
            .format_value(|_, v| format!("{v} €"));
    }
    if app.bare {
        chart = chart.toolbar(false).legend(false);
    }
    let boxed = col()
        .size(app.size[0], app.size[1])
        .child(chart.build(app, &kit));
    col()
        .key("page")
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .scroll(ScrollSpec::default())
        .child(boxed.padding(8.0))
        .child(el().h(900.0))
}

fn german(en: &Messages) -> Messages {
    let mut de = en.clone();
    for (field, text) in [
        (&mut de.chart_zoom_in, "Näher"),
        (&mut de.chart_zoom_out, "Weiter"),
        (&mut de.chart_show_all, "Alles"),
        (&mut de.chart_select, "Bereich"),
        (&mut de.chart_table, "Tabelle"),
        (&mut de.chart_toolbar, "Werkzeuge"),
        (&mut de.chart_legend, "Reihen"),
        (&mut de.chart_missing, "fehlt"),
        (&mut de.chart_absent, "kein Wert"),
        (&mut de.chart_value, "{series} = {value}"),
        (&mut de.chart_point, "{series} bei {x}: {value}"),
        (&mut de.chart_range, "Von {from} bis {to}."),
        (&mut de.chart_series, "{series} – {facts}."),
        (
            &mut de.chart_facts,
            "{count} Werte, {missing} fehlen, klein {smallest}, groß {largest}, erst {first}, zuletzt {last}",
        ),
        (&mut de.chart_no_values, "leer, {missing} fehlen"),
        (&mut de.loading, "Lädt"),
        (&mut de.empty, "Leer"),
        (&mut de.failed, "Fehler"),
    ] {
        *field = text.into();
    }
    de
}

fn days(values: &[Option<f64>]) -> Vec<Sample> {
    (0..)
        .zip(values)
        .map(|(i, &y)| Sample {
            x: T0 + f64::from(i) * DAY,
            y,
        })
        .collect()
}

fn at(values: &[Option<f64>]) -> Vec<Sample> {
    (0..)
        .zip(values)
        .map(|(i, &y)| Sample { x: f64::from(i), y })
        .collect()
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn series(name: &str, mark: Mark, samples: Vec<Sample>) -> Series {
    let title = format!("{}{}", name[..1].to_uppercase(), &name[1..]);
    Series::new(id(name), title, mark, samples)
}

fn axis(title: &str, kind: AxisKind) -> AxisSpec {
    AxisSpec::new(title, kind)
}

fn reference(name: &str, along: Along, from: f64, to: f64) -> Reference {
    Reference {
        id: id(name),
        label: format!("{}{}", name[..1].to_uppercase(), &name[1..]),
        along,
        from,
        to,
    }
}

fn line_values() -> Vec<Option<f64>> {
    vec![
        Some(40.0),
        Some(52.0),
        Some(47.0),
        Some(61.0),
        Some(58.0),
        Some(70.0),
        Some(66.0),
        Some(74.0),
        Some(69.0),
        Some(80.0),
    ]
}

fn area_values() -> Vec<Option<f64>> {
    let mut values: Vec<Option<f64>> = [20., 24., 30., 28., 0., 33., 36., 30., 41., 38.]
        .map(Some)
        .into();
    values[4] = None;
    values
}

fn mixed() -> ChartSpec {
    let points = [Some(55.0), None, Some(63.0), None, Some(45.0)];
    let points: Vec<Sample> = days(&points)
        .into_iter()
        .filter(|s| s.y.is_some())
        .collect();
    ChartSpec::new(
        "Sales per day",
        axis("Day", AxisKind::Time),
        axis("Thousand euros", AxisKind::Linear),
    )
    .series(series("north", Mark::Line, days(&line_values())))
    .series(series("south", Mark::Area, days(&area_values())))
    .series(series("checks", Mark::Points, points))
    .reference(reference("target", Along::Y, 75.0, 75.0))
    .reference(reference("sale", Along::X, T0 + 6.0 * DAY, T0 + 7.0 * DAY))
}

fn bars() -> ChartSpec {
    let names: Vec<String> = ["Apples", "Pears", "Plums"].map(Into::into).into();
    ChartSpec::new(
        "Harvest",
        axis("Fruit", AxisKind::Categories(names.into())),
        axis("Tonnes", AxisKind::Linear),
    )
    .series(series(
        "last",
        Mark::Bars,
        at(&[Some(30.0), Some(18.0), Some(12.0)]),
    ))
    .series(series(
        "now",
        Mark::Bars,
        at(&[Some(36.0), Some(15.0), Some(22.0)]),
    ))
}

fn app_of(spec: ChartSpec) -> App {
    App {
        chart: ChartState::new("chart", spec).unwrap(),
        events: Vec::new(),
        data: Loadable::Ready(()),
        dark: false,
        size: [760.0, 460.0],
        own: false,
        bare: false,
    }
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..8 {
        rt.frame(1.0 / 60.0);
    }
}

fn rest(rt: &mut Runtime<App>) {
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn run(app: App) -> Runtime<App> {
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    rt.set_srgb_blend(true);
    rune_kit_extended::rune::render::cpu_boot::attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn key_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    key_with(rt, key, Mods::default());
}

fn typed(rt: &mut Runtime<App>, text: &str) {
    press(rt, Key::Text(text.into()));
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

/// A short touch, which keeps the controls large; a click of the mouse does not.
fn tap(rt: &mut Runtime<App>, key: &str) {
    let [x, y, width, height] = rect(rt, key);
    let (x, y) = (x + width / 2.0, y + height / 2.0);
    rt.touch(1, TouchPhase::Started, x, y, 0.0);
    rt.touch(1, TouchPhase::Ended, x, y, 0.1);
    settle(rt);
}

fn events(rt: &mut Runtime<App>) -> Vec<ChartEvent> {
    std::mem::take(&mut rt.state.events)
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0
}

fn area(rt: &Runtime<App>) -> [f32; 4] {
    rect(rt, "chart/surface/area")
}

/// Where a value of the plot is in the window.
fn place(rt: &Runtime<App>, x: f64, y: f64) -> (f32, f32) {
    let [left, top, width, height] = area(rt);
    let plot = rt.state.chart.plot();
    let view = plot.viewport();
    let spec = rt.state.chart.spec();
    let kind = match spec.x().kind {
        AxisKind::Time => Axis::Time,
        AxisKind::Categories(_) => Axis::Band,
        _ => Axis::Linear,
    };
    let px = Scale::new(kind, view.x).position(x, width);
    let py = Scale::new(Axis::Linear, view.y).position(y, height);
    (left + px, top + height - py)
}

fn hover(rt: &mut Runtime<App>, x: f64, y: f64) {
    let (px, py) = place(rt, x, y);
    rt.pointer_move(px, py);
    settle(rt);
}

fn tree(rt: &Runtime<App>) -> Value {
    serde_json::from_str(&rt.accessibility_json().to_string()).unwrap()
}

/// The nodes of a role, as their JSON.
fn nodes(node: &Value, role: &str, out: &mut Vec<Value>) {
    match node {
        Value::Object(map) => {
            if node["role"] == role {
                out.push(node.clone());
            }
            map.values().for_each(|v| nodes(v, role, out));
        }
        Value::Array(all) => all.iter().for_each(|v| nodes(v, role, out)),
        _ => {}
    }
}

fn of_role(rt: &Runtime<App>, role: &str) -> Vec<Value> {
    let mut out = Vec::new();
    nodes(&tree(rt), role, &mut out);
    out
}

fn names(rt: &Runtime<App>, role: &str) -> Vec<String> {
    of_role(rt, role)
        .iter()
        .map(|n| n["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// The lines of the tooltip, or nothing without one.
fn tooltip(rt: &Runtime<App>) -> Vec<String> {
    let inside = rt
        .elements()
        .into_iter()
        .filter(|e| e.path.contains("chart%2Ftooltip/"));
    inside
        .filter_map(|e| {
            let details = rt.element_details(&e.path)?;
            details.displayed_text().map(str::to_owned)
        })
        .collect()
}

fn said(rt: &mut Runtime<App>) -> Vec<String> {
    rt.take_announcements()
        .into_iter()
        .map(|(t, _)| t)
        .collect()
}

fn picture<S: 'static>(rt: &mut Runtime<S>) -> Vec<u8> {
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

fn save(rt: &mut Runtime<App>, name: &str) {
    rest(rt);
    write(rt, name);
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn write<S: 'static>(rt: &mut Runtime<S>, name: &str) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/core-charts");
    std::fs::create_dir_all(&folder).unwrap();
    let pixels = picture(rt);
    let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels).unwrap();
    std::fs::write(folder.join(name), png).unwrap();
}

/// The same scene in light and dark, as a picture each.
fn save_both(rt: &mut Runtime<App>, name: &str) {
    for (dark, look) in [(false, "light"), (true, "dark")] {
        rt.state.dark = dark;
        settle(rt);
        save(rt, &format!("{name}-{look}.png"));
    }
    rt.state.dark = false;
    settle(rt);
}

/// What the engine did apart from building overlays.
fn steps(rt: &Runtime<App>) -> EngineStats {
    let mut stats = rt.state.chart.plot().stats();
    stats.overlay = 0;
    stats
}

// --- J1: read a chart by pointer ---

#[test]
fn cht023_the_title_stands_above_unless_the_host_turns_it_off() {
    fn untitled(app: &App, _: &mut Cx<App>) -> El {
        let chart = ChartView::new(|a: &App| &a.chart, |a: &mut App| &mut a.chart).title(false);
        col()
            .size(760.0, 460.0)
            .child(chart.build(app, &Kit::neutral(false)))
    }
    let rt = run(app_of(mixed()));
    let [_, top, _, height] = rect(&rt, "chart/title");
    assert!(top + height <= area(&rt)[1]);

    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(app_of(mixed()), untitled, size, Env::new(false, 1.0));
    settle(&mut rt);
    assert!(rt.find("chart/title").is_none());
    assert!(rt.find("chart/plot").is_some());
}

#[test]
fn cht002_cht020_cht021_every_series_differs_and_the_references_lie_below() {
    let mut rt = run(app_of(mixed()));
    let primitives = rt.state.chart.plot().scene().primitives().to_vec();
    let first_series = primitives
        .iter()
        .position(|p| {
            matches!(
                p,
                Primitive::Polyline {
                    role: PaintRole::Series(_),
                    ..
                }
            )
        })
        .unwrap();
    let marks: Vec<usize> = primitives
        .iter()
        .enumerate()
        .filter_map(|(i, p)| match p {
            Primitive::Segment {
                role: PaintRole::Annotation,
                ..
            }
            | Primitive::Rect {
                role: PaintRole::Annotation,
                ..
            } => Some(i),
            _ => None,
        })
        .collect();
    assert_eq!(marks.len(), 2);
    assert!(marks.iter().all(|&i| i < first_series));
    let patterns: std::collections::BTreeSet<String> = primitives
        .iter()
        .filter_map(|p| match p {
            Primitive::Polyline { pattern, role, .. } => Some(format!("{role:?} {pattern:?}")),
            _ => None,
        })
        .collect();
    assert_eq!(
        patterns.into_iter().collect::<Vec<_>>(),
        ["Series(0) Solid", "Series(1) Dashed"]
    );
    for name in ["North", "South", "Checks"] {
        assert!(names(&rt, "button").iter().any(|n| n == name), "{name}");
    }
    let text = |key: &str| {
        rt.element_details(key)
            .unwrap()
            .displayed_text()
            .unwrap()
            .to_owned()
    };
    assert_eq!(text("chart/note/target"), "Target");
    assert_eq!(text("chart/note/sale"), "Sale");
    save_both(&mut rt, "j1-plain");
}

#[test]
fn cht007_cht008_cht030_cht060_the_tooltip_tells_the_original_values() {
    let mut rt = run(app_of(mixed()));
    hover(&mut rt, T0 + DAY, 30.0);
    let before = steps(&rt);
    let (summary, table) = (
        rt.state.chart.summary().series.as_ptr(),
        rt.state.chart.table().columns().as_ptr(),
    );
    hover(&mut rt, T0 + 2.0 * DAY, 30.0);
    assert_eq!(
        tooltip(&rt),
        ["3 Mar 2026", "North: 47", "South: 30", "Checks: 63"]
    );
    save_both(&mut rt, "j1-tooltip");
    hover(&mut rt, T0 + 4.0 * DAY, 30.0);
    assert_eq!(
        tooltip(&rt),
        ["5 Mar 2026", "North: 58", "South: missing", "Checks: 45"]
    );
    save_both(&mut rt, "j1-gap");
    assert_eq!(steps(&rt), before, "only the overlay ran");
    assert_eq!(rt.state.chart.summary().series.as_ptr(), summary);
    assert_eq!(rt.state.chart.table().columns().as_ptr(), table);
    assert!(events(&mut rt).is_empty(), "moving reports nothing");

    // Near each edge it stays inside the chart, and beside the place it speaks of.
    let chart = rect(&rt, "chart");
    for (x, y) in [(0.02, 1.0), (8.98, 1.0), (0.02, 78.0), (8.98, 78.0)] {
        hover(&mut rt, T0 + x * DAY, y);
        assert!(!tooltip(&rt).is_empty(), "{x} {y}");
        let [left, top, width, height] = rect(&rt, "chart/tooltip");
        assert!(left >= chart[0] && top >= chart[1], "{x} {y}");
        assert!(left + width <= chart[0] + chart[2] + 0.5, "{x} {y}");
        assert!(top + height <= chart[1] + chart[3] + 0.5, "{x} {y}");
        let pointer = place(&rt, T0 + x * DAY, y).0;
        assert!(pointer < left || pointer > left + width, "{x} {y} covers");
    }
    save_both(&mut rt, "j1-corner");
    rt.pointer_leave();
    // The tooltip fades out.
    rest(&mut rt);
    assert!(tooltip(&rt).is_empty());
}

#[test]
fn cht030_the_tooltip_takes_no_pointer_input() {
    let mut app = app_of(mixed());
    // So small that the tooltip cannot stand beside the pointer.
    app.size = [150.0, 110.0];
    let mut rt = run(app);
    hover(&mut rt, T0 + 2.0 * DAY, 40.0);
    let [left, top, width, height] = rect(&rt, "chart/tooltip");
    let [x, y, w, h] = area(&rt);
    // A point of the plot under the tooltip: the plot still hears the pointer there.
    let at = (
        (left + width / 2.0).clamp(x, x + w),
        (top + height / 2.0).clamp(y, y + h),
    );
    assert!(at.0 > left && at.0 < left + width && at.1 > top && at.1 < top + height);
    for _ in 0..3 {
        rt.pointer_move(at.0, at.1);
        settle(&mut rt);
        assert!(!tooltip(&rt).is_empty(), "no flicker");
    }
    click(&mut rt, "chart/surface/area");
}

#[test]
fn cht033_cht034_the_wheel_zooms_only_with_the_focus_or_a_modifier() {
    let mut rt = run(app_of(mixed()));
    let [left, top, width, height] = area(&rt);
    let (x, y) = (left + width / 2.0, top + height / 2.0);
    let wheel = |mods: Mods| WheelEvent::new(0.0, -100.0).at(x, y).mods(mods);
    let before = rt.state.chart.plot().viewport();
    rt.wheel_event(wheel(Mods::default()));
    rest(&mut rt);
    assert_eq!(rt.state.chart.plot().viewport(), before);
    assert!(events(&mut rt).is_empty());
    let scrolled = rt.scroll_offset_f64("page").unwrap().1;
    assert!(scrolled > 0.0, "the page scrolls");
    rt.wheel_event(WheelEvent::new(0.0, 500.0).at(x, y));
    rest(&mut rt);

    // With a modifier key, without the focus.
    let ctrl = Mods {
        ctrl: true,
        ..Mods::default()
    };
    rt.wheel_event(wheel(ctrl));
    rest(&mut rt);
    assert!(matches!(
        events(&mut rt)[..],
        [ChartEvent::ViewportChanged(_)]
    ));

    // A click gives the chart the focus.
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert!(events(&mut rt).is_empty(), "a click changes nothing");
    let before = rt.state.chart.plot().viewport();
    rt.wheel_event(wheel(Mods::default()));
    rest(&mut rt);
    assert_ne!(rt.state.chart.plot().viewport(), before);
    assert!(matches!(
        events(&mut rt)[..],
        [ChartEvent::ViewportChanged(_)]
    ));
    assert_eq!(rt.scroll_offset_f64("page").unwrap().1, 0.0);
}

#[test]
fn cht033_a_drag_reports_once_when_it_ends() {
    let mut rt = run(app_of(mixed()));
    let [left, top, width, height] = area(&rt);
    let y = top + height / 2.0;
    let drag = |rt: &mut Runtime<App>| {
        rt.pointer_down(left + width / 2.0, y);
        for step in [20.0, 40.0, 60.0] {
            rt.pointer_move(left + width / 2.0 - step, y);
            settle(rt);
        }
        rt.pointer_up(left + width / 2.0 - 60.0, y);
        settle(rt);
    };
    let before = rt.state.chart.plot().viewport();
    drag(&mut rt);
    let after = rt.state.chart.plot().viewport();
    assert_ne!(before, after);
    assert_eq!(events(&mut rt), [ChartEvent::ViewportChanged(after)]);
    click(&mut rt, "chart/toolbar/select");
    drag(&mut rt);
    let range = rt.state.chart.plot().selection().unwrap();
    assert_eq!(events(&mut rt), [ChartEvent::SelectionChanged(Some(range))]);
    assert_eq!(rt.state.chart.plot().viewport(), after);
}

// --- J2: read a chart by keyboard ---

fn focus_plot(rt: &mut Runtime<App>) {
    for _ in 0..12 {
        press(rt, Key::Tab);
        if rt
            .elements()
            .iter()
            .any(|e| e.focused && e.key.as_deref() == Some("chart/plot"))
        {
            return;
        }
    }
    panic!("the plot is no tab stop");
}

#[test]
fn cht031_cht041_the_arrows_walk_over_the_present_values() {
    let spec = ChartSpec::new("c", axis("", AxisKind::Linear), axis("", AxisKind::Linear))
        .series(series(
            "a",
            Mark::Line,
            at(&[Some(1.0), None, Some(3.0), Some(4.0)]),
        ))
        .series(series(
            "b",
            Mark::Line,
            at(&[Some(9.0), Some(8.0), None, Some(6.0)]),
        ));
    let mut app = app_of(spec);
    app.bare = true;
    let mut rt = run(app);
    press(&mut rt, Key::Tab);
    // The first Right starts at the first value; the missing one is passed over.
    let walk = |rt: &mut Runtime<App>, key| {
        press(rt, key);
        said(rt)
    };
    let heard: Vec<String> = (0..3).flat_map(|_| walk(&mut rt, Key::Right)).collect();
    assert_eq!(heard, ["A, 0: 1", "A, 2: 3", "A, 3: 4"]);
    assert_eq!(tooltip(&rt), ["3", "A: 4", "B: 6"]);
    let heard: Vec<String> = [Key::Right, Key::Down, Key::Home, Key::Up]
        .into_iter()
        .flat_map(|key| walk(&mut rt, key))
        .collect();
    assert_eq!(heard, ["A, 3: 4", "B, 3: 6", "B, 0: 9", "A, 0: 1"]);
    assert!(events(&mut rt).is_empty(), "moving reports nothing");
}

#[test]
fn cht032_cht033_every_key_reports_one_event_for_one_action() {
    let mut rt = run(app_of(mixed()));
    focus_plot(&mut rt);
    let steps_before = steps(&rt);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::End);
    assert_eq!(steps(&rt), steps_before, "only the overlay ran");
    assert!(events(&mut rt).is_empty());
    let all = rt.state.chart.plot().viewport();
    typed(&mut rt, "+");
    let zoomed = rt.state.chart.plot().viewport();
    assert!(zoomed.x.end() - zoomed.x.start() < all.x.end() - all.x.start());
    assert_eq!(events(&mut rt), [ChartEvent::ViewportChanged(zoomed)]);
    typed(&mut rt, "-");
    assert_eq!(events(&mut rt).len(), 1);
    typed(&mut rt, "0");
    assert_eq!(rt.state.chart.plot().viewport(), all);
    events(&mut rt);
    typed(&mut rt, "0");
    assert!(events(&mut rt).is_empty(), "nothing changed");
    press(&mut rt, Key::PageDown);
    let later = rt.state.chart.plot().viewport();
    assert!(later.x.start() > all.x.start());
    assert_eq!(events(&mut rt), [ChartEvent::ViewportChanged(later)]);
    press(&mut rt, Key::PageUp);
    events(&mut rt);
    press(&mut rt, Key::End);
    press(&mut rt, Key::Enter);
    let last = days(&area_values())[9];
    assert_eq!(
        events(&mut rt),
        [ChartEvent::Activated {
            series: id("south"),
            index: 9,
            sample: last,
        }]
    );
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    key_with(&mut rt, Key::Left, shift);
    let range = Window::new(T0 + 8.0 * DAY, T0 + 9.0 * DAY).unwrap();
    assert_eq!(events(&mut rt), [ChartEvent::SelectionChanged(Some(range))]);
    key_with(&mut rt, Key::Left, shift);
    let range = Window::new(T0 + 7.0 * DAY, T0 + 9.0 * DAY).unwrap();
    assert_eq!(events(&mut rt), [ChartEvent::SelectionChanged(Some(range))]);
    press(&mut rt, Key::Escape);
    assert_eq!(events(&mut rt), [ChartEvent::SelectionChanged(None)]);
    assert!(!tooltip(&rt).is_empty());
    press(&mut rt, Key::Escape);
    rest(&mut rt);
    assert!(events(&mut rt).is_empty());
    assert!(tooltip(&rt).is_empty(), "no current item");
}

#[test]
fn cht040_cht042_name_description_and_toggle_buttons() {
    let mut rt = run(app_of(mixed()));
    let chart = &of_role(&rt, "application")[0];
    assert_eq!(chart["name"], "Sales per day");
    let summary = chart["description"].as_str().unwrap();
    assert!(
        summary.starts_with("From 1 Mar 2026 to 10 Mar 2026."),
        "{summary}"
    );
    assert!(
        summary.contains("South: 9 values, 1 missing, smallest 20 (1 Mar 2026)"),
        "{summary}"
    );
    let entry = |rt: &Runtime<App>| {
        of_role(rt, "button")
            .into_iter()
            .find(|n| n["name"] == "South")
            .unwrap()
            .to_string()
    };
    let pressed = entry(&rt);
    let before = rt.state.chart.plot().viewport();
    click(&mut rt, "chart/legend/south");
    assert_ne!(entry(&rt), pressed, "the state of the button");
    assert!(!rt.state.chart.is_shown(&id("south")));
    assert_eq!(rt.state.chart.plot().viewport(), before);
    assert_eq!(
        events(&mut rt),
        [ChartEvent::SeriesToggled {
            series: id("south"),
            shown: false
        }]
    );
}

// --- J3: bars by category ---

/// The bars of the series `n` as `(left, right, top, bottom)` in plot points.
fn drawn_bars(rt: &Runtime<App>, n: u8) -> Vec<(f32, f32, f32, f32)> {
    let primitives = rt.state.chart.plot().scene().primitives().iter();
    primitives
        .filter_map(|p| match p {
            Primitive::Rect {
                rect: [x, y, w, h],
                role: PaintRole::Series(m),
            } if *m == n => Some((*x, x + w, *y, y + h)),
            _ => None,
        })
        .collect()
}

#[test]
fn cht001_cht003_cht004_bars_stand_side_by_side_from_zero() {
    let mut rt = run(app_of(bars()));
    let (first, second) = (drawn_bars(&rt, 0), drawn_bars(&rt, 1));
    assert_eq!((first.len(), second.len()), (3, 3));
    for (a, b) in first.iter().zip(&second) {
        assert!((a.1 - b.0).abs() < 0.01, "side by side: {a:?} {b:?}");
    }
    assert!(first[0].1 < first[1].0, "categories are apart");
    let view = rt.state.chart.plot().viewport();
    assert_eq!(
        (view.y.start(), view.x.start(), view.x.end()),
        (0.0, 0.0, 3.0)
    );
    hover(&mut rt, 1.7, 5.0);
    assert_eq!(tooltip(&rt), ["Pears", "Last: 18", "Now: 15"]);
    let text = |key: &str| {
        rt.element_details(key)
            .unwrap()
            .displayed_text()
            .unwrap()
            .to_owned()
    };
    assert_eq!(text("chart/surface/x-tick-1"), "Pears");
    save_both(&mut rt, "j3-bars");
    rt.pointer_leave();
    focus_plot(&mut rt);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    assert_eq!(said(&mut rt).last().unwrap(), "Last, Pears: 18");
    press(&mut rt, Key::Enter);
    assert!(matches!(
        events(&mut rt)[..],
        [ChartEvent::Activated {
            index: 1,
            sample: Sample {
                x: 1.0,
                y: Some(18.0)
            },
            ..
        }]
    ));
    save_both(&mut rt, "j3-current");

    let bad = ChartSpec::new("c", bars().x().clone(), axis("", AxisKind::Linear)).series(series(
        "x",
        Mark::Bars,
        vec![Sample { x: 3.0, y: None }],
    ));
    assert_eq!(
        ChartState::new("c", bad).unwrap_err(),
        ModelError::UnknownId { id: id("x") }
    );
}

#[test]
fn cht006_hiding_keeps_the_viewport_and_the_last_series_stays() {
    let mut rt = run(app_of(bars()));
    let before = rt.state.chart.plot().viewport();
    let second = drawn_bars(&rt, 1);
    click(&mut rt, "chart/legend/last");
    assert_eq!(rt.state.chart.plot().viewport(), before);
    assert!(drawn_bars(&rt, 0).is_empty());
    assert_eq!(drawn_bars(&rt, 1), second, "the other bars do not move");
    events(&mut rt);
    click(&mut rt, "chart/legend/now");
    assert!(events(&mut rt).is_empty());
    assert!(rt.state.chart.is_shown(&id("now")));
    click(&mut rt, "chart/toolbar/all");
    let after = rt.state.chart.plot().viewport();
    assert!((after.y.end() - 36.0 * 1.05).abs() < 1e-9, "{after:?}");
    click(&mut rt, "chart/legend/last");
    click(&mut rt, "chart/legend/now");
    click(&mut rt, "chart/toolbar/all");
    assert!((rt.state.chart.plot().viewport().y.end() - 31.5).abs() < 1e-9);
}

// --- J4: table and summary ---

fn uneven() -> ChartSpec {
    let a = vec![
        Sample {
            x: 1.0,
            y: Some(5.0),
        },
        Sample { x: 2.0, y: None },
        Sample {
            x: 4.0,
            y: Some(2.0),
        },
    ];
    let b = vec![
        Sample {
            x: 3.0,
            y: Some(7.0),
        },
        Sample {
            x: 3.0,
            y: Some(8.0),
        },
        Sample {
            x: 1.0,
            y: Some(8.0),
        },
    ];
    ChartSpec::new(
        "Two",
        axis("Step", AxisKind::Linear),
        axis("", AxisKind::Linear),
    )
    .series(series("a", Mark::Line, a))
    .series(series("b", Mark::Points, b))
}

#[test]
fn cht011_cht012_the_table_has_every_x_and_tells_missing_from_absent() {
    let state = ChartState::new("c", uneven()).unwrap();
    let table = state.table();
    let rows: Vec<(f64, ChartCell, ChartCell)> = (0..table.len())
        .map(|i| (table.x(i), table.cell(i, 0), table.cell(i, 1)))
        .collect();
    use ChartCell::{Absent, Missing, Value};
    assert_eq!(
        rows,
        [
            (1.0, Value(5.0), Value(8.0)),
            (2.0, Missing, Absent),
            (3.0, Absent, Value(7.0)),
            (3.0, Absent, Value(8.0)),
            (4.0, Value(2.0), Absent),
        ]
    );
    assert_eq!(table.cell(99, 0), Absent);
}

#[test]
fn cht010_the_summary_is_of_all_data() {
    let mut state = ChartState::new("c", uneven()).unwrap();
    let a = state.summary().series[0].clone();
    assert_eq!((a.count, a.missing), (2, 1));
    let x = |s: Option<Sample>| s.unwrap().x;
    assert_eq!(
        (x(a.smallest), x(a.largest), x(a.first), x(a.last)),
        (4.0, 1.0, 1.0, 4.0)
    );
    // Ties go to the earliest sample.
    assert_eq!(x(state.summary().series[1].largest), 1.0);
    assert_eq!(state.summary().x, Some((1.0, 4.0)));
    let before = state.summary().clone();
    let zoom = Viewport {
        x: Window::new(2.0, 2.5).unwrap(),
        y: Window::new(0.0, 1.0).unwrap(),
    };
    assert!(state.plot_mut().set_viewport(zoom));
    assert_eq!(state.summary(), &before);
}

#[test]
fn cht013_cht043_the_table_takes_the_place_of_the_plot() {
    let many: Vec<Sample> = (0..100_000)
        .map(|i| Sample {
            x: f64::from(i),
            y: (i != 1).then(|| f64::from(i % 10)),
        })
        .collect();
    let spec = ChartSpec::new(
        "Many",
        axis("Step", AxisKind::Linear),
        axis("", AxisKind::Linear),
    )
    .series(series("a", Mark::Line, many))
    .series(series(
        "b",
        Mark::Points,
        vec![Sample {
            x: 0.0,
            y: Some(1.5),
        }],
    ));
    let mut rt = run(app_of(spec));
    assert_eq!(rt.state.chart.table().len(), 100_000);
    let built = |rt: &Runtime<App>| of_role(rt, "row").len();
    click(&mut rt, "chart/toolbar/table");
    rest(&mut rt);
    assert_eq!(events(&mut rt), [ChartEvent::TableToggled(true)]);
    assert!(rt.find("chart/surface").is_none());
    assert_eq!(names(&rt, "table"), ["Many"]);
    assert_eq!(names(&rt, "column-header"), ["Step", "A", "B"]);
    assert!(built(&rt) > 3 && built(&rt) < 60, "{}", built(&rt));
    let cells = names(&rt, "cell");
    assert_eq!(cells[..6], ["0", "0", "1.5", "1", "missing", "no sample"]);
    save_both(&mut rt, "j4-table");
    focus_plot(&mut rt);
    press(&mut rt, Key::End);
    rest(&mut rt);
    assert!(names(&rt, "cell").contains(&"99,999".to_owned()));
    typed(&mut rt, "t");
    assert_eq!(events(&mut rt), [ChartEvent::TableToggled(false)]);
    assert!(rt.find("chart/surface").is_some());
}

#[test]
fn cht060_moving_over_100000_samples_repeats_no_step_but_the_overlay() {
    let many: Vec<Sample> = (0..100_000)
        .map(|i| Sample {
            x: f64::from(i),
            y: Some(f64::from(i % 101)),
        })
        .collect();
    let spec = ChartSpec::new(
        "Many",
        axis("", AxisKind::Linear),
        axis("", AxisKind::Linear),
    )
    .series(series("a", Mark::Line, many));
    let mut rt = run(app_of(spec));
    let before = steps(&rt);
    let table = rt.state.chart.table().columns().as_ptr();
    for x in [10.0, 5_000.0, 90_000.0] {
        hover(&mut rt, x, 50.0);
        assert!(!tooltip(&rt).is_empty());
    }
    focus_plot(&mut rt);
    for key in [Key::Right, Key::Right, Key::Left] {
        press(&mut rt, key);
    }
    assert_eq!(steps(&rt), before);
    assert_eq!(rt.state.chart.table().columns().as_ptr(), table);
}

// --- J5: new data and states ---

#[test]
fn cht005_new_data_keep_the_viewport_hidden_series_and_current_item() {
    let mut rt = run(app_of(mixed()));
    focus_plot(&mut rt);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    typed(&mut rt, "+");
    click(&mut rt, "chart/legend/south");
    let view = rt.state.chart.plot().viewport();
    let spec = mixed().series(series("more", Mark::Line, days(&line_values())));
    rt.state.chart.set_spec(spec).unwrap();
    settle(&mut rt);
    assert_eq!(rt.state.chart.plot().viewport(), view);
    assert!(!rt.state.chart.is_shown(&id("south")));
    focus_plot(&mut rt);
    said(&mut rt);
    press(&mut rt, Key::Right);
    assert_eq!(said(&mut rt), ["North, 3 Mar 2026: 47"]);
    rt.state.chart.set_spec(mixed()).unwrap();
    settle(&mut rt);
    assert_eq!(rt.state.chart.plot().viewport(), view);

    let bad = mixed().series(series("north", Mark::Line, Vec::new()));
    assert_eq!(
        rt.state.chart.set_spec(bad),
        Err(ModelError::DuplicateId { id: id("north") })
    );
    assert_eq!(rt.state.chart.spec().all_series().len(), 3);
}

#[test]
fn cht005_a_chart_without_data_takes_the_viewport_of_the_first_ones() {
    let empty = ChartSpec::new("c", axis("", AxisKind::Time), axis("", AxisKind::Linear));
    let mut state = ChartState::new("c", empty).unwrap();
    assert_eq!(state.plot().viewport().x, Window::new(0.0, DAY).unwrap());
    state.set_spec(mixed()).unwrap();
    // The chart has points, so there is a little room before the first one.
    let x = state.plot().viewport().x;
    assert!(x.start() < T0 && x.start() > T0 - DAY, "{x:?}");
}

#[test]
fn the_toolbar_ends_the_line_of_the_title_and_its_signs_have_names() {
    let rt = run(app_of(mixed()));
    let [title, zoom, table] =
        ["title", "toolbar/zoom-in", "toolbar/table"].map(|key| rect(&rt, &format!("chart/{key}")));
    assert!(title[0] + title[2] <= zoom[0], "{title:?} {zoom:?}");
    let middle = |r: [f32; 4]| r[1] + r[3] / 2.0;
    assert!((middle(title) - middle(zoom)).abs() < 1.0);
    let chart = rect(&rt, "chart");
    assert!(
        chart[0] + chart[2] - table[0] - table[2] < 8.0,
        "at the end of the line"
    );
    let names = names(&rt, "button");
    for name in [
        "Zoom in",
        "Zoom out",
        "Show all",
        "Select range",
        "Show table",
    ] {
        assert!(names.iter().any(|n| n == name), "{name} in {names:?}");
    }
}

/// The middle of an element, from the top.
fn middle(r: [f32; 4]) -> f32 {
    r[1] + r[3] / 2.0
}

#[test]
fn cht025_a_narrow_chart_keeps_the_table_beside_its_title_and_folds_the_other_tools() {
    let mut app = app_of(mixed());
    app.size = [240.0, 460.0];
    let mut rt = run(app);
    rt.set_touch_controls(true);
    settle(&mut rt);
    rest(&mut rt);
    let part = |rt: &Runtime<App>, key: &str| rect(rt, &format!("chart/{key}"));
    let [title, table, more] = ["title", "toolbar/table", "toolbar/more"].map(|k| part(&rt, k));
    assert!((middle(title) - middle(table)).abs() < 1.0);
    assert!((middle(more) - middle(table)).abs() < 1.0);
    assert!(title[0] + title[2] <= table[0], "{title:?} {table:?}");
    let chart = rect(&rt, "chart");
    assert!(more[0] + more[2] <= chart[0] + chart[2]);
    assert!(part(&rt, "toolbar")[3] <= 50.0);
    assert!(rt.find("chart/toolbar/zoom-in").is_none());

    // The three points show the others below and hide them again.
    let plot = area(&rt)[3];
    tap(&mut rt, "chart/toolbar/more");
    settle(&mut rt);
    rest(&mut rt);
    for key in ["zoom-in", "zoom-out", "all", "select"] {
        let tool = part(&rt, &format!("toolbar/{key}"));
        assert!(tool[1] >= table[1] + table[3], "{key}: {tool:?}");
        assert!(tool[2] >= 44.0 && tool[3] >= 44.0, "{key}: {tool:?}");
    }
    tap(&mut rt, "chart/toolbar/zoom-in");
    settle(&mut rt);
    assert!(matches!(
        events(&mut rt)[..],
        [ChartEvent::ViewportChanged(_)]
    ));
    tap(&mut rt, "chart/toolbar/more");
    settle(&mut rt);
    rest(&mut rt);
    assert!(rt.find("chart/toolbar/zoom-in").is_none());
    assert!((area(&rt)[3] - plot).abs() < 1.0);
    assert!(events(&mut rt).is_empty(), "folding is no event");
}

#[test]
fn cht025_a_title_too_long_for_its_line_wraps_beside_the_tools() {
    let mut spec = mixed();
    spec = ChartSpec::new(
        "Sales of all shops in the north and the south for each day",
        spec.x().clone(),
        spec.y().clone(),
    )
    .series(series("north", Mark::Line, days(&line_values())));
    let mut app = app_of(spec);
    app.size = [280.0, 460.0];
    let rt = run(app);
    let [title, table, plot] =
        ["title", "toolbar/table", "surface"].map(|key| rect(&rt, &format!("chart/{key}")));
    assert!(title[3] > 30.0, "more than one line: {title:?}");
    assert!(title[0] + title[2] <= table[0], "{title:?} {table:?}");
    assert!(title[1] + title[3] <= plot[1], "{title:?} {plot:?}");
}

#[test]
fn cht026_the_legend_is_quiet_and_its_entries_are_large_enough_for_a_finger() {
    let mut rt = run(app_of(mixed()));
    rt.set_touch_controls(true);
    settle(&mut rt);
    rest(&mut rt);
    for key in ["north", "south", "checks"] {
        let entry = rect(&rt, &format!("chart/legend/{key}"));
        assert!(entry[2] >= 44.0 && entry[3] >= 44.0, "{key}: {entry:?}");
    }
    // What stands at the edge of an entry is the page, whether the series is shown or hidden.
    let ground = |rt: &mut Runtime<App>| {
        let [x, y, _, height] = rect(rt, "chart/legend/south");
        let pixels = picture(rt);
        // Above the sign, which begins at the very edge.
        let at = ((y + height / 5.0) as usize * SIZE.0 as usize + x as usize + 4) * 4;
        pixels[at..at + 3].to_vec()
    };
    let shown = ground(&mut rt);
    let page = picture(&mut rt)[..3].to_vec();
    assert_eq!(shown, page);
    click(&mut rt, "chart/legend/south");
    rt.pointer_move(1.0, 1.0);
    settle(&mut rt);
    rest(&mut rt);
    assert_eq!(ground(&mut rt), page);
}

#[test]
fn cht021_a_label_that_would_cover_data_is_left_out_but_stays_in_the_summary() {
    let full = |label: &str| {
        let mut mark = reference("goal", Along::Y, 8.0, 8.0);
        mark.label = label.into();
        bars().reference(mark)
    };
    let summary = |rt: &Runtime<App>| tree(rt).to_string();
    let rt = run(app_of(full("Goal of all regions for the whole year")));
    assert!(rt.find("chart/note/goal").is_none());
    assert!(
        summary(&rt).contains("Goal of all regions for the whole year at 8"),
        "{}",
        summary(&rt)
    );
    // Above all bars there is room.
    let mut mark = reference("goal", Along::Y, 36.5, 36.5);
    mark.label = "Goal".into();
    let rt = run(app_of(bars().reference(mark)));
    let label = rect(&rt, "chart/note/goal");
    let (_, plums) = place(&rt, 2.5, 22.0);
    assert!(label[1] + label[3] <= plums, "{label:?} {plums}");
}

#[test]
fn cht008_german_groups_and_month_names() {
    fn view(app: &App, _: &mut Cx<App>) -> El {
        let kit = rune_kit_extended::view::messages::german(Kit::neutral(false));
        ChartView::new(|a: &App| &a.chart, |a: &mut App| &mut a.chart)
            .build(app, &kit)
            .key("page")
    }
    let mut samples = vec![Some(250_000.0); 9];
    samples[0] = Some(12_500.5);
    samples[1] = Some(310_000.0);
    let samples = days(&samples);
    let spec = ChartSpec::new(
        "Umsatz",
        axis("Tag", AxisKind::Time),
        axis("Euro", AxisKind::Linear),
    )
    .series(series("nord", Mark::Line, samples));
    let mut rt = Runtime::new(app_of(spec), view, (800.0, 600.0), Env::new(false, 1.0));
    rune_kit_extended::rune::render::cpu_boot::attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    let all = tree(&rt).to_string();
    for text in ["12.500,5", "310.000", "1. Mär 2026"] {
        assert!(all.contains(text), "{text} in {all}");
    }
    let shown: Vec<String> = (rt.elements().into_iter())
        .filter_map(|e| Some(rt.element_details(&e.path)?.displayed_text()?.to_owned()))
        .collect();
    assert!(shown.iter().any(|t| t == "300.000"), "{shown:?}");
    assert!(shown.iter().any(|t| t == "4. Mär"), "{shown:?}");
}

#[test]
fn cht022_cht024_presets_and_a_small_chart() {
    let mut rt = run(app_of(mixed()));
    let size = rect(&rt, "chart");
    for (data, role, name) in [
        (Loadable::Loading, "status", "Loading"),
        (Loadable::Empty, "status", "Nothing here yet"),
        (
            Loadable::Failed("Down".into()),
            "alert",
            "This could not be loaded",
        ),
    ] {
        rt.state.data = data;
        settle(&mut rt);
        assert!(names(&rt, role).iter().any(|n| n == name), "{name}");
        assert_eq!(rect(&rt, "chart"), size, "{name}");
        assert!(rt.find("chart/surface").is_none());
    }
    rt.state.data = Loadable::Ready(());
    rt.state.size = [100.0, 80.0];
    settle(&mut rt);
    settle(&mut rt);
    // The parts that went make room in a movement.
    rest(&mut rt);
    for key in ["chart/title", "chart/toolbar", "chart/legend"] {
        assert!(rt.find(key).is_none(), "{key}");
    }
    let [_, _, width, height] = area(&rt);
    assert!(width >= 40.0 && height >= 40.0, "{width} {height}");
    save_both(&mut rt, "small");
    rt.state.size = [320.0, 220.0];
    settle(&mut rt);
    settle(&mut rt);
    assert!(rt.find("chart/title").is_some() && rt.find("chart/legend").is_some());
    save_both(&mut rt, "medium");
}

#[test]
fn cht044_every_text_and_format_can_be_replaced() {
    let mut app = app_of(mixed());
    app.own = true;
    let mut rt = run(app);
    focus_plot(&mut rt);
    press(&mut rt, Key::Right);
    let mut all = said(&mut rt);
    all.extend(tooltip(&rt));
    all.extend(names(&rt, "button"));
    all.push(of_role(&rt, "application")[0]["description"].to_string());
    typed(&mut rt, "t");
    all.extend(names(&rt, "cell"));
    all.extend(names(&rt, "column-header"));
    let all = all.join("|");
    for english in [
        "Zoom",
        "Show",
        "Select",
        "missing",
        "values",
        "smallest",
        "From ",
        "no sample",
    ] {
        assert!(!all.contains(english), "{english}: {all}");
    }
    assert!(all.contains("North bei Tag 1772323200000: 40 €"), "{all}");
    assert!(all.contains("fehlt") && all.contains("kein Wert"), "{all}");
}

// --- J6: sparkline ---

fn sparklines(dark: &bool, _: &mut Cx<bool>) -> El {
    let kit = Kit::neutral(*dark);
    let gap = at(&[Some(1.0), Some(3.0), None, Some(2.0), Some(4.0)]);
    let bad = vec![
        Sample {
            x: 1.0,
            y: Some(1.0),
        },
        Sample {
            x: 0.0,
            y: Some(f64::NAN),
        },
    ];
    let all = [
        Sparkline::new("line", gap.clone()).mark_last(true),
        Sparkline::new("bars", gap).mark(Mark::Bars),
        Sparkline::new("empty", Vec::new()).mark_last(true),
        Sparkline::new("invalid", bad),
    ];
    col().gap(8.0).padding(8.0).fill(kit.c.bg_base).children(
        all.into_iter()
            .map(|s| col().size(120.0, 32.0).child(s.build(&kit)))
            .collect::<Vec<_>>(),
    )
}

#[test]
fn cht050_cht051_cht061_sparklines_are_images_with_a_summary() {
    let mut rt = Runtime::new(false, sparklines, (200.0, 200.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    for (dark, look) in [(false, "light"), (true, "dark")] {
        let size = (SIZE.0 as f32, SIZE.1 as f32);
        let mut shown = Runtime::new(dark, sparklines, size, Env::new(dark, 1.0));
        shown.frame(0.0);
        shown.frame(1.0 / 60.0);
        write(&mut shown, &format!("j6-sparklines-{look}.png"));
    }
    let mut images = Vec::new();
    nodes(&tree, "image", &mut images);
    let found: Vec<(&str, &str)> = images
        .iter()
        .map(|n| {
            let text = |key: &str| n[key].as_str().unwrap_or_default();
            (text("name"), text("description"))
        })
        .collect();
    assert_eq!(
        found.iter().map(|f| f.0).collect::<Vec<_>>(),
        ["line", "bars", "empty", "invalid"]
    );
    assert!(
        found[0]
            .1
            .starts_with("4 values, 1 missing, smallest 1 (0)"),
        "{found:?}"
    );
    assert_eq!(found[2].1, "no values, 0 missing");
    assert_eq!(found[3].1, "");
}

#[test]
fn cht061_no_data_and_no_input_panics() {
    let huge = vec![
        Sample {
            x: -f64::MAX,
            y: Some(f64::MAX),
        },
        Sample {
            x: f64::MAX,
            y: Some(-f64::MAX),
        },
    ];
    for kind in [AxisKind::Linear, AxisKind::Log, AxisKind::Time] {
        for samples in [Vec::new(), huge.clone(), at(&[None, None])] {
            let spec = ChartSpec::new("c", axis("", kind.clone()), axis("", kind.clone()))
                .series(series("a", Mark::Line, samples));
            let Ok(chart) = ChartState::new("chart", spec) else {
                continue;
            };
            let mut app = app_of(mixed());
            app.chart = chart;
            let mut rt = run(app);
            focus_plot(&mut rt);
            for key in [
                Key::Right,
                Key::Up,
                Key::End,
                Key::PageDown,
                Key::Enter,
                Key::Escape,
            ] {
                press(&mut rt, key);
            }
            for text in ["+", "-", "0", "t", "t"] {
                typed(&mut rt, text);
            }
            let [x, y, _, _] = area(&rt);
            rt.pointer_move(x + 5.0, y + 5.0);
            settle(&mut rt);
        }
    }
}

#[test]
fn cht033_a_step_that_moves_the_window_reports_it() {
    let mut rt = run(app_of(mixed()));
    focus_plot(&mut rt);
    typed(&mut rt, "+");
    typed(&mut rt, "+");
    events(&mut rt);
    // The first step takes a value inside the window.
    press(&mut rt, Key::Right);
    assert!(events(&mut rt).is_empty(), "still within the window");
    press(&mut rt, Key::Home);
    let start = rt.state.chart.plot().viewport();
    assert_eq!(events(&mut rt), [ChartEvent::ViewportChanged(start)]);
    press(&mut rt, Key::Right);
    assert!(events(&mut rt).is_empty(), "the next value is in view");
    press(&mut rt, Key::End);
    let end = rt.state.chart.plot().viewport();
    assert!(end.x.start() > start.x.start());
    assert_eq!(events(&mut rt), [ChartEvent::ViewportChanged(end)]);
    // Extending past the edge reports the window and the selection, once each.
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    for _ in 0..10 {
        key_with(&mut rt, Key::Left, shift);
        let heard = events(&mut rt);
        let window = rt.state.chart.plot().viewport();
        if window != end {
            assert_eq!(heard.len(), 2, "{heard:?}");
            assert_eq!(heard[0], ChartEvent::ViewportChanged(window));
            assert!(matches!(heard[1], ChartEvent::SelectionChanged(Some(_))));
            return;
        }
        assert_eq!(heard.len(), 1, "{heard:?}");
    }
    panic!("the selection never left the window");
}

/// Whether a picture has a line at a point. A line of one point between two pixels colors both
/// at half strength; the lines of the grid are lighter than that.
fn dark_at(pixels: &[u8], at: [f32; 2]) -> bool {
    let at = (at[1] as usize * SIZE.0 as usize + at[0] as usize) * 4;
    pixels[at..at + 3].iter().all(|&c| c < 215)
}

#[test]
fn ple046_ple047_cht027_the_layout_of_a_plot_follows_the_rules() {
    let mut rt = run(app_of(mixed()));
    rest(&mut rt);
    let [title, legend, beside, below, area] = [
        "chart/title",
        "chart/legend/north",
        "axis-title-beside",
        "axis-title-below",
        "chart/surface/area",
    ]
    .map(|key| rect(&rt, key));
    // One left edge.
    assert_eq!([legend[0], beside[0]], [title[0]; 2]);
    let bottom = area[1] + area[3];
    let ticks = |axis: &str| -> Vec<[f32; 4]> {
        (0..40)
            .map(|i| format!("chart/surface/{axis}-tick-{i}"))
            .filter(|key| rt.find(key).is_some())
            .map(|key| rect(&rt, &key))
            .collect()
    };
    let (xs, ys) = (ticks("x"), ticks("y"));
    assert!(xs.len() >= 3 && ys.len() >= 3, "{xs:?} {ys:?}");
    let pixels = picture(&mut rt);
    // The labels of both axes are as far from their axis, with a mark in the middle of each.
    for [x, y, width, height] in xs {
        assert_eq!(y - bottom, 8.0);
        let middle = x + width / 2.0;
        let marked = (-1..=1).any(|by| dark_at(&pixels, [middle + by as f32, bottom + 2.0]));
        assert!(marked, "no mark at {middle}");
        // The title is nearer to the labels than they are to the axis.
        assert!(below[1] - (y + height) <= 5.0, "{below:?} {y} {height}");
    }
    for [x, y, width, height] in ys {
        assert!((area[0] - (x + width) - 8.0).abs() < 0.01);
        let middle = y + height / 2.0;
        let marked = (-1..=1).any(|by| dark_at(&pixels, [area[0] - 2.0, middle + by as f32]));
        assert!(marked, "no mark at {middle}");
    }
}
