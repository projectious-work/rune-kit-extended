//! `table-columns@v1`: texts in cells and the edges that change the width of a column, in every view
//! that has them. The pivot has its own file.

use std::sync::Arc;

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, ChartSpec, FlowGraph, FlowLink, FlowNode, Hierarchy, HierarchyItem, Mark,
    Series,
};
use rune_kit_extended::model::map::{MapRegion, MapShapes, MapSpec};
use rune_kit_extended::model::plan::{
    Assignment, CapacityRules, Lane, Plan, Portfolio, Project, Resource, Scenario, Task,
};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::model::schedule::{Appointment, Bookable, Schedule, When};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::model::viewers::FileEntry;
use rune_kit_extended::rune::{
    Cx, Direction, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime, el,
};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::charts::{
    ChartState, ChartView, HierarchyChart, HierarchyState, SankeyChart, SankeyState,
};
use rune_kit_extended::view::editor::{BlockEditor, BlockEditorState};
use rune_kit_extended::view::files::{FileManager, FileManagerState};
use rune_kit_extended::view::map::{MapState, MapView};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::Crumb;
use rune_kit_extended::view::planning::{
    CapacityState, CapacityView, GanttState, GanttView, PortfolioMode, PortfolioState,
    PortfolioView, ResourceState, ResourceView, RoadmapState, RoadmapView,
};
use rune_kit_extended::view::schedule::{BookingState, BookingView};

use crate::fixture::{App, has_state, id, middle, open, order_columns, orders, says};
use crate::picture::Picture;
use crate::support::{nodes, settle, swipe};

#[derive(Clone, Copy, PartialEq)]
enum Which {
    Chart,
    Treemap,
    Flows,
    Map,
    Gantt,
    Roadmap,
    Resources,
    Capacity,
    Bookings,
    Portfolio,
    Files,
    Blocks,
}

/// One view of each kind; the window shows one of them, whose key is `v`.
struct Shown {
    which: Which,
    from_right: bool,
    chart: ChartState,
    treemap: HierarchyState,
    flows: SankeyState,
    map: MapState,
    gantt: GanttState,
    roadmap: RoadmapState,
    resources: ResourceState,
    capacity: CapacityState,
    bookings: BookingState,
    portfolio: PortfolioState,
    files: FileManagerState,
    blocks: BlockEditorState,
}

const ROOM: (f32, f32) = (800.0, 480.0);

fn on(text: &str) -> Date {
    Date::parse(text).unwrap()
}

/// A chart of these names with one bar for each of the series.
fn chart(names: &[String], series: usize) -> ChartState {
    let names: Arc<[String]> = names.into();
    let count = names.len();
    let x = AxisSpec::new("City", AxisKind::Categories(names));
    let mut spec = ChartSpec::new("Sales", x, AxisSpec::new("Pieces", AxisKind::Linear));
    for at in 0..series {
        let samples: Vec<_> = (0_u32..)
            .take(count)
            .map(|x| Sample {
                x: f64::from(x),
                y: Some(f64::from(x) + 1.0),
            })
            .collect();
        let name = format!("Series {at}");
        spec = spec.series(Series::new(
            id(&format!("s{at}")),
            name,
            Mark::Bars,
            samples,
        ));
    }
    let mut chart = ChartState::new("v", spec).unwrap();
    chart.set_table(true);
    chart
}

fn plan() -> Plan {
    let days = |name: &str, title: &str, from: &str, to: &str| {
        Task::days(id(name), title, on(from), on(to))
    };
    let tasks = vec![
        days("t1", "Draw the plan", "2026-03-02", "2026-03-06"),
        days("t2", "Build the house", "2026-03-09", "2026-03-20"),
    ];
    let people = vec![
        Resource::new(id("ann"), "Ann", 480),
        Resource::new(id("bob"), "Bob", 480),
    ];
    let work = vec![
        Assignment::share(id("w1"), id("t1"), id("ann"), 1_000),
        Assignment::share(id("w2"), id("t2"), id("bob"), 500),
    ];
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    plan.with_resources(people, work).unwrap()
}

fn rules() -> CapacityRules {
    CapacityRules {
        calendar: rune_kit_extended::model::time::WorkCalendar::default(),
        groups: Vec::new(),
        allocations: Vec::new(),
    }
}

fn treemap() -> HierarchyState {
    let items = vec![
        HierarchyItem::new("a", "North").value(4.0),
        HierarchyItem::new("b", "South").value(6.0),
    ];
    let mut state = HierarchyState::new("v", "Area", Hierarchy::new(items).unwrap());
    state.set_table(true);
    state
}

fn flows() -> SankeyState {
    let nodes = vec![FlowNode::new("a", "Mill"), FlowNode::new("b", "Shop")];
    let links = vec![FlowLink::new("a", "b", 5.0)];
    let mut state = SankeyState::new("v", "Goods", FlowGraph::new(nodes, links).unwrap());
    state.set_table(true);
    state
}

fn map() -> MapState {
    let square = |left: f64| {
        let right = left + 10.0;
        vec![vec![
            [left, 0.0],
            [right, 0.0],
            [right, 10.0],
            [left, 10.0],
            [left, 0.0],
        ]]
    };
    let regions = vec![
        MapRegion::new("a", "Westland").polygon(square(0.0)),
        MapRegion::new("b", "Eastland").polygon(square(10.0)),
    ];
    let spec = MapSpec::new("People", MapShapes::new(regions).unwrap());
    let spec = spec.values("People", [("a", 5.0), ("b", 7.0)]);
    let mut state = MapState::new("v", spec).unwrap();
    state.set_table(true);
    state
}

fn bookings() -> BookingState {
    let when = When::day(on("2026-03-03")).unwrap();
    let booked = Appointment::new("m1", "Visit", when).resources(["car"]);
    let schedule = Schedule::new(vec![booked]).unwrap();
    let things = vec![Bookable::new("car", "Car"), Bookable::new("van", "Van")];
    BookingState::new("v", schedule, things, Zone::utc())
}

fn files() -> FileManagerState {
    let entries = vec![
        FileEntry::folder("docs", "Documents").changed(1, "Monday"),
        FileEntry::file("a", "Plan.txt", 1_200).changed(2, "Tuesday"),
    ];
    FileManagerState::new(Crumb::new(id("root"), "Home"), Loadable::Ready(entries)).unwrap()
}

fn shown(which: Which) -> Shown {
    let zone = Zone::utc;
    let project = Project::new(id("p"), "House", plan());
    let scenario = |name: &str| {
        let portfolio = Portfolio::new(vec![project.clone()]).unwrap();
        Scenario::new(id(name), format!("Plan {name}"), portfolio)
    };
    let scenarios = vec![scenario("one"), scenario("two")];
    let mut roadmap = RoadmapState::new("v", plan(), zone());
    roadmap.set_lanes(Some(vec![Lane {
        title: "Ground".to_owned(),
        tasks: vec![id("t1"), id("t2")],
    }]));
    let mut blocks = BlockEditorState::new("v");
    let table = "| City | Pieces |\n|---|---|\n| Bonn | 3 |\n| Ulm | 4 |\n";
    blocks.open_markdown(table).unwrap();
    let names = ["Bonn", "Ulm", "Jena"].map(str::to_owned);
    Shown {
        which,
        from_right: false,
        chart: chart(&names, 2),
        treemap: treemap(),
        flows: flows(),
        map: map(),
        gantt: GanttState::new("v", plan(), zone()),
        roadmap,
        resources: ResourceState::new("v", plan(), zone()),
        capacity: CapacityState::new("v", plan(), zone(), rules()).unwrap(),
        bookings: bookings(),
        portfolio: PortfolioState::new("v", scenarios, zone(), rules()).unwrap(),
        files: files(),
        blocks,
    }
}

fn view(s: &Shown, _: &mut Cx<Shown>) -> El {
    let kit = Kit::neutral(false);
    let mut layer = Vec::new();
    let one = match s.which {
        Which::Chart => ChartView::new(|s: &Shown| &s.chart, |s| &mut s.chart).build(s, &kit),
        Which::Treemap => {
            HierarchyChart::new(|s: &Shown| &s.treemap, |s| &mut s.treemap).build(s, &kit)
        }
        Which::Flows => SankeyChart::new(|s: &Shown| &s.flows, |s| &mut s.flows).build(s, &kit),
        Which::Map => MapView::new(|s: &Shown| &s.map, |s| &mut s.map).build(s, &kit),
        Which::Gantt => {
            GanttView::new("Plan", |s: &Shown| &s.gantt, |s| &mut s.gantt).build(s, &kit)
        }
        Which::Roadmap => {
            RoadmapView::new("Plan", |s: &Shown| &s.roadmap, |s| &mut s.roadmap).build(s, &kit)
        }
        Which::Resources => {
            ResourceView::new("Plan", |s: &Shown| &s.resources, |s| &mut s.resources).build(s, &kit)
        }
        Which::Capacity => {
            CapacityView::new("Plan", |s: &Shown| &s.capacity, |s| &mut s.capacity).build(s, &kit)
        }
        Which::Bookings => {
            BookingView::new("Plan", |s: &Shown| &s.bookings, |s| &mut s.bookings).build(s, &kit)
        }
        Which::Portfolio => {
            PortfolioView::new("Plan", |s: &Shown| &s.portfolio, |s| &mut s.portfolio)
                .build(s, &kit)
        }
        Which::Files => FileManager::new("v", "Files", |s: &Shown| &s.files, |s| &mut s.files)
            .build(s, &kit, &mut layer),
        Which::Blocks => {
            BlockEditor::new(|s: &Shown| &s.blocks, |s| &mut s.blocks).build(s, &kit, &mut layer)
        }
    };
    let base = el().w_full().h_full().child(one);
    let base = if s.from_right {
        base.dir(Direction::Rtl)
    } else {
        base
    };
    rune_kit::root(base, layer)
}

fn open_shown(shown: Shown) -> Runtime<Shown> {
    let mut rt = Runtime::new(shown, view, ROOM, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

/// The edges whose key contains `part`, from left to right.
fn edges(rt: &Runtime<Shown>, part: &str) -> Vec<ElementInfo> {
    let mut all: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|one| !one.exiting && one.role == "separator")
        .filter(|one| one.path.contains(part) && one.path.contains("edge"))
        .collect();
    all.sort_by(|a, b| a.rect[0].total_cmp(&b.rect[0]));
    all
}

/// Where the first edge with this key stands.
fn stand(rt: &Runtime<Shown>, part: &str) -> f32 {
    let all = edges(rt, part);
    middle(all.first().unwrap_or_else(|| panic!("no edge {part}")).rect).0
}

fn reach(rt: &mut Runtime<Shown>, part: &str) {
    for _ in 0..120 {
        if edges(rt, part).first().is_some_and(|one| one.focused) {
            return;
        }
        press(rt, Key::Tab, Mods::NONE);
    }
    panic!("Tab does not reach {part}");
}

fn press(rt: &mut Runtime<Shown>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn near(rt: &Runtime<Shown>, part: &str, expected: f32) {
    let now = stand(rt, part);
    assert!(
        (now - expected).abs() < 1.0,
        "{part} stands at {now}, not {expected}"
    );
}

/// `TCW-010` to `TCW-012`: the keys, the pointer and a double press at the first edge of a view.
/// `least` is the least width of its column where that begins at the left side of the view.
fn edge_works(rt: &mut Runtime<Shown>, part: &str, least: Option<f32>) {
    let start = stand(rt, part);
    reach(rt, part);
    press(rt, Key::Right, Mods::NONE);
    near(rt, part, start + 16.0);
    press(rt, Key::Right, Mods::SHIFT);
    near(rt, part, start + 80.0);
    press(rt, Key::Left, Mods::SHIFT);
    press(rt, Key::Left, Mods::NONE);
    near(rt, part, start);
    press(rt, Key::Right, Mods::NONE);
    press(rt, Key::Enter, Mods::NONE);
    near(rt, part, start);
    press(rt, Key::Home, Mods::NONE);
    let smallest = stand(rt, part);
    assert!(smallest <= start + 1.0);
    if let Some(least) = least {
        // The edge is a few points wide, and the view may have a margin.
        assert!(
            (least - 6.0..=least + 24.0).contains(&smallest),
            "{smallest} {least}"
        );
    }
    press(rt, Key::Left, Mods::NONE);
    near(rt, part, smallest);
    press(rt, Key::Enter, Mods::NONE);
    near(rt, part, start);
    let from = middle(edges(rt, part)[0].rect);
    pull(rt, from, from.0 + 50.0);
    let held = stand(rt, part);
    assert!(
        (38.0..=51.0).contains(&(held - start)),
        "it follows: {start} {held}"
    );
    rt.pointer_up(from.0 + 50.0, from.1);
    settle(rt);
    near(rt, part, held);
    let (x, y) = middle(edges(rt, part)[0].rect);
    for _ in 0..2 {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    settle(rt);
    near(rt, part, start);
}

/// Pulls with the pointer and holds.
fn pull(rt: &mut Runtime<Shown>, (from, y): (f32, f32), to: f32) {
    rt.pointer_move(from, y);
    rt.pointer_down(from, y);
    for step in 1..=10_u8 {
        rt.pointer_move(from + (to - from) * f32::from(step) / 10.0, y);
        rt.frame(1.0 / 60.0);
    }
    rt.invalidate();
    rt.frame(1.0 / 60.0);
}

/// `TCW-020`, `TCW-010` to `TCW-012`, RJ1 and RJ2: the table in the place of a chart.
#[test]
fn tcw020_the_table_of_a_chart_has_edges() {
    edge_works(
        &mut open_shown(shown(Which::Chart)),
        "v/table/edge/",
        Some(40.0),
    );
}

/// `TCW-020`: the table in the place of a treemap.
#[test]
fn tcw020_the_table_of_a_treemap_has_edges() {
    edge_works(
        &mut open_shown(shown(Which::Treemap)),
        "v/table/edge/",
        Some(40.0),
    );
}

/// `TCW-020`: the table in the place of flows.
#[test]
fn tcw020_the_table_of_flows_has_edges() {
    edge_works(
        &mut open_shown(shown(Which::Flows)),
        "v/table/edge/",
        Some(40.0),
    );
}

/// `TCW-020`: the table in the place of a map.
#[test]
fn tcw020_the_table_of_a_map_has_edges() {
    edge_works(
        &mut open_shown(shown(Which::Map)),
        "v/table/edge/",
        Some(40.0),
    );
}

/// `TCW-020`: the columns of the Gantt view.
#[test]
fn tcw020_the_gantt_view_has_edges() {
    edge_works(&mut open_shown(shown(Which::Gantt)), "v/column/", None);
}

/// `TCW-020`, RJ3.1: the names beside the axis of roadmap, resources, capacity, bookings and
/// portfolio, which have at least 60 points.
#[test]
fn tcw020_names_beside_an_axis_have_an_edge() {
    for which in [
        Which::Roadmap,
        Which::Resources,
        Which::Capacity,
        Which::Bookings,
        Which::Portfolio,
    ] {
        edge_works(&mut open_shown(shown(which)), "v/edge", Some(60.0));
    }
}

/// `TCW-020`: the table of a capacity view.
#[test]
fn tcw020_the_table_of_a_capacity_has_edges() {
    let mut rt = open_shown(shown(Which::Capacity));
    let words = Kit::neutral(false)
        .ext::<Messages>()
        .into_owned()
        .capacity_table;
    let all = rt.elements();
    let button = all.iter().find(|one| {
        one.accessible_name
            .as_deref()
            .is_some_and(|name| says(&words, name))
            && one.focusable
    });
    let (x, y) = middle(button.expect("a control for the table").rect);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    edge_works(&mut rt, "v/table/column/", None);
}

/// `TCW-020`: the scenarios of a portfolio side by side.
#[test]
fn tcw020_scenarios_side_by_side_have_edges() {
    let mut shown = shown(Which::Portfolio);
    shown.portfolio.set_mode(PortfolioMode::Scenarios);
    edge_works(&mut open_shown(shown), "v/column/", None);
}

/// `TCW-020`, `TCW-014`: the list of files; its names have at least 120 points and take from what
/// stands beside them, so that the last columns stay where they are.
#[test]
fn tcw020_the_list_of_files_has_edges() {
    let mut rt = open_shown(shown(Which::Files));
    edge_works(&mut rt, "v/edge/name", None);
    let (name, size) = (stand(&rt, "v/edge/name"), stand(&rt, "v/edge/size"));
    assert!(name < size);
    reach(&mut rt, "v/edge/name");
    press(&mut rt, Key::Left, Mods::NONE);
    near(&rt, "v/edge/name", name - 16.0);
    near(&rt, "v/edge/size", size);
}

/// `TCW-020`: the tables of the block editor.
#[test]
fn tcw020_a_table_of_the_block_editor_has_edges() {
    edge_works(&mut open_shown(shown(Which::Blocks)), "/edge/", None);
}

/// `TCW-010`: a drag that is cancelled gives back the width from before; a finger pulls too.
#[test]
fn tcw010_a_cancelled_drag_changes_nothing() {
    let mut rt = open_shown(shown(Which::Chart));
    let part = "v/table/edge/";
    let start = stand(&rt, part);
    let from = middle(edges(&rt, part)[0].rect);
    pull(&mut rt, from, from.0 + 50.0);
    assert!(stand(&rt, part) > start + 20.0);
    rt.cancel_pointer();
    settle(&mut rt);
    near(&rt, part, start);
    swipe(&mut rt, from, (from.0 + 80.0, from.1), 10.0);
    settle(&mut rt);
    let now = stand(&rt, part) - start;
    assert!((40.0..=81.0).contains(&now), "a finger: {now}");
}

/// `TCW-011`: a double press gives back the width of the view, after a key and after a drag.
#[test]
fn tcw011_a_double_press_gives_back_the_width() {
    let mut rt = open_shown(shown(Which::Chart));
    let part = "v/table/edge/0";
    let start = stand(&rt, part);
    for drag in [false, true] {
        let (x, y) = middle(edges(&rt, part)[0].rect);
        if drag {
            pull(&mut rt, (x, y), x + 50.0);
            rt.pointer_up(x + 50.0, y);
        } else {
            reach(&mut rt, part);
            press(&mut rt, Key::Right, Mods::SHIFT);
        }
        settle(&mut rt);
        assert!(
            (stand(&rt, part) - start).abs() > 20.0,
            "it is another width"
        );
        let (x, y) = middle(edges(&rt, part)[0].rect);
        rt.pointer_move(x, y);
        for _ in 0..2 {
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(1.0 / 60.0);
        }
        settle(&mut rt);
        near(&rt, part, start);
    }
}

/// `TCW-012`: from right to left the arrows are mirrored: Left makes the column wider.
#[test]
fn tcw012_arrows_are_mirrored_from_right_to_left() {
    let mut shown = shown(Which::Chart);
    shown.from_right = true;
    let mut rt = open_shown(shown);
    let last = |rt: &Runtime<Shown>| {
        let all = edges(rt, "v/table/edge/");
        all.last()
            .map(|one| (middle(one.rect).0, one.focused))
            .unwrap()
    };
    let (start, _) = last(&rt);
    for _ in 0..120 {
        if last(&rt).1 {
            break;
        }
        press(&mut rt, Key::Tab, Mods::NONE);
    }
    assert!(last(&rt).1, "the edge of the first column has the focus");
    press(&mut rt, Key::Left, Mods::NONE);
    assert!((last(&rt).0 - (start - 16.0)).abs() < 1.0);
    press(&mut rt, Key::Right, Mods::NONE);
    assert!((last(&rt).0 - start).abs() < 1.0);
}

/// `TCW-013`: assistive technology gets a separator with the title of the column and its width.
#[test]
fn tcw013_the_edge_is_a_named_separator() {
    let mut rt = open_shown(shown(Which::Chart));
    let all = nodes(&mut rt);
    let found: Vec<_> = all
        .iter()
        .filter(|one| one["role"] == "splitter")
        .filter(|one| {
            one["name"]
                .as_str()
                .is_some_and(|name| name.contains("City"))
        })
        .collect();
    assert_eq!(found.len(), 1, "{all:#?}");
    let [now, least, most] = range(found[0]);
    assert!(least < now && now < most, "{now} {least} {most}");
}

/// The width of a separator, the least and the largest one, as assistive technology gets them.
fn range(node: &serde_json::Value) -> [f64; 3] {
    [0, 1, 2].map(|at| {
        let number = node["range"][at].as_f64();
        number.unwrap_or_else(|| panic!("its width and range: {node}"))
    })
}

/// The range of the edge that has the focus.
fn focused_range(rt: &mut Runtime<Shown>) -> [f64; 3] {
    let all = nodes(rt);
    let found = all
        .iter()
        .find(|one| one["role"] == "splitter" && has_state(one, "focused"));
    range(found.unwrap_or_else(|| panic!("no edge has the focus: {all:#?}")))
}

/// Catalog `range`: 40 to 2,000 points; names beside an axis from 60, names of files from 120 and
/// the other columns of their list from 56.
#[test]
fn tcw012_widths_stay_in_their_range() {
    for (which, part, least) in [
        (Which::Chart, "v/table/edge/", 40.0),
        (Which::Resources, "v/edge", 60.0),
        (Which::Files, "v/edge/name", 120.0),
        (Which::Files, "v/edge/size", 56.0),
    ] {
        let mut rt = open_shown(shown(which));
        reach(&mut rt, part);
        press(&mut rt, Key::Home, Mods::NONE);
        press(&mut rt, Key::Left, Mods::NONE);
        let [now, lowest, _] = focused_range(&mut rt);
        assert!((now - least).abs() < 0.6, "{part}: {now}");
        assert!((lowest - least).abs() < 0.6, "{part}: {lowest}");
    }
    let mut rt = open_shown(shown(Which::Chart));
    reach(&mut rt, "v/table/edge/");
    for _ in 0..34 {
        press(&mut rt, Key::Right, Mods::SHIFT);
    }
    let [now, _, highest] = focused_range(&mut rt);
    assert!((now - 2_000.0).abs() < 0.6 && (highest - 2_000.0).abs() < 0.6);
}

/// `TCW-014`, RJ1.3: while one column changes, the others keep their widths.
#[test]
fn tcw014_the_other_columns_keep_their_widths() {
    let mut rt = open_shown(shown(Which::Chart));
    let part = "v/table/edge/";
    let before: Vec<_> = edges(&rt, part).iter().map(|one| one.rect[0]).collect();
    assert!(before.len() >= 2, "{before:?}");
    reach(&mut rt, part);
    press(&mut rt, Key::Right, Mods::NONE);
    let after: Vec<_> = edges(&rt, part).iter().map(|one| one.rect[0]).collect();
    for (before, after) in before.iter().zip(after) {
        assert!((after - before - 16.0).abs() < 1.0, "{before} {after}");
    }
}

/// `TCW-015`, RJ3.2: where the view gets too narrow for a chosen width, the axis keeps some room.
#[test]
fn tcw015_an_axis_keeps_a_least_room() {
    let mut rt = open_shown(shown(Which::Resources));
    reach(&mut rt, "v/edge");
    let start = stand(&rt, "v/edge");
    for _ in 0..4 {
        press(&mut rt, Key::Right, Mods::SHIFT);
    }
    let wide = stand(&rt, "v/edge");
    assert!(
        (wide - start - 256.0).abs() < 1.0,
        "4 x 64 points: {start} {wide}"
    );
    rt.set_viewport((360.0, 480.0), 1.0);
    settle(&mut rt);
    let now = stand(&rt, "v/edge");
    assert!(now < 340.0, "{now} of 360");
}

/// Every text stands inside its cell, and one that is wider than its place is shortened or wraps.
pub fn texts_stay_in_their_cells(all: &[ElementInfo]) {
    let cells: Vec<_> = all
        .iter()
        .filter(|one| matches!(one.role, "cell" | "gridcell" | "columnheader" | "rowheader"))
        .collect();
    assert!(!cells.is_empty());
    for text in all
        .iter()
        .filter(|one| one.text.is_some() && one.visible[2] > 0.0)
    {
        let (x, y) = middle(text.visible);
        let cell = cells.iter().find(|one| {
            let [left, top, width, height] = one.rect;
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        });
        let Some(cell) = cell else { continue };
        let (said, [left, _, width, _]) = (text.text.as_deref().unwrap(), text.visible);
        let ends = cell.rect[0] + cell.rect[2] + 0.5;
        assert!(left + width <= ends, "{said} is drawn beyond its cell");
        let needed = text.text_size.map_or(0.0, |size| size[0]);
        let whole = needed <= width + 1.0;
        assert!(
            whole || text.truncate || text.text_cut || text.wrap,
            "{said}"
        );
    }
}

const LONG: &str =
    "Llanfairpwllgwyngyllgogerychwyrndrobwllllantysiliogogoch by the sea and the hills";

/// `TCW-002`, `TCW-001`, RJ1.1 and RJ1.2: a long name ends with an ellipsis inside its cell, shows
/// whole while the pointer rests on it, and is always whole for assistive technology.
#[test]
fn tcw002_a_long_name_shows_whole_under_the_pointer() {
    let mut shown = shown(Which::Chart);
    let long = format!("{LONG} {LONG}");
    shown.chart = chart(&[long.clone(), "Ulm".to_owned()], 2);
    let mut rt = open_shown(shown);
    let all = rt.elements();
    texts_stay_in_their_cells(&all);
    let cell = all.iter().find(|one| {
        one.path.contains("v/table")
            && one
                .text
                .as_deref()
                .is_some_and(|text| text.contains("Llan"))
    });
    let cell = cell.expect("the long name").clone();
    assert!(cell.text_cut || cell.wrap, "it does not fit");
    assert!(nodes(&mut rt).iter().any(|one| {
        one["name"]
            .as_str()
            .is_some_and(|name| name.contains(&long))
            || one["value"]
                .as_str()
                .is_some_and(|name| name.contains(&long))
    }));
    let (x, y) = middle(cell.visible);
    rt.pointer_move(x, y);
    for _ in 0..180 {
        rt.frame(1.0 / 60.0);
    }
    let all = rt.elements();
    let hinted = all.iter().any(|one| {
        let (left, top) = middle(one.rect);
        let beside = (left - x).abs() > 1.0 || (top - y).abs() > 1.0;
        beside && !one.text_cut && one.text.as_deref() == Some(long.as_str())
            || one.help.as_deref() == Some(long.as_str()) && one.hover > 0.0
    });
    assert!(hinted, "the whole text while the pointer rests");
}

/// `TCW-003`: each column has room for its title and its first values, and the columns share what
/// is left.
#[test]
fn tcw003_columns_have_room_and_fill_the_table() {
    let rt = open_shown(shown(Which::Chart));
    let all = rt.elements();
    let table: Vec<_> = all
        .iter()
        .filter(|one| one.path.contains("v/table"))
        .collect();
    assert!(table.iter().all(|one| !one.text_cut), "all texts are short");
    let heads = table.iter().filter(|one| one.role == "columnheader");
    let end = heads
        .map(|one| one.rect[0] + one.rect[2])
        .fold(0.0, f32::max);
    assert!(end > ROOM.0 - 60.0, "the columns reach {end} of {}", ROOM.0);
}

/// `TCW-003`: where the columns have no room together, the table scrolls sideways.
#[test]
fn tcw003_many_columns_scroll_sideways() {
    let mut shown = shown(Which::Chart);
    shown.chart = chart(&["Bonn".to_owned(), "Ulm".to_owned()], 30);
    let mut rt = open_shown(shown);
    let sees = |rt: &Runtime<Shown>, title: &str| {
        rt.elements().iter().any(|one| {
            one.text.as_deref() == Some(title)
                && one.path.contains("v/table")
                && one.visible[2] > 10.0
                && !one.text_cut
        })
    };
    assert!(sees(&rt, "Series 0") && !sees(&rt, "Series 29"));
    rt.pointer_move(400.0, 300.0);
    rt.wheel_xy(400.0, 300.0, -20_000.0, 0.0);
    settle(&mut rt);
    assert!(sees(&rt, "Series 29") && !sees(&rt, "Series 0"));
}

/// `TCW-004`: while rows are hidden below the edge of the table, that edge fades: no stroke of a
/// letter is as strong in its last points as in the middle. At the end of the table nothing fades.
#[test]
fn tcw004_an_edge_with_hidden_rows_fades() {
    let names: Vec<_> = (0..200).map(|_| "████████".to_owned()).collect();
    let mut shown = shown(Which::Chart);
    shown.chart = chart(&names, 1);
    let mut rt = open_shown(shown);
    let all = rt.elements();
    let table = all
        .iter()
        .find(|one| one.path.contains("v/table") && one.scroll_axes[1] && one.visible[3] > 100.0);
    let [left, top, width, height] = table.expect("a table that scrolls").visible;
    let mut edge = 0;
    let mut inside = 0;
    for _ in 0..8 {
        rt.pointer_move(left + width / 2.0, top + height / 2.0);
        rt.wheel_xy(left + width / 2.0, top + height / 2.0, 0.0, -5.0);
        settle(&mut rt);
        let picture = Picture::of(&mut rt, ROOM);
        let ground = picture.ground([left, top + 60.0, width, height - 120.0]);
        let strongest = |from: f32, high: f32| {
            picture.strongest([left, from, 100.0_f32.min(width), high], ground)
        };
        edge = edge.max(strongest(top + height - 2.0, 2.0));
        inside = inside.max(strongest(top + height / 2.0, 40.0));
    }
    assert!(inside > 100, "the names are drawn: {inside}");
    assert!(
        u32::from(edge) * 10 < u32::from(inside) * 7,
        "{edge} at the edge, {inside} inside"
    );
}

/// `TCW-005`: the search field of a grid is not wider than the room that it has.
#[test]
fn tcw005_the_search_field_fits_its_room() {
    for room in [160.0, 260.0, 700.0] {
        let state = rune_kit_extended::view::grid::DataGridState::new("grid", order_columns());
        let mut app = App::new(state, orders());
        app.parts.bar = true;
        app.size.0 = room;
        let window = open(app);
        let words = window.messages().grid_search;
        let all = window.elements();
        let field = all.iter().find(|one| {
            matches!(one.role, "textbox" | "searchbox")
                && one
                    .accessible_name
                    .as_deref()
                    .is_some_and(|name| says(&words, name))
        });
        let [left, _, width, _] = field.expect("the search field").rect;
        assert!(
            left >= 0.0 && left + width <= room + 0.5,
            "{room}: {left} {width}"
        );
    }
}
