//! Financial charts (`financial-charts@v1`) without a window: journeys J1 to J4. It also writes
//! pictures to `target/gallery/financial-charts/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "charts-financial")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, Loadable, ModelError};
use rune_kit_extended::model::chart::{Average, FinancialSpec, Overlay, Period};
use rune_kit_extended::model::plot::{Candle, EngineStats, PaintRole, Primitive};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{
    Cx, El, Env, Key, KeyEvent, Mods, Runtime, ScrollSpec, WheelEvent, col, el,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{FinancialChart, FinancialEvent, FinancialState};
use serde_json::Value;

const SIZE: (u32, u32) = (800, 640);
const DAY: i64 = 86_400_000;
/// Monday, 2026-03-02 UTC.
const T0: i64 = 1_772_409_600_000;

struct App {
    chart: FinancialState,
    events: Vec<FinancialEvent>,
    data: Loadable<()>,
    dark: bool,
    size: [f32; 2],
}

/// A page that scrolls, with the chart in a box of its size above much room.
fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let chart = FinancialChart::new(|a: &App| &a.chart, |a: &mut App| &mut a.chart)
        .data(app.data.clone())
        .on_event(|a: &mut App, event, _| a.events.push(event));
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

/// Working days from Monday, 2026-03-02: every fifth day is followed by a weekend. Day 3 has no
/// volume and day 4 a volume of zero.
fn days(count: usize) -> Vec<Period> {
    let mut open = 100.0;
    (0..count as i64)
        .map(|i| {
            let wave = [3.0, -2.0, 4.0, -5.0, 1.0, 6.0, -3.0, 0.0, 2.0, -4.0, 5.0];
            let close = f64::max(open + wave[i as usize % wave.len()] + 0.25, 20.0);
            let candle = Candle {
                t_ms: T0 + (i / 5 * 7 + i % 5) * DAY,
                open,
                high: open.max(close) + 2.0 + (i % 3) as f64,
                low: open.min(close) - 2.0 - (i % 2) as f64,
                close,
            };
            open = close;
            let volume = match i {
                3 => None,
                4 => Some(0.0),
                _ => Some((400 + (i * 137) % 900) as f64),
            };
            Period { candle, volume }
        })
        .collect()
}

fn spec_of(periods: Vec<Period>) -> FinancialSpec {
    let overlay = |id: &str, title: &str, average| Overlay::new(Id::new(id), title, average);
    FinancialSpec::new("Share price", periods)
        .overlay(overlay("fast", "SMA 5", Average::Simple(5)))
        .overlay(overlay("slow", "EMA 12", Average::Exponential(12)))
}

fn app_of(spec: FinancialSpec) -> App {
    App {
        chart: FinancialState::new("chart", spec).unwrap(),
        events: Vec::new(),
        data: Loadable::Ready(()),
        dark: false,
        size: [760.0, 560.0],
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

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn typed(rt: &mut Runtime<App>, text: &str) {
    press(rt, Key::Text(text.into()));
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn events(rt: &mut Runtime<App>) -> Vec<FinancialEvent> {
    std::mem::take(&mut rt.state.events)
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0
}

fn area(rt: &Runtime<App>, pane: &str) -> [f32; 4] {
    rect(rt, &format!("chart/{pane}/surface/area"))
}

/// The texts of the readout, or nothing without one.
fn readout(rt: &Runtime<App>) -> Vec<String> {
    let inside = rt
        .elements()
        .into_iter()
        .filter(|e| e.path.contains("chart%2Freadout/"));
    inside
        .filter_map(|e| {
            let details = rt.element_details(&e.path)?;
            details.displayed_text().map(str::to_owned)
        })
        .collect()
}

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
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    nodes(&tree, role, &mut out);
    out
}

fn said(rt: &mut Runtime<App>) -> Vec<String> {
    rt.take_announcements()
        .into_iter()
        .map(|(t, _)| t)
        .collect()
}

/// What the engines did.
fn steps(rt: &Runtime<App>) -> [EngineStats; 2] {
    let chart = &rt.state.chart;
    [chart.price_plot().stats(), chart.volume_plot().stats()]
}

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
fn save_both(rt: &mut Runtime<App>, name: &str) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/financial-charts");
    std::fs::create_dir_all(&folder).unwrap();
    for (dark, look) in [(false, "light"), (true, "dark")] {
        rt.state.dark = dark;
        settle(rt);
        rest(rt);
        let pixels = picture(rt);
        let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels);
        std::fs::write(folder.join(format!("{name}-{look}.png")), png.unwrap()).unwrap();
    }
    rt.state.dark = false;
    settle(rt);
}

// --- J1: read prices and volume ---

#[test]
fn fin010_fin011_fin012_the_panes_are_aligned_and_fit_what_is_in_view() {
    let mut rt = run(app_of(spec_of(days(40))));
    let (price, volume) = (area(&rt, "price"), area(&rt, "volume"));
    assert_eq!((price[0], price[2]), (volume[0], volume[2]), "same edges");
    assert!(price[3] > 2.0 * volume[3]);
    let chart = &rt.state.chart;
    assert_eq!(
        chart.price_plot().viewport().x,
        chart.volume_plot().viewport().x
    );
    assert_eq!(chart.volume_plot().viewport().y.start(), 0.0);
    assert_eq!(chart.grouping(), 1);
    // A slot for each period: the weekend takes no room.
    let x = chart.price_plot().viewport().x;
    assert_eq!((x.start(), x.end()), (-500.0, 39_500.0));
    let y = chart.price_plot().viewport().y;
    let periods = chart.spec().periods();
    assert!(
        periods
            .iter()
            .all(|p| p.candle.low > y.start() && p.candle.high < y.end())
    );
    save_both(&mut rt, "j1-plain");

    let rt = run(app_of(spec_of(days(10)).keep_gaps()));
    let x = rt.state.chart.price_plot().viewport().x;
    assert_eq!(x.end() - x.start(), 12.0 * DAY as f64, "with the weekend");
}

#[test]
fn fin014_fin015_direction_and_overlays_differ_by_more_than_color() {
    for ohlc in [false, true] {
        let spec = spec_of(days(14));
        let spec = if ohlc { spec.ohlc_bars() } else { spec };
        let mut rt = run(app_of(spec));
        let drawn = rt.state.chart.price_plot().scene().primitives().to_vec();
        let count = |wanted: PaintRole| {
            let of = |p: &&Primitive| matches!(p, Primitive::Rect { role, .. } if *role == wanted);
            drawn.iter().filter(of).count()
        };
        let facts = rt.state.chart.summary().clone();
        if ohlc {
            assert_eq!((count(PaintRole::Gain), count(PaintRole::Loss)), (0, 0));
        } else {
            assert_eq!(count(PaintRole::Loss), facts.falling);
            assert!(facts.rising > 0 && facts.falling > 0);
            assert_eq!(count(PaintRole::Gain), facts.rising + facts.unchanged);
            // The ground and the inside of each hollow body.
            assert_eq!(count(PaintRole::Background), 1 + facts.rising);
        }
        let patterns: std::collections::BTreeSet<String> = drawn
            .iter()
            .filter_map(|p| match p {
                Primitive::Polyline { pattern, .. } => Some(format!("{pattern:?}")),
                _ => None,
            })
            .collect();
        assert_eq!(patterns.len(), 2);
        let name = if ohlc { "j1-ohlc" } else { "j1-candles" };
        save_both(&mut rt, name);
    }
}

#[test]
fn fin002_fin020_fin040_one_readout_gives_the_values_of_all_panes() {
    let mut rt = run(app_of(spec_of(days(40))));
    let [left, top, width, height] = area(&rt, "volume");
    let slot = width / 40.0;
    let before = steps(&rt);
    rt.pointer_move(left + 3.5 * slot, top + height / 2.0);
    settle(&mut rt);
    let lines = readout(&rt);
    assert_eq!(lines[0], "5 Mar 2026");
    assert!(lines.contains(&"Volume: missing".to_owned()), "{lines:?}");
    assert!(lines.contains(&"SMA 5: missing".to_owned()), "warming up");
    assert!(lines.iter().any(|l| l.starts_with("Close: ")));
    save_both(&mut rt, "j1-missing");
    rt.pointer_move(left + 4.5 * slot, top + height / 2.0);
    settle(&mut rt);
    let lines = readout(&rt);
    assert_eq!(lines[0], "6 Mar 2026");
    assert!(lines.contains(&"Volume: 0".to_owned()), "{lines:?}");
    rt.pointer_move(left + 30.5 * slot, area(&rt, "price")[1] + 40.0);
    settle(&mut rt);
    let lines = readout(&rt);
    let average = lines
        .iter()
        .find_map(|l| l.strip_prefix("EMA 12: 1"))
        .unwrap();
    let places = average.split_once('.').map_or(0, |(_, after)| after.len());
    assert!(
        places <= 2,
        "rounded to the places of the prices: {lines:?}"
    );
    save_both(&mut rt, "j1-readout");
    assert_eq!(steps(&rt), before, "the engines rest");
    assert!(events(&mut rt).is_empty(), "moving reports nothing");
    rt.pointer_leave();
    rest(&mut rt);
    assert!(readout(&rt).is_empty());
}

// --- J2: move through time ---

fn both(rt: &Runtime<App>) -> (f64, f64) {
    let price = rt.state.chart.price_plot().viewport().x;
    assert_eq!(price, rt.state.chart.volume_plot().viewport().x, "linked");
    (price.start(), price.end())
}

#[test]
fn fin021_fin023_fin024_drag_and_wheel_move_both_panes() {
    let mut rt = run(app_of(spec_of(days(60))));
    let [left, top, width, height] = area(&rt, "volume");
    let (x, y) = (left + width / 2.0, top + height / 2.0);
    let wheel = WheelEvent::new(0.0, -100.0).at(x, y);
    let all = both(&rt);
    rt.wheel_event(wheel);
    rest(&mut rt);
    assert_eq!(both(&rt), all, "without the focus the page scrolls");
    assert!(rt.scroll_offset_f64("page").unwrap().1 > 0.0);
    rt.wheel_event(WheelEvent::new(0.0, 500.0).at(x, y));
    rest(&mut rt);

    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert!(events(&mut rt).is_empty(), "a click changes nothing");
    rt.wheel_event(WheelEvent::new(0.0, 100.0).at(x, y));
    rest(&mut rt);
    let zoomed = both(&rt);
    assert_ne!(zoomed, all);
    assert!(matches!(
        events(&mut rt)[..],
        [FinancialEvent::ViewportChanged { .. }]
    ));

    for pane in ["price", "volume"] {
        let [left, top, width, height] = area(&rt, pane);
        let (x, y) = (left + width / 2.0, top + height / 2.0);
        let before = both(&rt);
        rt.pointer_down(x, y);
        for step in [20.0, 40.0, 60.0] {
            rt.pointer_move(x + step, y);
            settle(&mut rt);
        }
        rt.pointer_up(x + 60.0, y);
        settle(&mut rt);
        assert!(both(&rt).0 < before.0, "{pane}: earlier periods");
        assert!(matches!(
            events(&mut rt)[..],
            [FinancialEvent::ViewportChanged { .. }]
        ));
    }
    // Never beyond the data.
    let [left, top, width, _] = area(&rt, "price");
    rt.pointer_down(left + 10.0, top + 10.0);
    rt.pointer_move(left + width * 20.0, top + 10.0);
    rt.pointer_up(left + width * 20.0, top + 10.0);
    settle(&mut rt);
    assert_eq!(both(&rt).0, all.0);
    save_both(&mut rt, "j2-zoomed");
}

#[test]
fn fin022_fin023_fin031_every_action_has_a_key() {
    let mut rt = run(app_of(spec_of(days(40))));
    click(&mut rt, "chart/plot");
    events(&mut rt);
    said(&mut rt);
    press(&mut rt, Key::Home);
    let spoken = said(&mut rt).join(" ");
    assert!(spoken.starts_with("2 Mar 2026. Open: 100"), "{spoken}");
    press(&mut rt, Key::Right);
    assert_eq!(readout(&rt)[0], "3 Mar 2026");
    press(&mut rt, Key::End);
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Enter);
    assert_eq!(
        events(&mut rt),
        [FinancialEvent::Activated {
            first: 38,
            last: 38
        }]
    );
    let all = both(&rt);
    typed(&mut rt, "+");
    typed(&mut rt, "+");
    let zoomed = both(&rt);
    assert!((zoomed.1 - zoomed.0 - (all.1 - all.0) / 4.0).abs() < 1.0);
    press(&mut rt, Key::PageUp);
    assert!(both(&rt).0 < zoomed.0);
    assert_eq!(events(&mut rt).len(), 3, "one event each");
    // The current mark is brought into view.
    press(&mut rt, Key::Left);
    let chart = &rt.state.chart;
    let (first, last) = chart.shown_periods().unwrap();
    assert!((first..=last).contains(&37), "{first} {last}");
    save_both(&mut rt, "j2-keyboard");
    events(&mut rt);
    typed(&mut rt, "0");
    assert_eq!(both(&rt), all);
    for _ in 0..12 {
        typed(&mut rt, "+");
    }
    let (from, to) = both(&rt);
    assert_eq!(to - from, 5000.0, "never fewer than 5 periods");
    rt.pointer_leave();
    press(&mut rt, Key::Escape);
    rest(&mut rt);
    assert!(readout(&rt).is_empty());
}

#[test]
fn fin022_the_buttons_toggle_overlays_and_the_table() {
    let mut rt = run(app_of(spec_of(days(40))));
    let lines = |rt: &Runtime<App>| {
        let drawn = rt.state.chart.price_plot().scene().primitives();
        drawn
            .iter()
            .filter(|p| matches!(p, Primitive::Polyline { .. }))
            .count()
    };
    assert_eq!(lines(&rt), 2);
    click(&mut rt, "chart/legend/fast");
    assert_eq!(lines(&rt), 1);
    assert_eq!(
        events(&mut rt),
        [FinancialEvent::OverlayToggled {
            id: Id::new("fast"),
            shown: false
        }]
    );
    click(&mut rt, "chart/toolbar/table");
    assert_eq!(events(&mut rt), [FinancialEvent::TableToggled(true)]);
    let columns = of_role(&rt, "column-header");
    assert_eq!(columns.len(), 9, "{columns:?}");
    let cells: Vec<String> = of_role(&rt, "cell")
        .iter()
        .map(|c| c["name"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert!(cells.iter().any(|c| c == "missing"));
    assert!(cells.iter().any(|c| c == "Falling"));
    save_both(&mut rt, "j4-table");
    click(&mut rt, "chart/toolbar/table");
    assert!(rt.find("chart/price").is_some());
}

// --- J3: many periods ---

#[test]
fn fin004_fin005_fin013_many_periods_keep_their_extremes() {
    let mut periods = days(5000);
    periods[1234].candle.high = 9_000.0;
    periods[4321].candle.low = 1.0;
    let mut rt = run(app_of(spec_of(periods)));
    let chart = &rt.state.chart;
    let group = chart.grouping();
    assert!(group > 1);
    let width = area(&rt, "price")[2];
    let drawn = chart.price_plot().scene().primitives();
    let bodies: Vec<f32> = drawn
        .iter()
        .filter_map(|p| match p {
            Primitive::Rect {
                rect,
                role: PaintRole::Gain | PaintRole::Loss,
            } => Some(rect[2]),
            _ => None,
        })
        .collect();
    assert!(
        bodies.len() <= (width / 7.0) as usize + 2,
        "{}",
        bodies.len()
    );
    assert!(bodies.iter().all(|&w| w > 4.0), "{bodies:?}");
    let y = chart.price_plot().viewport().y;
    assert!(y.end() > 9_000.0 && y.start() < 1.0);
    let spoken = of_role(&rt, "application")[0]["description"].to_string();
    assert!(
        spoken.contains("Highest 9,000") && spoken.contains("lowest 1 "),
        "{spoken}"
    );
    // Panning keeps the grouping, and so the marks.
    click(&mut rt, "chart/plot");
    typed(&mut rt, "+");
    let group = rt.state.chart.grouping();
    let before = steps(&rt)[0].data;
    press(&mut rt, Key::PageUp);
    assert_eq!(rt.state.chart.grouping(), group);
    assert_eq!(steps(&rt)[0].data, before, "no marks built anew");
    press(&mut rt, Key::Home);
    let lines = readout(&rt);
    assert!(lines[0].contains(" periods)"), "{lines:?}");
    save_both(&mut rt, "j3-many");
}

// --- J4: without sight, and new data ---

#[test]
fn fin030_fin033_the_summary_states_facts() {
    let rt = run(app_of(spec_of(days(20))));
    let chart = &of_role(&rt, "application")[0];
    assert_eq!(chart["name"], "Share price");
    let text = chart["description"].as_str().unwrap();
    for part in [
        "20 periods from 2 Mar 2026 to 27 Mar 2026.",
        "First open 100,",
        "Periods without volume: 1.",
        "SMA 5: last ",
        "no value for the first 4 periods",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
}

#[test]
fn fin001_fin025_new_data_keep_the_view_and_invalid_ones_change_nothing() {
    let mut rt = run(app_of(spec_of(days(40))));
    let chart = &mut rt.state.chart;
    assert!(chart.show_periods(10, 19));
    let held = chart.clone();
    let mut bad = days(40);
    bad[7].candle.high = bad[7].candle.low - 1.0;
    assert_eq!(
        chart.set_spec(spec_of(bad)),
        Err(ModelError::InvalidCandle { index: 7 })
    );
    assert_eq!(chart.price_plot().viewport(), held.price_plot().viewport());
    assert_eq!(chart.spec(), held.spec());

    chart.set_spec(spec_of(days(50))).unwrap();
    assert_eq!(chart.shown_periods(), Some((10, 19)), "kept");
    chart.show_periods(40, 49);
    chart.set_spec(spec_of(days(53))).unwrap();
    assert_eq!(chart.shown_periods(), Some((43, 52)), "follows the end");
    chart.show_all();
    chart.set_spec(spec_of(days(60))).unwrap();
    assert_eq!(chart.shown_periods(), Some((0, 59)), "still all");
}

#[test]
fn fin042_odd_data_and_small_boxes_do_not_panic() {
    let flat = |t_ms| Period {
        candle: Candle {
            t_ms,
            open: 5.0,
            high: 5.0,
            low: 5.0,
            close: 5.0,
        },
        volume: None,
    };
    let huge = |t_ms| Period {
        candle: Candle {
            t_ms,
            open: f64::MAX / 2.0,
            high: f64::MAX,
            low: -f64::MAX,
            close: 0.0,
        },
        volume: Some(f64::MAX),
    };
    let cases = [
        Vec::new(),
        vec![flat(0)],
        vec![huge(i64::MIN), huge(i64::MAX)],
    ];
    for periods in cases {
        for spec in [
            spec_of(periods.clone()),
            spec_of(periods.clone()).keep_gaps(),
        ] {
            let mut rt = run(app_of(spec));
            click(&mut rt, "chart/plot");
            for key in [Key::End, Key::Left, Key::PageUp, Key::Enter] {
                press(&mut rt, key);
            }
            typed(&mut rt, "+");
            typed(&mut rt, "-");
            typed(&mut rt, "t");
        }
    }
    let mut app = app_of(spec_of(days(20)));
    app.size = [110.0, 90.0];
    let mut rt = run(app);
    assert!(rt.find("chart/toolbar").is_none() && rt.find("chart/legend").is_none());
    save_both(&mut rt, "j4-small");
    rt.state.data = Loadable::Empty;
    settle(&mut rt);
    assert!(rt.find("chart/plot").is_none());
}

/// The rectangles of rising bodies in the price pane.
fn rising_bodies(chart: &FinancialState) -> Vec<[f32; 4]> {
    let drawn = chart.price_plot().scene().primitives();
    drawn
        .iter()
        .filter_map(|p| match p {
            Primitive::Rect {
                rect,
                role: PaintRole::Gain,
            } => Some(*rect),
            _ => None,
        })
        .collect()
}

#[test]
fn fin016_a_small_rise_with_a_wick_is_tall_enough_for_its_outline() {
    let periods: Vec<Period> = (0..10)
        .map(|i| Period {
            candle: Candle {
                t_ms: T0 + i * DAY,
                open: 100.0,
                high: 150.0,
                low: 50.0,
                close: 100.01,
            },
            volume: None,
        })
        .collect();
    let rt = run(app_of(spec_of(periods)));
    let bodies = rising_bodies(&rt.state.chart);
    assert_eq!(bodies.len(), 10);
    assert!(bodies.iter().all(|r| r[3] >= 3.5), "{bodies:?}");
}

#[test]
fn the_borders_and_focus_rings_of_the_buttons_have_room_in_the_chart() {
    let rt = run(app_of(spec_of(days(40))));
    let chart = rect(&rt, "chart");
    for key in ["chart/toolbar/zoom-in", "chart/legend/fast"] {
        let button = rect(&rt, key);
        // The chart clips at its edge, and a focus ring is two points wide.
        assert!(button[0] >= chart[0] + 2.0, "{key}: {button:?} {chart:?}");
    }
    let (toolbar, first) = (
        rect(&rt, "chart/toolbar"),
        rect(&rt, "chart/toolbar/zoom-in"),
    );
    assert!(first[1] >= toolbar[1] + 2.0, "{first:?} {toolbar:?}");
}

#[test]
fn fin032_the_table_builds_only_the_rows_near_the_view() {
    let mut rt = run(app_of(spec_of(days(5000))));
    click(&mut rt, "chart/plot");
    typed(&mut rt, "t");
    let rows = of_role(&rt, "row").len();
    assert!(rows > 3 && rows < 100, "{rows} rows of 5000");
}

#[test]
fn fin041_the_work_of_a_frame_depends_on_what_is_in_view() {
    let shown = |count: usize| {
        let mut rt = run(app_of(spec_of(days(count))));
        assert!(rt.state.chart.show_periods(100, 119));
        settle(&mut rt);
        let chart = &rt.state.chart;
        (
            chart.grouping(),
            chart.price_plot().scene().primitives().len(),
        )
    };
    let (small, large) = (shown(200), shown(5000));
    assert_eq!(small.0, 1);
    assert_eq!(large.0, 1);
    // The same periods in view cost the same, give or take a grid line.
    assert!(large.1 <= small.1 + 8, "{small:?} {large:?}");
}

/// The labels of the time axis, which stand below the plot.
fn times(rt: &Runtime<App>) -> Vec<String> {
    let all = rt.elements().into_iter();
    let shown = all.filter_map(|e| {
        let details = rt.element_details(&e.path)?;
        details.displayed_text().map(str::to_owned)
    });
    shown
        .filter(|text| text.contains(":0") || text.contains(" Mar") || text.contains(" Apr"))
        .collect()
}

#[test]
fn ple007_periods_of_hours_name_the_day_where_it_changes() {
    const HOUR: i64 = 3_600_000;
    let mut all = days(80);
    for (i, period) in (0_i64..).zip(&mut all) {
        let day = i / 8;
        period.candle.t_ms = T0 + (day / 5 * 7 + day % 5) * DAY + (9 + i % 8) * HOUR;
    }
    let found = times(&run(app_of(spec_of(all))));
    assert!(found[0].starts_with("2 Mar 09:00"), "{found:?}");
    let named = found.iter().filter(|text| text.contains("Mar")).count();
    assert!(named >= 3, "{found:?}");
}

#[test]
fn ple007_days_from_local_midnight_stay_days_when_the_clock_changes() {
    const HOUR: i64 = 3_600_000;
    let mut all = days(60);
    for (i, period) in (0_i64..).zip(&mut all) {
        let ahead = if i < 28 { HOUR } else { 2 * HOUR };
        period.candle.t_ms = T0 + i * DAY - ahead;
    }
    let found = times(&run(app_of(spec_of(all))));
    assert!(found.len() >= 3, "{found:?}");
    assert!(found.iter().all(|text| !text.contains(':')), "{found:?}");
}
