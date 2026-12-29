//! The diagram and graph views (`diagram-view@v1`) without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "diagrams")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, Loadable, ModelError};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{
    DiagramLimits, DiagramProblem, DiagramState, DiagramView, GraphEvent, GraphItem, GraphLink,
    GraphNode, GraphState, GraphView,
};
use serde_json::Value;

const SIZE: (u32, u32) = (900, 700);
const FLOW: &str = "flowchart LR\n  A[Order] --> B{In stock?}\n  B -->|yes| C[Ship]\n  \
                    B -->|no| D[Reorder]\n  D --> B\n";

struct App {
    diagram: DiagramState,
    graph: GraphState,
    events: Vec<GraphEvent>,
    /// Which of the two views the page shows.
    show_graph: bool,
    dark: bool,
    data: Loadable<()>,
}

/// The view nested in a page beside other elements.
fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let inner = if app.show_graph {
        GraphView::new("Services", |a: &App| &a.graph, |a: &mut App| &mut a.graph)
            .on_event(|a: &mut App, event, _| a.events.push(event))
            .data(app.data.clone())
            .build(app, &kit)
    } else {
        DiagramView::new(
            "Order flow",
            |a: &App| &a.diagram,
            |a: &mut App| &mut a.diagram,
        )
        .data(app.data.clone())
        .build(app, &kit)
    };
    col()
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .child(text("Page").color(kit.c.text_base))
        .child(inner)
}

fn node(id: &str, name: &str, x: f32, y: f32) -> GraphNode {
    GraphNode::new(id, name, [x, y])
}

fn services() -> (Vec<GraphNode>, Vec<GraphLink>) {
    let nodes = vec![
        node("web", "Web shop", 0.0, 60.0).detail("frontend"),
        node("api", "Order API", 260.0, 60.0),
        node("db", "Database", 520.0, 0.0),
        node("mail", "Mail", 520.0, 140.0).error(true),
    ];
    let links = vec![
        GraphLink::new("w-a", "web", "api").label("HTTPS"),
        GraphLink::new("a-d", "api", "db"),
        GraphLink::new("a-m", "api", "mail").error(true),
    ];
    (nodes, links)
}

fn app(show_graph: bool) -> App {
    let mut diagram = DiagramState::new("diagram");
    diagram.set_source(FLOW, &DiagramLimits::default()).unwrap();
    let mut graph = GraphState::new("graph");
    let (nodes, links) = services();
    graph.set_data(nodes, links).unwrap();
    App {
        diagram,
        graph,
        events: Vec::new(),
        show_graph,
        dark: false,
        data: Loadable::Ready(()),
    }
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(
        app,
        view,
        (SIZE.0 as f32, SIZE.1 as f32),
        Env::new(false, 1.0),
    );
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press_with(rt: &mut Runtime<App>, key: Key, shift: bool) {
    let mods = Mods {
        shift,
        ..Mods::default()
    };
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    press_with(rt, key, false);
}

fn char_key(c: &str) -> Key {
    Key::Text(c.into())
}

fn keys(rt: &Runtime<App>) -> Vec<String> {
    rt.elements().into_iter().filter_map(|e| e.key).collect()
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    let elements = rt.elements();
    let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
    let e = found.unwrap_or_else(|| panic!("no {key}: {:?}", keys(rt)));
    e.rect
}

fn tree(rt: &mut Runtime<App>) -> String {
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    tree.to_string()
}

fn drag(rt: &mut Runtime<App>, from: [f32; 2], by: [f32; 2]) {
    rt.pointer_down(from[0], from[1]);
    for step in [0.5, 1.0] {
        rt.pointer_move(from[0] + by[0] * step, from[1] + by[1] * step);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(from[0] + by[0], from[1] + by[1]);
    settle(rt);
}

/// A point of the pane that no node covers.
fn ground(rt: &Runtime<App>, pane: &str) -> [f32; 2] {
    let [x, y, _, h] = rect(rt, pane);
    [x + 4.0, y + h - 4.0]
}

#[test]
fn j1_buttons_and_keys_zoom_fit_and_show_the_natural_size() {
    let mut rt = run(app(false));
    let fitted = rt.state.diagram.scale();
    assert!(fitted > 0.0 && fitted <= 1.0, "{fitted}");
    click(&mut rt, "diagram/in");
    assert!(rt.state.diagram.scale() > fitted);
    click(&mut rt, "diagram/natural");
    assert!((rt.state.diagram.scale() - 1.0).abs() < 0.001);
    click(&mut rt, "diagram/out");
    assert!(rt.state.diagram.scale() < 1.0);
    click(&mut rt, "diagram/fit");
    assert_eq!(rt.state.diagram.scale(), fitted);
    // The keys, with the pane focused.
    let at = ground(&rt, "diagram/pane");
    rt.pointer_down(at[0], at[1]);
    rt.pointer_up(at[0], at[1]);
    settle(&mut rt);
    press(&mut rt, char_key("+"));
    assert!(rt.state.diagram.scale() > fitted);
    press(&mut rt, char_key("1"));
    assert!((rt.state.diagram.scale() - 1.0).abs() < 0.001);
    press(&mut rt, char_key("-"));
    assert!(rt.state.diagram.scale() < 1.0);
    press(&mut rt, char_key("0"));
    assert_eq!(rt.state.diagram.scale(), fitted);
}

#[test]
fn j1_arrows_and_drags_pan_a_diagram_that_overflows() {
    let mut rt = run(app(false));
    for _ in 0..6 {
        click(&mut rt, "diagram/in");
    }
    let at = ground(&rt, "diagram/pane");
    rt.pointer_down(at[0], at[1]);
    rt.pointer_up(at[0], at[1]);
    settle(&mut rt);
    let title = |rt: &Runtime<App>| {
        let e = rt.elements();
        let found = e.iter().find(|e| e.key.as_deref() == Some("diagram/pane"));
        assert!(found.is_some());
        let drawn = e.iter().find(|e| e.label.as_deref() == Some("Diagram"));
        drawn.map(|e| (e.rect[0], e.rect[1])).unwrap()
    };
    let before = title(&rt);
    press(&mut rt, Key::Right);
    let right = title(&rt);
    assert!(right.0 < before.0, "{before:?} {right:?}");
    drag(&mut rt, at, [30.0, 0.0]);
    assert!(title(&rt).0 > right.0);
}

#[test]
fn j1_the_view_stays_for_a_drawing_of_the_same_size_and_fits_another() {
    let mut rt = run(app(false));
    click(&mut rt, "diagram/in");
    let held = rt.state.diagram.scale();
    let limits = DiagramLimits::default();
    let same = FLOW.replace("Order", "Older");
    rt.state.diagram.set_source(FLOW, &limits).unwrap();
    settle(&mut rt);
    assert_eq!(rt.state.diagram.scale(), held);
    rt.state.diagram.set_source(same, &limits).unwrap();
    let longer = format!("{FLOW}  C --> E[Bill]\n  E --> F[Pay]\n  F --> G[Close]\n");
    rt.state.diagram.set_source(longer, &limits).unwrap();
    settle(&mut rt);
    settle(&mut rt);
    assert!(rt.state.diagram.scale() < held);
}

#[test]
fn j1_the_drawing_has_a_text_alternative() {
    let mut app = app(false);
    app.diagram.set_title("How an order runs");
    app.diagram.set_description("Orders ship when in stock.");
    let mut rt = run(app);
    let tree = tree(&mut rt);
    for part in [
        "How an order runs",
        "Orders ship when in stock.",
        "B -->|yes| C[Ship]",
    ] {
        let part = serde_json::to_string(part).unwrap();
        assert!(
            tree.contains(part.trim_matches('"')),
            "{part} not in {tree}"
        );
    }
}

#[test]
fn j2_what_cannot_be_drawn_shows_the_reason_and_the_text() {
    let mut app = app(false);
    let many: String = (0..2_000).map(|i| format!("  line {i}\n")).collect();
    let source = format!("kanban\n{many}");
    app.diagram
        .set_source(source.as_str(), &DiagramLimits::default())
        .unwrap();
    assert_eq!(app.diagram.problem(), Some(DiagramProblem::Unsupported));
    let mut rt = run(app);
    let shown = keys(&rt);
    let built = shown.iter().filter(|k| k.starts_with("diagram/line/"));
    let built = built.count();
    assert!(built > 3 && built < 100, "{built}");
    let tree = tree(&mut rt);
    assert!(
        tree.contains("This type of diagram cannot be drawn"),
        "{tree}"
    );
    assert!(tree.contains("line 1999"));
    assert!(!shown.iter().any(|k| k == "diagram/pane"));
}

#[test]
fn j2_too_long_text_is_refused_and_the_old_drawing_stays() {
    let mut rt = run(app(false));
    let limits = DiagramLimits::default();
    let long = "x".repeat(limits.diagram_bytes + 1);
    let error = rt.state.diagram.set_source(long, &limits);
    let limit = "diagram_bytes";
    assert_eq!(error, Err(ModelError::LimitExceeded { limit }));
    let line = format!("flowchart TD\n a{}x", "[(".repeat(50_000));
    let error = rt.state.diagram.set_source(line, &limits);
    let limit = "paragraph_effort";
    assert_eq!(error, Err(ModelError::LimitExceeded { limit }));
    settle(&mut rt);
    assert_eq!(rt.state.diagram.source(), FLOW);
    assert!(keys(&rt).iter().any(|k| k == "diagram/pane"));
}

/// Huge, deeply nested and broken text up to the limit: a drawing or a reason, never a panic.
#[test]
fn j2_bad_text_up_to_the_limit_ends_in_a_drawing_or_a_reason() {
    let limits = DiagramLimits::default();
    let fill = |head: &str, line: &dyn Fn(usize) -> String| {
        let mut out = format!("{head}\n");
        let mut i = 0;
        while out.len() + 4_096 < limits.diagram_bytes && i < 20_000 {
            out.push_str(&line(i));
            out.push('\n');
            i += 1;
        }
        out
    };
    let cases = [
        fill("flowchart TD", &|i| format!("subgraph s{i}")),
        fill("sequenceDiagram", &|_| "loop again".into()),
        fill("stateDiagram-v2", &|i| format!("state s{i} {{")),
        fill("C4Context", &|i| format!("Boundary(b{i}, \"x\") {{")),
        fill("mindmap", &|i| format!("{}n", " ".repeat(i.min(400)))),
        fill("flowchart TD", &|i| format!("n{i} --> n{}", i + 1)),
        format!("flowchart TD\n a{}x", "[(".repeat(2_000)),
        format!("flowchart TD\n a[\"{}\"]", "word ".repeat(20_000)),
        "gantt\ndateFormat YYYY-MM-DD\n a :0001-01-01, 9999-01-01".into(),
        "pie\n \"a\" : 1e999\n \"b\" : -3".into(),
        "xychart-beta\n bar [1e308, -1e308, inf, nan]".into(),
        "flowchart TD\n a\0b --> \u{202e}\u{7}".into(),
        "---\ntitle: never closed".into(),
        "%%{ never closed".into(),
        "\u{feff}".into(),
    ];
    let mut state = DiagramState::new("d");
    for source in cases {
        state.set_source(source.as_str(), &limits).unwrap();
        assert_eq!(state.source(), source);
    }
}

#[test]
fn j3_a_press_selects_once_and_a_second_press_opens() {
    let mut rt = run(app(true));
    let api = GraphItem::Node(Id::new("api"));
    click(&mut rt, "graph/node/api");
    assert_eq!(rt.state.graph.selected(), Some(&api));
    assert_eq!(rt.state.events, [GraphEvent::Selected(Some(api.clone()))]);
    click(&mut rt, "graph/node/api");
    assert_eq!(rt.state.events[1..], [GraphEvent::Activated(api)]);
    let link = GraphItem::Link(Id::new("w-a"));
    click(&mut rt, "graph/link/w-a");
    assert_eq!(rt.state.graph.selected(), Some(&link));
    assert_eq!(rt.state.events.len(), 3);
}

#[test]
fn j3_the_keyboard_walks_along_the_links() {
    let mut rt = run(app(true));
    let at = ground(&rt, "graph/pane");
    rt.pointer_down(at[0], at[1]);
    rt.pointer_up(at[0], at[1]);
    settle(&mut rt);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    let walk = [
        (Key::Home, "web"),
        (Key::Right, "w-a"),
        (Key::Right, "api"),
        (Key::Right, "a-d"),
        (Key::Down, "a-m"),
        (Key::Right, "mail"),
        (Key::Left, "a-m"),
        (Key::Left, "api"),
        (Key::End, "mail"),
        (Key::Up, "db"),
    ];
    for (n, (key, want)) in walk.into_iter().enumerate() {
        press(&mut rt, key);
        let got = match rt.state.graph.selected() {
            Some(GraphItem::Node(id) | GraphItem::Link(id)) => id.to_string(),
            None => String::new(),
        };
        assert_eq!(got, want, "step {n}");
        assert_eq!(rt.state.events.len(), n + 1);
    }
    // Where no link leads on, nothing is reported.
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.events.len(), 10);
    press(&mut rt, Key::Enter);
    let db = GraphItem::Node(Id::new("db"));
    assert_eq!(rt.state.events[10], GraphEvent::Activated(db));
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.graph.selected(), None);
    assert_eq!(rt.state.events[11], GraphEvent::Selected(None));
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events.len(), 12);
}

#[test]
fn j3_the_list_and_the_names_say_what_the_picture_shows() {
    let mut rt = run(app(true));
    click(&mut rt, "graph/entry/1");
    assert_eq!(rt.state.events.len(), 1);
    let tree = tree(&mut rt);
    for part in [
        "Order API; links to Database, Mail; linked from Web shop",
        "Web shop, frontend",
        "Mail, error",
        "Link from Order API to Mail, error",
        "Link from Web shop to Order API: HTTPS",
        "1 to 4 of 4",
    ] {
        assert!(tree.contains(part), "{part} not in {tree}");
    }
}

#[test]
fn j3_zoom_and_drag_report_nothing() {
    let mut rt = run(app(true));
    for key in ["graph/in", "graph/in", "graph/in", "graph/in", "graph/out"] {
        click(&mut rt, key);
    }
    let held = rect(&rt, "graph/node/api");
    let at = ground(&rt, "graph/pane");
    drag(&mut rt, at, [-40.0, 0.0]);
    let moved = rect(&rt, "graph/node/api");
    assert!(
        (held[0] - moved[0] - 40.0).abs() < 1.5,
        "{held:?} {moved:?}"
    );
    press_with(&mut rt, Key::Left, true);
    assert!(rect(&rt, "graph/node/api")[0] > moved[0]);
    assert!(rt.state.events.is_empty() && rt.state.graph.selected().is_none());
    // A double press on the background fits again.
    let held = rt.state.graph.scale();
    for _ in 0..2 {
        rt.pointer_down(at[0], at[1]);
        rt.pointer_up(at[0], at[1]);
    }
    settle(&mut rt);
    assert!(rt.state.graph.scale() < held);
}

#[test]
fn j3_after_a_press_on_a_node_the_keys_walk_from_it() {
    let mut rt = run(app(true));
    let [x, y, w, h] = rect(&rt, "graph/node/web");
    rt.pointer_down(x + w / 2.0, y + h / 2.0);
    rt.pointer_up(x + w / 2.0, y + h / 2.0);
    settle(&mut rt);
    press(&mut rt, Key::Right);
    let link = GraphItem::Link(Id::new("w-a"));
    assert_eq!(rt.state.graph.selected(), Some(&link));
    assert_eq!(rt.state.events.len(), 2);
}

fn wide(count: usize) -> App {
    let mut app = app(true);
    let nodes: Vec<_> = (0..count)
        .map(|i| {
            let (x, y) = ((i % 100) as f32 * 240.0, (i / 100) as f32 * 90.0);
            node(&format!("n{i}"), &format!("Node {i}"), x, y)
        })
        .collect();
    let links = (1..count)
        .map(|i| GraphLink::new(format!("l{i}"), format!("n{}", i - 1), format!("n{i}")))
        .collect();
    app.graph.set_data(nodes, links).unwrap();
    app
}

#[test]
fn j4_thousands_of_nodes_build_only_those_near_the_pane() {
    let mut rt = run(wide(10_000));
    let nodes = |rt: &Runtime<App>| {
        let all = keys(rt);
        all.iter().filter(|k| k.starts_with("graph/node/")).count()
    };
    // Fitted, the pane holds more than a build draws, and says so.
    assert!(nodes(&rt) <= 1_000);
    click(&mut rt, "graph/natural");
    let near = nodes(&rt);
    assert!(near > 0 && near < 150, "{near}");
    // Walking to the far end brings it into view.
    let at = ground(&rt, "graph/pane");
    rt.pointer_down(at[0], at[1]);
    rt.pointer_up(at[0], at[1]);
    settle(&mut rt);
    press(&mut rt, Key::End);
    settle(&mut rt);
    let last = GraphItem::Node(Id::new("n9999"));
    assert_eq!(
        rt.state.graph.selected(),
        Some(&last),
        "{:?}",
        rt.state.events
    );
    assert!(keys(&rt).iter().any(|k| k == "graph/node/n9999"));
    assert!(tree(&mut rt).contains("Node 9999"));
}

#[test]
fn j4_bad_data_is_refused_and_the_graph_stays() {
    let mut rt = run(app(true));
    let nodes = vec![node("a", "A", 0.0, 0.0), node("a", "B", 0.0, 0.0)];
    let error = rt.state.graph.set_data(nodes, Vec::new());
    assert_eq!(error, Err(ModelError::DuplicateId { id: Id::new("a") }));
    let error = rt
        .state
        .graph
        .set_data(vec![node("a", "A", f32::NAN, 0.0)], Vec::new());
    assert_eq!(error, Err(ModelError::NonFinite { index: 0 }));
    assert_eq!(rt.state.graph.nodes().len(), 4);
    settle(&mut rt);
    // Extreme but allowed positions and a link from a node to itself draw without harm.
    let nodes = vec![
        node("a", "A", -10_000_000.0, -10_000_000.0),
        node("b", &"long name ".repeat(1_000), 10_000_000.0, 10_000_000.0),
    ];
    let links = vec![
        GraphLink::new("aa", "a", "a"),
        GraphLink::new("ab", "a", "b"),
    ];
    rt.state.graph.set_data(nodes, links).unwrap();
    settle(&mut rt);
    settle(&mut rt);
    click(&mut rt, "graph/natural");
    assert_eq!(rt.state.graph.links().len(), 2);
}

#[test]
fn dgm014_without_data_the_views_show_the_presets() {
    for graph in [false, true] {
        let mut app = app(graph);
        app.data = Loadable::Failed("no answer".into());
        let mut rt = run(app);
        assert!(tree(&mut rt).contains("no answer"));
        rt.state.data = Loadable::Ready(());
        rt.state.graph = GraphState::new("graph");
        rt.state.diagram = DiagramState::new("diagram");
        settle(&mut rt);
        assert!(!keys(&rt).iter().any(|k| k.ends_with("/pane")));
    }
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
fn save(folder: &Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn the_pictures_of_both_views() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/diagram-view");
    for (name, graph, dark) in [
        ("diagram-light", false, false),
        ("diagram-dark", false, true),
        ("graph-light", true, false),
        ("graph-dark", true, true),
        ("fallback-light", false, false),
        ("fallback-dark", false, true),
    ] {
        let mut app = app(graph);
        app.dark = dark;
        if name.starts_with("fallback") {
            app.diagram
                .set_source("kanban\n  todo\n    [Write]\n", &DiagramLimits::default())
                .unwrap();
        }
        let mut rt = run(app);
        if graph {
            click(&mut rt, "graph/node/api");
        }
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
        let png =
            rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &picture(&mut rt));
        save(&folder, &format!("{name}.png"), &png.unwrap());
    }
}
