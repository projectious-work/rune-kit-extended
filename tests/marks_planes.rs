//! Marks on what the user zooms and pans: graphs, drawings, maps and the free canvas. Each stays at the
//! thing on which it was made.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "marks",
    feature = "drawings",
    feature = "maps",
    feature = "canvas"
))]

#[path = "support/editor_window.rs"]
mod window;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{Canvas, Element, Form, Words};
use rune_kit_extended::model::drawing::{Automaton, State, Transition};
use rune_kit_extended::model::graph::{
    Arrangement, Connection, Direction, Health, Network, NetworkNode, System, Topology, Tree,
    TreeItem,
};
use rune_kit_extended::model::map::{MapExtent, MapPlace, MapShapes, MapSpec, MapViewport};
use rune_kit_extended::model::marks::{Mark, MarkAnchor, MarkKind};
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, Tx, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{CanvasState, CanvasView};
use rune_kit_extended::view::graph::{
    DrawingState, DrawingView, GraphLink, GraphNode, GraphState, GraphView, NetworkMapState,
    NetworkMapView, TopologyState, TopologyView, TreeDiagramState, TreeDiagramView,
};
use rune_kit_extended::view::map::{MapState, MapView};
use rune_kit_extended::view::marks::{
    MarkEvent, MarkLayer, MarkPlane, MarkStanding, MarksState, PlaneMarks,
};
use window::{chord, save, settle};

const SIZE: (f32, f32) = (1000.0, 700.0);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Shows {
    Graph,
    Tree,
    Topology,
    Network,
    Drawing,
    Map,
    Canvas,
}

struct Host {
    kit: Kit,
    marks: MarksState,
    shows: Shows,
    graph: GraphState,
    tree: TreeDiagramState,
    topology: TopologyState,
    network: NetworkMapState,
    drawing: DrawingState,
    map: MapState,
    canvas: CanvasState,
}

fn marked(s: &Host, view: &impl MarkPlane<Host>) -> MarkLayer<Host> {
    MarkLayer::new(|s: &Host| &s.marks, |s: &mut Host| &mut s.marks)
        .on_event(|s, event, _| {
            if let MarkEvent::Change { request, .. } = event {
                let _ = s.marks.done(request);
            }
        })
        .map(PlaneMarks::new(view, s))
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let kit = &s.kit;
    let marks = match s.shows {
        Shows::Graph => {
            let view = GraphView::new("Shop", |s: &Host| &s.graph, |s: &mut Host| &mut s.graph);
            marked(s, &view).over(view.build(s, kit))
        }
        Shows::Tree => {
            let view = TreeDiagramView::new("Team", |s: &Host| &s.tree, |s: &mut Host| &mut s.tree);
            marked(s, &view).over(view.build(s, kit))
        }
        Shows::Topology => {
            let view = TopologyView::new(
                "Systems",
                |s: &Host| &s.topology,
                |s: &mut Host| &mut s.topology,
            );
            marked(s, &view).over(view.build(s, kit))
        }
        Shows::Network => {
            let view = NetworkMapView::new(
                "Papers",
                |s: &Host| &s.network,
                |s: &mut Host| &mut s.network,
            );
            marked(s, &view).over(view.build(s, kit))
        }
        Shows::Drawing => {
            let view = DrawingView::new(
                "States",
                |s: &Host| &s.drawing,
                |s: &mut Host| &mut s.drawing,
            );
            marked(s, &view).over(view.build(s, kit))
        }
        Shows::Map => {
            let view = MapView::new(|s: &Host| &s.map, |s: &mut Host| &mut s.map);
            marked(s, &view).over(view.build(s, kit))
        }
        Shows::Canvas => {
            let view = CanvasView::new(
                "sketch",
                "Plan",
                |s: &Host| &s.canvas,
                |s: &mut Host| &mut s.canvas,
            );
            marked(s, &view).over(view.build(s, kit))
        }
    };
    col()
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .child(marks.build(s, kit, &mut layer))
        .children(layer)
}

fn start(shows: Shows) -> Runtime<Host> {
    let mut marks = MarksState::new("marks");
    marks.set_user(Id::new("ada"), "Ada");
    marks.set_now(Instant::parse("2027-01-01T09:30:00Z"));
    let mut graph = GraphState::new("graph");
    let nodes = vec![
        GraphNode::new("one", "First", [0.0, 0.0]),
        GraphNode::new("two", "Second", [420.0, 220.0]),
        GraphNode::new("far", "Third", [840.0, 0.0]),
    ];
    let links = vec![GraphLink::new("l", "one", "two")];
    graph.set_data(nodes, links).unwrap();
    let mut tree = TreeDiagramState::new("tree");
    let below = |id: &str, name: &str| TreeItem::new(id, name).below("one");
    let items = vec![
        TreeItem::new("one", "First"),
        below("two", "Second"),
        below("far", "Third"),
    ];
    tree.set_tree(Tree::new(items).unwrap());
    let mut topology = TopologyState::new("topology");
    let system = |id: &str, name: &str| System::new(id, name, Health::Ok);
    let systems = vec![
        system("one", "First"),
        system("two", "Second"),
        system("far", "Third"),
    ];
    let lines = vec![
        Connection::new("a", "one", "two", Health::Ok),
        Connection::new("b", "two", "far", Health::Ok),
    ];
    topology.set_topology(Topology::new(Vec::new(), systems, lines).unwrap());
    let mut network = NetworkMapState::new("network");
    let node = |id: &str, name: &str| NetworkNode::new(id, name);
    let nodes = vec![
        node("one", "First"),
        node("two", "Second"),
        node("far", "Third"),
    ];
    let links = [
        (Id::new("one"), Id::new("two")),
        (Id::new("two"), Id::new("far")),
    ];
    let how = Arrangement::Layers(Direction::default());
    network.set_network(Network::new(nodes, &links, how).unwrap());
    let states = vec![
        State::new("one", "First").start(),
        State::new("two", "Second"),
        State::new("far", "Third").accepting(),
    ];
    let steps = [
        Transition::new("one", "two", "a"),
        Transition::new("two", "far", "b"),
    ];
    let states = Automaton::new(states, &steps).unwrap();
    let places = vec![
        MapPlace::new("one", "Berlin", [13.4, 52.5]),
        MapPlace::new("two", "Madrid", [-3.7, 40.4]),
    ];
    let map = MapSpec::new("Staff", MapShapes::world())
        .extent(MapExtent::EUROPE)
        .places("Staff", places);
    let mut canvas = Canvas::new();
    for (id, name, x, y) in [
        ("one", "First", 0.0, 0.0),
        ("two", "Second", 300.0, 160.0),
        ("far", "Third", 600.0, 0.0),
    ] {
        let mut shape = Element::new(Id::new(id), Form::Ellipse, [x, y, 160.0, 80.0]);
        shape.label = Some(Words {
            text: name.into(),
            ..Words::default()
        });
        canvas.add(shape).unwrap();
    }
    let host = Host {
        kit: Kit::neutral(false),
        marks,
        shows,
        graph,
        tree,
        topology,
        network,
        drawing: DrawingState::new("drawing", states),
        map: MapState::new("map", map).unwrap(),
        canvas: CanvasState::new(canvas),
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn rect(rt: &mut Runtime<Host>, of: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| e.key.as_deref() == Some(of) || e.text.as_deref() == Some(of));
    found.unwrap_or_else(|| panic!("no {of}")).rect
}

fn middle(rt: &mut Runtime<Host>, of: &str) -> [f32; 2] {
    let [x, y, w, h] = rect(rt, of);
    [x + w / 2.0, y + h / 2.0]
}

fn drag(rt: &mut Runtime<Host>, tool: MarkKind, from: [f32; 2], to: [f32; 2]) -> Mark {
    let before = rt.state.marks.marks().marks().len();
    rt.update(move |s: &mut Host, _: &mut Tx| s.marks.set_tool(Some(tool)));
    settle(rt);
    rt.pointer_down(from[0], from[1]);
    rt.pointer_move(to[0], to[1]);
    rt.frame(0.02);
    rt.pointer_up(to[0], to[1]);
    settle(rt);
    rt.update(|s: &mut Host, _: &mut Tx| s.marks.set_tool(None));
    settle(rt);
    let marks = rt.state.marks.marks().marks();
    assert_eq!(marks.len(), before + 1);
    marks[before].clone()
}

fn sign(rt: &mut Runtime<Host>, mark: &Mark) -> [f32; 2] {
    middle(rt, &format!("marks/mark/{}", mark.id.as_str()))
}

fn stands(rt: &Runtime<Host>, mark: &Mark) -> Option<MarkStanding> {
    rt.state.marks.standing(&mark.id)
}

/// The view from nearer, so that the first thing still shows.
fn nearer(rt: &mut Runtime<Host>) {
    let key = match rt.state.shows {
        Shows::Graph => "graph/pane",
        Shows::Tree => "tree/pane",
        Shows::Topology => "topology/pane",
        Shows::Network => "network/pane",
        Shows::Drawing => "drawing/pane",
        Shows::Map => {
            rt.update(|s: &mut Host, _: &mut Tx| {
                let center = [6.0, 48.0];
                s.map.set_viewport(MapViewport { center, zoom: 1.8 });
            });
            return settle(rt);
        }
        Shows::Canvas => {
            rt.update(|s: &mut Host, _: &mut Tx| s.canvas.show([-80.0, -80.0, 620.0, 400.0]));
            return settle(rt);
        }
    };
    rt.update(move |_: &mut Host, tx: &mut Tx| tx.focus(key, true));
    settle(rt);
    chord(rt, Key::Text("-".into()), Mods::default());
    settle(rt);
}

/// A frame beside the first thing and a circle around the second one stay there when the view changes
/// its scale.
fn stays(shows: Shows, [first, second]: [&str; 2], kind: &str) {
    let mut rt = start(shows);
    save(
        &mut rt,
        "marks",
        &format!("plane-{shows:?}-empty.png"),
        SIZE,
    );
    let a = middle(&mut rt, first);
    let from = [a[0] + 30.0, a[1] + 24.0];
    let frame = drag(
        &mut rt,
        MarkKind::Frame,
        from,
        [from[0] + 40.0, from[1] + 30.0],
    );
    let pin = {
        // The list of comments has made the view smaller.
        let b = middle(&mut rt, second);
        rt.update(|s: &mut Host, _: &mut Tx| s.marks.set_tool(Some(MarkKind::Pin)));
        settle(&mut rt);
        rt.pointer_down(b[0], b[1]);
        rt.pointer_up(b[0], b[1]);
        settle(&mut rt);
        rt.state.marks.marks().marks()[1].clone()
    };
    let of = |mark: &Mark| match &mark.spots[0].anchor {
        MarkAnchor::Item { kind, id } => (kind.clone(), id.as_str().to_owned()),
        other => panic!("{shows:?}: {other:?}"),
    };
    assert_eq!(of(&pin), (kind.to_owned(), "two".to_owned()), "{shows:?}");
    assert_eq!(of(&frame).0, if kind == "place" { "region" } else { kind });
    assert!(pin.spots[0].about().starts_with(second), "{shows:?}");
    let look = |rt: &mut Runtime<Host>| {
        [
            middle(rt, first),
            middle(rt, second),
            sign(rt, &frame),
            sign(rt, &pin),
        ]
    };
    let before = look(&mut rt);
    save(&mut rt, "marks", &format!("plane-{shows:?}.png"), SIZE);
    nearer(&mut rt);
    save(
        &mut rt,
        "marks",
        &format!("plane-{shows:?}-zoomed.png"),
        SIZE,
    );
    let after = look(&mut rt);
    for i in 0..2 {
        let scale = (after[1][i] - after[0][i]) / (before[1][i] - before[0][i]);
        assert!(
            !scale.is_finite() || (scale - 1.0).abs() > 0.05,
            "{shows:?}: {scale}"
        );
        if !scale.is_finite() {
            continue;
        }
        for mark in [2, 3] {
            let there = after[0][i] + (before[mark][i] - before[0][i]) * scale;
            let off = (there - after[mark][i]).abs();
            // The names on a map keep their size, so their middles say less.
            let most = if shows == Shows::Map { 40.0 } else { 14.0 };
            assert!(off < most, "{shows:?} {i} {mark}: {before:?} {after:?}");
        }
    }
    assert_eq!(stands(&rt, &frame), Some(MarkStanding::Here));
}

#[test]
fn marks_on_a_graph_stay_at_their_node() {
    stays(Shows::Graph, ["First", "Second"], "node");
}

#[test]
fn marks_on_a_tree_stay_at_their_node() {
    stays(Shows::Tree, ["First", "Second"], "node");
}

#[test]
fn marks_on_a_topology_stay_at_their_node() {
    stays(Shows::Topology, ["First", "Second"], "node");
}

#[test]
fn marks_on_a_network_stay_at_their_node() {
    stays(Shows::Network, ["First", "Second"], "node");
}

#[test]
fn marks_on_a_drawing_stay_at_their_part() {
    stays(Shows::Drawing, ["First", "Second"], "part");
}

#[test]
fn marks_on_a_map_stay_at_their_country() {
    stays(Shows::Map, ["Berlin", "Madrid"], "place");
}

#[test]
fn marks_on_a_canvas_stay_at_their_element() {
    stays(Shows::Canvas, ["First", "Second"], "element");
}

#[test]
fn a_mark_moves_with_its_element_and_is_lost_with_it() {
    let mut rt = start(Shows::Canvas);
    let [x, y, w, h] = rect(&mut rt, "Second");
    let mark = drag(
        &mut rt,
        MarkKind::Circle,
        [x + w / 2.0 - 90.0, y + h / 2.0 - 50.0],
        [x + w / 2.0 + 90.0, y + h / 2.0 + 50.0],
    );
    let two = MarkAnchor::item("element", Id::new("two"));
    assert_eq!(mark.spots.len(), 1);
    assert_eq!(
        (&mark.spots[0].anchor, mark.spots[0].about()),
        (&two, "Second")
    );
    let before = sign(&mut rt, &mark);
    rt.update(|s: &mut Host, _: &mut Tx| {
        s.canvas.show([-200.0, -200.0, 1000.0, 700.0]);
    });
    settle(&mut rt);
    let still = sign(&mut rt, &mark);
    rt.update(|s: &mut Host, _: &mut Tx| {
        s.canvas.edit(|canvas| {
            let mut element = canvas.get(&Id::new("two")).unwrap().clone();
            element.area[0] += 100.0;
            canvas.replace(element).unwrap();
        });
    });
    settle(&mut rt);
    let moved = sign(&mut rt, &mark);
    assert!(
        before != still && moved[0] > still[0] + 40.0,
        "{still:?} {moved:?}"
    );
    // Far away, it is brought back.
    rt.update(|s: &mut Host, _: &mut Tx| s.canvas.show([5000.0, 0.0, 100.0, 100.0]));
    settle(&mut rt);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Away));
    let id = mark.id.clone();
    rt.update(move |s: &mut Host, _: &mut Tx| {
        s.marks.show(&id);
    });
    settle(&mut rt);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Here));
    rt.update(|s: &mut Host, _: &mut Tx| {
        s.canvas.edit(|canvas| {
            canvas.remove(&[Id::new("two")]);
        });
    });
    settle(&mut rt);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Lost));
}
