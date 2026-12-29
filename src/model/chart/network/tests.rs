use std::f64::consts::TAU;

use super::*;
use crate::model::base::{Id, ModelError};

fn item(id: &str, parent: Option<&str>, value: Option<f64>) -> HierarchyItem {
    let mut item = HierarchyItem::new(id, id.to_uppercase());
    item.parent = parent.map(Id::new);
    item.value = value;
    item
}

/// Three groups with uneven parts, one of them nested.
fn sample() -> Hierarchy {
    let mut items = vec![
        item("a", None, None),
        item("b", None, None),
        item("c", None, Some(7.0)),
    ];
    for (i, v) in [30.0, 20.0, 10.0, 5.0, 0.01, 0.02].into_iter().enumerate() {
        items.push(item(&format!("a{i}"), Some("a"), Some(v)));
    }
    items.push(item("b0", Some("b"), None));
    items.push(item("b00", Some("b0"), Some(12.0)));
    items.push(item("b01", Some("b0"), Some(8.0)));
    Hierarchy::new(items).unwrap()
}

fn overlap(a: [f64; 4], b: [f64; 4]) -> f64 {
    let along = |i: usize| (a[i] + a[i + 2]).min(b[i] + b[i + 2]) - a[i].max(b[i]);
    along(0).max(0.0) * along(1).max(0.0)
}

#[test]
fn hrc001_refused_hierarchies() {
    let code = |items| Hierarchy::new(items).map(|_| ()).unwrap_err();
    let twice = vec![item("a", None, None), item("a", None, None)];
    assert_eq!(code(twice).code(), "duplicate_id");
    assert_eq!(code(vec![item("a", Some("x"), None)]).code(), "unknown_id");
    let ring = vec![
        item("r", None, None),
        item("d", Some("a"), None),
        item("a", Some("b"), None),
        item("b", Some("a"), None),
    ];
    let ModelError::ParentCycle { mut ids } = code(ring) else {
        panic!("no cycle")
    };
    ids.sort();
    assert_eq!(ids, [Id::new("a"), Id::new("b")]);
    assert_eq!(
        code(vec![item("a", Some("a"), None)]).code(),
        "dependency_cycle"
    );
    let many = (0..=HIERARCHY_ITEMS).map(|i| item(&i.to_string(), None, None));
    assert_eq!(code(many.collect()).code(), "limit_exceeded");
    let chain = |n: usize| {
        (0..n)
            .map(|i| {
                let parent = (i > 0).then(|| (i - 1).to_string());
                item(&i.to_string(), parent.as_deref(), Some(1.0))
            })
            .collect::<Vec<_>>()
    };
    assert!(Hierarchy::new(chain(HIERARCHY_DEPTH)).is_ok());
    assert_eq!(code(chain(HIERARCHY_DEPTH + 1)).code(), "limit_exceeded");
    let huge = vec![
        item("a", None, Some(f64::MAX)),
        item("b", None, Some(f64::MAX)),
    ];
    assert_eq!(code(huge).code(), "overflow");
}

#[test]
fn hrc002_to_hrc004_values_sums_and_differences() {
    let data = Hierarchy::new(vec![
        item("more", None, Some(10.0)),
        item("m1", Some("more"), Some(4.0)),
        item("less", None, Some(1.0)),
        item("l1", Some("less"), Some(4.0)),
        item("bad", None, Some(-3.0)),
        item("x1", Some("bad"), Some(2.0)),
        item("neg", None, Some(-5.0)),
        item("nan", None, Some(f64::NAN)),
        item("none", None, None),
        item("zero", None, Some(0.0)),
        item("sum", None, Some(0.3)),
        item("s1", Some("sum"), Some(0.1)),
        item("s2", Some("sum"), Some(0.2)),
    ])
    .unwrap();
    let node = |id: &str| &data.nodes()[data.find(&Id::new(id)).unwrap()];
    assert_eq!((node("more").total, node("more").rest()), (10.0, 6.0));
    assert_eq!(
        (node("less").total, node("less").difference),
        (4.0, Some(-3.0))
    );
    assert_eq!(
        (node("bad").total, node("bad").difference),
        (2.0, Some(-5.0))
    );
    assert_eq!(node("neg").amount(), Amount::Negative(-5.0));
    assert_eq!(node("nan").amount(), Amount::NotFinite);
    assert_eq!(node("none").amount(), Amount::Missing);
    assert_eq!(node("zero").amount(), Amount::Value(0.0));
    // What adding in binary loses is no difference.
    assert_eq!(node("sum").difference, None);
    assert_eq!(data.parts(None).len(), 4);
    assert!((data.total(None) - 16.3).abs() < 1e-9);
}

#[test]
fn hrc011_areas_are_proportional_and_nothing_overlaps() {
    let data = sample();
    let tiles = treemap(&data, None, [600.0, 400.0], 8.0, 20.0);
    let total = data.total(None);
    let outer: Vec<_> = tiles.iter().filter(|t| t.level == 0).collect();
    for t in &outer {
        let area = t.rect[2] * t.rect[3];
        assert!((area / (600.0 * 400.0) - t.value / total).abs() < 1e-9);
    }
    for level in [0, 1] {
        let same: Vec<_> = tiles.iter().filter(|t| t.level == level).collect();
        for (i, a) in same.iter().enumerate() {
            let [x, y, w, h] = a.rect;
            assert!(x >= -1e-9 && y >= -1e-9 && x + w <= 600.0 + 1e-9 && y + h <= 400.0 + 1e-9);
            for b in &same[i + 1..] {
                assert!(overlap(a.rect, b.rect) < 1e-6, "{a:?} {b:?}");
            }
        }
    }
    // Within a group the areas are proportional to each other and lie inside it.
    let inner: Vec<_> = tiles
        .iter()
        .filter(|t| t.level == 1 && t.group == 0)
        .collect();
    let per_unit = inner[0].rect[2] * inner[0].rect[3] / inner[0].value;
    for t in &inner {
        assert!((t.rect[2] * t.rect[3] / t.value - per_unit).abs() < 1e-6);
        assert!((overlap(t.rect, outer[0].rect) - t.rect[2] * t.rect[3]).abs() < 1e-6);
    }
    assert_eq!(tiles, treemap(&data, None, [600.0, 400.0], 8.0, 20.0));
}

#[test]
fn hrc013_tiny_parts_become_other_and_none_is_lost() {
    let items = (0..1000).map(|i| item(&i.to_string(), None, Some(if i == 0 { 1e6 } else { 1.0 })));
    let data = Hierarchy::new(items.collect()).unwrap();
    let tiles = treemap(&data, None, [500.0, 300.0], 24.0, 20.0);
    let mut shown = 0;
    let mut merged = 0;
    for t in &tiles {
        match t.part {
            Part::Other { count, .. } => merged += count,
            _ => shown += 1,
        }
        assert!(t.rect[2] * t.rect[3] >= 24.0 * 24.0 - 1e-6, "{t:?}");
    }
    assert_eq!(shown + merged, 1000);
    let sum: f64 = tiles.iter().map(|t| t.value).sum();
    assert!((sum - data.total(None)).abs() < 1e-6);
    let sectors = sunburst(&data, None, &[100.0], 8.0);
    let merged: usize = sectors
        .iter()
        .map(|s| match s.part {
            Part::Other { count, .. } => count,
            _ => 1,
        })
        .sum();
    assert_eq!(merged, 1000);
    for s in &sectors {
        assert!((s.turn[1] - s.turn[0]) * TAU * 100.0 >= 8.0 - 1e-6);
    }
}

#[test]
fn hrc012_angles_are_proportional_and_children_stay_inside() {
    let data = sample();
    let sectors = sunburst(&data, None, &[40.0, 60.0, 80.0, 100.0], 1.0);
    let total = data.total(None);
    for s in sectors.iter().filter(|s| s.ring == 0) {
        assert!((s.turn[1] - s.turn[0] - s.value / total).abs() < 1e-9);
    }
    for (i, a) in sectors.iter().enumerate() {
        for b in &sectors[i + 1..] {
            if a.ring == b.ring {
                assert!(a.turn[1] <= b.turn[0] + 1e-9 || b.turn[1] <= a.turn[0] + 1e-9);
            }
        }
    }
    let b0 = data.find(&Id::new("b0")).unwrap();
    let outer = sectors.iter().find(|s| s.part == Part::Node(b0)).unwrap();
    assert_eq!(outer.ring, 1);
    let inner: Vec<_> = sectors.iter().filter(|s| s.ring == 2).collect();
    assert_eq!(inner.len(), 2);
    assert_eq!(inner[0].turn[0], outer.turn[0]);
    assert_eq!(inner[1].turn[1], outer.turn[1]);
}

fn nodes(names: &[&str]) -> Vec<FlowNode> {
    names.iter().map(|n| FlowNode::new(*n, *n)).collect()
}

#[test]
fn hrc030_refused_flows() {
    let code = |n: Vec<FlowNode>, l| FlowGraph::new(n, l).map(|_| ()).unwrap_err();
    assert_eq!(code(nodes(&["a", "a"]), vec![]).code(), "duplicate_id");
    let lost = vec![FlowLink::new("a", "x", 1.0)];
    assert_eq!(code(nodes(&["a"]), lost).code(), "unknown_id");
    let own = vec![FlowLink::new("a", "a", 1.0)];
    assert_eq!(code(nodes(&["a"]), own).code(), "dependency_cycle");
    let ring = vec![
        FlowLink::new("r", "a", 1.0),
        FlowLink::new("a", "b", 1.0),
        FlowLink::new("b", "a", -1.0),
        FlowLink::new("b", "d", 1.0),
    ];
    let ModelError::DependencyCycle { mut ids } = code(nodes(&["r", "a", "b", "d"]), ring) else {
        panic!("no cycle")
    };
    ids.sort();
    assert_eq!(ids, [Id::new("a"), Id::new("b")]);
    let huge = vec![
        FlowLink::new("a", "b", f64::MAX),
        FlowLink::new("a", "b", f64::MAX),
    ];
    assert_eq!(code(nodes(&["a", "b"]), huge).code(), "overflow");
    let many = (0..=FLOW_NODES).map(|i| FlowNode::new(i.to_string(), ""));
    assert_eq!(code(many.collect(), vec![]).code(), "limit_exceeded");
    let chain: Vec<String> = (0..=FLOW_LAYERS).map(|i| i.to_string()).collect();
    let long = chain
        .windows(2)
        .map(|p| FlowLink::new(p[0].as_str(), p[1].as_str(), 1.0));
    let names: Vec<&str> = chain.iter().map(String::as_str).collect();
    assert_eq!(code(nodes(&names), long.collect()).code(), "limit_exceeded");
}

const SIZES: FlowSizes = FlowSizes {
    node: 12.0,
    gap: 8.0,
    least: 1.0,
};

fn budget() -> FlowGraph {
    let mut links = vec![
        FlowLink::new("in2", "hub", 40.0),
        FlowLink::new("in1", "hub", 60.0),
        FlowLink::new("hub", "out1", 30.0),
        FlowLink::new("hub", "out2", 50.0),
        FlowLink::new("in1", "out1", 10.0),
        FlowLink::new("hub", "out3", 0.001),
        FlowLink::new("hub", "out3", -4.0),
    ];
    links.push(FlowLink {
        value: None,
        ..FlowLink::new("in1", "out3", 0.0)
    });
    FlowGraph::new(
        nodes(&["in1", "in2", "hub", "out1", "out2", "out3", "alone"]),
        links,
    )
    .unwrap()
}

#[test]
fn hrc032_to_hrc035_layers_widths_and_conservation() {
    let graph = budget();
    let node = |id: &str| &graph.nodes()[graph.find(&Id::new(id)).unwrap()];
    assert_eq!((node("hub").layer, node("out1").layer), (1, 2));
    assert_eq!(node("in1").outflow, 70.0);
    assert!((node("hub").difference().unwrap() - 19.999).abs() < 1e-9);
    assert_eq!(node("in1").difference(), None);
    assert!(!node("alone").linked);
    let layout = flow_layout(&graph, [600.0, 300.0], SIZES);
    assert_eq!(layout.ribbons.len(), 6);
    assert_eq!(layout.nodes.len(), 6);
    assert_eq!(layout.widened, 1);
    for r in &layout.ribbons {
        let value = graph.links()[r.link].amount.size();
        assert!((r.width - (value * layout.scale).max(1.0)).abs() < 1e-9);
        assert!(
            r.edge
                .iter()
                .all(|p| p[1] >= -1e-6 && p[1] + r.width <= 300.0 + 1e-6)
        );
    }
    for (i, a) in layout.nodes.iter().enumerate() {
        for b in &layout.nodes[i + 1..] {
            assert!(overlap(a.rect, b.rect) < 1e-6, "{a:?} {b:?}");
        }
    }
    assert_eq!(layout, flow_layout(&graph, [600.0, 300.0], SIZES));
}

#[test]
fn hrc032_crossings_are_reduced() {
    let links = vec![FlowLink::new("a", "y", 1.0), FlowLink::new("b", "x", 1.0)];
    let graph = FlowGraph::new(nodes(&["a", "b", "x", "y"]), links).unwrap();
    assert_eq!(flow_layout(&graph, [200.0, 100.0], SIZES).crossings, 0);
}

#[test]
fn hrc033_a_crowded_flow_still_fits() {
    let names: Vec<String> = (0..FLOW_NODES).map(|i| format!("n{i}")).collect();
    let all: Vec<&str> = names.iter().map(String::as_str).collect();
    let links = (0..FLOW_LINKS).map(|i| {
        let to = 1 + i % (FLOW_NODES - 1);
        FlowLink::new("n0", all[to], 1.0 + i as f64 * 1e100)
    });
    let graph = FlowGraph::new(nodes(&all), links.collect()).unwrap();
    let layout = flow_layout(&graph, [400.0, 200.0], SIZES);
    assert_eq!(layout.ribbons.len(), FLOW_LINKS);
    for n in &layout.nodes {
        assert!(
            n.rect[1] >= 0.0 && n.rect[1] + n.rect[3] <= 200.0 + 1e-6,
            "{n:?}"
        );
    }
}
