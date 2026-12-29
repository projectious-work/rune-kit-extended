//! `node-editor@v1`: the view that builds a graph.

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::graph::{
    Flow, FlowChange, FlowHistory, FlowKind, FlowLink, FlowNode, FlowPort, PortRef,
};
use rune_kit_extended::rune::{El, Key, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{NodeEditorEvent, NodeEditorState, NodeEditorView};

use super::{
    App, PHONE, WINDOW, click, drag, pictures, press, press_with, rect, run, settle, shows, spoken,
    tap, within,
};

struct Own {
    history: FlowHistory,
    editor: NodeEditorState,
    events: Vec<NodeEditorEvent>,
    /// Whether the host makes the changes.
    agrees: bool,
    read_only: bool,
    data: Loadable<()>,
}

fn kinds() -> Vec<FlowKind> {
    let table = |port: FlowPort| port.carries("Table");
    vec![
        FlowKind::new(
            "file",
            "File",
            vec![table(FlowPort::output("rows", "Rows"))],
        ),
        FlowKind::new(
            "filter",
            "Filter",
            vec![
                table(FlowPort::input("in", "Rows")),
                table(FlowPort::output("yes", "Matching")),
                table(FlowPort::output("no", "Others")),
            ],
        ),
        FlowKind::new(
            "join",
            "Join",
            vec![
                table(FlowPort::input("a", "Left")),
                table(FlowPort::input("b", "Right")),
                table(FlowPort::output("out", "Rows")),
            ],
        ),
        FlowKind::new("chart", "Chart", vec![table(FlowPort::input("in", "Rows"))]),
    ]
}

fn flow() -> Flow {
    let mut flow = Flow::new(kinds()).unwrap();
    let nodes = vec![
        FlowNode::new("orders", "file", "Orders", [0.0, 0.0]),
        FlowNode::new("people", "file", "Customers", [0.0, 176.0]),
        FlowNode::new("open", "filter", "Open orders", [330.0, 0.0]),
        FlowNode::new("join", "join", "Join", [660.0, 88.0]),
        FlowNode::new("chart", "chart", "Chart", [990.0, 88.0]),
    ];
    let port = PortRef::new;
    let links = vec![
        FlowLink::new("1", port("orders", "rows"), port("open", "in")),
        FlowLink::new("2", port("open", "yes"), port("join", "a")),
        FlowLink::new("3", port("people", "rows"), port("join", "b")),
    ];
    flow.apply(&FlowChange::Add { nodes, links }).unwrap();
    flow
}

fn with(flow: Flow) -> Own {
    let history = FlowHistory::new(flow);
    let mut editor = NodeEditorState::new("ed");
    editor.show(&history);
    Own {
        history,
        editor,
        events: Vec::new(),
        agrees: true,
        read_only: false,
        data: Loadable::Ready(()),
    }
}

fn own() -> Own {
    with(flow())
}

fn build(app: &App<Own>, kit: &Kit) -> El {
    NodeEditorView::new(
        "How the report is made",
        |a: &App<Own>| &a.own.editor,
        |a: &mut App<Own>| &mut a.own.editor,
    )
    .on_event(|a: &mut App<Own>, event, _| {
        let own = &mut a.own;
        own.events.push(event.clone());
        match event {
            NodeEditorEvent::Proposed(change) if own.agrees => {
                own.history.apply(&change).unwrap();
            }
            NodeEditorEvent::Undo => assert!(own.history.undo()),
            NodeEditorEvent::Redo => assert!(own.history.redo()),
            _ => return,
        }
        own.editor.show(&own.history);
    })
    .read_only(app.own.read_only)
    .data(app.own.data.clone())
    .build(app, kit)
}

fn start() -> Runtime<App<Own>> {
    run(own(), build, false, WINDOW)
}

fn node(id: &str) -> String {
    format!("ed/pane:node:{id}")
}

fn middle(rt: &Runtime<App<Own>>, key: &str) -> [f32; 2] {
    let [x, y, w, h] = rect(rt, key);
    [x + w / 2.0, y + h / 2.0]
}

fn now(rt: &Runtime<App<Own>>) -> &Flow {
    rt.state.own.history.flow()
}

fn proposed(rt: &Runtime<App<Own>>) -> usize {
    let events = rt.state.own.events.iter();
    events
        .filter(|e| matches!(e, NodeEditorEvent::Proposed(_)))
        .count()
}

fn select(rt: &mut Runtime<App<Own>>, ids: &[&str]) {
    let ids: Vec<Id> = ids.iter().map(|id| Id::new(*id)).collect();
    rt.state.own.editor.select(&ids);
    settle(rt);
}

fn command(rt: &mut Runtime<App<Own>>, key: char, shift: bool) {
    let mods = Mods {
        cmd: cfg!(target_os = "macos"),
        ctrl: !cfg!(target_os = "macos"),
        shift,
        ..Mods::default()
    };
    press_with(rt, Key::Command(key), mods);
}

#[test]
fn ned_020_dragging_a_node_is_one_step_that_can_be_undone() {
    let mut rt = start();
    let from = middle(&rt, &node("chart"));
    drag(&mut rt, from, [from[0] + 60.0, from[1] + 80.0]);
    assert_eq!(proposed(&rt), 1);
    let at = now(&rt).node(&Id::new("chart")).unwrap().at();
    assert!(at[0] > 1_000.0 && at[1] > 100.0, "{at:?}");
    let moved = middle(&rt, &node("chart"));
    assert!(
        (moved[1] - from[1] - 80.0).abs() < 20.0,
        "{from:?} {moved:?}"
    );
    click(&mut rt, "ed/undo");
    assert_eq!(*now(&rt), flow());
    let back = middle(&rt, &node("chart"));
    assert!((back[1] - from[1]).abs() < 1.0);
    command(&mut rt, 'z', true);
    assert_eq!(now(&rt).node(&Id::new("chart")).unwrap().at(), at);
    command(&mut rt, 'z', false);
    assert_eq!(*now(&rt), flow());
}

#[test]
fn ned_021_a_link_is_drawn_from_port_to_port_where_they_fit() {
    let mut rt = start();
    let out = middle(&rt, "ed/pane:port:join:out");
    let into = middle(&rt, "ed/pane:port:chart:in");
    drag(&mut rt, out, into);
    assert_eq!(now(&rt).links().len(), 4);
    // The input has its link; another one is refused.
    let others = middle(&rt, "ed/pane:port:open:no");
    let into = middle(&rt, "ed/pane:port:chart:in");
    drag(&mut rt, others, into);
    assert_eq!(now(&rt).links().len(), 4);
    assert_eq!(proposed(&rt), 1);
}

#[test]
fn ned_022_the_panel_links_moves_copies_and_deletes_without_dragging() {
    let mut rt = start();
    select(&mut rt, &["chart"]);
    click(&mut rt, "ed/connect/in");
    // Neither its own ports nor inputs are among the choices.
    assert!(shows(&rt, "ed/target/join/out") && !shows(&rt, "ed/target/join/a"));
    click(&mut rt, "ed/target/join/out");
    assert_eq!(now(&rt).links().len(), 4);
    assert!(!shows(&rt, "ed/targets"));
    click(&mut rt, "ed/move/down");
    let at = now(&rt).node(&Id::new("chart")).unwrap().at();
    assert_eq!(at, [990.0, 110.0]);
    click(&mut rt, "ed/duplicate");
    assert_eq!(now(&rt).nodes().len(), 6);
    let (nodes, _) = rt.state.own.editor.selected();
    assert_eq!(nodes, [Id::new("chart-1")]);
    click(&mut rt, "ed/delete");
    assert_eq!(now(&rt).nodes().len(), 5);
    select(&mut rt, &["join"]);
    click(&mut rt, "ed/link/2");
    assert_eq!(rt.state.own.editor.selected().1, [Id::new("2")]);
    assert!(spoken(&rt).contains("Open orders, Matching to Join, Left"));
    click(&mut rt, "ed/delete");
    assert!(now(&rt).link(&Id::new("2")).is_none());
}

#[test]
fn ned_023_the_palette_adds_nodes_beside_each_other() {
    let mut rt = run(with(Flow::new(kinds()).unwrap()), build, false, WINDOW);
    for _ in 0..3 {
        click(&mut rt, "ed/add/join");
    }
    let places: Vec<_> = now(&rt).nodes().map(FlowNode::at).collect();
    assert_eq!(places.len(), 3);
    assert!(places[0] != places[1] && places[1] != places[2]);
    // The new one is selected, so that its ports can be linked at once.
    assert_eq!(rt.state.own.editor.selected().0, [Id::new("join-3")]);
    assert!(shows(&rt, "ed/connect/a"));
}

#[test]
fn ned_024_the_keyboard_walks_moves_copies_and_deletes_in_one_step() {
    let mut rt = start();
    let at = middle(&rt, &node("orders"));
    tap(&mut rt, at, 1);
    press(&mut rt, Key::Right);
    let (nodes, _) = rt.state.own.editor.selected();
    assert_eq!(nodes, [Id::new("open")]);
    let alt = Mods {
        alt: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Down, alt);
    let at = now(&rt).node(&Id::new("open")).unwrap().at();
    assert!(at[1] > 0.0);
    command(&mut rt, 'd', false);
    assert_eq!(now(&rt).nodes().len(), 6);
    // Two nodes and their links: one step.
    select(&mut rt, &["open", "join"]);
    let before = now(&rt).clone();
    let steps = proposed(&rt);
    press(&mut rt, Key::Delete);
    assert_eq!(proposed(&rt), steps + 1);
    assert_eq!(now(&rt).nodes().len(), 4);
    command(&mut rt, 'z', false);
    assert_eq!(*now(&rt), before);
}

#[test]
fn ned_025_arranging_is_one_step_and_the_overview_map_follows() {
    let mut rt = start();
    click(&mut rt, "ed/arrange");
    assert_eq!(proposed(&rt), 1);
    let at = |id: &str| now(&rt).node(&Id::new(id)).unwrap().at()[0];
    assert!(at("orders") < at("open") && at("open") < at("join"));
    assert!(!shows(&rt, "ed/overview"));
    click(&mut rt, "ed/overview-toggle");
    assert!(shows(&rt, "ed/overview"));
}

#[test]
fn ned_026_what_the_host_refuses_is_gone_from_the_view() {
    let mut own = own();
    own.agrees = false;
    let mut rt = run(own, build, false, WINDOW);
    let from = middle(&rt, &node("chart"));
    drag(&mut rt, from, [from[0] - 60.0, from[1] + 80.0]);
    assert_eq!(proposed(&rt), 1);
    let after = middle(&rt, &node("chart"));
    assert!(
        (after[0] - from[0]).abs() < 1.0 && (after[1] - from[1]).abs() < 1.0,
        "{from:?} {after:?}"
    );
    select(&mut rt, &["chart"]);
    press(&mut rt, Key::Delete);
    click(&mut rt, "ed/delete");
    assert!(shows(&rt, &node("chart")));
    let out = middle(&rt, "ed/pane:port:join:out");
    let into = middle(&rt, "ed/pane:port:chart:in");
    drag(&mut rt, out, into);
    assert_eq!(rt.state.own.editor.flow().links().len(), 3);
    assert!(!spoken(&rt).contains("link-1"));
}

#[test]
fn ned_027_read_only_shows_and_selects_but_changes_nothing() {
    let mut own = own();
    own.read_only = true;
    let mut rt = run(own, build, false, WINDOW);
    assert!(!shows(&rt, "ed/palette") && !shows(&rt, "ed/undo"));
    let from = middle(&rt, &node("chart"));
    drag(&mut rt, from, [from[0], from[1] + 80.0]);
    press(&mut rt, Key::Delete);
    assert_eq!(proposed(&rt), 0);
    assert_eq!(rt.state.own.editor.selected().0, [Id::new("chart")]);
    rt.state.own.data = Loadable::Failed("no answer".into());
    settle(&mut rt);
    assert!(spoken(&rt).contains("no answer"));
}

#[test]
fn ned_022_every_link_of_a_port_is_reached_page_by_page() {
    let many = |port: FlowPort| port.many(true);
    let ports = vec![
        many(FlowPort::input("in", "In")),
        many(FlowPort::output("out", "Out")),
    ];
    let mut flow = Flow::new(vec![FlowKind::new("k", "Kind", ports)])
        .unwrap()
        .circles(true);
    let nodes = (0..12_u8).map(|n| {
        let at = [f32::from(n % 4) * 330.0, f32::from(n / 4) * 176.0];
        FlowNode::new(format!("n{n}"), "k", format!("Node {n}"), at)
    });
    // From the first one to every node, itself included.
    let links = (0..12_u8).map(|n| {
        let to = PortRef::new(format!("n{n}"), "in");
        FlowLink::new(format!("l{n:02}"), PortRef::new("n0", "out"), to)
    });
    let (nodes, links) = (nodes.collect(), links.collect());
    flow.apply(&FlowChange::Add { nodes, links }).unwrap();
    let mut rt = run(with(flow), build, false, WINDOW);
    select(&mut rt, &["n0"]);
    assert!(shows(&rt, "ed/link/l00") && shows(&rt, "ed/link/l00/end"));
    assert!(!shows(&rt, "ed/link/l11"));
    click(&mut rt, "ed/links/out/after");
    assert!(shows(&rt, "ed/link/l11"));
    click(&mut rt, "ed/link/l11");
    click(&mut rt, "ed/delete");
    assert!(now(&rt).link(&Id::new("l11")).is_none());
}

#[test]
#[allow(clippy::disallowed_methods)] // The time is what is tested.
fn ned_028_the_largest_graph_shows_soon_and_a_phone_has_room() {
    // 32 ports on each node: the most that a kind can have.
    let ports = |way: fn(String, String) -> FlowPort, name: &str| {
        let port = |n| way(format!("{name}{n}"), format!("{name} {n}")).many(true);
        (0..16).map(port).collect::<Vec<_>>()
    };
    let mut all = ports(FlowPort::input, "in");
    all.extend(ports(FlowPort::output, "out"));
    let mut flow = Flow::new(vec![FlowKind::new("k", "Kind", all)]).unwrap();
    let nodes = (0..500_u16).map(|n| {
        let at = [f32::from(n % 25) * 330.0, f32::from(n / 25) * 800.0];
        FlowNode::new(format!("n{n}"), "k", format!("Node {n}"), at)
    });
    let links = (0..1_000_u16).map(|n| {
        let (from, side) = (n % 499, n / 499);
        let ends = [(from, "out"), (from + 1, "in")];
        let [from, to] =
            ends.map(|(n, port)| PortRef::new(format!("n{n}"), format!("{port}{side}")));
        FlowLink::new(format!("l{n}"), from, to)
    });
    let (nodes, links) = (nodes.collect(), links.collect());
    flow.apply(&FlowChange::Add { nodes, links }).unwrap();
    assert_eq!((flow.nodes().len(), flow.links().len()), (500, 1_000));
    let start = std::time::Instant::now();
    let mut rt = run(with(flow), build, false, WINDOW);
    let shown = start.elapsed();
    assert!(rt.elements().len() < 6_000, "{}", rt.elements().len());
    rt.state.own.editor.select(&[Id::new("n0")]);
    settle(&mut rt);
    let start = std::time::Instant::now();
    click(&mut rt, "ed/connect/out5");
    let linking = start.elapsed();
    assert!(shows(&rt, "ed/targets"));
    eprintln!("shown {shown:?}, linking {linking:?}");
    // Each stands for several frames of an unoptimized build.
    assert!(
        shown.as_secs() < 5 && linking.as_secs() < 5,
        "{shown:?} {linking:?}"
    );
    let mut own = own();
    own.editor.select(&[Id::new("join")]);
    let rt = run(own, build, false, PHONE);
    within(&rt, 390.0, "the editor");
}

#[test]
fn the_pictures_of_an_editor() {
    pictures("editor-plain", own, build, |_| {});
    pictures("editor-selected", own, build, |rt| select(rt, &["join"]));
    pictures("editor-linking", own, build, |rt| {
        select(rt, &["chart"]);
        click(rt, "ed/connect/in");
    });
}
