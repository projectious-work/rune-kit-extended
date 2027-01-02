//! `diagram-view@v3`, editing: changes of a graph, by the model and in the graph view.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::graph::{EditHistory, Editable};
use rune_kit_extended::rune::Runtime;
use rune_kit_extended::view::graph::{
    GraphChange, GraphData, GraphEdit, GraphEvent, GraphItem, GraphLink, GraphNode, GraphState,
    GraphView,
};
use rune_kit_extended::view::messages::{GraphMessages, Messages};

use crate::support::{click, press, press_with, settle, swipe};
use crate::tools::*;

const WIDTH: u32 = 1200;
const HEIGHT: u32 = 800;
/// The size of a node in the units of the data.
const NODE: [f32; 2] = [120.0, 40.0];

fn node(id: &str, name: &str, x: f32, y: f32) -> GraphNode {
    GraphNode::new(id, name, [x, y])
}

/// Alpha to Beta in one row, Gamma below Beta; `ab` and `bg`.
fn flow() -> GraphData {
    let nodes = vec![
        node("a", "Alpha", 0.0, 0.0),
        node("b", "Beta", 350.0, 0.0),
        node("g", "Gamma", 350.0, 220.0).detail("Last"),
    ];
    let links = vec![
        GraphLink::new("ab", "a", "b"),
        GraphLink::new("bg", "b", "g").label("then"),
    ];
    GraphData::new(nodes, links).unwrap()
}

fn words(data: &GraphData) -> Vec<String> {
    let nodes = data.nodes().iter().map(|node| {
        let (id, name, error) = (node.id().as_str(), node.name(), node.has_error());
        format!(
            "{id} {name} {:?} {:?} {error}",
            node.second_line(),
            node.at()
        )
    });
    let links = data.links().iter().map(|link| {
        let (id, from, to) = (link.id().as_str(), link.from().as_str(), link.to().as_str());
        format!("{id} {from} {to} {:?} {}", link.name(), link.has_error())
    });
    nodes.chain(links).collect()
}

fn remove(nodes: &[&str], links: &[&str]) -> GraphChange {
    GraphChange::Remove {
        nodes: nodes.iter().copied().map(id).collect(),
        links: links.iter().copied().map(id).collect(),
    }
}

fn rename(name: &str, to: &str, detail: Option<&str>) -> GraphChange {
    GraphChange::Rename {
        id: id(name),
        name: to.into(),
        detail: detail.map(str::to_owned),
    }
}

fn label(name: &str, to: Option<&str>) -> GraphChange {
    GraphChange::Label {
        id: id(name),
        label: to.map(str::to_owned),
    }
}

fn add(nodes: Vec<GraphNode>, links: Vec<GraphLink>) -> GraphChange {
    GraphChange::Add {
        nodes: nodes
            .into_iter()
            .enumerate()
            .map(|(at, node)| (at + 3, node))
            .collect(),
        links: links
            .into_iter()
            .enumerate()
            .map(|(at, link)| (at + 2, link))
            .collect(),
    }
}

/// `DGM-030` with `GRE-010` and `GRE-012`, `DGM-035`: each change goes back and forth, a deleted node
/// with all its links.
#[test]
fn dgm030_changes_go_back() {
    let new = || node("n", "New", 10.0, 90.0).detail("Two").error(true);
    let before = words(&flow());
    for change in [
        add(
            vec![new()],
            vec![GraphLink::new("an", "a", "n").error(true)],
        ),
        remove(&["b"], &[]),
        remove(&["a"], &["bg"]),
        remove(&[], &["bg"]),
        GraphChange::Move(vec![(id("a"), [5.0, 6.0]), (id("g"), [7.0, -8.0])]),
        rename("g", "Golf", None),
        rename("a", "Able", Some("First")),
        label("ab", Some("goes to")),
        label("bg", None),
    ] {
        let mut data = flow();
        let back = data.apply(&change).unwrap();
        let after = words(&data);
        assert_ne!(after, before);
        data.apply(&back).unwrap();
        assert_eq!(words(&data), before);
        let mut history = EditHistory::new(flow());
        history.apply(&change).unwrap();
        assert!(history.undo());
        assert_eq!(words(history.now()), before);
        assert!(history.redo());
        assert_eq!(words(history.now()), after);
    }
    let mut data = flow();
    data.apply(&remove(&["b"], &[])).unwrap();
    assert!(data.links().is_empty(), "both links led to Beta");
}

/// `DGM-038` with `DGM-021` and `GRE-011`: a change that leads to bad data is refused as a whole.
#[test]
fn dgm038_bad_changes_are_refused_as_a_whole() {
    let good = || node("n", "New", 0.0, 90.0);
    let long = "ä".repeat(501);
    let before = words(&flow());
    for (change, wanted) in [
        (
            add(vec![good(), node("a", "Twice", 0.0, 0.0)], vec![]),
            "duplicate_id",
        ),
        (
            add(vec![good()], vec![GraphLink::new("ab", "a", "n")]),
            "duplicate_id",
        ),
        (
            add(vec![good()], vec![GraphLink::new("x", "n", "nobody")]),
            "unknown_id",
        ),
        (
            add(vec![good(), node("m", "M", f32::NAN, 0.0)], vec![]),
            "non_finite",
        ),
        (
            add(vec![good(), node("m", "M", 10_000_001.0, 0.0)], vec![]),
            "invalid_domain",
        ),
        (
            add(vec![good(), node("m", &long, 0.0, 0.0)], vec![]),
            "limit_exceeded",
        ),
        (remove(&["a", "nobody"], &[]), "unknown_id"),
        (remove(&["a"], &["nothing"]), "unknown_id"),
        (
            GraphChange::Move(vec![(id("a"), [1.0, 1.0]), (id("x"), [0.0; 2])]),
            "unknown_id",
        ),
        (
            GraphChange::Move(vec![(id("a"), [1.0, 1.0]), (id("b"), [f32::INFINITY, 0.0])]),
            "non_finite",
        ),
        (
            GraphChange::Move(vec![(id("a"), [1.0, -10_000_001.0])]),
            "invalid_domain",
        ),
        (rename("nobody", "X", None), "unknown_id"),
        (rename("a", &long, None), "limit_exceeded"),
        (label("nothing", None), "unknown_id"),
        (label("ab", Some(&long)), "limit_exceeded"),
    ] {
        let mut data = flow();
        assert_eq!(code(data.apply(&change)), wanted);
        assert_eq!(words(&data), before);
        let mut history = EditHistory::new(flow());
        assert!(history.apply(&change).is_err() && !history.can_undo());
        assert_eq!(words(history.now()), before);
    }
    assert_eq!(limit(flow().apply(&rename("a", &long, None))), "graph_name");
    assert_eq!(
        code(flow().apply(&rename("a", &long[2..], None))),
        "accepted"
    );
}

/// `DGM-038`: a change leads to 20,000 nodes and 40,000 links at most.
#[test]
fn dgm038_changes_have_limits() {
    let nodes = |count: usize| -> Vec<GraphNode> {
        (0..count)
            .map(|at| node(&format!("n{at}"), "N", at as f32, 0.0))
            .collect()
    };
    let links = |count: usize| -> Vec<GraphLink> {
        let two = |at: usize| (at % 300, at / 300);
        let all = (0..count).map(|at| {
            let (from, to) = two(at);
            GraphLink::new(
                format!("l{at}"),
                format!("n{from}"),
                format!("n{}", 300 + to),
            )
        });
        all.collect()
    };
    let more = |at: usize| GraphChange::Add {
        nodes: vec![(at, node(&format!("m{at}"), "M", 0.0, 9.0))],
        links: vec![],
    };
    let mut data = GraphData::new(nodes(19_999), vec![]).unwrap();
    assert_eq!(limit(data.apply(&more(19_999))), "accepted");
    assert_eq!(limit(data.apply(&more(20_000))), "graph_nodes");
    assert_eq!(data.nodes().len(), 20_000);
    let link = |at: usize| GraphChange::Add {
        nodes: vec![],
        links: vec![(
            at,
            GraphLink::new(format!("m{at}"), format!("n{at}"), "n299"),
        )],
    };
    let mut data = GraphData::new(nodes(600), links(39_999)).unwrap();
    let first = GraphChange::Add {
        nodes: vec![],
        links: vec![(39_999, GraphLink::new("m1", "n1", "n2"))],
    };
    assert_eq!(limit(data.apply(&first)), "accepted");
    assert_eq!(limit(data.apply(&link(3))), "graph_links");
    assert_eq!(data.links().len(), 40_000);
}

/// `DGM-038`: an undo brings back what the application gave, also beyond the limits.
#[test]
fn dgm038_an_undo_goes_beyond_the_limits() {
    let long = "x".repeat(600);
    let nodes: Vec<GraphNode> = (0..20_001)
        .map(|at| {
            node(
                &format!("n{at}"),
                if at == 0 { &long } else { "N" },
                at as f32,
                0.0,
            )
        })
        .collect();
    let data = GraphData::new(nodes, vec![]).expect("the limits are those of a change");
    let mut history = EditHistory::new(data);
    history.apply(&remove(&["n5", "n6"], &[])).unwrap();
    history.apply(&rename("n0", "Short", None)).unwrap();
    assert!(history.undo());
    assert_eq!(history.now().nodes()[0].name(), long);
    assert!(history.undo());
    assert_eq!(history.now().nodes().len(), 20_001);
}

// The view

struct Desk {
    graph: GraphState,
    history: EditHistory<GraphData>,
    events: Vec<GraphEvent>,
    proposed: Vec<GraphChange>,
    takes: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    GraphView::new("Flow", |s: &Desk| &s.graph, |s: &mut Desk| &mut s.graph)
        .on_event(|s: &mut Desk, event, _| s.events.push(event))
        .on_edit(|s: &mut Desk, edit, _| {
            match edit {
                GraphEdit::Proposed(change) => {
                    if s.takes {
                        s.history
                            .apply(&change)
                            .expect("only what fits is proposed");
                    }
                    s.proposed.push(change);
                }
                GraphEdit::Undo => {
                    s.history.undo();
                }
                GraphEdit::Redo => {
                    s.history.redo();
                }
                _ => {}
            }
            s.graph.show(&s.history);
        })
        .node_size(NODE)
        .list(false)
        .build(s, &kit())
}

fn desk(data: GraphData, size: (f32, f32)) -> Runtime<Desk> {
    let history = EditHistory::new(data);
    let mut graph = GraphState::new("flow");
    graph.show(&history);
    let desk = Desk {
        graph,
        history,
        events: Vec::new(),
        proposed: Vec::new(),
        takes: true,
    };
    start(desk, view, size)
}

/// The graph at its natural size, so that a point of the window is one of the data.
fn natural() -> Runtime<Desk> {
    let mut rt = desk(flow(), (WIDTH as f32, HEIGHT as f32));
    enter_pane(&mut rt);
    press(&mut rt, letter("1"));
    assert!(close(rt.state.graph.scale(), 1.0, 0.000_1));
    rt
}

fn of<'a>(s: &'a Desk, name: &str) -> &'a GraphNode {
    s.history
        .now()
        .nodes()
        .iter()
        .find(|node| *node.id() == id(name))
        .expect("the node is there")
}

/// The middle of a node in the window. Nodes stand where the host says, so that one that is known
/// gives the places of all. The middle of Alpha is found by its name.
fn spots(rt: &Runtime<Desk>) -> impl Fn([f32; 2]) -> (f32, f32) + use<> {
    let area = pane(rt).rect;
    let name = live(rt).into_iter().find(|e| {
        let (x, y) = middle(e.rect);
        let inside = x > area[0] && x < area[0] + area[2] && y > area[1] && y < area[1] + area[3];
        inside && e.text.as_deref() == Some("Alpha")
    });
    let (x, y) = middle(name.expect("the name of Alpha").rect);
    let first = of(&rt.state, "a").at();
    move |at| (x + at[0] - first[0], y + at[1] - first[1])
}

fn spot(rt: &Runtime<Desk>, name: &str) -> (f32, f32) {
    spots(rt)(of(&rt.state, name).at())
}

fn choose(rt: &mut Runtime<Desk>, what: GraphItem) {
    rt.state.graph.select(Some(what));
    settle(rt);
}

fn node_item(name: &str) -> GraphItem {
    GraphItem::Node(id(name))
}

/// `DGM-030`, `GRE-032`, `GRE-026`: a dragged node stays where it is dropped, and the others stay.
#[test]
fn dgm030_a_node_stays_where_it_is_dropped() {
    let mut rt = natural();
    let (at, other) = (spot(&rt, "g"), spot(&rt, "b"));
    drag(&mut rt, at, (at.0 - 90.0, at.1 + 60.0));
    assert_eq!(rt.state.proposed.len(), 1);
    let now = of(&rt.state, "g").at();
    assert!(
        close(now[0], 260.0, 6.0) && close(now[1], 280.0, 6.0),
        "{now:?}"
    );
    assert_eq!(of(&rt.state, "a").at(), [0.0, 0.0]);
    assert_eq!(of(&rt.state, "b").at(), [350.0, 0.0]);
    let after = spot(&rt, "b");
    assert!(
        close(after.0, other.0, 1.0) && close(after.1, other.1, 1.0),
        "no jump"
    );
}

/// `DGM-031`, J6.1: near the row or column of another node a dragged one stands in it.
#[test]
fn dgm031_a_node_catches_the_row_of_another() {
    let mut rt = natural();
    let at = spot(&rt, "g");
    // Near the row of Alpha and Beta, far from every column.
    drag(&mut rt, at, (at.0 - 170.0, at.1 - 216.0));
    let now = of(&rt.state, "g").at();
    assert!(close(now[1], 0.0, 0.01), "the row: {now:?}");
    assert!(close(now[0], 180.0, 6.0), "the column is free: {now:?}");
    let mut rt = natural();
    let at = spot(&rt, "g");
    drag(&mut rt, at, (at.0 - 346.0, at.1 + 50.0));
    let now = of(&rt.state, "g").at();
    assert!(close(now[0], 0.0, 0.01), "the column of Alpha: {now:?}");
    let mut rt = natural();
    let at = spot(&rt, "g");
    drag(&mut rt, at, (at.0 - 170.0, at.1 - 195.0));
    let now = of(&rt.state, "g").at();
    assert!(
        close(now[1], 25.0, 1.0),
        "25 points away nothing catches: {now:?}"
    );
}

/// `DGM-031`, J6.1: while a node is dragged, its line follows.
#[test]
fn dgm031_the_lines_follow_a_dragged_node() {
    let pictures = [true, false].map(|linked| {
        let mut data = flow();
        if !linked {
            data.apply(&remove(&[], &["bg"])).unwrap();
        }
        let mut rt = desk(data, (WIDTH as f32, HEIGHT as f32));
        enter_pane(&mut rt);
        press(&mut rt, letter("1"));
        let at = spot(&rt, "g");
        let to = (at.0 - 200.0, at.1 + 40.0);
        hold(&mut rt, at, to);
        let all = picture(&mut rt, WIDTH, HEIGHT);
        rt.cancel_pointer();
        (all, to)
    });
    let [(with, to), (without, _)] = pictures;
    // The line ends at an edge of the node, whose middle is at the pointer.
    let around = [
        to.0 - NODE[0] / 2.0 - 15.0,
        to.1 - NODE[1] / 2.0 - 15.0,
        NODE[0] + 30.0,
        NODE[1] + 30.0,
    ];
    assert!(differs(&with, &without, WIDTH, around) > 10);
}

/// `GRE-024`, `DGM-030`: Alt with an arrow moves a node by 20 points.
#[test]
fn dgm030_alt_with_an_arrow_moves_a_node() {
    let mut rt = natural();
    choose(&mut rt, node_item("g"));
    for (key, wanted) in [
        (Key::Right, [370.0, 220.0]),
        (Key::Down, [370.0, 240.0]),
        (Key::Left, [350.0, 240.0]),
        (Key::Up, [350.0, 220.0]),
    ] {
        press_with(&mut rt, key, ALT);
        assert_eq!(of(&rt.state, "g").at(), wanted);
    }
    assert_eq!(rt.state.proposed.len(), 4);
}

/// `DGM-030`, `GRE-033`, J6.2: a link is drawn from the handle; `DGM-032`: not one that is there.
#[test]
fn dgm032_links_are_drawn_once() {
    let mut rt = natural();
    choose(&mut rt, node_item("a"));
    let handle = by_key(&rt, "flow/link-handle")
        .expect("a handle beside the node")
        .rect;
    let (beta, gamma) = (spot(&rt, "b"), spot(&rt, "g"));
    drag(&mut rt, middle(handle), beta);
    assert!(rt.state.proposed.is_empty(), "Alpha leads to Beta already");
    choose(&mut rt, node_item("a"));
    let itself = spot(&rt, "a");
    drag(&mut rt, middle(handle), itself);
    assert!(rt.state.proposed.is_empty(), "no link to itself");
    choose(&mut rt, node_item("a"));
    drag(&mut rt, middle(handle), gamma);
    let links = rt.state.history.now().links();
    assert_eq!(links.len(), 3);
    assert_eq!((links[2].from(), links[2].to()), (&id("a"), &id("g")));
}

/// `DGM-032`, J6.2: the list of targets offers neither the node itself nor one that is linked.
#[test]
fn dgm032_the_list_offers_only_new_links() {
    let mut rt = natural();
    choose(&mut rt, node_item("a"));
    edit_tool(&mut rt, "flow", "link");
    assert!(by_key(&rt, "flow/choice/to/a").is_none());
    assert!(by_key(&rt, "flow/choice/to/b").is_none());
    click(&mut rt, "flow/choice/to/g");
    assert_eq!(rt.state.history.now().links().len(), 3);
}

/// `DGM-033`, J6.2: a press on any part of a line selects the link, which gets a name and is deleted.
#[test]
fn dgm033_a_link_is_selected_named_and_deleted() {
    let mut rt = natural();
    let place = spots(&rt);
    // The line from Alpha to Beta is free from 60 to 290.
    for x in [110.0, 150.0, 175.0, 210.0, 240.0] {
        rt.state.graph.select(None);
        settle(&mut rt);
        click_at(&mut rt, place([x, 0.0]));
        assert!(
            rt.state.graph.selected() == Some(&GraphItem::Link(id("ab"))),
            "at {x}"
        );
    }
    press(&mut rt, Key::Function(2));
    write_over(&mut rt, "flow/name/0", "leads to");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.history.now().links()[0].name(), Some("leads to"));
    enter_pane(&mut rt);
    choose(&mut rt, GraphItem::Link(id("ab")));
    press(&mut rt, Key::Delete);
    assert_eq!(rt.state.history.now().links().len(), 1);
    assert_eq!(rt.state.history.now().nodes().len(), 3);
}

/// `DGM-034`, `GRE-025`: a node gets a second line together with its name, as one change.
#[test]
fn dgm034_a_node_has_a_second_line() {
    let mut rt = natural();
    let at = spot(&rt, "a");
    double_at(&mut rt, at);
    write_over(&mut rt, "flow/name/0", "Start");
    write_over(&mut rt, "flow/name/1", "Six o'clock");
    press(&mut rt, Key::Enter);
    let node = of(&rt.state, "a");
    assert_eq!(
        (node.name(), node.second_line()),
        ("Start", Some("Six o'clock"))
    );
    assert_eq!(rt.state.proposed.len(), 1);
}

fn overlap(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < NODE[0] && (a[1] - b[1]).abs() < NODE[1]
}

/// `DGM-034`, J6.3: a new node is linked from the selected one and stands at a free place, or near the
/// middle of the pane where none is selected.
#[test]
fn dgm034_a_new_node_finds_a_free_place() {
    let mut rt = natural();
    enter_pane(&mut rt);
    for round in 1..=3 {
        choose(&mut rt, node_item("a"));
        press(&mut rt, Key::Insert);
        press(&mut rt, Key::Escape);
        let now = rt.state.history.now();
        assert_eq!(now.nodes().len(), 3 + round);
        let (new, rest) = now.nodes().split_last().unwrap();
        let link = now.links().last().unwrap();
        assert_eq!((link.from(), link.to()), (&id("a"), new.id()));
        assert!(
            rest.iter().all(|node| !overlap(node.at(), new.at())),
            "{:?}",
            new.at()
        );
        enter_pane(&mut rt);
    }
    let mut rt = natural();
    rt.state.graph.select(None);
    settle(&mut rt);
    let area = pane(&rt).visible;
    edit_tool(&mut rt, "flow", "add");
    press(&mut rt, Key::Escape);
    let now = rt.state.history.now();
    assert_eq!((now.nodes().len(), now.links().len()), (4, 2), "no link");
    let (at, centre) = (spots(&rt)(now.nodes()[3].at()), middle(area));
    // "Near" has no number in the contract: a quarter of the pane to each side is taken here.
    assert!(
        close(at.0, centre.0, area[2] / 4.0) && close(at.1, centre.1, area[3] / 4.0),
        "{at:?}"
    );
}

/// `DGM-035`, `GRE-027`, J6.3: a deleted node takes its links along, and one undo brings all back.
#[test]
fn dgm035_a_deleted_node_comes_back_with_its_links() {
    let mut rt = natural();
    let before = words(rt.state.history.now());
    choose(&mut rt, node_item("b"));
    press(&mut rt, Key::Delete);
    assert_eq!(rt.state.history.now().nodes().len(), 2);
    assert!(rt.state.history.now().links().is_empty());
    let there = |rt: &Runtime<Desk>| match rt.state.graph.selected() {
        Some(GraphItem::Node(name)) => rt
            .state
            .history
            .now()
            .nodes()
            .iter()
            .any(|node| node.id() == name),
        Some(GraphItem::Link(_)) => false,
        None => rt.state.events.contains(&GraphEvent::Selected(None)),
    };
    assert!(there(&rt));
    command(&mut rt, 'z', false);
    assert_eq!(words(rt.state.history.now()), before);
    command(&mut rt, 'z', true);
    assert_eq!(rt.state.history.now().nodes().len(), 2);
}

/// `DGM-036`, J6.4: an empty graph shows the pane and the buttons, and a first node is added.
#[test]
fn dgm036_an_empty_graph_can_be_filled() {
    let one = GraphData::new(vec![node("a", "Alpha", 0.0, 0.0)], vec![]).unwrap();
    let mut rt = desk(one, (WIDTH as f32, HEIGHT as f32));
    enter_pane(&mut rt);
    choose(&mut rt, node_item("a"));
    press(&mut rt, Key::Delete);
    assert!(rt.state.history.now().nodes().is_empty());
    assert!(
        !is_named(&rt, "status", &Messages::default().empty),
        "no preset"
    );
    let area = pane(&rt).visible;
    assert!(area[2] > 600.0 && area[3] > 300.0, "{area:?}");
    edit_tool(&mut rt, "flow", "add");
    assert_eq!(rt.state.history.now().nodes().len(), 1);
}

/// `DGM-037`, J6.4: a double press on the ground still fits, and a drag there still pans.
#[test]
fn dgm037_the_ground_still_pans_and_fits() {
    let mut rt = natural();
    press(&mut rt, letter("0"));
    let fit = rt.state.graph.scale();
    press(&mut rt, letter("1"));
    let before = spot(&rt, "a");
    let area = pane(&rt).visible;
    let ground = (area[0] + 60.0, area[1] + area[3] - 90.0);
    drag(&mut rt, ground, (ground.0 + 50.0, ground.1 - 30.0));
    let after = spot(&rt, "a");
    assert!(close(after.0 - before.0, 50.0, 6.0) && close(after.1 - before.1, -30.0, 6.0));
    for _ in 0..2 {
        press(&mut rt, letter("-"));
    }
    double_at(&mut rt, ground);
    assert!(close(rt.state.graph.scale(), fit, 0.001));
    assert!(rt.state.proposed.is_empty());
}

/// `DGM-030`, `GRE-021`, J6.5: when the application refuses a change, nothing moves, and it is said.
#[test]
fn dgm030_a_refusal_moves_nothing() {
    let mut rt = natural();
    rt.state.takes = false;
    let at = spot(&rt, "a");
    announced(&mut rt);
    drag(&mut rt, at, (at.0 + 30.0, at.1 + 130.0));
    assert_eq!(rt.state.proposed.len(), 1);
    assert!(heard(&mut rt, &GraphMessages::default().refused));
    let after = spot(&rt, "a");
    assert!(close(after.0, at.0, 1.0) && close(after.1, at.1, 1.0));
    assert_eq!(rt.state.graph.nodes()[0].at(), [0.0, 0.0]);
}

/// `GRE-023`, `DGM-030`: a finger moves the selected node only, elsewhere the picture.
#[test]
fn dgm030_a_finger_moves_only_the_selected_node() {
    let mut rt = natural();
    rt.state.graph.select(None);
    settle(&mut rt);
    let at = spot(&rt, "g");
    let to = (at.0 - 90.0, at.1 + 60.0);
    swipe(&mut rt, at, to, 10.0);
    settle(&mut rt);
    assert!(rt.state.proposed.is_empty());
    let mut rt = natural();
    choose(&mut rt, node_item("g"));
    swipe(&mut rt, at, to, 20.0);
    settle(&mut rt);
    assert_eq!(rt.state.proposed.len(), 1);
    let now = of(&rt.state, "g").at();
    assert!(
        close(now[0], 260.0, 12.0) && close(now[1], 280.0, 12.0),
        "{now:?}"
    );
}

/// `GRE-040`, `DGM-030`: a phone has every button, in the line or in its menu, and the boxes for a
/// name and a target stay in the window.
#[test]
fn dgm030_a_phone_has_all_buttons() {
    let needed = [
        "undo", "redo", "add", "rename", "link", "unlink", "delete", "left", "right", "up", "down",
    ];
    for size in [(WIDTH as f32, HEIGHT as f32), (390.0, 844.0)] {
        let mut rt = desk(flow(), size);
        choose(&mut rt, node_item("b"));
        let there = edit_tools(&mut rt, "flow");
        for tool in needed {
            assert!(there.iter().any(|one| one == tool), "{tool} in {there:?}");
        }
        for (tool, part) in [("rename", "name"), ("link", "choice")] {
            edit_tool(&mut rt, "flow", tool);
            let area = by_key(&rt, &format!("flow/{part}"))
                .expect("the box is open")
                .rect;
            assert!(
                area[0] >= -0.5 && area[0] + area[2] <= size.0 + 0.5,
                "{part}: {area:?}"
            );
            assert!(
                area[1] >= -0.5 && area[1] + area[3] <= size.1 + 0.5,
                "{part}: {area:?}"
            );
            press(&mut rt, Key::Escape);
        }
    }
}

/// `GRE-029`, `GRE-022`: Enter still opens what is selected, and a click moves nothing.
#[test]
fn dgm030_enter_still_opens() {
    let mut rt = natural();
    let at = spot(&rt, "b");
    click_at(&mut rt, at);
    assert!(rt.state.graph.selected() == Some(&node_item("b")));
    enter_pane(&mut rt);
    choose(&mut rt, node_item("b"));
    rt.state.events.clear();
    press(&mut rt, Key::Enter);
    assert!(rt.state.events == [GraphEvent::Activated(node_item("b"))]);
    assert!(rt.state.proposed.is_empty());
    let chosen: Option<&Id> = match rt.state.graph.selected() {
        Some(GraphItem::Node(name)) => Some(name),
        _ => None,
    };
    assert_eq!(chosen, Some(&id("b")));
}
