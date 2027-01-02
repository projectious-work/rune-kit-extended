//! `task-network@v2`: the layers, rows and lines of a network, and its limits.

use rune_kit_extended::model::plan::{
    Critical, Dependency, MOST_NETWORK_LINKS, MOST_NETWORK_TASKS, Network, NetworkFrame,
    NetworkStep, Plan, Task,
};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::view::planning::NetworkState;

use crate::common::{id, ids, link, plan, task, title};

const FRAME: NetworkFrame = NetworkFrame {
    node: [160.0, 64.0],
    gap: [60.0, 30.0],
    line: 8.0,
};

/// Some tasks with links from fixed tables, each from a lower to a higher number.
fn table(tasks: u32, case: u32) -> Plan {
    let mut links = Vec::new();
    for to in 1..tasks {
        for from in to.saturating_sub(7)..to {
            if (from * 5 + to * 11 + case * 3).is_multiple_of(4 + case) {
                links.push(numbered(from, to));
            }
        }
    }
    let all = (0..tasks).map(|n| task(&n.to_string(), 2, 4));
    plan(all.collect(), links)
}

fn numbered(from: u32, to: u32) -> Dependency {
    link(&format!("{from}-{to}"), &from.to_string(), &to.to_string())
}

fn layer(plan: &Plan, network: &Network, name: &str) -> usize {
    let node = network.node_of(plan.position(&id(name)).unwrap()).unwrap();
    network.nodes()[node].layer
}

fn names(plan: &Plan, network: &Network) -> Vec<String> {
    let all = network.nodes().iter();
    let mut all: Vec<String> = all
        .map(|node| plan.tasks()[node.task].id().to_string())
        .collect();
    all.sort();
    all
}

/// `TNW-001`, `TNW-002`, J1.1: tasks without children have boxes, a summary only where a dependency
/// names it; the dependencies are links between the boxes. A cycle is refused by the plan.
#[test]
fn tnw002_who_has_a_box() {
    let tasks = || {
        vec![
            Task::group(id("plain"), title("plain")),
            task("a", 2, 4).parent(id("plain")),
            Task::group(id("named"), title("named")),
            task("b", 4, 6).parent(id("named")),
            task("c", 6, 8),
        ]
    };
    let given = plan(tasks(), vec![link("n-c", "named", "c")]);
    let network = Network::new(&given).unwrap();
    assert_eq!(names(&given, &network), ["a", "b", "c", "named"]);
    let plain = given.position(&id("plain")).unwrap();
    assert_eq!(network.node_of(plain), None);
    assert_eq!(network.links().len(), 1);
    let one = network.links()[0];
    let of = |node: usize| given.tasks()[network.nodes()[node].task].id().clone();
    assert_eq!((of(one.from), of(one.to)), (id("named"), id("c")));
    assert_eq!(network.outgoing(one.from), [0]);
    assert_eq!(network.incoming(one.to), [0]);
    let ring = vec![link("b-c", "b", "c"), link("c-b", "c", "b")];
    let error = Plan::new(tasks(), ring).unwrap_err();
    assert_eq!(error.code(), "dependency_cycle");
}

/// `TNW-003`, J5.1: 2,000 boxes and 8,000 dependencies are accepted, one more of either is refused
/// with the name of the limit, and the state keeps the plan that it showed. Summaries without a
/// box do not count.
#[test]
fn tnw003_the_limits() {
    assert_eq!((MOST_NETWORK_TASKS, MOST_NETWORK_LINKS), (2_000, 8_000));
    let boxes = |count: u32| {
        let mut all = vec![Task::group(id("sum"), "sum")];
        all.extend((0..count).map(|n| task(&n.to_string(), 2, 4).parent(id("sum"))));
        plan(all, vec![])
    };
    let linked = |count: u32| {
        let all = (0..200).map(|n| task(&n.to_string(), 2, 4));
        let pairs = (0..200).flat_map(|from| (from + 1..200).map(move |to| (from, to)));
        let links = pairs.take(count as usize);
        plan(
            all.collect(),
            links.map(|(from, to)| numbered(from, to)).collect(),
        )
    };
    assert_eq!(Network::new(&boxes(2_000)).unwrap().nodes().len(), 2_000);
    assert_eq!(Network::new(&linked(8_000)).unwrap().links().len(), 8_000);
    let mut state = NetworkState::new("net", table(5, 0), Zone::utc()).unwrap();
    for (given, limit) in [
        (boxes(2_001), "network_tasks"),
        (linked(8_001), "network_dependencies"),
    ] {
        let error = Network::new(&given).unwrap_err();
        assert_eq!(error.code(), "limit_exceeded");
        assert!(format!("{error:?}").contains(limit), "{error:?}");
        assert!(state.set_plan(given).is_err());
        assert_eq!(state.plan().tasks().len(), 5, "it keeps what it showed");
    }
}

/// `TNW-010`, J1.1: every link goes to a later layer.
#[test]
fn tnw010_links_go_from_left_to_right() {
    for case in 0..5 {
        let given = table(40, case);
        let network = Network::new(&given).unwrap();
        assert!(!network.links().is_empty());
        for one in network.links() {
            let (from, to) = (network.nodes()[one.from], network.nodes()[one.to]);
            assert!(from.layer < to.layer, "case {case}: {from:?} to {to:?}");
            let (left, right) = (network.rect(one.from, &FRAME), network.rect(one.to, &FRAME));
            assert!(left[0] + left[2] < right[0]);
        }
        for node in network.nodes() {
            assert!(node.layer < network.layers() && node.row < network.rows());
        }
    }
    let chain = plan(
        vec![task("c", 2, 4), task("a", 2, 4), task("b", 2, 4)],
        vec![link("a-b", "a", "b"), link("b-c", "b", "c")],
    );
    let network = Network::new(&chain).unwrap();
    let layers = ["a", "b", "c"].map(|name| layer(&chain, &network, name));
    assert!(layers[0] < layers[1] && layers[1] < layers[2], "{layers:?}");
}

/// Whether a line from `a` to `b` passes through the inside of a box.
fn through([left, top, width, height]: [f32; 4], a: [f32; 2], b: [f32; 2]) -> bool {
    const IN: f32 = 0.5;
    let (mut first, mut last) = (0.0_f32, 1.0_f32);
    let low = [left + IN, top + IN];
    let high = [left + width - IN, top + height - IN];
    for axis in 0..2 {
        let way = b[axis] - a[axis];
        if way.abs() < 1e-6 {
            if a[axis] <= low[axis] || a[axis] >= high[axis] {
                return false;
            }
            continue;
        }
        let (one, two) = ((low[axis] - a[axis]) / way, (high[axis] - a[axis]) / way);
        first = first.max(one.min(two));
        last = last.min(one.max(two));
    }
    first < last
}

/// For how many points two lines run along each other.
fn along([a, b]: [[f32; 2]; 2], [c, d]: [[f32; 2]; 2]) -> f32 {
    for (across, way) in [(0, 1), (1, 0)] {
        let flat = |x: f32, y: f32| (x - y).abs() < 0.25;
        if flat(a[across], b[across]) && flat(c[across], d[across]) && flat(a[across], c[across]) {
            let from = a[way].min(b[way]).max(c[way].min(d[way]));
            let to = a[way].max(b[way]).min(c[way].max(d[way]));
            return (to - from).max(0.0);
        }
    }
    0.0
}

/// `TNW-011`: boxes do not overlap, no line passes through a box, each begins at the side of its
/// first box and ends at the side of its second one, and no two run along each other.
#[test]
fn tnw011_boxes_and_lines_keep_apart() {
    for case in 0..5 {
        let given = table(30, case);
        let network = Network::new(&given).unwrap();
        let boxes: Vec<[f32; 4]> = (0..network.nodes().len())
            .map(|node| network.rect(node, &FRAME))
            .collect();
        let [width, height] = network.size(&FRAME);
        for (index, a) in boxes.iter().enumerate() {
            assert!((a[2] - 160.0).abs() < 0.01 && (a[3] - 64.0).abs() < 0.01);
            assert!(a[0] >= 0.0 && a[0] + a[2] <= width + 0.01);
            assert!(a[1] >= 0.0 && a[1] + a[3] <= height + 0.01);
            for b in &boxes[index + 1..] {
                let apart = a[0] + a[2] <= b[0]
                    || b[0] + b[2] <= a[0]
                    || a[1] + a[3] <= b[1]
                    || b[1] + b[3] <= a[1];
                assert!(apart, "case {case}: {a:?} and {b:?}");
            }
        }
        let routes: Vec<Vec<[f32; 2]>> = (0..network.links().len())
            .map(|one| network.route(one, &FRAME))
            .collect();
        for (one, route) in network.links().iter().zip(&routes) {
            let (from, to) = (boxes[one.from], boxes[one.to]);
            let (start, end) = (route[0], route[route.len() - 1]);
            assert!((start[0] - from[0] - from[2]).abs() < 1.0, "{start:?}");
            assert!((end[0] - to[0]).abs() < 1.0, "{end:?}");
            assert!(start[1] > from[1] && start[1] < from[1] + from[3]);
            assert!(end[1] > to[1] && end[1] < to[1] + to[3]);
            for two in route.windows(2) {
                let hit = boxes.iter().find(|one| through(**one, two[0], two[1]));
                assert!(hit.is_none(), "case {case}: {two:?} through {hit:?}");
            }
        }
        for (index, route) in routes.iter().enumerate() {
            for other in &routes[index + 1..] {
                for a in route.windows(2) {
                    for b in other.windows(2) {
                        let shared = along([a[0], a[1]], [b[0], b[1]]);
                        assert!(shared < 0.5, "case {case}: {a:?} along {b:?}");
                    }
                }
            }
        }
    }
}

/// `TNW-012`: the same plan gives the same layout.
#[test]
fn tnw012_the_layout_is_the_same_each_time() {
    for case in 0..3 {
        let (one, two) = (table(60, case), table(60, case));
        let (one, two) = (Network::new(&one).unwrap(), Network::new(&two).unwrap());
        assert_eq!(one.nodes(), two.nodes());
        assert_eq!(one.links(), two.links());
        for index in 0..one.links().len() {
            assert_eq!(one.route(index, &FRAME), two.route(index, &FRAME));
        }
    }
}

/// `TNW-013`: in the order of the host the two links would cross; the layout puts the boxes so that
/// they do not.
#[test]
fn tnw013_crossings_are_reduced() {
    let given = plan(
        ["a1", "a2", "b1", "b2"]
            .map(|name| task(name, 2, 4))
            .to_vec(),
        vec![link("x", "a1", "b2"), link("y", "a2", "b1")],
    );
    let network = Network::new(&given).unwrap();
    let row = |name: &str| {
        let node = network.node_of(given.position(&id(name)).unwrap()).unwrap();
        network.nodes()[node].row
    };
    assert_eq!(row("a1") < row("a2"), row("b2") < row("b1"));
}

/// `TNW-032`, `TNW-033`, J3.2: only the critical tasks and links have a place, a critical link with
/// its two tasks; the steps go from the first layer to the last.
#[test]
fn tnw032_only_the_critical_ones() {
    let given = plan(
        ["a", "b", "c", "d", "e"]
            .map(|name| task(name, 2, 4))
            .to_vec(),
        vec![
            link("a-b", "a", "b"),
            link("b-c", "b", "c"),
            link("a-d", "a", "d"),
        ],
    );
    let critical = Critical {
        tasks: ids(&["e"]).into_iter().collect(),
        links: ids(&["b-c"]).into_iter().collect(),
    };
    let only = Network::critical_only(&given, &critical).unwrap();
    assert_eq!(names(&given, &only), ["b", "c", "e"]);
    let shown: Vec<_> = only
        .links()
        .iter()
        .map(|one| given.dependencies()[one.dependency].id().clone())
        .collect();
    assert_eq!(shown, ids(&["b-c"]));
    let all = Critical {
        tasks: ids(&["a", "b", "c"]).into_iter().collect(),
        links: ids(&["a-b", "b-c"]).into_iter().collect(),
    };
    let network = Network::new(&given).unwrap();
    let steps = network.critical_steps(&given, &all);
    assert_eq!(steps.len(), 5);
    let place = |step: &NetworkStep| match step {
        NetworkStep::Node(node) => network.nodes()[*node].layer * 2,
        NetworkStep::Link(one) => network.nodes()[network.links()[*one].from].layer * 2 + 1,
    };
    let places: Vec<usize> = steps.iter().map(place).collect();
    assert!(places.is_sorted(), "{places:?}");
}

/// `TNW-030`: what is critical comes from the host: none at first, and an identity that the plan
/// does not have is refused.
#[test]
fn tnw030_the_host_says_what_is_critical() {
    let given = plan(
        vec![task("a", 2, 4), task("b", 4, 6)],
        vec![link("a-b", "a", "b")],
    );
    let mut state = NetworkState::new("net", given, Zone::utc()).unwrap();
    assert!(state.critical().tasks.is_empty() && state.critical().links.is_empty());
    let critical = Critical {
        tasks: ids(&["a"]).into_iter().collect(),
        links: ids(&["a-b"]).into_iter().collect(),
    };
    state.set_critical(critical.clone()).unwrap();
    assert_eq!(state.critical(), &critical);
    for (tasks, links) in [(vec!["nobody"], vec![]), (vec![], vec!["nobody"])] {
        let wrong = Critical {
            tasks: ids(&tasks).into_iter().collect(),
            links: ids(&links).into_iter().collect(),
        };
        assert_eq!(state.set_critical(wrong).unwrap_err().code(), "unknown_id");
        assert_eq!(state.critical(), &critical);
    }
}
