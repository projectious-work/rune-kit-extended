//! Delivery charts (`delivery-charts@v1`) without a window: journeys J1 to J3. It also writes
//! pictures to `target/gallery/delivery-charts/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "charts-statistical")]

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{
    Delivery, DeliveryRange, Grain, Measure, PERCENTILES, WorkItem,
};
use rune_kit_extended::model::time::{Date, WorkCalendar};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, el, row};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    ChartState, ChartView, FlowChart, FlowEvent, FlowState, burn_down_spec, burn_up_spec,
    cycle_time_spec, delivery_notes, throughput_spec,
};
use rune_kit_extended::view::messages::Messages;

const SIZE: (u32, u32) = (800, 600);

enum Chart {
    Lines(Box<ChartState>),
    Flow(Box<FlowState>),
}

struct App {
    chart: Chart,
    delivery: Delivery,
    events: Vec<FlowEvent>,
    dark: bool,
}

fn chart_state(app: &App) -> &ChartState {
    match &app.chart {
        Chart::Lines(state) => state,
        Chart::Flow(_) => unreachable!(),
    }
}

fn chart_state_mut(app: &mut App) -> &mut ChartState {
    match &mut app.chart {
        Chart::Lines(state) => state,
        Chart::Flow(_) => unreachable!(),
    }
}

fn flow_state(app: &App) -> &FlowState {
    match &app.chart {
        Chart::Flow(state) => state,
        Chart::Lines(_) => unreachable!(),
    }
}

fn flow_state_mut(app: &mut App) -> &mut FlowState {
    match &mut app.chart {
        Chart::Flow(state) => state,
        Chart::Lines(_) => unreachable!(),
    }
}

/// The chart beside another element, with the report of the records below.
fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let chart = match app.chart {
        Chart::Lines(_) => ChartView::new(chart_state, chart_state_mut).build(app, &kit),
        Chart::Flow(_) => FlowChart::new(flow_state, flow_state_mut)
            .on_event(|a: &mut App, event, _| a.events.push(event))
            .build(app, &kit),
    };
    let boxed = col().size(760.0, 470.0).child(chart);
    col()
        .key("page")
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .child(row().padding(8.0).child(boxed).child(el().w(16.0)))
        .child(delivery_notes("notes", app.delivery.audit(), &kit))
}

fn day(month: i8, day: i8) -> Date {
    Date::new(2026, month, day).unwrap()
}

/// A sprint from Monday 2 to Friday 13 March with work added, removed and one bad record.
fn sprint() -> Delivery {
    let item = |i: u32, created: i8| WorkItem::new(Id::new(format!("T-{i}")), day(3, created));
    let mut items = Vec::new();
    for i in 0..12_u32 {
        let start = 2 + (i % 8) as i8;
        let item = item(i, 2).started(day(3, start));
        let done = start + 1 + (i % 4) as i8;
        items.push(if i < 9 {
            item.finished(day(3, done))
        } else {
            item
        });
    }
    items.push(item(12, 5).started(day(3, 6)).finished(day(3, 10)));
    items.push(item(13, 9));
    items.push(item(14, 9).reopened().started(day(3, 9)));
    items.push(item(15, 2).removed(day(3, 6)));
    items.push(item(16, 6).finished(day(3, 4)));
    let range = DeliveryRange {
        from: day(3, 2),
        to: day(3, 13),
        as_of: day(3, 11),
    };
    Delivery::new(&items, range, Measure::Items).unwrap()
}

/// Ten weeks of finished work, with one week in which nothing was finished.
fn quarter() -> Delivery {
    let start = day(1, 5).day_number();
    let date = |n: i64| Date::from_day_number(start + n).unwrap();
    let items: Vec<WorkItem> = (0..90_i64)
        .map(|i| {
            let begin = i * 7 / 10;
            let mut end = begin + 1 + (i * 13 % 11) + if i % 17 == 0 { 12 } else { 0 };
            // Week four is the one without anything finished.
            if (21..28).contains(&end) {
                end += 7;
            }
            let created = (begin - 2 - i % 9).max(0);
            WorkItem::new(Id::new(format!("Q-{i}")), date(created))
                .started(date(begin))
                .finished(date(end))
        })
        .collect();
    let range = DeliveryRange {
        from: date(0),
        to: date(69),
        as_of: date(67),
    };
    Delivery::new(&items, range, Measure::Items).unwrap()
}

fn lines(spec: rune_kit_extended::model::chart::ChartSpec) -> Chart {
    Chart::Lines(Box::new(ChartState::new("chart", spec).unwrap()))
}

fn charts(name: &str) -> (Chart, Delivery) {
    let messages = Messages::default();
    let (sprint, quarter) = (sprint(), quarter());
    let burn = sprint.burn(&WorkCalendar::default());
    match name {
        "burn-down" => (
            lines(burn_down_spec("Sprint 5", &burn, Measure::Items, &messages)),
            sprint,
        ),
        "burn-up" => (
            lines(burn_up_spec("Sprint 5", &burn, Measure::Items, &messages)),
            sprint,
        ),
        "cycle-time" => {
            let times = quarter.cycle_times(&PERCENTILES).unwrap();
            (
                lines(cycle_time_spec("Cycle time", &times, &messages)),
                quarter,
            )
        }
        "throughput" => {
            let weeks = quarter.throughput(Grain::Week);
            let spec = throughput_spec("Throughput", &weeks, Measure::Items, &messages);
            (lines(spec), quarter)
        }
        _ => {
            let flow = FlowState::new("chart", quarter.flow()).unwrap();
            (Chart::Flow(Box::new(flow)), quarter)
        }
    }
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..8 {
        rt.frame(1.0 / 60.0);
    }
}

fn run(name: &str, dark: bool) -> Runtime<App> {
    let (chart, delivery) = charts(name);
    let app = App {
        chart,
        delivery,
        events: Vec::new(),
        dark,
    };
    let mut rt = Runtime::new(app, view, (800.0, 600.0), Env::new(false, 1.0));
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

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn tree(rt: &mut Runtime<App>) -> String {
    rt.accessibility_json().to_string()
}

#[test]
fn j1_the_burn_down_shows_scope_changes_and_the_report_names_bad_records() {
    let mut rt = run("burn-down", false);
    let tree = tree(&mut rt);
    for text in [
        "Remaining",
        "Ideal",
        "Scope",
        "Added",
        "Removed",
        "Records counted: 16.",
        "Left out, finished before it was created: T-16.",
        "Reopened, shown as they stand now: T-14.",
    ] {
        assert!(tree.contains(text), "{text}\n{tree}");
    }
    click(&mut rt, "chart/plot");
    press(&mut rt, Key::Text("t".into()));
    assert!(chart_state(&rt.state).shows_table());
}

#[test]
fn j2_the_flow_is_read_day_by_day_and_as_a_table() {
    let mut rt = run("flow", false);
    let first = tree(&mut rt);
    assert!(first.contains("From 5 Jan 2026 to 13 Mar 2026."), "{first}");
    assert!(first.contains("In progress: dashed edge"), "{first}");
    click(&mut rt, "chart/plot");
    rt.state.events.clear();
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Home);
    assert_eq!(flow_state(&rt.state).current(), Some(day(1, 5)));
    press(&mut rt, Key::Right);
    press(&mut rt, Key::PageDown);
    assert_eq!(flow_state(&rt.state).current(), Some(day(1, 13)));
    press(&mut rt, Key::Left);
    press(&mut rt, Key::PageUp);
    assert_eq!(flow_state(&rt.state).current(), Some(day(1, 5)));
    press(&mut rt, Key::End);
    // Moving reports nothing; Enter does, once.
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events, [FlowEvent::Activated(day(3, 13))]);
    press(&mut rt, Key::Escape);
    assert_eq!(flow_state(&rt.state).current(), None);
    rt.state.events.clear();
    press(&mut rt, Key::Text("t".into()));
    assert_eq!(rt.state.events, [FlowEvent::TableToggled(true)]);
    let table = tree(&mut rt);
    assert!(table.contains("column-header"), "{table}");
    assert!(table.contains("5 Jan 2026"), "{table}");
    rt.state.events.clear();
    click(&mut rt, "chart/toolbar/table");
    assert_eq!(rt.state.events, [FlowEvent::TableToggled(false)]);
}

#[test]
fn j2_a_click_on_the_flow_reports_its_day_once() {
    let mut rt = run("flow", false);
    let ([x, y, width, height], _) = rt.presented("chart/surface/area").unwrap();
    let at = [x + width / 2.0, y + height / 2.0];
    rt.pointer_move(at[0], at[1]);
    rt.pointer_down(at[0], at[1]);
    rt.pointer_up(at[0], at[1]);
    settle(&mut rt);
    let [FlowEvent::Activated(date)] = rt.state.events[..] else {
        panic!("{:?}", rt.state.events);
    };
    assert_eq!(flow_state(&rt.state).current(), Some(date));
    let middle = day(2, 8);
    assert!(
        (date.day_number() - middle.day_number()).abs() <= 2,
        "{date}"
    );
}

#[test]
fn j3_cycle_times_name_their_percentiles_and_an_empty_week_is_shown() {
    let mut rt = run("cycle-time", false);
    assert!(tree(&mut rt).contains("85% within"), "{}", tree(&mut rt));
    let mut rt = run("throughput", false);
    let weeks = quarter().throughput(Grain::Week);
    assert_eq!(weeks[3].value, 0.0);
    click(&mut rt, "chart/plot");
    press(&mut rt, Key::Text("t".into()));
    let table = tree(&mut rt);
    assert!(table.contains("2026-W05"), "{table}");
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
fn save(folder: &Path, name: &str, pixels: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, pixels);
    std::fs::write(folder.join(name), png.unwrap()).unwrap();
}

#[test]
fn pictures_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/delivery-charts");
    for name in ["burn-down", "burn-up", "cycle-time", "throughput", "flow"] {
        for (dark, shade) in [(false, "light"), (true, "dark")] {
            let mut rt = run(name, dark);
            click(&mut rt, "chart/plot");
            if name == "flow" {
                for _ in 0..3 {
                    press(&mut rt, Key::PageDown);
                }
            }
            for _ in 0..40 {
                rt.frame(1.0 / 60.0);
            }
            save(&folder, &format!("{name}-{shade}.png"), &picture(&mut rt));
        }
    }
}
