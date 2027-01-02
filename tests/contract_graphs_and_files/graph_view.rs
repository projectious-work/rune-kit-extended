//! `diagram-view@v3`: the graph view, which shows nodes at the places of the host.

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::rune::Runtime;
use rune_kit_extended::view::graph::{
    GraphEvent, GraphItem, GraphLink, GraphNode, GraphState, GraphView,
};
use rune_kit_extended::view::messages::Messages;

use crate::support::{press, press_with, settle};
use crate::tools::*;

const WIDTH: u32 = 1200;
const HEIGHT: u32 = 800;

struct Desk {
    graph: GraphState,
    events: Vec<GraphEvent>,
    data: Loadable<()>,
    list: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    GraphView::new("Flow", |s: &Desk| &s.graph, |s: &mut Desk| &mut s.graph)
        .on_event(|s: &mut Desk, event, _| s.events.push(event))
        .node_size([120.0, 40.0])
        .list(s.list)
        .data(s.data.clone())
        .build(s, &kit())
}

fn desk(nodes: Vec<GraphNode>, links: Vec<GraphLink>) -> Runtime<Desk> {
    let mut graph = GraphState::new("flow");
    graph.set_data(nodes, links).unwrap();
    let desk = Desk {
        graph,
        events: Vec::new(),
        data: Loadable::Ready(()),
        list: false,
    };
    start(desk, view, (WIDTH as f32, HEIGHT as f32))
}

fn node(id: &str, name: &str, x: f32, y: f32) -> GraphNode {
    GraphNode::new(id, name, [x, y])
}

fn link(id: &str, from: &str, to: &str) -> GraphLink {
    GraphLink::new(id, from, to)
}

/// Two rows: Alpha, Beta, Gamma above, Delta below Beta.
/// `ab` Alpha to Beta, `ag` Alpha to Gamma, `bd` Beta to Delta, `gb` Gamma to Beta.
fn flow() -> (Vec<GraphNode>, Vec<GraphLink>) {
    (
        vec![
            node("a", "Alpha", 0.0, 0.0),
            node("b", "Beta", 300.0, 0.0),
            node("g", "Gamma", 600.0, 0.0),
            node("d", "Delta", 300.0, 250.0),
        ],
        vec![
            link("ab", "a", "b"),
            link("ag", "a", "g"),
            link("bd", "b", "d").label("then"),
            link("gb", "g", "b"),
        ],
    )
}

fn flow_desk() -> Runtime<Desk> {
    let (nodes, links) = flow();
    desk(nodes, links)
}

fn item(name: &str) -> GraphItem {
    if name.len() == 1 {
        GraphItem::Node(id(name))
    } else {
        GraphItem::Link(id(name))
    }
}

fn choose(rt: &mut Runtime<Desk>, what: &GraphItem) {
    rt.state.graph.select(Some(what.clone()));
    settle(rt);
}

/// The text of a node within the pane.
fn label(rt: &Runtime<Desk>, name: &str) -> [f32; 4] {
    let at = pane(rt).rect;
    let inside = |area: [f32; 4]| {
        let (x, y) = middle(area);
        x >= at[0] && x <= at[0] + at[2] && y >= at[1] && y <= at[1] + at[3]
    };
    let found = live(rt)
        .into_iter()
        .find(|e| e.text.as_deref().is_some_and(|text| text.contains(name)) && inside(e.rect));
    found.unwrap_or_else(|| panic!("{name} does not show")).rect
}

/// The middle of a node; its name may stand a little beside it.
fn spot(rt: &Runtime<Desk>, name: &str) -> (f32, f32) {
    middle(label(rt, name))
}

/// `DGM-020`, J3.1: nodes stand at the places of the host.
#[test]
fn dgm020_nodes_stand_where_the_host_puts_them() {
    let rt = flow_desk();
    let scale = rt.state.graph.scale();
    let (a, b, g, d) = (
        label(&rt, "Alpha"),
        label(&rt, "Beta"),
        label(&rt, "Gamma"),
        label(&rt, "Delta"),
    );
    // Names may be centred or begin at the left, so that half of their difference in width is allowed.
    let apart = |one: [f32; 4], two: [f32; 4], way: f32| {
        let slack = (one[2] - two[2]).abs() / 2.0 + 1.5;
        close(middle(two).0 - middle(one).0, way * scale, slack)
    };
    assert!(apart(a, b, 300.0) && apart(a, g, 600.0) && apart(b, d, 0.0));
    assert!(close(b[1], a[1], 1.0) && close(g[1], a[1], 1.0));
    assert!(close(d[1] - b[1], 250.0 * scale, 1.5));
    assert_eq!(
        rt.state.graph.nodes()[1].at(),
        [300.0, 0.0],
        "the data stay"
    );
}

fn shot(nodes: Vec<GraphNode>, links: Vec<GraphLink>) -> (Runtime<Desk>, Vec<[u8; 3]>) {
    let mut rt = desk(nodes, links);
    let all = picture(&mut rt, WIDTH, HEIGHT);
    (rt, all)
}

/// `DGM-020`: a link has an arrow at its target: the line is thicker there than at its source.
#[test]
fn dgm020_a_link_has_an_arrow_at_its_target() {
    let nodes = || vec![node("a", "Alpha", 0.0, 0.0), node("b", "Beta", 400.0, 0.0)];
    let (_, without) = shot(nodes(), Vec::new());
    let mut heights = Vec::new();
    for (from, to) in [("a", "b"), ("b", "a")] {
        let (rt, with) = shot(nodes(), vec![link("l", from, to)]);
        let spots = spots(&without, &with, WIDTH, pane(&rt).visible);
        assert!(spots.len() > 50, "a line is drawn");
        let first = spots.iter().map(|(x, _)| *x).min().unwrap();
        let last = spots.iter().map(|(x, _)| *x).max().unwrap();
        let part = (last - first) / 5;
        let height = |from: u32, to: u32| {
            let rows = spots
                .iter()
                .filter(|(x, _)| (from..=to).contains(x))
                .map(|(_, y)| *y);
            let rows: Vec<u32> = rows.collect();
            rows.iter().max().unwrap() - rows.iter().min().unwrap()
        };
        heights.push([height(first, first + part), height(last - part, last)]);
    }
    assert!(heights[0][1] > heights[0][0] + 2, "{heights:?}");
    assert!(heights[1][0] > heights[1][1] + 2, "{heights:?}");
}

/// `DGM-020`: a line goes around a node in its way.
#[test]
fn dgm020_a_line_goes_around_a_node() {
    let (mut nodes, _) = flow();
    nodes.truncate(3);
    let (_, without) = shot(nodes.clone(), Vec::new());
    let (rt, with) = shot(nodes, vec![link("ag", "a", "g")]);
    let scale = rt.state.graph.scale();
    let (x, y) = spot(&rt, "Beta");
    let size = [120.0 * scale, 40.0 * scale];
    // Two points inside of the edge of the node nothing of the line shows, and next to its left and
    // right edge the line does not enter it.
    let beside = [
        x - size[0] / 2.0 - 3.0,
        y - size[1] / 2.0 + 4.0,
        size[0] + 6.0,
        size[1] - 8.0,
    ];
    assert_eq!(differs(&without, &with, WIDTH, beside), 0);
    let column = [x - 2.0, 0.0, 4.0, HEIGHT as f32];
    assert!(
        differs(&without, &with, WIDTH, column) > 0,
        "the line passes above or below"
    );
}

/// `DGM-020`: where nodes stand in a row, no line runs along another one. Both lines lead around a
/// node, and a lane beside the row would suit both.
#[test]
fn dgm020_no_line_runs_along_another() {
    let nodes: Vec<GraphNode> = ["Alpha", "Beta", "Gamma", "Delta"]
        .iter()
        .enumerate()
        .map(|(at, name)| node(&name[..1].to_lowercase(), name, at as f32 * 250.0, 0.0))
        .collect();
    let links = |marked: Option<&str>| {
        let one = |id: &str, from: &str, to: &str| link(id, from, to).error(marked == Some(id));
        vec![one("ag", "a", "g"), one("bd", "b", "d")]
    };
    let (_, plain) = shot(nodes.clone(), links(None));
    // The pixels of a line are those that change with its error or its selection.
    let mut lines = ["ag", "bd"].map(|name| {
        let (mut rt, marked) = shot(nodes.clone(), links(Some(name)));
        let area = pane(&rt).visible;
        let mut all = spots(&plain, &marked, WIDTH, area);
        rt.state.graph.set_data(nodes.clone(), links(None)).unwrap();
        choose(&mut rt, &item(name));
        let chosen = picture(&mut rt, WIDTH, HEIGHT);
        all.extend(spots(&plain, &chosen, WIDTH, area));
        all.sort_unstable();
        all.dedup();
        assert!(all.len() > 150, "{name} changes only {} pixels", all.len());
        all
    });
    let second = std::mem::take(&mut lines[1]);
    let both = lines[0]
        .iter()
        .filter(|at| second.binary_search(at).is_ok())
        .count();
    // Lines may cross; a crossing of two lines of six points each is 36.
    assert!(both <= 80, "{both} pixels belong to both lines");
}

/// `DGM-021`, J4.2: bad data are refused with a code, and what was there stays.
#[test]
fn dgm021_bad_data_are_refused() {
    let mut state = GraphState::new("flow");
    let (nodes, links) = flow();
    state.set_data(nodes, links).unwrap();
    let two = |x: f32| vec![node("x", "X", x, 0.0), node("y", "Y", 0.0, 0.0)];
    let same = vec![node("x", "X", 0.0, 0.0), node("x", "Y", 9.0, 0.0)];
    for (nodes, links, wanted) in [
        (same, vec![], "duplicate_id"),
        (
            two(1.0),
            vec![link("l", "x", "y"), link("l", "y", "x")],
            "duplicate_id",
        ),
        (two(1.0), vec![link("l", "x", "z")], "unknown_id"),
        (two(1.0), vec![link("l", "z", "x")], "unknown_id"),
        (two(f32::NAN), vec![], "non_finite"),
        (two(f32::INFINITY), vec![], "non_finite"),
        (two(10_000_001.0), vec![], "invalid_domain"),
        (two(-10_000_001.0), vec![], "invalid_domain"),
    ] {
        assert_eq!(code(state.set_data(nodes, links)), wanted);
        assert_eq!((state.nodes().len(), state.links().len()), (4, 4));
    }
    assert_eq!(code(state.set_data(two(10_000_000.0), vec![])), "accepted");
}

/// `DGM-022`, J3.1: a press on a node or on the middle of a link selects it and reports once; Enter or
/// a press on the selected one reports one activation.
#[test]
fn dgm022_a_press_selects_and_activates() {
    let nodes = vec![node("a", "Alpha", 0.0, 0.0), node("b", "Beta", 400.0, 0.0)];
    let mut rt = desk(nodes, vec![link("ab", "a", "b")]);
    let (a, b) = (spot(&rt, "Alpha"), spot(&rt, "Beta"));
    let between = (f32::midpoint(a.0, b.0), f32::midpoint(a.1, b.1));
    for (at, wanted) in [(a, "a"), (between, "ab"), (b, "b")] {
        rt.state.events.clear();
        click_at(&mut rt, at);
        assert!(
            rt.state.events == [GraphEvent::Selected(Some(item(wanted)))],
            "{wanted}"
        );
        assert!(rt.state.graph.selected() == Some(&item(wanted)));
        rt.state.events.clear();
        click_at(&mut rt, at);
        assert!(
            rt.state.events == [GraphEvent::Activated(item(wanted))],
            "{wanted}"
        );
    }
    enter_pane(&mut rt);
    choose(&mut rt, &item("a"));
    rt.state.events.clear();
    press(&mut rt, Key::Enter);
    assert!(rt.state.events == [GraphEvent::Activated(item("a"))]);
}

/// `DGM-023`, J3.2: the keys walk along links, over the links of a node and to the ends.
#[test]
fn dgm023_the_keyboard_walks_the_graph() {
    let mut rt = flow_desk();
    enter_pane(&mut rt);
    let mut walk = |from: Option<&str>, key: Key, wanted: Option<&str>| {
        rt.state.graph.select(from.map(item));
        settle(&mut rt);
        rt.state.events.clear();
        press(&mut rt, key);
        let wanted = wanted.map(item);
        assert!(
            rt.state.graph.selected() == wanted.as_ref(),
            "from {from:?}"
        );
        assert!(
            rt.state.events == [GraphEvent::Selected(wanted)],
            "from {from:?}"
        );
    };
    walk(None, Key::Home, Some("a"));
    walk(Some("a"), Key::End, Some("d"));
    walk(Some("a"), Key::Down, Some("b"));
    walk(Some("g"), Key::Up, Some("b"));
    walk(Some("a"), Key::Right, Some("ab"));
    walk(Some("b"), Key::Left, Some("ab"));
    walk(Some("bd"), Key::Right, Some("d"));
    walk(Some("bd"), Key::Left, Some("b"));
    walk(Some("bd"), Key::Escape, None);
    // `ab` and `ag` are the two outgoing links of Alpha.
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Down);
    assert!(rt.state.graph.selected() == Some(&item("ag")));
    press(&mut rt, Key::Up);
    assert!(rt.state.graph.selected() == Some(&item("ab")));
}

/// `DGM-023`: every node and link is reached with the keyboard.
#[test]
fn dgm023_everything_is_reached() {
    let mut rt = flow_desk();
    enter_pane(&mut rt);
    let mut seen = vec![item("a")];
    let mut next = 0;
    while next < seen.len() {
        for key in [Key::Up, Key::Down, Key::Left, Key::Right] {
            rt.state.graph.select(Some(seen[next].clone()));
            tap_key(&mut rt, key);
            let now = rt.state.graph.selected().cloned();
            if let Some(now) = now.filter(|now| !seen.contains(now)) {
                seen.push(now);
            }
        }
        next += 1;
    }
    assert_eq!(seen.len(), 8, "four nodes and four links");
}

/// `DGM-023`: what is newly selected comes into view and is announced.
#[test]
fn dgm023_a_selected_item_comes_into_view() {
    let nodes = (0..30_u8).map(|at| {
        let sign = char::from(b'A' + at % 26);
        node(
            &format!("n{at}"),
            &format!("Stop {sign}{at}"),
            f32::from(at) * 400.0,
            0.0,
        )
    });
    let mut rt = desk(nodes.collect(), Vec::new());
    enter_pane(&mut rt);
    press(&mut rt, letter("1"));
    for (key, name) in [(Key::End, "Stop D29"), (Key::Home, "Stop A0")] {
        announced(&mut rt);
        press(&mut rt, key);
        let heard = announced(&mut rt);
        assert!(heard.iter().any(|text| text.contains(name)), "{heard:?}");
        let area = pane(&rt).visible;
        let at = label(&rt, name);
        assert!(
            at[0] >= area[0] && at[0] + at[2] <= area[0] + area[2],
            "{name} at {at:?}"
        );
    }
}

/// The names that stand beside the pane, from top to bottom.
fn listed(rt: &Runtime<Desk>, names: &[&str]) -> Vec<String> {
    let at = pane(rt).rect;
    let outside = |area: [f32; 4]| {
        let (x, y) = middle(area);
        x < at[0] || x > at[0] + at[2] || y < at[1] || y > at[1] + at[3]
    };
    let mut found: Vec<(f32, String)> = live(rt)
        .into_iter()
        .filter(|e| outside(e.rect) && e.visible[3] > 0.0)
        .filter_map(|e| {
            let name = names
                .iter()
                .find(|name| e.text.as_deref().is_some_and(|t| t.contains(*name)))?;
            Some((e.rect[1], (*name).to_owned()))
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut all: Vec<String> = found.into_iter().map(|(_, name)| name).collect();
    all.dedup();
    all
}

/// `DGM-024`, J3.2: the list names the neighbours of the selected node in the order of the host, in
/// pages of 8, and a press on one selects it.
#[test]
fn dgm024_a_list_names_the_neighbours() {
    let names = [
        "Oslo", "Bern", "Rome", "Kiel", "Graz", "Turin", "Lyon", "Brest", "Nice", "Faro", "Cork",
    ];
    let mut nodes = vec![node("hub", "Centre", 0.0, 0.0)];
    let mut links = Vec::new();
    for (at, name) in names.iter().enumerate() {
        nodes.push(node(name, name, 300.0, at as f32 * 80.0));
        // The last one leads to the centre, the others away from it.
        let (from, to) = if at == 10 {
            (*name, "hub")
        } else {
            ("hub", *name)
        };
        links.push(link(&format!("l{at}"), from, to));
    }
    let mut rt = desk(nodes, links);
    rt.state.list = true;
    settle(&mut rt);
    let words = Messages::default();
    assert!(says(&mut rt, &words.graph_nothing_selected));
    choose(&mut rt, &GraphItem::Node(id("hub")));
    assert_eq!(listed(&rt, &names), names[..8]);
    press_named(&mut rt, "button", &words.graph_next);
    assert_eq!(listed(&rt, &names), names[8..]);
    press_named(&mut rt, "button", &words.graph_previous);
    assert_eq!(listed(&rt, &names), names[..8]);
    let at = pane(&rt).rect;
    let entry = live(&rt).into_iter().find(|e| {
        let (x, y) = middle(e.rect);
        let outside = x > at[0] + at[2] || x < at[0] || y > at[1] + at[3] || y < at[1];
        outside && e.text.as_deref().is_some_and(|text| text.contains("Rome"))
    });
    rt.state.events.clear();
    click_at(&mut rt, middle(entry.unwrap().rect));
    assert!(rt.state.graph.selected() == Some(&GraphItem::Node(id("Rome"))));
    assert_eq!(rt.state.events.len(), 1);
    assert_eq!(listed(&rt, &["Centre"]), ["Centre"], "the list follows");
}

/// `DGM-025`, J3.3: an error of a node and of a link is told by a name and a sign.
#[test]
fn dgm025_errors_are_told_by_a_name() {
    let (nodes, links) = flow();
    let mut rt = desk(nodes.clone(), links.clone());
    rt.state.list = true;
    settle(&mut rt);
    let word = Messages::default().graph_error;
    assert!(!tells(&mut rt, &word));
    let mut bad = nodes.clone();
    bad[1] = bad[1].clone().error(true);
    rt.state.graph.set_data(bad, links.clone()).unwrap();
    choose(&mut rt, &item("b"));
    assert!(heard(&mut rt, &word), "a node with an error");
    let mut bad = links;
    bad[2] = bad[2].clone().error(true);
    rt.state.graph.set_data(nodes, bad).unwrap();
    enter_pane(&mut rt);
    choose(&mut rt, &item("b"));
    announced(&mut rt);
    choose(&mut rt, &item("d"));
    press(&mut rt, Key::Left);
    assert!(rt.state.graph.selected() == Some(&item("bd")));
    assert!(heard(&mut rt, &word), "a link with an error");
}

/// `DGM-026`, J4.1: of thousands of nodes only those near the pane are built, at most 1,000, and the
/// view says when it leaves some out.
#[test]
fn dgm026_large_graphs_build_what_is_near() {
    let nodes: Vec<GraphNode> = (0..6_400_u16)
        .map(|at| {
            let (x, y) = (f32::from(at % 80) * 160.0, f32::from(at / 80) * 80.0);
            node(&format!("n{at}"), &format!("Node {at}"), x, y)
        })
        .collect();
    let links = (1..6_400).map(|at| {
        link(
            &format!("l{at}"),
            &format!("n{}", at - 1),
            &format!("n{at}"),
        )
    });
    let mut rt = desk(nodes, links.collect());
    let left_out = Messages::default().graph_not_all;
    let built = |rt: &Runtime<Desk>| {
        let all = live(rt).into_iter();
        all.filter(|e| {
            e.text
                .as_deref()
                .is_some_and(|text| text.starts_with("Node "))
        })
        .count()
    };
    enter_pane(&mut rt);
    press(&mut rt, letter("0"));
    assert!(built(&rt) <= 1_000, "{} nodes", built(&rt));
    assert!(tells(&mut rt, &left_out));
    press(&mut rt, letter("1"));
    // A window of 1,200 by 800 points holds about 8 by 11 nodes.
    assert!((20..1_000).contains(&built(&rt)), "{} nodes", built(&rt));
    assert!(!tells(&mut rt, &left_out));
}

/// `DGM-001`, `DGM-002`, `DGM-003`, `DGM-005`: the graph zooms and pans with buttons, keys and the
/// pointer, and reports none of it.
#[test]
fn dgm001_the_graph_zooms_and_pans_in_silence() {
    let words = Messages::default();
    let mut rt = flow_desk();
    press_named(&mut rt, "button", &words.diagram_natural);
    assert!(close(rt.state.graph.scale(), 1.0, 0.000_1));
    press_named(&mut rt, "button", &words.diagram_zoom_in);
    assert!(close(
        rt.state.graph.scale(),
        std::f32::consts::SQRT_2,
        0.001
    ));
    press_named(&mut rt, "button", &words.diagram_zoom_out);
    assert!(close(rt.state.graph.scale(), 1.0, 0.001));
    press_named(&mut rt, "button", &words.diagram_fit);
    let fit = rt.state.graph.scale();
    enter_pane(&mut rt);
    for (key, wanted) in [
        ("1", 1.0),
        ("+", std::f32::consts::SQRT_2),
        ("-", 1.0),
        ("0", fit),
    ] {
        press(&mut rt, letter(key));
        assert!(close(rt.state.graph.scale(), wanted, 0.001), "{key}");
    }
    press(&mut rt, letter("1"));
    let first = spot(&rt, "Beta");
    press_with(&mut rt, Key::Right, SHIFT);
    let second = spot(&rt, "Beta");
    assert!((second.0 - first.0).abs() > 5.0 && close(second.1, first.1, 0.5));
    press_with(&mut rt, Key::Left, SHIFT);
    assert!(close(spot(&rt, "Beta").0, first.0, 0.5));
    let area = pane(&rt).visible;
    let ground = (area[0] + 40.0, area[1] + area[3] - 40.0);
    drag(&mut rt, ground, (ground.0 + 70.0, ground.1 - 50.0));
    let third = spot(&rt, "Beta");
    assert!(close(third.0 - first.0, 70.0, 6.0) && close(third.1 - first.1, -50.0, 6.0));
    double_at(&mut rt, ground);
    assert!(close(rt.state.graph.scale(), fit, 0.001));
    assert!(rt.state.events.is_empty(), "no event of zoom and pan");
}

/// `DGM-004`: data of the same size keep the view, others fit.
#[test]
fn dgm004_other_data_fit_again() {
    let mut rt = flow_desk();
    enter_pane(&mut rt);
    press(&mut rt, letter("1"));
    press_with(&mut rt, Key::Right, SHIFT);
    let before = spot(&rt, "Gamma");
    let (mut nodes, mut links) = flow();
    nodes[1] = node("b", "Bravo", 280.0, 30.0);
    links.truncate(2);
    rt.state
        .graph
        .set_data(nodes.clone(), links.clone())
        .unwrap();
    settle(&mut rt);
    let after = spot(&rt, "Gamma");
    assert!(close(rt.state.graph.scale(), 1.0, 0.000_1));
    assert!(close(after.0, before.0, 0.5) && close(after.1, before.1, 0.5));
    nodes.push(node("z", "Zeta", 2_500.0, 900.0));
    rt.state
        .graph
        .set_data(nodes.clone(), links.clone())
        .unwrap();
    settle(&mut rt);
    assert!(close(
        rt.state.graph.scale(),
        desk(nodes, links).state.graph.scale(),
        0.001
    ));
}

/// `DGM-014`: loading, failed and empty data show their presets in the graph view too.
#[test]
fn dgm014_other_states_have_presets() {
    let words = Messages::default();
    let mut rt = flow_desk();
    for (data, role, name) in [
        (Loadable::Loading, "status", words.loading.clone()),
        (Loadable::Empty, "status", words.empty.clone()),
        (
            Loadable::Failed("No rights".into()),
            "alert",
            words.failed.clone(),
        ),
    ] {
        rt.state.data = data;
        settle(&mut rt);
        assert!(is_named(&rt, role, &name), "{name}");
    }
    assert!(says(&mut rt, "No rights"));
}

/// `select_unknown`: an item that is not there clears the selection.
#[test]
fn dgm022_an_unknown_item_clears_the_selection() {
    let mut rt = flow_desk();
    choose(&mut rt, &item("a"));
    rt.state.graph.select(Some(GraphItem::Link(id("nothing"))));
    assert!(rt.state.graph.selected().is_none());
}
