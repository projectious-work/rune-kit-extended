//! `network-layouts@v2`: arrangements of networks and the map that shows them.

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::graph::{
    ArrangeWork, Arranged, Arrangement, Direction, EditHistory, MOST_ARRANGED_LINKS,
    MOST_ARRANGED_NODES, Network, NetworkChange, NetworkNode, arrange,
};
use rune_kit_extended::rune::Runtime;
use rune_kit_extended::view::graph::{GraphEdit, NetworkMapEvent, NetworkMapState, NetworkMapView};
use rune_kit_extended::view::messages::{GraphMessages, Messages};

use crate::support::{click, press, type_text};
use crate::tools::*;

const GAP: [f32; 2] = [40.0, 20.0];
const ALL: [Arrangement; 5] = [
    Arrangement::Layers(Direction::Right),
    Arrangement::Layers(Direction::Down),
    Arrangement::Forces,
    Arrangement::Circle,
    Arrangement::Rings,
];

/// A tree with a cross link, a cycle and two nodes without a link.
fn mixed() -> (Vec<[f32; 2]>, Vec<[usize; 2]>) {
    let links = vec![
        [0, 1],
        [0, 2],
        [1, 3],
        [2, 3],
        [3, 4],
        [4, 0],
        [0, 4],
        [5, 6],
        [6, 7],
    ];
    (vec![[80.0, 30.0]; 10], links)
}

/// The boxes of the nodes, once with the place as the upper left corner and once as the middle:
/// the contract does not say which of the two `places()` gives.
fn boxes(done: &Arranged, sizes: &[[f32; 2]]) -> [Vec<[f32; 4]>; 2] {
    let all = || done.places().iter().zip(sizes);
    [
        all()
            .map(|(at, size)| [at[0], at[1], size[0], size[1]])
            .collect(),
        all()
            .map(|(at, size)| {
                [
                    at[0] - size[0] / 2.0,
                    at[1] - size[1] / 2.0,
                    size[0],
                    size[1],
                ]
            })
            .collect(),
    ]
}

fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
    let slack = 0.01;
    a[0] + a[2] > b[0] + slack
        && b[0] + b[2] > a[0] + slack
        && a[1] + a[3] > b[1] + slack
        && b[1] + b[3] > a[1] + slack
}

fn apart(boxes: &[[f32; 4]]) -> bool {
    let pairs = boxes.iter().enumerate();
    pairs
        .flat_map(|(at, a)| boxes[at + 1..].iter().map(move |b| (a, b)))
        .all(|(a, b)| !overlap(*a, *b))
}

/// Whether a line passes through a box, a little inside of its edge.
fn crosses(way: &[[f32; 2]], area: [f32; 4]) -> bool {
    way.windows(2).any(|pair| {
        (0..=200_u16).any(|step| {
            let part = f32::from(step) / 200.0;
            let x = pair[0][0] + (pair[1][0] - pair[0][0]) * part;
            let y = pair[0][1] + (pair[1][1] - pair[0][1]) * part;
            x > area[0] + 0.5
                && x < area[0] + area[2] - 0.5
                && y > area[1] + 0.5
                && y < area[1] + area[3] - 0.5
        })
    })
}

/// `NWL-010`: no node covers another one and no coordinate is negative, in every arrangement, also
/// with nodes of different sizes.
#[test]
fn nwl010_every_node_has_a_place_of_its_own() {
    let (even, links) = mixed();
    let sizes = [
        [40.0, 20.0],
        [200.0, 30.0],
        [60.0, 90.0],
        [20.0, 20.0],
        [120.0, 40.0],
    ];
    let odd: Vec<[f32; 2]> = (0..10).map(|at| sizes[at % 5]).collect();
    for how in ALL {
        for sizes in [&even, &odd] {
            let done = arrange(how, sizes, &links, GAP).unwrap();
            assert_eq!(done.places().len(), 10);
            let free = boxes(&done, sizes).iter().any(|boxes| apart(boxes));
            assert!(
                free,
                "{how:?} puts nodes over each other: {:?}",
                done.places()
            );
            let least = done.places().iter().flatten().copied().fold(0.0, f32::min);
            assert!(least >= 0.0, "{how:?} has the coordinate {least}");
        }
    }
}

/// `NWL-011`: each link leads to a later layer, to the right or down.
#[test]
fn nwl011_links_lead_to_later_layers() {
    let links = [[0, 1], [0, 2], [1, 3], [2, 4], [4, 3], [0, 3]];
    for (way, axis) in [(Direction::Right, 0), (Direction::Down, 1)] {
        let how = Arrangement::Layers(way);
        let done = arrange(how, &[[80.0, 30.0]; 5], &links, GAP).unwrap();
        for [from, to] in links {
            let (from, to) = (done.places()[from][axis], done.places()[to][axis]);
            assert!(to > from, "{way:?}: {from} to {to}");
        }
    }
}

/// `NWL-011`: where links form a cycle, only the one that closes it may lead back.
#[test]
fn nwl011_only_the_link_that_closes_a_cycle_leads_back() {
    let links = [[0, 1], [1, 2], [2, 0]];
    let how = Arrangement::Layers(Direction::Right);
    let done = arrange(how, &[[80.0, 30.0]; 3], &links, GAP).unwrap();
    let forward = |link: &&[usize; 2]| done.places()[link[1]][0] > done.places()[link[0]][0];
    assert_eq!(links.iter().filter(forward).count(), 2);
}

/// `NWL-011`: a line that passes over a layer goes around the nodes in it.
#[test]
fn nwl011_no_line_crosses_a_node_that_is_not_its_end() {
    let links = [
        [0, 1],
        [1, 2],
        [0, 2],
        [2, 3],
        [0, 3],
        [4, 3],
        [0, 5],
        [5, 3],
    ];
    let sizes = [[80.0, 30.0]; 6];
    for way in [Direction::Right, Direction::Down] {
        let done = arrange(Arrangement::Layers(way), &sizes, &links, GAP).unwrap();
        assert_eq!(done.ways().len(), links.len());
        let clear = boxes(&done, &sizes).iter().any(|boxes| {
            links.iter().zip(done.ways()).all(|(ends, line)| {
                let others = (0..6).filter(|at| !ends.contains(at));
                others.into_iter().all(|at| !crosses(line, boxes[at]))
            })
        });
        assert!(clear, "{way:?}: {:?} {:?}", done.places(), done.ways());
    }
}

/// `NWL-012`: a chain is a straight line, with its nodes and with its links.
#[test]
fn nwl012_a_chain_is_straight() {
    let links = [[0, 1], [1, 2], [2, 3]];
    for (way, axis) in [(Direction::Right, 1), (Direction::Down, 0)] {
        let how = Arrangement::Layers(way);
        let done = arrange(how, &[[80.0, 30.0]; 4], &links, GAP).unwrap();
        let first = done.places()[0][axis];
        for place in done.places() {
            assert!(
                close(place[axis], first, 0.01),
                "{way:?}: {:?}",
                done.places()
            );
        }
        let line = done.ways()[0][0][axis];
        for point in done.ways().iter().flatten() {
            assert!(close(point[axis], line, 0.01), "{way:?}: {:?}", done.ways());
        }
    }
}

/// `NWL-012`: two links that cross in the order of the data do not cross in the drawing.
#[test]
fn nwl012_links_do_not_cross_where_another_order_avoids_it() {
    // 0 and 1 in the first layer, 2 and 3 in the second: in this order 0-3 and 1-2 would cross.
    let links = [[0, 3], [1, 2]];
    let how = Arrangement::Layers(Direction::Right);
    let done = arrange(how, &[[80.0, 30.0]; 4], &links, GAP).unwrap();
    let y = |at: usize| done.places()[at][1];
    assert!((y(0) - y(1)) * (y(3) - y(2)) > 0.0, "{:?}", done.places());
}

/// `NWL-013`: with forces, linked nodes stand nearer to each other on average than others.
#[test]
fn nwl013_linked_nodes_stand_nearer() {
    // Three groups of six nodes, all linked within their group and one link from group to group.
    let mut links = Vec::new();
    for group in 0..3 {
        for a in 0..6 {
            links.extend((a + 1..6).map(|b| [group * 6 + a, group * 6 + b]));
        }
    }
    links.extend([[0, 6], [6, 12]]);
    let done = arrange(Arrangement::Forces, &[[40.0, 20.0]; 18], &links, GAP).unwrap();
    let (mut near, mut far) = ((0.0, 0.0), (0.0, 0.0));
    for a in 0..18 {
        for b in a + 1..18 {
            let (p, q) = (done.places()[a], done.places()[b]);
            let way = (p[0] - q[0]).hypot(p[1] - q[1]);
            let sum = if links.contains(&[a, b]) {
                &mut near
            } else {
                &mut far
            };
            *sum = (sum.0 + way, sum.1 + 1.0);
        }
    }
    assert!(near.0 / near.1 < far.0 / far.1, "{near:?} {far:?}");
}

/// `NWL-014`: sizes that are no positive finite number are refused.
#[test]
fn nwl014_sizes_have_to_be_positive_and_finite() {
    for bad in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        for size in [[bad, 20.0], [20.0, bad]] {
            let refusal = code(arrange(
                Arrangement::Circle,
                &[[20.0, 20.0], size],
                &[],
                GAP,
            ));
            assert!(
                ["non_finite", "invalid_domain"].contains(&refusal),
                "{size:?} is {refusal}"
            );
        }
    }
}

/// `NWL-014`: 10,000 nodes and 40,000 links are taken, one more of either is refused.
#[test]
fn nwl014_nodes_and_links_have_limits() {
    assert_eq!((MOST_ARRANGED_NODES, MOST_ARRANGED_LINKS), (10_000, 40_000));
    let work = |nodes: usize, links: usize| {
        let links: Vec<[usize; 2]> = (0..links).map(|at| [at % 7, 7 + at % 9]).collect();
        code(ArrangeWork::new(
            Arrangement::Circle,
            &vec![[10.0, 10.0]; nodes],
            &links,
            GAP,
        ))
    };
    assert_eq!(work(10_000, 10), "accepted");
    assert_eq!(work(10_001, 10), "limit_exceeded");
    assert_eq!(work(20, 40_000), "accepted");
    assert_eq!(work(20, 40_001), "limit_exceeded");
}

/// `NWL-014`, NJ4.1: doubled identities and unknown ends are refused with their code.
#[test]
fn nwl014_identities_have_to_be_known_and_unique() {
    let nodes = |ids: &[&str]| ids.iter().map(|id| NetworkNode::new(*id, *id)).collect();
    let how = Arrangement::Circle;
    assert_eq!(
        code(Network::new(nodes(&["a", "b", "a"]), &[], how)),
        "duplicate_id"
    );
    let unknown = [(id("a"), id("z"))];
    assert_eq!(
        code(Network::new(nodes(&["a", "b"]), &unknown, how)),
        "unknown_id"
    );
    let unknown = [(id("z"), id("a"))];
    assert_eq!(
        code(Network::prepare(nodes(&["a", "b"]), &unknown, how)),
        "unknown_id"
    );
}

/// `NWL-015`: in steps of any size the places are the same as in one go.
#[test]
fn nwl015_steps_give_the_same_places() {
    let (sizes, links) = mixed();
    for how in ALL {
        let whole = arrange(how, &sizes, &links, GAP).unwrap();
        for size in [1, 3, 1_000] {
            let mut work = ArrangeWork::new(how, &sizes, &links, GAP).unwrap();
            for _ in 0..5 {
                work.advance(size);
            }
            let parts = work.finish();
            assert_eq!(parts.places(), whole.places(), "{how:?} in steps of {size}");
            assert_eq!(parts.ways(), whole.ways(), "{how:?} in steps of {size}");
            assert_eq!(parts.size(), whole.size());
        }
    }
}

/// `NWL-015`: the same holds for a network of named nodes.
#[test]
fn nwl015_a_network_can_be_prepared_in_steps() {
    let whole = packages(Arrangement::Forces);
    let (nodes, links) = package_data();
    let mut work = Network::prepare(nodes, &links, Arrangement::Forces).unwrap();
    for _ in 0..4 {
        work.advance(2);
    }
    let parts = work.finish();
    for at in 0..whole.nodes().len() {
        assert_eq!(parts.middle(at), whole.middle(at));
    }
}

/// `NWL-016`: empty, single, looping, complete, star-shaped and unconnected graphs all end, with a
/// finite place for each node.
#[test]
fn nwl016_every_arrangement_ends() {
    let complete: Vec<[usize; 2]> = (0..30).flat_map(|a| (0..30).map(move |b| [a, b])).collect();
    let star: Vec<[usize; 2]> = (1..400).map(|at| [0, at]).collect();
    let ring: Vec<[usize; 2]> = (0..300).map(|at| [at, (at + 1) % 300]).collect();
    let chain: Vec<[usize; 2]> = (0..399).map(|at| [at, at + 1]).collect();
    let shapes = [
        (0, Vec::new()),
        (1, Vec::new()),
        (1, vec![[0, 0]]),
        (2, vec![[0, 1], [1, 0], [0, 1]]),
        (200, Vec::new()),
        (30, complete),
        (400, star),
        (300, ring),
        (400, chain),
    ];
    for how in ALL {
        for (nodes, links) in &shapes {
            let done = arrange(how, &vec![[20.0, 10.0]; *nodes], links, GAP).unwrap();
            assert_eq!(done.places().len(), *nodes);
            assert_eq!(done.ways().len(), links.len());
            assert!(done.places().iter().flatten().all(|at| at.is_finite()));
        }
    }
}

// The view

struct Desk {
    map: NetworkMapState,
    events: Vec<NetworkMapEvent>,
    edits: Vec<NetworkChange>,
    data: Loadable<()>,
    editing: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let mut map = NetworkMapView::new("Packages", |s: &Desk| &s.map, |s: &mut Desk| &mut s.map)
        .data(s.data.clone())
        .on_event(|s: &mut Desk, event, _| s.events.push(event));
    if s.editing {
        map = map.on_edit(|s: &mut Desk, edit, _| {
            if let GraphEdit::Proposed(change) = edit {
                s.edits.push(change);
            }
        });
    }
    map.build(s, &kit())
}

fn package_data() -> (Vec<NetworkNode>, Vec<(Id, Id)>) {
    let nodes = vec![
        NetworkNode::new("app", "Application").group("Programs"),
        NetworkNode::new("log", "Logger").group("Tools"),
        NetworkNode::new("cat", "Catalog").group("Tools"),
        NetworkNode::new("net", "Transport").group("Base"),
    ];
    let pair = |a: &str, b: &str| (id(a), id(b));
    (
        nodes,
        vec![pair("app", "log"), pair("log", "cat"), pair("cat", "net")],
    )
}

/// `app` to `log` to `cat` to `net`.
fn packages(how: Arrangement) -> Network {
    let (nodes, links) = package_data();
    Network::new(nodes, &links, how).unwrap()
}

fn desk(network: Network) -> Desk {
    let mut map = NetworkMapState::new("map");
    map.set_network(network);
    Desk {
        map,
        events: Vec::new(),
        edits: Vec::new(),
        data: Loadable::Ready(()),
        editing: false,
    }
}

fn row() -> Runtime<Desk> {
    let network = packages(Arrangement::Layers(Direction::Right));
    start(desk(network), view, (1000.0, 600.0))
}

fn graph_words() -> GraphMessages {
    GraphMessages::default()
}

fn chosen(s: &Desk) -> Option<&str> {
    s.map.selected().map(Id::as_str)
}

/// The names of the entries of the list, in their order.
fn entries(rt: &Runtime<Desk>) -> Vec<(String, String)> {
    let all = live(rt).into_iter().filter_map(|e| {
        let key = e.key?;
        key.starts_with("map/entry/")
            .then(|| (key, e.accessible_name.unwrap_or_default()))
    });
    all.collect()
}

/// `NWL-020`: a press selects and reports once, a double press reports that the node is opened.
#[test]
fn nwl020_a_press_selects_and_a_double_press_opens() {
    let mut rt = row();
    let area = pane(&rt).visible;
    let at = hunt(&mut rt, area, 8.0, |s| chosen(s) == Some("log")).expect("a place of Logger");
    let wanted = NetworkMapEvent::Selected(Some(id("log")));
    assert_eq!(rt.state.events.iter().filter(|e| **e == wanted).count(), 1);
    rt.state.map.select(None);
    rt.state.events.clear();
    double_at(&mut rt, at);
    let opened = NetworkMapEvent::Activated(id("log"));
    assert_eq!(rt.state.events.iter().filter(|e| **e == opened).count(), 1);
    assert_eq!(chosen(&rt.state), Some("log"));
}

/// `NWL-021`, NJ3.1: the arrow keys walk from node to node, Enter opens and Escape clears.
#[test]
fn nwl021_the_keyboard_walks_opens_and_clears() {
    let mut rt = row();
    rt.state.map.select(Some(&id("app")));
    enter_pane(&mut rt);
    for next in ["log", "cat", "net"] {
        press(&mut rt, Key::Right);
        assert_eq!(chosen(&rt.state), Some(next));
    }
    press(&mut rt, Key::Left);
    assert_eq!(chosen(&rt.state), Some("cat"));
    rt.state.events.clear();
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events, [NetworkMapEvent::Activated(id("cat"))]);
    rt.state.events.clear();
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.events, [NetworkMapEvent::Selected(None)]);
    assert_eq!(chosen(&rt.state), None);
}

/// `NWL-021`: from any node the arrow keys lead to every other one, whatever the arrangement.
#[test]
fn nwl021_each_node_is_reachable_by_keyboard() {
    for how in ALL {
        let nodes = (0..9).map(|at| NetworkNode::new(at.to_string(), format!("Node {at}")));
        let links: Vec<(Id, Id)> = (1..9)
            .map(|at| (id(&(at / 2).to_string()), id(&at.to_string())))
            .collect();
        let network = Network::new(nodes.collect(), &links, how).unwrap();
        let mut rt = start(desk(network), view, (1000.0, 600.0));
        rt.state.map.select(Some(&id("0")));
        enter_pane(&mut rt);
        let (mut seen, mut next) = (vec![id("0")], 0);
        while next < seen.len() {
            let from = seen[next].clone();
            for key in [Key::Up, Key::Down, Key::Left, Key::Right] {
                rt.state.map.select(Some(&from));
                tap_key(&mut rt, key);
                let now = rt.state.map.selected().unwrap().clone();
                if !seen.contains(&now) {
                    seen.push(now);
                }
            }
            next += 1;
        }
        assert_eq!(seen.len(), 9, "{how:?} reaches only {seen:?}");
    }
}

/// `NWL-022`, NJ1.1: the search lists the nodes whose names contain the text in any case, and Enter
/// goes from one to the next.
#[test]
fn nwl022_the_search_finds_names_in_any_case() {
    let mut rt = row();
    click(&mut rt, "map/query");
    type_text(&mut rt, "LOG");
    let listed: Vec<String> = entries(&rt).into_iter().map(|(_, name)| name).collect();
    assert_eq!(listed.len(), 2, "{listed:?}");
    assert!(
        listed.iter().any(|name| name.contains("Logger")),
        "{listed:?}"
    );
    assert!(
        listed.iter().any(|name| name.contains("Catalog")),
        "{listed:?}"
    );
    let mut visited = Vec::new();
    for _ in 0..2 {
        press(&mut rt, Key::Enter);
        visited.push(chosen(&rt.state).unwrap().to_owned());
    }
    visited.sort();
    assert_eq!(visited, ["cat", "log"]);
}

/// `NWL-022`: what is found is emphasized in the drawing: with a text that finds some nodes it looks
/// different from one that finds none.
#[test]
fn nwl022_what_is_found_is_emphasized() {
    let look = |query: &str| {
        let mut rt = row();
        rt.state.map.set_overview(Some(false));
        rt.state.map.set_query(query);
        crate::support::settle(&mut rt);
        let area = pane(&rt).visible;
        (picture(&mut rt, 1000, 600), area)
    };
    let (none, area) = look("xyz");
    let (some, _) = look("log");
    assert!(differs(&none, &some, 1000, area) > 20);
}

/// `NWL-022`: the model finds the same nodes.
#[test]
fn nwl022_the_model_finds_parts_of_names() {
    let network = packages(Arrangement::Circle);
    let found = |text: &str| {
        let mut all = network.find(text);
        all.sort_unstable();
        all
    };
    assert_eq!(found("log"), [1, 2]);
    assert_eq!(found("TRANS"), [3]);
    assert!(found("xyz").is_empty());
}

/// `NWL-023`, NJ1.2: the list names both neighbours with the direction of their links, and a press on
/// one goes there.
#[test]
fn nwl023_the_list_names_the_neighbours() {
    let mut rt = row();
    rt.state.map.select(Some(&id("log")));
    crate::support::settle(&mut rt);
    let listed = entries(&rt);
    assert_eq!(listed.len(), 2, "{listed:?}");
    let name = |part: &str| listed.iter().find(|(_, name)| name.contains(part)).cloned();
    assert!(name("Application").is_some(), "{listed:?}");
    let (key, _) = name("Catalog").unwrap();
    for (key, _) in &listed {
        assert_eq!(by_key(&rt, key).unwrap().role, "button");
    }
    let words = graph_words();
    assert!(
        tells(&mut rt, &words.linked_from),
        "the link from Application"
    );
    assert!(tells(&mut rt, &words.linked_to), "the link to Catalog");
    click(&mut rt, &key);
    assert_eq!(chosen(&rt.state), Some("cat"));
}

/// `NWL-023`: the model tells the directions of the links between two nodes.
#[test]
fn nwl023_directions_are_told_apart() {
    let network = packages(Arrangement::Circle);
    assert_eq!(network.neighbours(1).len(), 2);
    let to = network.directions(1, 2);
    let from = network.directions(1, 0);
    assert!(to[0] != to[1] && from == [to[1], to[0]], "{to:?} {from:?}");
    assert_eq!(network.directions(0, 3), [false, false]);
}

/// `NWL-024`, NJ2.1: with a part out of view the overview map shows, and a button takes it away and
/// brings it back.
#[test]
fn nwl024_the_overview_map_can_be_switched() {
    let mut rt = row();
    enter_pane(&mut rt);
    for _ in 0..10 {
        press(&mut rt, letter("+"));
    }
    assert!(by_key(&rt, "map/overview").is_some());
    click(&mut rt, "map/overview-toggle");
    assert!(by_key(&rt, "map/overview").is_none());
    click(&mut rt, "map/overview-toggle");
    assert!(by_key(&rt, "map/overview").is_some());
}

/// `NWL-025`, NJ4.1: 10,000 nodes build fewer than 1,000 elements.
#[test]
fn nwl025_ten_thousand_nodes_build_few_elements() {
    let nodes = (0..10_000).map(|at| NetworkNode::new(at.to_string(), format!("Package {at}")));
    let links: Vec<(Id, Id)> = (1..10_000)
        .map(|at| (id(&(at / 3).to_string()), id(&at.to_string())))
        .collect();
    let network = Network::new(nodes.collect(), &links, Arrangement::Circle).unwrap();
    let rt = start(desk(network), view, (1000.0, 600.0));
    assert_eq!(rt.state.map.network().nodes().len(), 10_000);
    let built = live(&rt).len();
    assert!(built < 1_000, "{built} elements");
}

/// `NWL-026`, NJ4.1: after a refusal the map still shows the network from before.
#[test]
fn nwl026_a_refused_network_leaves_the_one_that_shows() {
    let mut rt = row();
    let (mut nodes, links) = package_data();
    nodes.push(NetworkNode::new("app", "Twice"));
    assert_eq!(
        code(Network::new(nodes, &links, Arrangement::Circle)),
        "duplicate_id"
    );
    let mut history = EditHistory::new(rt.state.map.network().clone());
    let refused = history.apply(&NetworkChange::Remove {
        nodes: vec![id("app"), id("nobody")],
        links: Vec::new(),
    });
    assert_eq!(code(refused), "unknown_id");
    rt.state.map.show(&history);
    crate::support::settle(&mut rt);
    let names: Vec<&str> = rt
        .state
        .map
        .network()
        .nodes()
        .iter()
        .map(NetworkNode::name)
        .collect();
    assert_eq!(names, ["Application", "Logger", "Catalog", "Transport"]);
}

/// `NWL-027`: data that load, are missing or failed show in place of the network.
#[test]
fn nwl027_other_states_replace_the_network() {
    let words = Messages::default();
    let mut rt = row();
    for (data, role, name) in [
        (Loadable::Loading, "status", words.loading.clone()),
        (Loadable::Empty, "status", words.empty.clone()),
        (
            Loadable::Failed("The server is away".into()),
            "alert",
            words.failed.clone(),
        ),
    ] {
        rt.state.data = data;
        crate::support::settle(&mut rt);
        assert!(is_named(&rt, role, &name), "{name}");
        assert!(
            by_key(&rt, "map/zoom").is_none(),
            "{name}: the network still shows"
        );
    }
    assert!(says(&mut rt, "The server is away"));
}

/// `NWL-028`: the selection stays with a new network that has its node, and ends with one that has
/// not.
#[test]
fn nwl028_the_selection_stays_while_its_node_is_there() {
    let mut rt = row();
    rt.state.map.select(Some(&id("cat")));
    rt.state.map.set_network(packages(Arrangement::Circle));
    crate::support::settle(&mut rt);
    assert_eq!(chosen(&rt.state), Some("cat"));
    let other = vec![NetworkNode::new("app", "Application")];
    rt.state
        .map
        .set_network(Network::new(other, &[], Arrangement::Circle).unwrap());
    crate::support::settle(&mut rt);
    assert_eq!(chosen(&rt.state), None);
}

/// `NWL-029`: beside its color each group is told by its name.
#[test]
fn nwl029_groups_are_told_by_their_names() {
    let mut rt = row();
    assert!(by_key(&rt, "map/groups").is_some());
    assert_eq!(rt.state.map.network().groups().len(), 3);
    for (at, name) in rt.state.map.network().groups().to_vec().iter().enumerate() {
        assert!(by_key(&rt, &format!("map/group/{at}")).is_some(), "{name}");
        assert!(says(&mut rt, name), "{name}");
    }
}

/// `NWL-030`: at the smallest scale a node is still at least 8 points wide, measured in the picture.
#[test]
fn nwl030_nodes_stay_wide_enough_to_see() {
    let one = Network::new(vec![NetworkNode::new("a", "A")], &[], Arrangement::Circle).unwrap();
    let mut rt = start(desk(one), view, (1000.0, 600.0));
    rt.state.map.set_overview(Some(false));
    enter_pane(&mut rt);
    for _ in 0..40 {
        press(&mut rt, letter("-"));
    }
    assert!(rt.state.map.scale() < 0.2, "{}", rt.state.map.scale());
    let area = pane(&rt).visible;
    let at = hunt(&mut rt, area, 4.0, |s| chosen(s) == Some("a")).expect("a place of the node");
    rt.state.map.select(None);
    crate::support::settle(&mut rt);
    rt.pointer_leave();
    crate::support::settle(&mut rt);
    let pixels = picture(&mut rt, 1000, 600);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let (x, y) = (at.0 as usize, at.1 as usize);
    let color = |x: usize, y: usize| pixels[y * 1000 + x];
    // The ground is the color that most of the pane has; the node is what differs, row by row.
    let mut counts = std::collections::HashMap::new();
    for y in y.saturating_sub(40)..(y + 40).min(600) {
        for x in x.saturating_sub(40)..(x + 40).min(1000) {
            *counts.entry(color(x, y)).or_insert(0) += 1;
        }
    }
    let ground = *counts.iter().max_by_key(|(_, count)| **count).unwrap().0;
    let widest = (y.saturating_sub(12)..(y + 12).min(600))
        .flat_map(|y| {
            let row: Vec<bool> = (x.saturating_sub(20)..(x + 20).min(1000))
                .map(|x| color(x, y) != ground)
                .collect();
            row.split(|drawn| !drawn)
                .map(<[bool]>::len)
                .collect::<Vec<_>>()
        })
        .max()
        .unwrap();
    assert!(widest >= 8, "{widest} points");
}

/// Two nodes with a link between them, and where a press hits the first and the second.
fn pair(from: &str, to: &str) -> (Runtime<Desk>, [(f32, f32); 2]) {
    let nodes = vec![NetworkNode::new("a", "A"), NetworkNode::new("b", "B")];
    let network = Network::new(nodes, &[(id(from), id(to))], Arrangement::Circle).unwrap();
    let mut rt = start(desk(network), view, (1000.0, 600.0));
    rt.state.map.set_overview(Some(false));
    crate::support::settle(&mut rt);
    let area = pane(&rt).visible;
    let places = ["a", "b"].map(|name| {
        hunt(&mut rt, area, 6.0, |s| chosen(s) == Some(name)).expect("a place of the node")
    });
    rt.state.map.select(None);
    rt.pointer_leave();
    crate::support::settle(&mut rt);
    (rt, places)
}

/// `NWL-030`: a link stands out from the ground less than a node does.
#[test]
fn nwl030_links_are_quieter_than_nodes() {
    let (mut rt, [a, b]) = pair("a", "b");
    let area = pane(&rt).visible;
    let pixels = picture(&mut rt, 1000, 600);
    let color = |x: f32, y: f32| pixels[y as usize * 1000 + x as usize];
    let ground = color(area[0] + 6.0, area[1] + area[3] / 2.0);
    let strongest = |at: (f32, f32), far: i8| {
        let near = (-far..=far).flat_map(|y| (-far..=far).map(move |x| (x, y)));
        near.map(|(x, y)| {
            let seen = color(at.0 + f32::from(x), at.1 + f32::from(y));
            (0..3)
                .map(|part| u32::from(seen[part].abs_diff(ground[part])))
                .sum::<u32>()
        })
        .max()
        .unwrap()
    };
    let link = strongest((f32::midpoint(a.0, b.0), f32::midpoint(a.1, b.1)), 5);
    // A press may hit a node from a little beside it.
    let nodes = strongest(a, 14).min(strongest(b, 14));
    assert!(link > 0, "the link shows");
    assert!(link < nodes, "{link} and {nodes}");
}

/// `NWL-030`: an arrow head tells the way of a link from 35 percent of the natural size, and below that
/// at the selected node. The two pictures have the same nodes at the same places, and a link that goes
/// the other way.
#[test]
fn nwl030_arrow_heads_tell_the_way() {
    for small in [false, true] {
        let look = |from: &str, to: &str| {
            let (mut rt, _) = pair(from, to);
            if small {
                enter_pane(&mut rt);
                for _ in 0..40 {
                    if rt.state.map.scale() < 0.34 {
                        break;
                    }
                    press(&mut rt, letter("-"));
                }
                rt.state.map.select(Some(&id("a")));
                crate::support::settle(&mut rt);
            }
            let scale = rt.state.map.scale();
            assert!(if small { scale < 0.35 } else { scale >= 0.35 }, "{scale}");
            let area = pane(&rt).visible;
            (picture(&mut rt, 1000, 600), area)
        };
        let ((there, area), (back, _)) = (look("a", "b"), look("b", "a"));
        assert!(differs(&there, &back, 1000, area) > 0, "small: {small}");
    }
}

/// `NWL-031`: with editing on, a double press asks for a name and a drag moves the node, and neither
/// opens it.
#[test]
fn nwl031_editing_replaces_the_double_press_and_the_drag() {
    let mut rt = row();
    rt.state.editing = true;
    crate::support::settle(&mut rt);
    let area = pane(&rt).visible;
    let at = hunt(&mut rt, area, 8.0, |s| chosen(s) == Some("log")).expect("a place of Logger");
    drag(&mut rt, at, (at.0 + 10.0, at.1 + 90.0));
    assert!(
        matches!(&rt.state.edits[..], [NetworkChange::Move { nodes, .. }] if nodes[0].0 == id("log")),
        "{} changes",
        rt.state.edits.len()
    );
    rt.state.events.clear();
    double_at(&mut rt, at);
    assert!(by_key(&rt, "map/name").is_some(), "a field for the name");
    assert!(
        !rt.state
            .events
            .contains(&NetworkMapEvent::Activated(id("log")))
    );
}

/// `NWL-032`: a changed network can be arranged again as it is, in one go or in steps.
#[test]
fn nwl032_a_network_is_arranged_again_with_what_was_added() {
    let mut history = EditHistory::new(packages(Arrangement::Layers(Direction::Right)));
    let added = history
        .now()
        .added("Parser", None, Some(&id("net")), [500.0, 300.0]);
    history.apply(&added).unwrap();
    let whole = history
        .now()
        .rearrange(Arrangement::Rings)
        .unwrap()
        .finish();
    let mut work = history.now().rearrange(Arrangement::Rings).unwrap();
    for _ in 0..3 {
        work.advance(1);
    }
    let parts = work.finish();
    assert_eq!(whole.nodes().len(), 5);
    assert_eq!(whole.links(), history.now().links());
    assert_eq!(whole.nodes()[4].name(), "Parser");
    for at in 0..5 {
        assert_eq!(parts.middle(at), whole.middle(at));
    }
}
