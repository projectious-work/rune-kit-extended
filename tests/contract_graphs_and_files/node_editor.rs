//! `node-editor@v1`: graphs of steps with ports, their history and the editor.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::graph::{
    Flow, FlowChange, FlowError, FlowHistory, FlowKind, FlowLink, FlowNode, FlowPort,
    MOST_FLOW_KINDS, MOST_FLOW_LINKS, MOST_FLOW_NODES, MOST_FLOW_PORTS, PortRef,
};
use rune_kit_extended::rune::{ElementInfo, Runtime};
use rune_kit_extended::view::graph::{NodeEditorEvent, NodeEditorState, NodeEditorView};
use rune_kit_extended::view::messages::Messages;

use crate::support::{click, press, press_with, settle, tab_to};
use crate::tools::*;

/// `source` gives rows, `filter` takes and gives rows, `sink` takes any number of rows, `draw`
/// takes pictures and `any` takes what it gets.
fn kinds() -> Vec<FlowKind> {
    vec![
        FlowKind::new(
            "source",
            "Source",
            vec![FlowPort::output("out", "Rows").carries("rows")],
        ),
        FlowKind::new(
            "filter",
            "Filter",
            vec![
                FlowPort::input("in", "Rows").carries("rows").many(false),
                FlowPort::output("out", "Kept").carries("rows"),
            ],
        ),
        FlowKind::new(
            "sink",
            "Sink",
            vec![FlowPort::input("in", "All").carries("rows").many(true)],
        ),
        FlowKind::new(
            "draw",
            "Drawing",
            vec![
                FlowPort::input("in", "Image")
                    .carries("picture")
                    .many(false),
            ],
        ),
        FlowKind::new(
            "any",
            "Note",
            vec![FlowPort::input("in", "Anything").many(false)],
        ),
    ]
}

fn place(node: &str, port: &str) -> PortRef {
    PortRef::new(node, port)
}

fn link(name: &str, from: &str, to: &str) -> FlowLink {
    FlowLink::new(name, place(from, "out"), place(to, "in"))
}

fn add(nodes: Vec<FlowNode>, links: Vec<FlowLink>) -> FlowChange {
    FlowChange::Add { nodes, links }
}

/// `read` to `keep` to `save`, with `show` and `note` unlinked.
fn report() -> Flow {
    let mut flow = Flow::new(kinds()).unwrap();
    let node = |id: &str, kind: &str, name: &str, at| FlowNode::new(id, kind, name, at);
    let nodes = vec![
        node("read", "source", "Orders", [0.0, 0.0]),
        node("keep", "filter", "Only open", [300.0, 0.0]),
        node("save", "sink", "Archive", [600.0, 0.0]),
        node("show", "draw", "Chart", [300.0, 220.0]),
        node("note", "any", "Remark", [600.0, 220.0]),
    ];
    let links = vec![link("l1", "read", "keep"), link("l2", "keep", "save")];
    flow.apply(&add(nodes, links)).unwrap();
    flow
}

/// The nodes and links as text, in the order of their identities.
fn content(flow: &Flow) -> Vec<String> {
    let nodes = flow.nodes().map(|n| {
        format!(
            "{} {} {} {:?}",
            n.id().as_str(),
            n.kind().as_str(),
            n.name(),
            n.at()
        )
    });
    let end = |at: &PortRef| format!("{}.{}", at.node.as_str(), at.port.as_str());
    let links = flow
        .links()
        .map(|l| format!("{} {} {}", l.id().as_str(), end(l.from()), end(l.to())));
    let mut all: Vec<String> = nodes.chain(links).collect();
    all.sort();
    all
}

fn refusal<T>(result: Result<T, FlowError>) -> &'static str {
    match result {
        Ok(_) => "accepted",
        Err(error) => error.code(),
    }
}

/// `NED-010`: ports link only from an output to an input, in whatever order they are given.
#[test]
fn ned010_an_output_links_to_an_input() {
    let flow = report();
    let ends = [place("read", "out"), place("save", "in")];
    assert!(flow.can_link(&ends[0], &ends[1]).unwrap() == ends);
    assert!(flow.can_link(&ends[1], &ends[0]).unwrap() == ends);
    let two_outputs = flow.can_link(&place("read", "out"), &place("keep", "out"));
    assert_eq!(refusal(two_outputs), "same_way");
    let two_inputs = flow.can_link(&place("save", "in"), &place("note", "in"));
    assert_eq!(refusal(two_inputs), "same_way");
}

/// `NED-010`, NJ3.2: contents have to be the same unless one port says nothing about it, and the
/// refusal has its reason in words.
#[test]
fn ned010_contents_have_to_fit() {
    let flow = report();
    let other = flow.can_link(&place("read", "out"), &place("show", "in"));
    let Err(error) = other else {
        panic!("rows went into a picture");
    };
    assert_eq!(error.code(), "other_content");
    let reason = error.to_string();
    assert!(
        reason.contains("rows") && reason.contains("picture"),
        "{reason}"
    );
    assert!(reason.contains(' '), "{reason}");
    assert!(
        flow.can_link(&place("read", "out"), &place("note", "in"))
            .is_ok()
    );
}

/// `NED-010`: an input without room, a link that is there already and an unknown port are refused.
#[test]
fn ned010_full_inputs_and_repeated_links_are_refused() {
    let mut flow = report();
    let more = add(
        vec![FlowNode::new("extra", "source", "Returns", [0.0, 300.0])],
        Vec::new(),
    );
    flow.apply(&more).unwrap();
    let full = flow.can_link(&place("extra", "out"), &place("keep", "in"));
    assert_eq!(refusal(full), "taken");
    let again = flow.can_link(&place("keep", "out"), &place("save", "in"));
    assert_eq!(refusal(again), "linked");
    assert!(
        flow.can_link(&place("extra", "out"), &place("save", "in"))
            .is_ok()
    );
    assert!(
        flow.can_link(&place("extra", "gone"), &place("save", "in"))
            .is_err()
    );
    assert!(
        flow.can_link(&place("gone", "out"), &place("save", "in"))
            .is_err()
    );
}

fn ring(circles: bool) -> Flow {
    let mut flow = Flow::new(kinds()).unwrap().circles(circles);
    let node = |id: &str| FlowNode::new(id, "filter", id, [0.0, 0.0]);
    let nodes = vec![node("a"), node("b"), node("c")];
    flow.apply(&add(nodes, vec![link("1", "a", "b"), link("2", "b", "c")]))
        .unwrap();
    flow
}

/// `NED-010`: a link that closes a circle is refused only where the graph allows none.
#[test]
fn ned010_circles_are_refused_where_they_are_not_allowed() {
    let (from, to) = (place("c", "out"), place("a", "in"));
    assert_eq!(refusal(ring(false).can_link(&from, &to)), "circle");
    assert!(ring(true).can_link(&from, &to).is_ok());
    let own = (place("c", "out"), place("c", "in"));
    let mut single = ring(false);
    single
        .apply(&FlowChange::Remove {
            nodes: Vec::new(),
            links: vec![id("2")],
        })
        .unwrap();
    assert_eq!(refusal(single.can_link(&own.0, &own.1)), "circle");
    // The rule holds for a change too, not only for the question.
    let change = add(Vec::new(), vec![link("3", "c", "a")]);
    assert_eq!(refusal(ring(false).apply(&change)), "circle");
}

/// `NED-010`: the targets of a port are exactly those that it can be linked with.
#[test]
fn ned010_targets_are_the_ports_that_fit() {
    let flow = report();
    let found = flow.targets(&place("read", "out"));
    let names: Vec<&str> = found.iter().map(|at| at.node.as_str()).collect();
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(
        names.contains(&"save") && names.contains(&"note"),
        "{names:?}"
    );
}

/// `NED-011`: each kind of change gives the one that takes it back.
#[test]
fn ned011_each_change_gives_its_way_back() {
    let start = report();
    let changes = [
        add(
            vec![FlowNode::new("n", "any", "New", [1.0, 2.0])],
            vec![link("l9", "read", "n")],
        ),
        FlowChange::Remove {
            nodes: vec![id("keep")],
            links: Vec::new(),
        },
        FlowChange::Remove {
            nodes: Vec::new(),
            links: vec![id("l1")],
        },
        FlowChange::Move(vec![(id("read"), [7.0, 8.0]), (id("save"), [9.0, 9.0])]),
        FlowChange::Rename {
            id: id("show"),
            name: "Map".into(),
        },
    ];
    for change in &changes {
        let mut flow = start.clone();
        let back = flow.apply(change).unwrap();
        assert_ne!(content(&flow), content(&start));
        let again = flow.apply(&back).unwrap();
        assert_eq!(content(&flow), content(&start));
        flow.apply(&again).unwrap();
        assert_ne!(content(&flow), content(&start));
    }
}

/// `NED-011`: a deleted node takes its links along, and both come back.
#[test]
fn ned011_links_go_and_come_back_with_their_node() {
    let mut flow = report();
    let removal = FlowChange::Remove {
        nodes: vec![id("keep")],
        links: Vec::new(),
    };
    let back = flow.apply(&removal).unwrap();
    assert_eq!((flow.nodes().len(), flow.links().len()), (4, 0));
    flow.apply(&back).unwrap();
    assert_eq!((flow.nodes().len(), flow.links().len()), (5, 2));
    assert_eq!(content(&flow), content(&report()));
}

/// `NED-012`: a copy has the selected nodes and only the links between them, with new identities.
#[test]
fn ned012_a_copy_has_the_links_between_its_nodes() {
    let mut flow = report();
    let change = flow.copied(&[id("read"), id("keep")], [20.0, 30.0]);
    let FlowChange::Add { nodes, links } = &change else {
        panic!("a copy adds");
    };
    assert_eq!((nodes.len(), links.len()), (2, 1));
    for node in nodes {
        assert!(flow.node(node.id()).is_none(), "the identity is new");
    }
    assert!(flow.link(links[0].id()).is_none());
    let named = |name: &str| nodes.iter().find(|n| n.name().contains(name)).unwrap();
    assert!(links[0].from().node == *named("Orders").id());
    assert!(links[0].to().node == *named("Only open").id());
    assert_eq!(named("Orders").at(), [20.0, 30.0]);
    assert_eq!(named("Only open").at(), [320.0, 30.0]);
    flow.apply(&change).unwrap();
    assert_eq!((flow.nodes().len(), flow.links().len()), (7, 3));
}

/// `NED-013`: one bad part refuses the whole change.
#[test]
fn ned013_a_change_is_taken_whole_or_not_at_all() {
    let node = |id: &str| FlowNode::new(id, "any", "New", [0.0, 0.0]);
    let bad = [
        add(vec![node("n")], vec![link("l9", "read", "show")]),
        add(vec![node("n"), node("read")], Vec::new()),
        add(
            vec![node("n"), FlowNode::new("m", "unheard", "New", [0.0, 0.0])],
            Vec::new(),
        ),
        FlowChange::Remove {
            nodes: vec![id("read"), id("nobody")],
            links: Vec::new(),
        },
        FlowChange::Remove {
            nodes: vec![id("read")],
            links: vec![id("nothing")],
        },
        FlowChange::Move(vec![(id("read"), [5.0, 5.0]), (id("nobody"), [0.0, 0.0])]),
        FlowChange::Move(vec![
            (id("read"), [5.0, 5.0]),
            (id("keep"), [f32::NAN, 0.0]),
        ]),
    ];
    for (at, change) in bad.iter().enumerate() {
        let mut flow = report();
        assert_ne!(refusal(flow.apply(change)), "accepted", "change {at}");
        assert_eq!(content(&flow), content(&report()), "change {at}");
    }
}

/// `NED-014`: kinds and ports with the same identity, or more than the limits, are refused.
#[test]
fn ned014_kinds_and_ports_are_bounded_and_unique() {
    assert_eq!((MOST_FLOW_KINDS, MOST_FLOW_PORTS), (200, 32));
    let kind = |id: String, ports: usize| {
        let ports = (0..ports).map(|at| FlowPort::input(at.to_string(), "Port"));
        FlowKind::new(id, "Kind", ports.collect())
    };
    let many = |count: usize| (0..count).map(|at| kind(at.to_string(), 1)).collect();
    assert_eq!(code(Flow::new(many(200))), "accepted");
    assert_eq!(code(Flow::new(many(201))), "limit_exceeded");
    assert_eq!(code(Flow::new(vec![kind("a".into(), 32)])), "accepted");
    assert_eq!(
        code(Flow::new(vec![kind("a".into(), 33)])),
        "limit_exceeded"
    );
    let twice = vec![kind("a".into(), 1), kind("a".into(), 1)];
    assert_eq!(code(Flow::new(twice)), "duplicate_id");
    let ports = vec![FlowPort::input("p", "One"), FlowPort::output("p", "Two")];
    assert_eq!(
        code(Flow::new(vec![FlowKind::new("a", "A", ports)])),
        "duplicate_id"
    );
}

/// The nodes `s0`, `s1`, … of the kind `sink`, and one `source` before them.
fn crowd(nodes: usize) -> Flow {
    let mut flow = Flow::new(kinds()).unwrap();
    let sinks = (1..nodes).map(|at| FlowNode::new(format!("s{at}"), "sink", "Sink", [0.0, 0.0]));
    let first = FlowNode::new("s0", "source", "Source", [0.0, 0.0]);
    flow.apply(&add(
        std::iter::once(first).chain(sinks).collect(),
        Vec::new(),
    ))
    .unwrap();
    flow
}

/// `NED-014`: 500 nodes and 1,000 links are taken, one more of either and doubled identities are
/// refused.
#[test]
fn ned014_nodes_and_links_are_bounded_and_unique() {
    assert_eq!((MOST_FLOW_NODES, MOST_FLOW_LINKS), (500, 1_000));
    let mut full = crowd(500);
    let one = |id: &str| {
        add(
            vec![FlowNode::new(id, "sink", "Sink", [0.0, 0.0])],
            Vec::new(),
        )
    };
    assert_eq!(refusal(full.apply(&one("more"))), "limit_exceeded");
    assert_eq!(refusal(crowd(3).apply(&one("s1"))), "duplicate_id");
    // Four sources times 250 sinks make 1,000 links.
    let sources: Vec<FlowNode> = (1..5)
        .map(|at| FlowNode::new(format!("q{at}"), "source", "Source", [0.0, 0.0]))
        .collect();
    let mut flow = crowd(260);
    flow.apply(&add(sources, Vec::new())).unwrap();
    let links = (1..5).flat_map(|from| {
        (1..251).map(move |to| {
            link(
                &format!("{from}-{to}"),
                &format!("q{from}"),
                &format!("s{to}"),
            )
        })
    });
    flow.apply(&add(Vec::new(), links.collect())).unwrap();
    assert_eq!(flow.links().len(), 1_000);
    let more = add(Vec::new(), vec![link("more", "q1", "s251")]);
    assert_eq!(refusal(flow.apply(&more)), "limit_exceeded");
    let mut flow = report();
    let twice = add(Vec::new(), vec![link("l1", "read", "save")]);
    assert_eq!(refusal(flow.apply(&twice)), "duplicate_id");
}

fn shift(step: u16) -> FlowChange {
    FlowChange::Move(vec![(id("read"), [f32::from(step), 0.0])])
}

/// `NED-015`, NJ1.1: 200 steps go back and forth, and a new change drops what was taken back.
#[test]
fn ned015_two_hundred_steps_go_back_and_forth() {
    let mut history = FlowHistory::new(report());
    assert!(!history.can_undo() && !history.can_redo() && !history.undo() && !history.redo());
    for step in 1..=200 {
        history.apply(&shift(step)).unwrap();
    }
    let x = |history: &FlowHistory| history.flow().node(&id("read")).unwrap().at()[0];
    for step in (0..200_u16).rev() {
        assert!(history.can_undo() && history.undo());
        assert!(close(x(&history), f32::from(step), 0.0));
    }
    assert!(!history.can_undo());
    for _ in 0..200 {
        assert!(history.redo());
    }
    assert!(close(x(&history), 200.0, 0.0) && !history.can_redo());
    history.undo();
    history.undo();
    history.apply(&shift(999)).unwrap();
    assert!(!history.can_redo() && !history.redo());
    assert!(history.undo());
    assert!(close(x(&history), 198.0, 0.0));
}

/// `NED-015`: a refused change is no step.
#[test]
fn ned015_a_refused_change_is_no_step() {
    let mut history = FlowHistory::new(report());
    let bad = FlowChange::Rename {
        id: id("nobody"),
        name: "X".into(),
    };
    assert!(history.apply(&bad).is_err());
    assert!(!history.can_undo());
}

/// `NED-016`: arranging sets the nodes in layers along their links, apart from each other, in one
/// change.
#[test]
fn ned016_arranging_makes_layers() {
    let mut flow = report();
    let all: Vec<Id> = flow.nodes().map(|n| n.id().clone()).collect();
    flow.apply(&FlowChange::Move(
        all.iter().map(|id| (id.clone(), [5.0, 5.0])).collect(),
    ))
    .unwrap();
    let mut history = FlowHistory::new(flow);
    let change = history
        .flow()
        .arranged(|_| [160.0, 80.0], [40.0, 40.0])
        .unwrap()
        .unwrap();
    history.apply(&change).unwrap();
    let at = |name: &str| history.flow().node(&id(name)).unwrap().at();
    let later =
        |axis: usize| at("read")[axis] < at("keep")[axis] && at("keep")[axis] < at("save")[axis];
    assert!(later(0) || later(1), "the links lead on");
    for (place, a) in all.iter().enumerate() {
        for b in &all[place + 1..] {
            let (p, q) = (at(a.as_str()), at(b.as_str()));
            let apart = (p[0] - q[0]).abs() >= 159.9 || (p[1] - q[1]).abs() >= 79.9;
            assert!(apart, "{} covers {}", a.as_str(), b.as_str());
        }
    }
    assert!(history.undo() && !history.can_undo());
}

// The view

struct Desk {
    editor: NodeEditorState,
    history: FlowHistory,
    events: Vec<NodeEditorEvent>,
    refuses: bool,
    read_only: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    NodeEditorView::new("Report", |s: &Desk| &s.editor, |s: &mut Desk| &mut s.editor)
        .read_only(s.read_only)
        .on_event(|s: &mut Desk, event, _| {
            match &event {
                NodeEditorEvent::Proposed(change) if !s.refuses => {
                    s.history.apply(change).unwrap();
                }
                NodeEditorEvent::Undo => {
                    s.history.undo();
                }
                NodeEditorEvent::Redo => {
                    s.history.redo();
                }
                _ => {}
            }
            s.editor.show(&s.history);
            s.events.push(event);
        })
        .build(s, &kit())
}

fn desk(flow: Flow, size: (f32, f32)) -> Runtime<Desk> {
    let history = FlowHistory::new(flow);
    let mut editor = NodeEditorState::new("ed");
    editor.show(&history);
    let (events, refuses, read_only) = (Vec::new(), false, false);
    start(
        Desk {
            editor,
            history,
            events,
            refuses,
            read_only,
        },
        view,
        size,
    )
}

fn wide() -> Runtime<Desk> {
    desk(report(), (1200.0, 800.0))
}

/// What was proposed since the last call.
fn proposals(rt: &mut Runtime<Desk>) -> Vec<FlowChange> {
    let all = std::mem::take(&mut rt.state.events).into_iter();
    all.filter_map(|event| match event {
        NodeEditorEvent::Proposed(change) => Some(change),
        _ => None,
    })
    .collect()
}

fn card(rt: &Runtime<Desk>, node: &str) -> ElementInfo {
    by_end(rt, &format!(":node:{node}"))
}

fn port(rt: &Runtime<Desk>, node: &str, port: &str) -> (f32, f32) {
    middle(by_end(rt, &format!(":port:{node}:{port}")).rect)
}

/// The drawing around the cards.
fn drawing(rt: &Runtime<Desk>, node: &str) -> [f32; 4] {
    let key = card(rt, node).key.unwrap();
    let (graph, _) = key.split_once(":node:").unwrap();
    by_key(rt, graph).unwrap().visible
}

/// A place on the card that is no port.
fn grip(rt: &Runtime<Desk>, node: &str) -> (f32, f32) {
    let [left, top, width, _] = card(rt, node).rect;
    (left + width / 2.0, top + 10.0)
}

fn center(rt: &Runtime<Desk>, node: &str) -> (f32, f32) {
    middle(card(rt, node).rect)
}

/// `NED-020`: a drag proposes one change, and only at its end.
#[test]
fn ned020_a_drag_proposes_one_move_at_its_end() {
    let mut rt = wide();
    let from = grip(&rt, "show");
    hold(&mut rt, from, (from.0 + 60.0, from.1 + 50.0));
    assert!(proposals(&mut rt).is_empty(), "while the mouse is down");
    rt.pointer_up(from.0 + 60.0, from.1 + 50.0);
    settle(&mut rt);
    let all = proposals(&mut rt);
    let [FlowChange::Move(moves)] = &all[..] else {
        panic!("{} changes", all.len());
    };
    assert_eq!(moves.len(), 1);
    assert!(moves[0].0 == id("show"));
    assert!(
        moves[0].1[0] > 300.0 && moves[0].1[1] > 220.0,
        "{:?}",
        moves[0].1
    );
}

/// `NED-021`, NJ1.1: a link drawn from port to port is proposed where the ports fit, and can be
/// undone.
#[test]
fn ned021_a_drawn_link_is_proposed_where_ports_fit() {
    let mut rt = wide();
    let (from, to) = (port(&rt, "read", "out"), port(&rt, "note", "in"));
    drag(&mut rt, from, to);
    let all = proposals(&mut rt);
    let [FlowChange::Add { nodes, links }] = &all[..] else {
        panic!("{} changes", all.len());
    };
    assert!(nodes.is_empty() && links.len() == 1);
    assert!(*links[0].from() == place("read", "out") && *links[0].to() == place("note", "in"));
    assert_eq!(rt.state.history.flow().links().len(), 3);
    command(&mut rt, 'z', false);
    assert_eq!(rt.state.history.flow().links().len(), 2);
    let (from, to) = (port(&rt, "read", "out"), port(&rt, "show", "in"));
    rt.state.events.clear();
    drag(&mut rt, from, to);
    assert!(
        proposals(&mut rt).is_empty(),
        "rows do not go into a picture"
    );
}

/// `NED-021`: while a link is drawn, a port that fits looks different from before.
#[test]
fn ned021_ports_that_fit_are_marked_meanwhile() {
    let mut rt = wide();
    let (from, fits) = (port(&rt, "read", "out"), port(&rt, "note", "in"));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let look = |rt: &mut Runtime<Desk>| {
        let all = picture(rt, 1200, 800);
        let (x, y) = (fits.0 as usize, fits.1 as usize);
        let rows = y - 12..y + 12;
        rows.flat_map(|y| all[y * 1200 + x - 12..y * 1200 + x + 12].to_vec())
            .collect::<Vec<_>>()
    };
    let before = look(&mut rt);
    // To an empty place below the first card, far from the port that is looked at.
    hold(&mut rt, from, (from.0 + 10.0, from.1 + 120.0));
    let during = look(&mut rt);
    assert!(before != during);
}

/// `NED-022`: the panel moves, copies and deletes the selected node without a drag.
#[test]
fn ned022_the_panel_moves_copies_and_deletes() {
    let mut rt = wide();
    rt.state.editor.select(&[id("show")]);
    settle(&mut rt);
    click(&mut rt, "ed/move/right");
    let all = proposals(&mut rt);
    let [FlowChange::Move(moves)] = &all[..] else {
        panic!("{} changes", all.len());
    };
    assert!(moves[0].1[0] > 300.0 && close(moves[0].1[1], 220.0, 0.01));
    click(&mut rt, "ed/duplicate");
    assert!(matches!(&proposals(&mut rt)[..], [FlowChange::Add { nodes, .. }] if nodes.len() == 1));
    assert_eq!(rt.state.history.flow().nodes().len(), 6);
    rt.state.editor.select(&[id("show")]);
    settle(&mut rt);
    click(&mut rt, "ed/delete");
    assert!(
        matches!(&proposals(&mut rt)[..], [FlowChange::Remove { nodes, .. }] if *nodes == [id("show")])
    );
}

/// `NED-022`, NJ2.1: a link is made with the button of a port and a list of ends that fit.
#[test]
fn ned022_the_panel_links_from_a_list() {
    let mut rt = wide();
    rt.state.editor.select(&[id("read")]);
    settle(&mut rt);
    click(&mut rt, "ed/connect/out");
    let list = by_key(&rt, "ed/targets").expect("the list of ends").rect;
    let buttons = |rt: &Runtime<Desk>, name: &str| {
        live(rt).into_iter().find(|e| {
            let (x, y) = middle(e.rect);
            let inside =
                x >= list[0] && x <= list[0] + list[2] && y >= list[1] && y <= list[1] + list[3];
            inside
                && e.focusable
                && e.accessible_name
                    .as_deref()
                    .is_some_and(|n| n.contains(name))
        })
    };
    assert!(buttons(&rt, "Chart").is_none(), "a picture does not fit");
    let end = buttons(&rt, "Remark").expect("the note fits");
    click_at(&mut rt, middle(end.rect));
    let all = proposals(&mut rt);
    let [FlowChange::Add { links, .. }] = &all[..] else {
        panic!("{} changes", all.len());
    };
    assert!(*links[0].from() == place("read", "out") && *links[0].to() == place("note", "in"));
}

/// `NED-022`: each of thirty links of one port can be taken away in the panel, page by page.
#[test]
fn ned022_every_link_of_a_port_is_within_reach() {
    let mut flow = crowd(31);
    let links = (1..31).map(|at| link(&format!("l{at}"), "s0", &format!("s{at}")));
    flow.apply(&add(Vec::new(), links.collect())).unwrap();
    let mut rt = desk(flow, (1200.0, 800.0));
    rt.state.editor.select(&[id("s0")]);
    settle(&mut rt);
    let words = Messages::default();
    let mut seen = Vec::new();
    for _ in 0..40 {
        for e in live(&rt) {
            let key = e.key.unwrap_or_default();
            if key.starts_with("ed/link/") && !seen.contains(&key) {
                seen.push(key);
            }
        }
        let next = [&words.graph_next, &words.next_page]
            .into_iter()
            .flat_map(|name| rt.find_all_by_role("button", name))
            .find(|e| !e.disabled);
        let Some(next) = next.filter(|_| seen.len() < 30) else {
            break;
        };
        click_at(&mut rt, middle(next.rect));
    }
    assert_eq!(seen.len(), 30, "{seen:?}");
    let last = seen.last().unwrap().clone();
    rt.state.events.clear();
    click(&mut rt, &last);
    let all = proposals(&mut rt);
    let wanted = last.strip_prefix("ed/link/").unwrap();
    assert!(
        matches!(&all[..], [FlowChange::Remove { nodes, links }] if nodes.is_empty() && *links == [id(wanted)])
    );
}

/// `NED-023`, NJ1.2: a kind in the palette gives a node of it, in view and beside the others.
#[test]
fn ned023_the_palette_adds_beside_the_others() {
    let mut rt = wide();
    for count in 6..9 {
        click(&mut rt, "ed/add/any");
        let all = proposals(&mut rt);
        let [FlowChange::Add { nodes, .. }] = &all[..] else {
            panic!("{} changes", all.len());
        };
        assert!(nodes.len() == 1 && *nodes[0].kind() == id("any"));
        assert_eq!(rt.state.history.flow().nodes().len(), count);
        let fresh = nodes[0].id().as_str();
        let new = card(&rt, fresh).rect;
        let area = drawing(&rt, fresh);
        let (x, y) = middle(new);
        assert!(x > area[0] && x < area[0] + area[2] && y > area[1] && y < area[1] + area[3]);
        let others: Vec<String> = rt
            .state
            .history
            .flow()
            .nodes()
            .map(|n| n.id().as_str().to_owned())
            .collect();
        for other in others.iter().filter(|other| *other != fresh) {
            let old = card(&rt, other).rect;
            let apart = new[0] + new[2] <= old[0] + 0.5
                || old[0] + old[2] <= new[0] + 0.5
                || new[1] + new[3] <= old[1] + 0.5
                || old[1] + old[3] <= new[1] + 0.5;
            assert!(apart, "the new node covers {other}");
        }
    }
}

/// `NED-024`, NJ2.2: with the keyboard a node is moved three times in three steps, copied and
/// deleted, and all of it is undone and done again.
#[test]
fn ned024_the_keyboard_changes_the_graph() {
    let mut rt = wide();
    let at = center(&rt, "show");
    click_at(&mut rt, at);
    assert!(rt.state.editor.selected().0 == [id("show")]);
    rt.state.events.clear();
    // The contract names no key for moving: the arrows, or Alt with them as in graph-editing@v1.
    press_with(&mut rt, Key::Right, ALT);
    let with_alt = !proposals(&mut rt).is_empty();
    let first = usize::from(with_alt);
    for _ in first..3 {
        let mods = if with_alt {
            ALT
        } else {
            rune_kit_extended::rune::Mods::default()
        };
        press_with(&mut rt, Key::Right, mods);
    }
    assert_eq!(proposals(&mut rt).len(), 3 - first);
    for _ in 0..3 {
        command(&mut rt, 'z', false);
    }
    assert!(!rt.state.history.can_undo(), "three moves are three steps");
    command(&mut rt, 'z', true);
    assert!(rt.state.history.can_undo());
    tab_to(&mut rt, "ed/duplicate");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.history.flow().nodes().len(), 6);
    let at = center(&rt, "show");
    click_at(&mut rt, at);
    press(&mut rt, Key::Delete);
    assert!(rt.state.history.flow().node(&id("show")).is_none());
}

/// `NED-024`: undo and redo work with Ctrl as well as with Cmd.
#[test]
fn ned024_both_keys_undo_and_redo() {
    for mac in [false, true] {
        let mut rt = wide();
        let at = center(&rt, "show");
        click_at(&mut rt, at);
        press(&mut rt, Key::Delete);
        assert!(rt.state.history.can_undo());
        command_on(&mut rt, mac, 'z', false);
        assert!(!rt.state.history.can_undo(), "on a Mac: {mac}");
        command_on(&mut rt, mac, 'z', true);
        assert!(rt.state.history.can_undo(), "on a Mac: {mac}");
    }
}

/// `NED-025`, NJ1.2: one button arranges everything in one step, and the overview map follows.
#[test]
fn ned025_arranging_is_one_step_and_the_map_follows() {
    let mut rt = wide();
    rt.state.editor.set_overview(Some(true));
    settle(&mut rt);
    let [left, top, width, height] = by_key(&rt, "ed/overview").unwrap().rect;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let map = |rt: &mut Runtime<Desk>| {
        let all = picture(rt, 1200, 800);
        let rows = top as usize..(top + height) as usize;
        rows.flat_map(|y| {
            all[y * 1200 + left as usize..y * 1200 + (left + width) as usize].to_vec()
        })
        .collect::<Vec<_>>()
    };
    let before = map(&mut rt);
    click(&mut rt, "ed/arrange");
    assert!(matches!(&proposals(&mut rt)[..], [FlowChange::Move(_)]));
    rt.pointer_leave();
    settle(&mut rt);
    assert!(map(&mut rt) != before);
    click(&mut rt, "ed/undo");
    assert!(!rt.state.history.can_undo());
    assert_eq!(content(rt.state.history.flow()), content(&report()));
}

/// `NED-026`, NJ3.1: what the host refuses disappears from the view.
#[test]
fn ned026_a_refused_change_disappears() {
    let mut rt = wide();
    rt.state.refuses = true;
    let before = card(&rt, "show").rect;
    let from = grip(&rt, "show");
    drag(&mut rt, from, (from.0 + 70.0, from.1 + 60.0));
    assert_eq!(proposals(&mut rt).len(), 1);
    let after = card(&rt, "show").rect;
    assert!(close(before[0], after[0], 0.5) && close(before[1], after[1], 0.5));
    let (from, to) = (port(&rt, "read", "out"), port(&rt, "note", "in"));
    drag(&mut rt, from, to);
    assert_eq!(proposals(&mut rt).len(), 1);
    assert_eq!(content(rt.state.editor.flow()), content(&report()));
}

/// `NED-027`: a read-only editor selects and zooms but proposes nothing.
#[test]
fn ned027_read_only_proposes_nothing() {
    let mut rt = wide();
    rt.state.read_only = true;
    settle(&mut rt);
    let at = center(&rt, "show");
    click_at(&mut rt, at);
    assert!(rt.state.editor.selected().0 == [id("show")]);
    press(&mut rt, Key::Delete);
    press_with(&mut rt, Key::Right, ALT);
    press(&mut rt, Key::Right);
    let from = grip(&rt, "show");
    drag(&mut rt, from, (from.0 + 70.0, from.1 + 60.0));
    let (from, to) = (port(&rt, "read", "out"), port(&rt, "note", "in"));
    drag(&mut rt, from, to);
    assert!(proposals(&mut rt).is_empty());
    for key in ["ed/add/any", "ed/delete", "ed/duplicate", "ed/arrange"] {
        assert!(by_key(&rt, key).is_none_or(|e| e.disabled), "{key}");
    }
    let before = rt.state.editor.scale();
    let at = center(&rt, "show");
    click_at(&mut rt, at);
    press(&mut rt, letter("+"));
    assert!(rt.state.editor.scale() > before);
}

/// 500 nodes of a kind with 32 ports and 1,000 links.
fn largest() -> Flow {
    let mut ports: Vec<FlowPort> = (0..16)
        .map(|at| FlowPort::input(format!("i{at}"), format!("In {at}")).many(true))
        .collect();
    ports.extend(
        (0..16).map(|at| FlowPort::output(format!("o{at}"), format!("Out {at}")).many(true)),
    );
    let mut flow = Flow::new(vec![FlowKind::new("k", "Kind", ports)]).unwrap();
    let nodes = (0..500_u16).map(|at| {
        let place = [f32::from(at % 25) * 400.0, f32::from(at / 25) * 700.0];
        FlowNode::new(format!("n{at}"), "k", format!("Node {at}"), place)
    });
    // Each node to the next two, and the last to none.
    let link = |name: String, from: u16, to: u16| {
        let ends = (
            PortRef::new(format!("n{from}"), "o0"),
            PortRef::new(format!("n{to}"), "i0"),
        );
        FlowLink::new(name, ends.0, ends.1)
    };
    let near = (0..499).map(|at| link(format!("a{at}"), at, at + 1));
    let far = (0..498).map(|at| link(format!("b{at}"), at, at + 2));
    let rest = (0..3).map(|at| link(format!("c{at}"), at, at + 3));
    flow.apply(&add(nodes.collect(), near.chain(far).chain(rest).collect()))
        .unwrap();
    flow
}

/// `NED-028`: the largest graph builds fewer than 6,000 elements and is still usable.
#[test]
fn ned028_the_largest_graph_is_usable() {
    let flow = largest();
    assert_eq!((flow.nodes().len(), flow.links().len()), (500, 1_000));
    let mut rt = desk(flow, (1200.0, 800.0));
    let built = live(&rt).len();
    assert!(built < 6_000, "{built} elements");
    rt.state.editor.select(&[id("n0")]);
    settle(&mut rt);
    click(&mut rt, "ed/delete");
    assert_eq!(rt.state.history.flow().nodes().len(), 499);
}

/// `NED-028`: in a window of 390 points the drawing keeps room. The contract gives no number; at
/// least a quarter of the window is asked for here.
#[test]
fn ned028_a_phone_leaves_room_for_the_drawing() {
    let rt = desk(report(), (390.0, 844.0));
    let area = drawing(&rt, "read");
    assert!(area[2] >= 300.0 && area[3] >= 844.0 / 4.0, "{area:?}");
    assert_fits(&rt, 390.0);
}

/// `NED-029`: a graph that does not fit starts at its upper left corner, at 85 percent or more, and
/// at the natural size on a phone.
#[test]
fn ned029_a_large_graph_starts_at_its_corner() {
    for (size, least) in [((1200.0, 800.0), 0.85), ((390.0, 844.0), 0.999)] {
        let rt = desk(largest(), size);
        let scale = rt.state.editor.scale();
        assert!(scale >= least, "{scale}");
        let first = card(&rt, "n0").rect;
        let area = drawing(&rt, "n0");
        assert!(
            first[0] >= area[0] - 0.5 && first[0] < area[0] + area[2] / 4.0,
            "{first:?}"
        );
        assert!(
            first[1] >= area[1] - 0.5 && first[1] < area[1] + area[3] / 4.0,
            "{first:?}"
        );
    }
    let rt = desk(largest(), (390.0, 844.0));
    assert!(close(rt.state.editor.scale(), 1.0, 0.001));
}
