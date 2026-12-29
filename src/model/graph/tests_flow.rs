//! `node-editor@v1`: what may be linked, and the steps back and forth.

use super::{
    Flow, FlowChange, FlowError, FlowHistory, FlowKind, FlowLink, FlowNode, FlowPort, PortRef,
};
use crate::model::base::{Id, ModelError};

fn kinds() -> Vec<FlowKind> {
    vec![
        FlowKind::new(
            "file",
            "File",
            vec![FlowPort::output("rows", "Rows").carries("Table")],
        ),
        FlowKind::new(
            "join",
            "Join",
            vec![
                FlowPort::input("a", "Left").carries("Table"),
                FlowPort::input("b", "Right").carries("Table"),
                FlowPort::output("out", "Rows").carries("Table"),
            ],
        ),
        FlowKind::new(
            "log",
            "Log",
            vec![
                FlowPort::input("all", "Anything").many(true),
                FlowPort::output("text", "Text").carries("Text"),
            ],
        ),
    ]
}

fn node(id: &str, kind: &str, x: f32) -> FlowNode {
    FlowNode::new(id, kind, id, [x, 0.0])
}

fn link(id: &str, from: (&str, &str), to: (&str, &str)) -> FlowLink {
    let port = |(node, port): (&str, &str)| PortRef::new(node, port);
    FlowLink::new(id, port(from), port(to))
}

fn flow() -> Flow {
    let mut flow = Flow::new(kinds()).expect("kinds");
    let nodes = vec![
        node("f1", "file", 0.0),
        node("f2", "file", 0.0),
        node("j1", "join", 200.0),
        node("j2", "join", 400.0),
        node("log", "log", 600.0),
    ];
    let links = vec![
        link("1", ("f1", "rows"), ("j1", "a")),
        link("2", ("j1", "out"), ("j2", "a")),
        link("3", ("j2", "out"), ("log", "all")),
    ];
    flow.apply(&FlowChange::Add { nodes, links })
        .expect("a graph");
    flow
}

fn port(node: &str, port: &str) -> PortRef {
    PortRef::new(node, port)
}

#[test]
fn ned_010_ports_say_what_may_be_linked_and_why_not() {
    let flow = flow();
    let ask = |a: (&str, &str), b: (&str, &str)| flow.can_link(&port(a.0, a.1), &port(b.0, b.1));
    // The order of the two does not matter.
    let want = [port("f2", "rows"), port("j1", "b")];
    assert_eq!(ask(("j1", "b"), ("f2", "rows")), Ok(want));
    assert_eq!(ask(("f1", "rows"), ("j1", "a")), Err(FlowError::Linked));
    assert_eq!(ask(("f2", "rows"), ("j1", "a")), Err(FlowError::Taken));
    assert_eq!(ask(("f2", "rows"), ("f1", "rows")), Err(FlowError::SameWay));
    assert_eq!(ask(("j2", "out"), ("j1", "b")), Err(FlowError::Circle));
    assert_eq!(ask(("j1", "out"), ("j1", "b")), Err(FlowError::Circle));
    let other = FlowError::OtherContent {
        from: "Text".into(),
        to: "Table".into(),
    };
    assert_eq!(ask(("log", "text"), ("j1", "b")), Err(other));
    // Takes many, and does not say what it carries.
    assert!(ask(("f1", "rows"), ("log", "all")).is_ok());
    let nobody = ask(("x", "rows"), ("j1", "b")).expect_err("no such node");
    assert_eq!(nobody.code(), "unknown_id");
    let round = flow.circles(true);
    assert!(round.can_link(&port("j2", "out"), &port("j1", "b")).is_ok());
}

#[test]
fn ned_011_every_change_comes_with_its_way_back() {
    let id = |id: &str| Id::new(id);
    let changes = [
        FlowChange::Remove {
            nodes: vec![id("j1"), id("log")],
            links: vec![],
        },
        FlowChange::Remove {
            nodes: vec![],
            links: vec![id("2")],
        },
        FlowChange::Move(vec![(id("f1"), [5.0, 6.0]), (id("j2"), [-7.0, 8.0])]),
        FlowChange::Rename {
            id: id("f1"),
            name: "Orders".into(),
        },
        flow().added(&id("join"), [1.0, 2.0]).expect("a node"),
        flow()
            .linked(&port("f2", "rows"), &port("j1", "b"))
            .expect("a link"),
        flow().copied(&[id("j1"), id("j2")], [20.0, 20.0]),
    ];
    for change in changes {
        let mut now = flow();
        let back = now.apply(&change).expect("a change");
        assert_ne!(now, flow(), "{change:?}");
        now.apply(&back).expect("the way back");
        assert_eq!(now, flow(), "{change:?}");
    }
}

#[test]
fn ned_012_a_copy_has_the_links_within_it() {
    let mut flow = flow();
    let ids = [Id::new("j1"), Id::new("j2")];
    let copy = flow.copied(&ids, [10.0, 20.0]);
    let FlowChange::Add { nodes, links } = &copy else {
        panic!("nodes are added");
    };
    assert_eq!(nodes[0].at(), [210.0, 20.0]);
    assert_eq!((nodes.len(), links.len()), (2, 1));
    flow.apply(&copy).expect("a copy");
    assert_eq!((flow.nodes().len(), flow.links().len()), (7, 4));
}

#[test]
fn ned_013_a_refused_change_leaves_everything_as_it_was() {
    let mut now = flow();
    let mut refuse = |change: FlowChange, code: &str| {
        assert_eq!(now.apply(&change).expect_err("refused").code(), code);
        assert_eq!(now, flow());
    };
    let add = |nodes, links| FlowChange::Add { nodes, links };
    // The first link fits, the second one closes the circle.
    let two = vec![
        link("8", ("f2", "rows"), ("j1", "b")),
        link("9", ("j2", "out"), ("j2", "b")),
    ];
    refuse(add(vec![], two), "circle");
    refuse(add(vec![node("f1", "file", 0.0)], vec![]), "duplicate_id");
    refuse(add(vec![node("x", "none", 0.0)], vec![]), "unknown_id");
    refuse(add(vec![node("x", "file", f32::NAN)], vec![]), "non_finite");
    refuse(add(vec![node("x", "file", 1e9)], vec![]), "invalid_domain");
    let many = (0..500).map(|n| node(&format!("n{n}"), "file", 0.0));
    refuse(add(many.collect(), vec![]), "limit_exceeded");
    let gone = vec![(Id::new("f1"), [1.0; 2]), (Id::new("x"), [1.0; 2])];
    refuse(FlowChange::Move(gone), "unknown_id");
    let remove = FlowChange::Remove {
        nodes: vec![Id::new("f1")],
        links: vec![Id::new("x")],
    };
    refuse(remove, "unknown_id");
}

#[test]
fn ned_014_bad_kinds_are_refused() {
    let twice = vec![kinds().remove(0), kinds().remove(0)];
    let id = Id::new("file");
    assert_eq!(Flow::new(twice), Err(ModelError::DuplicateId { id }));
    let ports = (0..33).map(|n| FlowPort::input(n.to_string(), "x"));
    let kind = FlowKind::new("k", "K", ports.collect());
    let limit = "flow_ports";
    assert_eq!(
        Flow::new(vec![kind]),
        Err(ModelError::LimitExceeded { limit })
    );
}

#[test]
fn ned_015_steps_go_back_and_forth_and_the_oldest_ones_are_forgotten() {
    let mut history = FlowHistory::new(flow());
    assert!(!history.undo() && !history.redo());
    let to = |x: f32| FlowChange::Move(vec![(Id::new("f1"), [x, 0.0])]);
    for x in 1..=250_u8 {
        history.apply(&to(f32::from(x))).expect("a step");
    }
    let at = |h: &FlowHistory| h.flow().node(&Id::new("f1")).expect("a node").at()[0];
    assert!(history.undo() && history.undo());
    assert!((at(&history) - 248.0).abs() < f32::EPSILON);
    assert!(history.redo() && history.can_redo());
    assert!((at(&history) - 249.0).abs() < f32::EPSILON);
    history.apply(&to(7.0)).expect("a step");
    assert!(!history.can_redo());
    let mut steps = 0;
    while history.undo() {
        steps += 1;
    }
    assert_eq!(steps, 200);
}

#[test]
fn ned_016_arranging_sets_the_nodes_along_the_links_and_is_one_step() {
    let mut history = FlowHistory::new(flow());
    let arranged = |h: &FlowHistory| h.flow().arranged(|_| [160.0, 80.0], [60.0, 20.0]);
    let change = arranged(&history).expect("places").expect("a change");
    history.apply(&change).expect("a step");
    let at = |id: &str| history.flow().node(&Id::new(id)).expect("a node").at();
    for (a, b) in [("f1", "j1"), ("j1", "j2"), ("j2", "log")] {
        assert!(at(a)[0] + 160.0 < at(b)[0], "{a} before {b}");
    }
    assert_eq!(arranged(&history), Ok(None));
    history.undo();
    assert_eq!(*history.flow(), flow());
}

/// Finding all ends in one go agrees with asking for each one.
#[test]
fn ned_010_the_targets_of_a_port_are_those_that_can_be_linked() {
    let ports = || {
        vec![
            FlowPort::input("a", "A").carries("Table"),
            FlowPort::input("b", "B").many(true),
            FlowPort::output("x", "X").carries("Table"),
            FlowPort::output("y", "Y").carries("Text").many(true),
        ]
    };
    let mut seed = 5_usize;
    let mut next = |most: usize| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % most
    };
    let mut found = 0;
    for round in 0..40 {
        let kinds = vec![FlowKind::new("k", "Kind", ports())];
        let mut flow = Flow::new(kinds).expect("a kind").circles(round % 2 == 0);
        let nodes = (0..6).map(|n| node(&format!("n{n}"), "k", 0.0)).collect();
        let links = Vec::new();
        flow.apply(&FlowChange::Add { nodes, links })
            .expect("nodes");
        let all: Vec<PortRef> = (0..6)
            .flat_map(|n| ["a", "b", "x", "y"].map(|p| port(&format!("n{n}"), p)))
            .collect();
        for _ in 0..12 {
            let ends = [&all[next(all.len())], &all[next(all.len())]];
            if let Ok(change) = flow.linked(ends[0], ends[1]) {
                flow.apply(&change).expect("a link");
            }
        }
        for from in &all {
            let one_by_one = all.iter().filter(|to| flow.can_link(from, to).is_ok());
            let one_by_one: Vec<PortRef> = one_by_one.cloned().collect();
            let mut at_once = flow.targets(from);
            at_once.sort();
            found += at_once.len();
            assert_eq!(at_once, one_by_one);
        }
    }
    assert!(found > 500, "{found}");
}
