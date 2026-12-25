//! The network layout (`task-network`): invariants rather than pictures.

use super::{
    Critical, Dependency, DependencyKind, MOST_NETWORK_LINKS, MOST_NETWORK_TASKS, Network,
    NetworkFrame, NetworkStep, Plan, Task,
};
use crate::model::base::{Id, ModelError};
use crate::model::time::Date;

const FRAME: NetworkFrame = NetworkFrame {
    node: [160.0, 64.0],
    gap: [64.0, 24.0],
    line: 12.0,
};

fn id(prefix: &str, at: usize) -> Id {
    Id::new(format!("{prefix}{at}"))
}

fn task(at: usize) -> Task {
    let day = |d| Date::new(2026, 3, d).unwrap();
    Task::days(id("t", at), format!("T{at}"), day(2), day(3))
}

fn plan_of(count: usize, edges: &[(usize, usize)]) -> Plan {
    let links = edges
        .iter()
        .enumerate()
        .map(|(i, &(a, b))| Dependency::new(id("d", i), id("t", a), id("t", b)))
        .collect();
    Plan::new((0..count).map(task).collect(), links).unwrap()
}

/// A fixed stream of numbers, so that the same plans are tried each time.
fn random(seed: &mut u64) -> usize {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    usize::try_from(*seed >> 33).unwrap()
}

/// Edges only from a lower to a higher task, so there is no cycle.
fn any_edges(seed: &mut u64, count: usize, edges: usize) -> Vec<(usize, usize)> {
    (0..edges)
        .filter_map(|_| {
            let (a, b) = (random(seed) % count, random(seed) % count);
            (a != b).then(|| (a.min(b), a.max(b)))
        })
        .collect()
}

fn crosses(a: [f32; 2], b: [f32; 2], [x, y, w, h]: [f32; 4]) -> bool {
    let (low, high) = (
        [a[0].min(b[0]), a[1].min(b[1])],
        [a[0].max(b[0]), a[1].max(b[1])],
    );
    low[0] < x + w - 0.01 && high[0] > x + 0.01 && low[1] < y + h - 0.01 && high[1] > y + 0.01
}

fn check(net: &Network) {
    let nodes = net.nodes();
    for (i, a) in nodes.iter().enumerate() {
        for b in &nodes[i + 1..] {
            assert!((a.layer, a.row) != (b.layer, b.row), "boxes overlap");
        }
    }
    for (at, link) in net.links().iter().enumerate() {
        assert!(nodes[link.from].layer < nodes[link.to].layer);
        let route = net.route(at, &FRAME);
        for part in route.windows(2) {
            // No diagonals, and no box in the way.
            assert!(part[0][0] == part[1][0] || part[0][1] == part[1][1]);
            for node in 0..nodes.len() {
                let rect = net.rect(node, &FRAME);
                assert!(!crosses(part[0], part[1], rect), "{at} crosses {node}");
            }
        }
        assert!(route.windows(2).all(|p| p[0][0] <= p[1][0] + 0.01));
    }
    // No line covers a part of another one, and none leaves the picture.
    let [width, height] = net.size(&FRAME);
    let mut level = Vec::new();
    let mut upright = Vec::new();
    for at in 0..net.links().len() {
        for part in net.route(at, &FRAME).windows(2) {
            let ([x0, y0], [x1, y1]) = (part[0], part[1]);
            assert!(x0 >= 0.0 && x1 <= width && y0 >= 0.0 && y0 <= height);
            if y0 == y1 {
                level.push((y0, x0, x1, at));
            } else {
                upright.push((x0, y0.min(y1), y0.max(y1), at));
            }
        }
    }
    for mut parts in [level, upright] {
        parts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        for pair in parts.windows(2) {
            let ((a, _, end, one), (b, start, _, other)) = (pair[0], pair[1]);
            assert!(
                (a - b).abs() > 0.01 || start >= end - 0.01,
                "{one} and {other} run along each other"
            );
        }
    }
}

#[test]
fn tnw010_tnw011_layouts_of_any_plan_keep_the_invariants() {
    let mut seed = 7;
    for round in 0..60 {
        let count = 2 + round % 25;
        let edges = any_edges(&mut seed, count, round);
        let net = Network::new(&plan_of(count, &edges)).unwrap();
        assert_eq!(net.nodes().len(), count);
        assert_eq!(net.links().len(), edges.len());
        check(&net);
    }
}

#[test]
fn tnw012_the_same_plan_gives_the_same_layout() {
    let mut seed = 3;
    let edges = any_edges(&mut seed, 40, 70);
    let layout = || {
        let net = Network::new(&plan_of(40, &edges)).unwrap();
        let routes: Vec<_> = (0..net.links().len())
            .map(|l| net.route(l, &FRAME))
            .collect();
        (net.nodes().to_vec(), routes)
    };
    assert_eq!(layout(), layout());
}

#[test]
fn tnw013_crossings_of_two_swapped_pairs_are_removed_and_chains_are_straight() {
    let net = Network::new(&plan_of(4, &[(0, 3), (1, 2)])).unwrap();
    let row = |t| net.nodes()[net.node_of(t).unwrap()].row;
    assert_eq!(row(0), row(3));
    assert_eq!(row(1), row(2));
    let chain = Network::new(&plan_of(4, &[(0, 1), (1, 2), (2, 3), (0, 3)])).unwrap();
    assert_eq!((chain.layers(), chain.rows()), (4, 1));
    check(&chain);
}

#[test]
fn tnw011_a_line_over_several_layers_stays_in_its_row_where_no_box_is_in_the_way() {
    // 0 to 1 to 2, and 3 below them straight to 4 beside the last of them.
    let net = Network::new(&plan_of(5, &[(0, 1), (1, 2), (3, 4), (1, 4)])).unwrap();
    let at = |dependency| {
        let links = net.links().iter();
        links.clone().position(|l| l.dependency == dependency)
    };
    let row = |t| net.nodes()[net.node_of(t).unwrap()];
    assert_eq!((row(3).layer, row(4).layer), (0, 2));
    assert_eq!(row(3).row, row(4).row);
    assert_eq!(net.route(at(2).unwrap(), &FRAME).len(), 2, "no corner");
    check(&net);
}

#[test]
fn tnw001_a_cycle_is_refused_by_the_plan() {
    let link = |d, a, b| Dependency::new(id("d", d), id("t", a), id("t", b));
    let refused = Plan::new(vec![task(0), task(1)], vec![link(0, 0, 1), link(1, 1, 0)]);
    assert!(matches!(refused, Err(ModelError::DependencyCycle { .. })));
}

#[test]
fn tnw002_a_summary_has_a_box_only_if_a_dependency_names_it() {
    let tasks = |links| {
        let parts = vec![
            Task::group(id("g", 0), "Named"),
            task(0).parent(id("g", 0)),
            Task::group(id("g", 1), "Plain"),
            task(1).parent(id("g", 1)),
        ];
        Network::new(&Plan::new(parts, links).unwrap()).unwrap()
    };
    let kind = DependencyKind::StartToStart;
    let link = Dependency::new(id("d", 0), id("g", 0), id("t", 1)).kind(kind);
    assert_eq!(tasks(vec![]).nodes().len(), 2);
    assert_eq!(tasks(vec![link]).nodes().len(), 3);
}

#[test]
fn tnw003_a_plan_at_both_limits_has_a_layout() {
    // Forty layers of fifty tasks, each linked to tasks of the next two layers.
    let (wide, count) = (50, MOST_NETWORK_TASKS);
    let mut edges = Vec::new();
    for from in 0..count {
        let next = (from / wide + 1) * wide;
        for step in 0..5 {
            let to = next + (from * 7 + step * 11) % (2 * wide);
            if to < count {
                edges.push((from, to));
            }
        }
    }
    edges.truncate(MOST_NETWORK_LINKS);
    assert_eq!(edges.len(), MOST_NETWORK_LINKS);
    let net = Network::new(&plan_of(count, &edges)).unwrap();
    assert_eq!((net.nodes().len(), net.links().len()), (count, edges.len()));
    assert!(
        net.links()
            .iter()
            .all(|l| net.nodes()[l.from].layer < net.nodes()[l.to].layer)
    );
}

#[test]
fn tnw003_too_many_tasks_or_dependencies_are_refused() {
    let named = |limit| Err::<(), _>(ModelError::LimitExceeded { limit });
    let most = Network::new(&plan_of(MOST_NETWORK_TASKS, &[])).map(|_| ());
    assert_eq!(most, Ok(()));
    let more = Network::new(&plan_of(MOST_NETWORK_TASKS + 1, &[])).map(|_| ());
    assert_eq!(more, named("network_tasks"));
    let edges: Vec<_> = (0..=MOST_NETWORK_LINKS)
        .map(|i| (i % 100, 100 + i % 97))
        .collect();
    let linked = Network::new(&plan_of(200, &edges)).map(|_| ());
    assert_eq!(linked, named("network_dependencies"));
}

#[test]
fn tnw025_only_the_shown_part_is_given() {
    let edges: Vec<_> = (0..999).map(|i| (i, i + 1)).collect();
    let net = Network::new(&plan_of(1_000, &edges)).unwrap();
    assert_eq!(net.nodes_in(500..503, 0..5), [500, 501, 502]);
    assert_eq!(net.links_in(500..503).len(), 4);
    assert!(net.nodes_in(500..503, 1..5).is_empty());
}

#[test]
fn tnw032_tnw033_the_critical_part_and_its_steps() {
    let plan = plan_of(5, &[(0, 1), (1, 2), (0, 3), (3, 4)]);
    let critical = Critical {
        tasks: [id("t", 0), id("t", 1)].into(),
        links: [id("d", 0), id("d", 1)].into(),
    };
    let net = Network::critical_only(&plan, &critical).unwrap();
    assert_eq!(net.nodes().len(), 3, "the link brings its task");
    assert_eq!(net.links().len(), 2);
    check(&net);
    let steps = net.critical_steps(&plan, &critical);
    let expected = [
        NetworkStep::Node(0),
        NetworkStep::Link(0),
        NetworkStep::Node(1),
        NetworkStep::Link(1),
    ];
    assert_eq!(steps, expected);
}
