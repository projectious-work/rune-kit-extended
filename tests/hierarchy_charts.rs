//! Treemap, sunburst and Sankey diagram (`hierarchy-charts@v1`) without a window: journeys J1 to
//! J4. It also writes pictures to `target/gallery/hierarchy-charts/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "charts-network")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{FlowGraph, FlowLink, FlowNode, Hierarchy, HierarchyItem};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, el, row};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    FlowItem, HierarchyChart, HierarchyEvent, HierarchyKind, HierarchyState, SankeyChart,
    SankeyEvent, SankeyState,
};

const SIZE: (u32, u32) = (820, 640);

enum Chart {
    Hierarchy(Box<HierarchyState>),
    Sankey(Box<SankeyState>),
}

struct App {
    chart: Chart,
    events: Vec<HierarchyEvent>,
    flows: Vec<SankeyEvent>,
    dark: bool,
}

fn hierarchy(app: &App) -> &HierarchyState {
    match &app.chart {
        Chart::Hierarchy(state) => state,
        Chart::Sankey(_) => unreachable!(),
    }
}

fn hierarchy_mut(app: &mut App) -> &mut HierarchyState {
    match &mut app.chart {
        Chart::Hierarchy(state) => state,
        Chart::Sankey(_) => unreachable!(),
    }
}

fn sankey(app: &App) -> &SankeyState {
    match &app.chart {
        Chart::Sankey(state) => state,
        Chart::Hierarchy(_) => unreachable!(),
    }
}

fn sankey_mut(app: &mut App) -> &mut SankeyState {
    match &mut app.chart {
        Chart::Sankey(state) => state,
        Chart::Hierarchy(_) => unreachable!(),
    }
}

/// The chart nested in a page beside another element.
fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let chart = match app.chart {
        Chart::Hierarchy(_) => HierarchyChart::new(hierarchy, hierarchy_mut)
            .on_event(|a: &mut App, event, _| a.events.push(event))
            .build(app, &kit),
        Chart::Sankey(_) => SankeyChart::new(sankey, sankey_mut)
            .on_event(|a: &mut App, event, _| a.flows.push(event))
            .build(app, &kit),
    };
    let boxed = col().size(790.0, 620.0).child(chart);
    col()
        .key("page")
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .child(row().padding(8.0).child(boxed).child(el().w(8.0)))
}

fn spending() -> Hierarchy {
    let item = HierarchyItem::new;
    let mut items = vec![
        item("eu", "Europe"),
        item("de", "Germany").parent("eu"),
        item("dev", "Development").parent("de").value(420.0),
        item("ops", "Operations").parent("de").value(180.5),
        item("fr", "France").parent("eu").value(310.0),
        item("it", "Italy").parent("eu").value(140.0),
        item("as", "Asia").value(700.0),
        item("jp", "Japan").parent("as").value(330.0),
        item("in", "India").parent("as").value(250.25),
        item("am", "Americas"),
        item("us", "United States").parent("am").value(390.0),
        item("br", "Brazil").parent("am").value(95.0),
        item("refund", "Refunds").parent("am").value(-12.0),
        item("open", "Not reported").parent("am"),
        item("odd", "Broken feed").parent("am").value(f64::NAN),
        item("misc", "Small offices").parent("eu"),
    ];
    for i in 0..30 {
        let office = HierarchyItem::new(format!("o{i}"), format!("Office {i}"));
        items.push(office.parent("misc").value(0.4));
    }
    Hierarchy::new(items).unwrap()
}

fn budget() -> FlowGraph {
    let node = FlowNode::new;
    let nodes = vec![
        node("sales", "Sales"),
        node("service", "Service"),
        node("grants", "Grants"),
        node("income", "Income"),
        node("staff", "Staff"),
        node("rent", "Rent"),
        node("tools", "Tools"),
        node("pay", "Salaries"),
        node("train", "Training"),
        node("idle", "Unused account"),
    ];
    let link = FlowLink::new;
    let links = vec![
        link("sales", "income", 640.0),
        link("service", "income", 280.0),
        link("grants", "income", 90.0),
        link("income", "staff", 560.0),
        link("income", "rent", 150.0),
        link("income", "tools", 95.5),
        link("staff", "pay", 510.0),
        link("staff", "train", 50.0),
        link("grants", "tools", 40.0),
        link("income", "train", 0.25),
        link("sales", "rent", -5.0),
    ];
    FlowGraph::new(nodes, links).unwrap()
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn run(chart: Chart, dark: bool) -> Runtime<App> {
    let app = App {
        chart,
        events: Vec::new(),
        flows: Vec::new(),
        dark,
    };
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    // The sizes of the chart are known after a layout and a second build.
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn map() -> Runtime<App> {
    let state = HierarchyState::new("chart", "Spending", spending());
    run(Chart::Hierarchy(Box::new(state)), false)
}

fn flow() -> Runtime<App> {
    let state = SankeyState::new("chart", "Budget", budget());
    run(Chart::Sankey(Box::new(state)), false)
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn text(c: &str) -> Key {
    Key::Text(c.into())
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn click_at(rt: &mut Runtime<App>, at: [f32; 2]) {
    rt.pointer_move(at[0], at[1]);
    rt.pointer_down(at[0], at[1]);
    rt.pointer_up(at[0], at[1]);
    settle(rt);
}

fn tree(rt: &mut Runtime<App>) -> String {
    rt.accessibility_json().to_string()
}

fn id(text: &str) -> Id {
    Id::new(text)
}

#[test]
fn j1_the_treemap_drills_by_keyboard_and_lists_every_value() {
    let mut rt = map();
    let first = tree(&mut rt);
    assert!(first.contains("Negative, not drawn: 1."), "{first}");
    assert!(first.contains("Without a value: 1."), "{first}");
    assert!(first.contains("Not a number: 1."), "{first}");
    click(&mut rt, "chart/plot");
    rt.state.events.clear();
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Home);
    assert_eq!(hierarchy(&rt.state).current(), Some(id("eu")));
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    press(&mut rt, Key::Enter);
    assert_eq!(
        rt.state.events,
        [HierarchyEvent::FocusChanged(Some(id("eu")))]
    );
    assert_eq!(hierarchy(&rt.state).focus_id(), Some(id("eu")));
    assert!(tree(&mut rt).contains("Europe / Treemap") || tree(&mut rt).contains("Europe"));
    rt.state.events.clear();
    press(&mut rt, Key::Backspace);
    assert_eq!(rt.state.events, [HierarchyEvent::FocusChanged(None)]);
    // The group that the user came from is current.
    assert_eq!(hierarchy(&rt.state).current(), Some(id("eu")));
    rt.state.events.clear();
    press(&mut rt, text("t"));
    assert_eq!(rt.state.events, [HierarchyEvent::TableToggled(true)]);
    // Only the rows in view are built, so the table is read at both ends.
    let mut table = tree(&mut rt);
    press(&mut rt, Key::End);
    table += &tree(&mut rt);
    for said in [
        "column-header",
        "Europe / Germany / Operations",
        "180.5",
        "negative: \u{2212}12",
        "Americas / Not reported",
        "not finite",
        "own value 700, parts 580.25",
    ] {
        assert!(table.contains(said), "{said}\n{table}");
    }
}

#[test]
fn j1_small_parts_are_merged_and_counted() {
    let mut rt = map();
    assert!(rt.state.events.is_empty());
    assert!(hierarchy_mut(&mut rt.state).set_focus(Some(&id("misc"))));
    settle(&mut rt);
    let focused = tree(&mut rt);
    assert!(focused.contains("30 parts, total 12"), "{focused}");
    let state = HierarchyState::new("chart", "Many", {
        let mut items = vec![HierarchyItem::new("big", "Big").value(1000.0)];
        for i in 0..200 {
            let small = HierarchyItem::new(format!("s{i}"), "Small");
            items.push(small.value(0.1));
        }
        Hierarchy::new(items).unwrap()
    });
    let mut rt = run(Chart::Hierarchy(Box::new(state)), false);
    let many = tree(&mut rt);
    assert!(many.contains("Small parts in Other: 200."), "{many}");
    click(&mut rt, "chart/plot");
    press(&mut rt, Key::End);
    assert_eq!(hierarchy(&rt.state).current(), None);
    rt.state.events.clear();
    // "Other" has no identity of its own: it opens the table.
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events, [HierarchyEvent::TableToggled(true)]);
}

#[test]
fn j1_a_click_opens_a_group_and_the_path_leads_back() {
    let mut rt = map();
    let ([x, y, width, height], _) = rt.presented("chart/surface").unwrap();
    // The largest group is at the top left; its band holds its name.
    click_at(&mut rt, [x + 12.0, y + 6.0]);
    assert_eq!(
        rt.state.events,
        [HierarchyEvent::FocusChanged(Some(id("eu")))]
    );
    rt.state.events.clear();
    click(&mut rt, "chart/path/crumb/0");
    assert_eq!(rt.state.events, [HierarchyEvent::FocusChanged(None)]);
    rt.state.events.clear();
    // A press that ends elsewhere reports nothing.
    rt.pointer_move(x + 12.0, y + 6.0);
    rt.pointer_down(x + 12.0, y + 6.0);
    rt.pointer_up(x + width - 4.0, y + height - 4.0);
    settle(&mut rt);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
}

#[test]
fn j2_the_sunburst_shows_the_same_focus() {
    let mut rt = map();
    click(&mut rt, "chart/plot");
    rt.state.events.clear();
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Enter);
    press(&mut rt, text("v"));
    assert_eq!(
        rt.state.events,
        [
            HierarchyEvent::FocusChanged(Some(id("eu"))),
            HierarchyEvent::KindChanged(HierarchyKind::Sunburst),
        ]
    );
    assert_eq!(hierarchy(&rt.state).focus_id(), Some(id("eu")));
    assert!(tree(&mut rt).contains("Spending / Sunburst"));
    rt.state.events.clear();
    let ([x, y, width, height], _) = rt.presented("chart/surface").unwrap();
    click_at(&mut rt, [x + width / 2.0, y + height / 2.0]);
    assert_eq!(rt.state.events, [HierarchyEvent::FocusChanged(None)]);
    rt.state.events.clear();
    click(&mut rt, "chart/toolbar/sunburst");
    assert_eq!(hierarchy(&rt.state).kind(), HierarchyKind::Treemap);
    assert_eq!(rt.state.events.len(), 1);
}

#[test]
fn j3_the_flow_is_read_by_keyboard_and_as_a_table() {
    let mut rt = flow();
    let first = tree(&mut rt);
    assert!(
        first.contains("10 nodes and 10 links in 4 columns."),
        "{first}"
    );
    assert!(first.contains("Negative, not drawn: 1."), "{first}");
    assert!(first.contains("Nodes without a drawn link: 1."), "{first}");
    assert!(
        first.contains("Links drawn wider than their value: 1."),
        "{first}"
    );
    click(&mut rt, "chart/plot");
    rt.state.flows.clear();
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Home);
    assert!(matches!(
        sankey(&rt.state).current(),
        Some(FlowItem::Node(_))
    ));
    press(&mut rt, Key::Right);
    assert!(matches!(
        sankey(&rt.state).current(),
        Some(FlowItem::Link(_))
    ));
    press(&mut rt, Key::Down);
    assert!(matches!(
        sankey(&rt.state).current(),
        Some(FlowItem::Node(_))
    ));
    assert!(rt.state.flows.is_empty(), "{:?}", rt.state.flows);
    press(&mut rt, Key::Enter);
    let item = sankey(&rt.state).current().unwrap();
    assert_eq!(rt.state.flows, [SankeyEvent::Activated(item)]);
    press(&mut rt, Key::Escape);
    assert_eq!(sankey(&rt.state).current(), None);
    rt.state.flows.clear();
    press(&mut rt, text("t"));
    assert_eq!(rt.state.flows, [SankeyEvent::TableToggled(true)]);
    let table = tree(&mut rt);
    for said in [
        "Income to Tools",
        "95.5",
        "negative: \u{2212}5",
        "1,010",
        "805.75",
    ] {
        assert!(table.contains(said), "{said}\n{table}");
    }
}

#[test]
fn j3_a_click_on_a_node_reports_it_once() {
    let mut rt = flow();
    let ([x, y, _, height], _) = rt.presented("chart/surface").unwrap();
    // Down the first column until a node is under the pointer.
    let mut at = y + 1.0;
    while rt.state.flows.is_empty() && at < y + height {
        click_at(&mut rt, [x + 3.0, at]);
        at += 8.0;
    }
    let [SankeyEvent::Activated(FlowItem::Node(_))] = rt.state.flows[..] else {
        panic!("{:?}", rt.state.flows);
    };
}

#[test]
fn j4_refused_data_are_errors() {
    let ring = FlowGraph::new(
        vec![FlowNode::new("a", "A"), FlowNode::new("b", "B")],
        vec![FlowLink::new("a", "b", 1.0), FlowLink::new("b", "a", 1.0)],
    );
    assert!(matches!(ring, Err(ModelError::DependencyCycle { .. })));
    let twice = Hierarchy::new(vec![
        HierarchyItem::new("a", "A"),
        HierarchyItem::new("a", "A"),
    ]);
    assert_eq!(twice.unwrap_err().code(), "duplicate_id");
}

#[test]
fn an_empty_chart_and_hostile_titles_are_harmless() {
    let empty = HierarchyState::new("chart", "Empty", Hierarchy::new(Vec::new()).unwrap());
    let mut rt = run(Chart::Hierarchy(Box::new(empty)), false);
    click(&mut rt, "chart/plot");
    for key in [Key::Right, Key::Enter, Key::Backspace, text("v"), Key::End] {
        press(&mut rt, key);
    }
    assert!(tree(&mut rt).contains("Nothing to draw."));
    let odd = Hierarchy::new(vec![
        HierarchyItem::new("a/../b", "x".repeat(10_000)).value(1.0),
        HierarchyItem::new("", "").value(f64::MAX / 4.0),
    ]);
    let state = HierarchyState::new("chart", "Odd", odd.unwrap());
    let mut rt = run(Chart::Hierarchy(Box::new(state)), false);
    click(&mut rt, "chart/plot");
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Enter);
    let none = FlowGraph::new(Vec::new(), Vec::new()).unwrap();
    let state = SankeyState::new("chart", "None", none);
    let mut rt = run(Chart::Sankey(Box::new(state)), false);
    click(&mut rt, "chart/plot");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert!(rt.state.flows.is_empty());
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
fn pictures_of_all_three_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/hierarchy-charts");
    for dark in [false, true] {
        let shade = if dark { "dark" } else { "light" };
        for name in ["treemap", "sunburst", "sankey"] {
            let chart = if name == "sankey" {
                Chart::Sankey(Box::new(SankeyState::new("chart", "Budget", budget())))
            } else {
                let mut state = HierarchyState::new("chart", "Spending", spending());
                if name == "sunburst" {
                    state.set_kind(HierarchyKind::Sunburst);
                }
                Chart::Hierarchy(Box::new(state))
            };
            let mut rt = run(chart, dark);
            save(&folder, &format!("{name}-{shade}.png"), &picture(&mut rt));
            click(&mut rt, "chart/plot");
            press(&mut rt, Key::Escape);
            press(&mut rt, Key::Home);
            press(&mut rt, Key::Right);
            save(
                &folder,
                &format!("{name}-current-{shade}.png"),
                &picture(&mut rt),
            );
        }
    }
    let mut rt = map();
    click(&mut rt, "chart/toolbar/table");
    save(&folder, "table-light.png", &picture(&mut rt));
}

/// In the place of the treemap (`table-columns@v1`, TCW-001 to TCW-003).
#[test]
fn tcw001_a_long_name_does_not_run_into_the_number_beside_it() {
    let long = "Development of the new production line in the south of the country";
    let item = HierarchyItem::new;
    let items = vec![
        item("a", long).value(420.0),
        item("b", "Sales").value(310.0),
        item("c", "Training of new colleagues").value(95.5),
        item("d", "Travel").value(40.0),
    ];
    let state = HierarchyState::new("chart", "Spending", Hierarchy::new(items).unwrap());
    let mut rt = run(Chart::Hierarchy(Box::new(state)), false);
    click(&mut rt, "chart/toolbar/table");
    let cells = |rt: &Runtime<App>| {
        let all = rt.elements();
        let texts = all
            .iter()
            .filter(|e| e.text.is_some() && e.path.contains("row%2F0"));
        let texts = texts.map(|e| (e.rect, e.text_cut));
        texts.collect::<Vec<_>>()
    };
    let before = cells(&rt);
    let ([x, _, w, _], cut) = before[0];
    assert!(cut && x + w <= before[1].0[0], "{before:?}");
    // A voice gets the whole name.
    assert!(tree(&mut rt).contains(long));
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/hierarchy-charts");
    save(&folder, "long-name.png", &picture(&mut rt));

    // A pointer that rests on it gets the whole name too.
    rt.pointer_move(x + 20.0, before[0].0[1] + 4.0);
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(rt.help_tooltip().map(|(t, _)| t), Some(long));
    rt.pointer_leave();

    // Pulled far enough, the column shows all of it, and the next one moves.
    let all = rt.elements();
    let edge = all
        .iter()
        .find(|e| e.key.as_deref() == Some("chart/table/edge/0"));
    let [x, y, w, h] = edge.unwrap().rect;
    let (x, y) = (x + w / 2.0 - 1.0, y + h / 2.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_move(x + 320.0, y);
    rt.pointer_up(x + 320.0, y);
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    let after = cells(&rt);
    assert!(!after[0].1, "{after:?}");
    assert!(
        (after[1].0[0] - before[1].0[0] - 320.0).abs() < 2.0,
        "{before:?} {after:?}"
    );
}
