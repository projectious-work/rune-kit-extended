//! `diagram-view@v3` with `graph-editing@v1`: a user moves, links, names, adds and deletes the nodes of a
//! graph.

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::graph::{EditHistory, Editable, MOST_GRAPH_NAME};
use rune_kit_extended::rune::{El, Key, Mods, Runtime, TouchPhase};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{
    GraphChange, GraphData, GraphEdit, GraphEvent, GraphItem, GraphLink, GraphNode, GraphState,
    GraphView,
};

use super::{
    App, PHONE, WINDOW, click, command, drag, hold, middle, pictures, press, press_with, rect, run,
    save, settle, shows, spoken, tap, write,
};

struct Own {
    graph: GraphState,
    history: EditHistory<GraphData>,
    accepts: bool,
    events: Vec<GraphEvent>,
}

fn data() -> GraphData {
    let nodes = vec![
        GraphNode::new("web", "Web shop", [0.0, 0.0]).detail("client"),
        GraphNode::new("app", "Phone app", [0.0, 120.0]).detail("client"),
        GraphNode::new("api", "Order API", [260.0, 0.0]),
        GraphNode::new("db", "Database", [520.0, 0.0]).error(true),
        GraphNode::new("mail", "Mail", [520.0, 120.0]),
    ];
    let links = vec![
        GraphLink::new("w-a", "web", "api").label("HTTPS"),
        GraphLink::new("p-a", "app", "api"),
        GraphLink::new("a-d", "api", "db"),
        GraphLink::new("a-m", "api", "mail"),
    ];
    GraphData::new(nodes, links).unwrap()
}

fn own() -> Own {
    let history = EditHistory::new(data());
    let mut graph = GraphState::new("graph");
    graph.show(&history);
    Own {
        graph,
        history,
        accepts: true,
        events: Vec::new(),
    }
}

fn build(app: &App<Own>, kit: &Kit) -> El {
    GraphView::new(
        "Services",
        |a: &App<Own>| &a.own.graph,
        |a: &mut App<Own>| &mut a.own.graph,
    )
    .on_event(|a: &mut App<Own>, event, _| a.own.events.push(event))
    .on_edit(|a: &mut App<Own>, edit, _| {
        match edit {
            GraphEdit::Proposed(_) if !a.own.accepts => {}
            GraphEdit::Proposed(change) => a.own.history.apply(&change).unwrap(),
            GraphEdit::Undo => assert!(a.own.history.undo()),
            GraphEdit::Redo => assert!(a.own.history.redo()),
            _ => {}
        }
        a.own.graph.show(&a.own.history);
    })
    .build(app, kit)
}

fn start() -> Runtime<App<Own>> {
    run(own(), build, false, WINDOW)
}

fn now(rt: &Runtime<App<Own>>) -> &GraphData {
    rt.state.own.history.now()
}

fn node<'a>(rt: &'a Runtime<App<Own>>, id: &str) -> &'a GraphNode {
    let mut nodes = now(rt).nodes().iter();
    nodes.find(|node| node.id().as_str() == id).unwrap()
}

fn place(rt: &Runtime<App<Own>>, id: &str) -> [f32; 2] {
    middle(rt, &format!("graph/node/{id}"))
}

fn choose(rt: &mut Runtime<App<Own>>, id: &str) {
    let at = place(rt, id);
    tap(rt, at, 1);
    assert_eq!(chosen(rt), Some(GraphItem::Node(Id::new(id))));
}

fn chosen(rt: &Runtime<App<Own>>) -> Option<GraphItem> {
    rt.state.own.graph.selected().cloned()
}

fn has(rt: &Runtime<App<Own>>, from: &str, to: &str) -> usize {
    let links = now(rt).links().iter();
    let links = links.filter(|l| l.from().as_str() == from && l.to().as_str() == to);
    links.count()
}

fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < 2.0
}

#[test]
fn dgm_030_a_node_follows_the_pointer_and_the_others_stay() {
    let mut rt = start();
    let (from, still) = (place(&rt, "mail"), place(&rt, "api"));
    let to = [from[0] + 50.0, from[1] + 90.0];
    hold(&mut rt, from, to);
    assert!(near(place(&rt, "mail"), to), "while it is held");
    assert!(!rt.state.own.history.can_undo());
    rt.pointer_up(to[0], to[1]);
    settle(&mut rt);
    assert!(near(place(&rt, "mail"), to) && near(place(&rt, "api"), still));
    assert_eq!(chosen(&rt), Some(GraphItem::Node(Id::new("mail"))));
    command(&mut rt, 'z', false);
    assert!(near(place(&rt, "mail"), from) && near(place(&rt, "api"), still));
    assert!(!rt.state.own.history.can_undo(), "one drag is one step");
    command(&mut rt, 'z', true);
    assert!(near(place(&rt, "mail"), to));
}

#[test]
fn dgm_031_a_node_goes_into_the_row_of_another_one() {
    let mut rt = start();
    let from = place(&rt, "api");
    // Four points beside the row of the phone app, and far from every column.
    let row = place(&rt, "app")[1] - from[1];
    drag(&mut rt, from, [from[0] + 37.0, from[1] + row + 4.0]);
    assert_eq!(node(&rt, "api").at()[1], 120.0);
    let column = node(&rt, "api").at()[0];
    assert!((column - 260.0).abs() > 20.0, "{column}");
    // Back where it was is no step.
    let from = place(&rt, "api");
    hold(&mut rt, from, [from[0] + 40.0, from[1] + 40.0]);
    rt.pointer_move(from[0], from[1]);
    rt.pointer_up(from[0], from[1]);
    settle(&mut rt);
    rt.state.own.history.undo();
    assert!(!rt.state.own.history.can_undo());
}

#[test]
fn dgm_032_links_come_from_the_handle_and_from_a_list() {
    let mut rt = start();
    choose(&mut rt, "web");
    let (handle, db) = (middle(&rt, "graph/link-handle"), place(&rt, "db"));
    let (own, count) = (place(&rt, "web"), now(&rt).links().len());
    drag(&mut rt, handle, db);
    assert_eq!(has(&rt, "web", "db"), 1);
    // Into the empty, to itself or once more is no link.
    for to in [[db[0], db[1] + 300.0], own, db] {
        drag(&mut rt, handle, to);
    }
    assert_eq!(now(&rt).links().len(), count + 1);
    click(&mut rt, "graph/edit/link");
    assert!(shows(&rt, "graph/choice/to/mail") && !shows(&rt, "graph/choice/to/db"));
    write(&mut rt, "phone");
    press(&mut rt, Key::Enter);
    assert_eq!(has(&rt, "web", "app"), 1);
}

#[test]
fn dgm_033_a_link_is_named_and_deleted() {
    let mut rt = start();
    let line = place_of_link(&rt, "w-a");
    tap(&mut rt, line, 1);
    let link = GraphItem::Link(Id::new("w-a"));
    assert_eq!(chosen(&rt), Some(link.clone()));
    let line = place_of_link(&rt, "w-a");
    tap(&mut rt, line, 2);
    assert!(shows(&rt, "graph/name/0") && !shows(&rt, "graph/name/1"));
    write(&mut rt, "gRPC");
    press(&mut rt, Key::Enter);
    assert_eq!(now(&rt).links()[0].name(), Some("gRPC"));
    assert_eq!(chosen(&rt), Some(link));
    press(&mut rt, Key::Delete);
    assert_eq!(has(&rt, "web", "api"), 0);
    assert_eq!(chosen(&rt), None);
    assert_eq!(
        rt.state.own.events.last(),
        Some(&GraphEvent::Selected(None))
    );
}

fn place_of_link(rt: &Runtime<App<Own>>, id: &str) -> [f32; 2] {
    middle(rt, &format!("graph/link/{id}"))
}

#[test]
fn dgm_034_everything_goes_by_keys() {
    let mut rt = start();
    choose(&mut rt, "mail");
    press(&mut rt, Key::Function(2));
    write(&mut rt, "Letters");
    press(&mut rt, Key::Enter);
    assert_eq!(node(&rt, "mail").name(), "Letters");
    press(&mut rt, Key::Insert);
    write(&mut rt, "Queue");
    press(&mut rt, Key::Enter);
    assert_eq!(has(&rt, "mail", "node-1"), 1);
    assert_eq!(chosen(&rt), Some(GraphItem::Node(Id::new("node-1"))));
    // It stands in the row of what it is linked with, free of the others.
    let [x, y] = node(&rt, "node-1").at();
    assert!(x > 700.0 && y == 120.0, "{x} {y}");
    let alt = Mods {
        alt: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Down, alt);
    assert_eq!(node(&rt, "node-1").at(), [x, 140.0]);
    // Enter still opens it, and the arrows still walk along the links.
    press(&mut rt, Key::Enter);
    let opened = GraphEvent::Activated(GraphItem::Node(Id::new("node-1")));
    assert_eq!(rt.state.own.events.last(), Some(&opened));
    press(&mut rt, Key::Left);
    assert_eq!(chosen(&rt), Some(GraphItem::Link(Id::new("link-1"))));
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Delete);
    assert_eq!(now(&rt).nodes().len(), 5);
    assert_eq!(has(&rt, "mail", "node-1"), 0);
    for _ in 0..4 {
        command(&mut rt, 'z', false);
    }
    assert_eq!(*now(&rt), data());
}

#[test]
fn dgm_035_what_the_host_refuses_changes_nothing() {
    let mut rt = start();
    rt.state.own.accepts = false;
    choose(&mut rt, "mail");
    let from = place(&rt, "mail");
    drag(&mut rt, from, [from[0], from[1] + 90.0]);
    assert!(near(place(&rt, "mail"), from));
    press(&mut rt, Key::Delete);
    assert_eq!(*now(&rt), data());
}

#[test]
fn dgm_036_an_empty_graph_takes_a_first_node() {
    let mut own = own();
    own.history = EditHistory::new(GraphData::default());
    own.graph.show(&own.history);
    let mut rt = run(own, build, false, WINDOW);
    click(&mut rt, "graph/edit/add");
    write(&mut rt, "First");
    press(&mut rt, Key::Enter);
    let pane = rect(&rt, "graph/pane");
    let [x, y] = place(&rt, "node-1");
    assert!(x > pane[0] && x < pane[0] + pane[2] && y > pane[1] && y < pane[1] + pane[3]);
    // Alone it moves too, and does not jump back into the middle.
    let from = [x, y];
    drag(&mut rt, from, [x + 80.0, y - 60.0]);
    assert!(near(place(&rt, "node-1"), [x + 80.0, y - 60.0]));
    press(&mut rt, Key::Delete);
    assert!(now(&rt).nodes().is_empty() && shows(&rt, "graph/edit/add"));
}

#[test]
fn dgm_037_a_double_press_on_the_ground_fits_and_a_drag_there_pans() {
    let mut rt = start();
    click(&mut rt, "graph/in");
    click(&mut rt, "graph/in");
    let [x, y, _, h] = rect(&rt, "graph/pane");
    let ground = [x + 4.0, y + h - 4.0];
    let (held, scale) = (place(&rt, "api"), rt.state.own.graph.scale());
    drag(&mut rt, ground, [ground[0] + 40.0, ground[1]]);
    assert!(near(place(&rt, "api"), [held[0] + 40.0, held[1]]));
    assert!(!rt.state.own.history.can_undo());
    tap(&mut rt, ground, 2);
    assert!(rt.state.own.graph.scale() < scale);
}

fn add(node: GraphNode, link: GraphLink) -> GraphChange {
    GraphChange::Add {
        nodes: vec![(9, node)],
        links: vec![(0, link)],
    }
}

/// Changes that do not fit are refused as a whole, and random ones go back to where they began.
#[test]
fn dgm_038_changes_fit_or_leave_no_trace() {
    let id = |id: &str| Id::new(id);
    let mut graph = data();
    let long = "x".repeat(MOST_GRAPH_NAME + 1);
    let unknown = Err(ModelError::UnknownId { id: id("none") });
    let rename = |name: &str| GraphChange::Rename {
        id: id("web"),
        name: name.to_owned(),
        detail: None,
    };
    let limit = Err(ModelError::LimitExceeded {
        limit: "graph_name",
    });
    for (change, want) in [
        (rename(&long), limit),
        (
            GraphChange::Move(vec![(id("web"), [1.0, 1.0]), (id("none"), [0.0; 2])]),
            unknown.clone(),
        ),
        (
            GraphChange::Move(vec![(id("web"), [f32::NAN, 1.0])]),
            Err(ModelError::NonFinite { index: 0 }),
        ),
        (
            GraphChange::Move(vec![(id("web"), [1.0e9, 1.0])]),
            Err(ModelError::InvalidDomain),
        ),
        (
            GraphChange::Remove {
                nodes: vec![id("web")],
                links: vec![id("none")],
            },
            unknown.clone(),
        ),
        (
            add(
                GraphNode::new("new", "New", [0.0; 2]),
                GraphLink::new("l", "new", "none"),
            ),
            unknown,
        ),
        (
            add(
                GraphNode::new("web", "Web", [0.0; 2]),
                GraphLink::new("l", "web", "db"),
            ),
            Err(ModelError::DuplicateId { id: id("web") }),
        ),
    ] {
        assert_eq!(graph.apply(&change), want);
        assert_eq!(graph, data());
    }
}

/// What the host gave comes back, also where it is longer than what a user may type.
#[test]
fn dgm_038_undo_brings_back_long_names_and_many_nodes() {
    let long = "x".repeat(MOST_GRAPH_NAME + 1);
    let mut nodes: Vec<_> = (0..20_002)
        .map(|n| GraphNode::new(format!("n{n}"), "Node", [0.0, n as f32]))
        .collect();
    nodes[0] = GraphNode::new("n0", &long, [0.0; 2]);
    let start = GraphData::new(nodes, Vec::new()).unwrap();
    let mut history = EditHistory::new(start.clone());
    let rename = GraphChange::Rename {
        id: Id::new("n0"),
        name: "Short".into(),
        detail: None,
    };
    let remove = GraphChange::Remove {
        nodes: vec![Id::new("n0")],
        links: Vec::new(),
    };
    for change in [rename, remove] {
        history.apply(&change).unwrap();
        let after = history.now().clone();
        assert!(history.undo() && *history.now() == start);
        assert!(history.redo() && *history.now() == after);
        assert!(history.undo());
    }
}

/// A change by someone else leaves the others where they are.
#[test]
fn dgm_030_a_change_from_outside_keeps_the_view() {
    let mut rt = start();
    click(&mut rt, "graph/in");
    let before = place(&rt, "api");
    let change = GraphChange::Move(vec![(Id::new("web"), [-200.0, -90.0])]);
    rt.state.own.history.apply(&change).unwrap();
    let own = &mut rt.state.own;
    own.graph.show(&own.history);
    settle(&mut rt);
    assert!(near(place(&rt, "api"), before));
}

#[test]
fn dgm_038_random_changes_go_back_to_where_they_began() {
    let id = |id: &str| Id::new(id);
    let mut seed = 11_u64;
    let mut next = move |most: usize| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(seed >> 33).unwrap() % most.max(1)
    };
    let mut history = EditHistory::new(data());
    for round in 0..3_000 {
        let before = history.now().clone();
        let some = |n: usize| {
            before
                .nodes()
                .get(n % 7)
                .map_or(id("none"), |n| n.id().clone())
        };
        let link = before
            .links()
            .get(next(9))
            .map_or(id("none"), |l| l.id().clone());
        let change = match next(5) {
            0 => GraphChange::Move(vec![(some(next(7)), [next(900) as f32, next(900) as f32])]),
            1 => GraphChange::Remove {
                nodes: vec![some(next(7))],
                links: vec![link],
            },
            2 => add(
                GraphNode::new(format!("n{}", next(9)), "New", [next(900) as f32, 0.0]),
                GraphLink::new(
                    format!("l{round}"),
                    some(next(7)).as_str(),
                    some(next(7)).as_str(),
                ),
            ),
            3 => GraphChange::Label {
                id: link,
                label: (next(2) == 0).then(|| "to".into()),
            },
            _ => GraphChange::Rename {
                id: some(next(7)),
                name: "Other".into(),
                detail: None,
            },
        };
        if history.apply(&change).is_err() {
            assert_eq!(*history.now(), before);
        } else {
            let after = history.now().clone();
            assert!(history.undo());
            assert_eq!(*history.now(), before);
            assert!(history.redo());
            assert_eq!(*history.now(), after);
        }
        if history.now().nodes().len() < 3 {
            history = EditHistory::new(data());
        }
    }
}

#[test]
fn dgm_034_a_finger_moves_only_what_is_selected() {
    let mut rt = start();
    let finger = |rt: &mut Runtime<App<Own>>, from: [f32; 2]| {
        rt.touch(1, TouchPhase::Started, from[0], from[1], 0.0);
        for step in 1..=8_u8 {
            let y = from[1] + 8.0 * f32::from(step);
            rt.touch(1, TouchPhase::Moved, from[0], y, 0.02 * f64::from(step));
            rt.frame(1.0 / 60.0);
        }
        rt.touch(1, TouchPhase::Moved, from[0], from[1] + 64.0, 0.6);
        rt.touch(1, TouchPhase::Ended, from[0], from[1] + 64.0, 0.8);
        settle(rt);
    };
    let from = place(&rt, "mail");
    finger(&mut rt, from);
    assert_eq!(*now(&rt), data());
    let from = place(&rt, "mail");
    rt.state
        .own
        .graph
        .select(Some(GraphItem::Node(Id::new("mail"))));
    settle(&mut rt);
    finger(&mut rt, from);
    assert!(node(&rt, "mail").at()[1] > 150.0);
}

#[test]
fn the_pictures_of_editing_a_graph() {
    pictures("graph-edit", own, build, |rt| choose(rt, "api"));
    pictures("graph-edit-name", own, build, |rt| {
        choose(rt, "mail");
        press(rt, Key::Function(2));
    });
    let mut rt = start();
    choose(&mut rt, "web");
    let (handle, to) = (middle(&rt, "graph/link-handle"), place(&rt, "mail"));
    hold(&mut rt, handle, to);
    save(&mut rt, "graph-edit-link-light", WINDOW);
    let mut rt = start();
    let from = place(&rt, "api");
    hold(&mut rt, from, [from[0] - 30.0, from[1] + 160.0]);
    save(&mut rt, "graph-edit-move-light", WINDOW);
    let mut rt = run(own(), build, true, PHONE);
    choose(&mut rt, "api");
    assert!(spoken(&rt).contains("Order API"));
    save(&mut rt, "graph-edit-phone-dark", PHONE);
}
