//! `hierarchy-charts@v1`: hierarchies, flow graphs and their layouts (J1, J3, J4).

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{
    Amount, FLOW_LAYERS, FLOW_LINKS, FLOW_NODES, FlowGraph, FlowLayout, FlowLink, FlowNode,
    FlowSizes, HIERARCHY_DEPTH, HIERARCHY_ITEMS, Hierarchy, HierarchyItem, HierarchyNode, Part,
    Ribbon, Sector, Tile, flow_layout, sunburst, treemap,
};

use crate::common::{close, id};

/// An item: identity and title in capitals, parent, value.
pub fn item(name: &str, parent: &str, value: Option<f64>) -> HierarchyItem {
    let mut item = HierarchyItem::new(name, name.to_uppercase());
    if !parent.is_empty() {
        item = item.parent(parent);
    }
    item.value = value;
    item
}

pub fn tree(items: &[(&str, &str, Option<f64>)]) -> Hierarchy {
    Hierarchy::new(items.iter().map(|(n, p, v)| item(n, p, *v)).collect()).unwrap()
}

/// Spending of two regions: north has 30 + 20, south 50 with an own value of 60.
pub fn spending() -> Hierarchy {
    tree(&[
        ("north", "", None),
        ("a", "north", Some(20.0)),
        ("b", "north", Some(30.0)),
        ("south", "", Some(60.0)),
        ("c", "south", Some(50.0)),
        ("none", "south", None),
        ("minus", "south", Some(-5.0)),
        ("broken", "south", Some(f64::NAN)),
        ("zero", "south", Some(0.0)),
    ])
}

fn node<'a>(data: &'a Hierarchy, name: &str) -> &'a HierarchyNode {
    &data.nodes()[data.find(&id(name)).unwrap()]
}

/// `HRC-001`, J1.1: a flat list with parents, which may stand after their children.
#[test]
fn hrc001_a_hierarchy_is_built_from_a_list() {
    let data = tree(&[
        ("a", "top", Some(1.0)),
        ("top", "", None),
        ("b", "a", Some(2.0)),
    ]);
    let (top, a, b) = (node(&data, "top"), node(&data, "a"), node(&data, "b"));
    assert_eq!((top.item.title.as_str(), top.parent), ("TOP", None));
    assert_eq!(a.parent, data.find(&id("top")));
    assert!(top.is_group() && a.is_group() && !b.is_group());
    assert_eq!((a.depth - top.depth, b.depth - top.depth), (1, 2));
    assert_eq!(top.children, [data.find(&id("a")).unwrap()]);
    assert_eq!(data.path(data.find(&id("b"))).len(), 3);
    assert_eq!(data.find(&id("z")), None);
}

/// `HRC-001`, `errors`, J4.1: a repeated identity, an unknown parent, and parents that go round.
#[test]
fn hrc001_wrong_items_are_refused() {
    let error = |items: Vec<HierarchyItem>| Hierarchy::new(items).map(|_| ()).unwrap_err();
    let twice = error(vec![item("a", "", None), item("a", "", None)]);
    assert_eq!(twice, ModelError::DuplicateId { id: id("a") });
    let unknown = error(vec![item("a", "z", None)]);
    assert_eq!(unknown.code(), "unknown_id");
    let round = vec![
        item("a", "b", None),
        item("b", "c", None),
        item("c", "a", None),
    ];
    assert_eq!(error(round).code(), "dependency_cycle");
    assert_eq!(error(vec![item("a", "a", None)]).code(), "dependency_cycle");
}

/// `HRC-001`, `limits`, the quality of capacity, J4.1: 10,000 items and 32 levels, and not one more.
#[test]
fn hrc001_items_and_levels_are_limited() {
    assert_eq!((HIERARCHY_ITEMS, HIERARCHY_DEPTH), (10_000, 32));
    let flat = |count: usize| {
        let all = (0..count).map(|n| item(&n.to_string(), "", Some(1.0)));
        Hierarchy::new(all.collect()).map(|_| ())
    };
    assert_eq!(flat(10_000), Ok(()));
    let limit = ModelError::LimitExceeded {
        limit: "hierarchy.items",
    };
    assert_eq!(flat(10_001), Err(limit));
    let deep = |levels: usize| {
        let of = |n: usize| {
            let parent = if n == 0 {
                String::new()
            } else {
                (n - 1).to_string()
            };
            item(&n.to_string(), &parent, Some(1.0))
        };
        Hierarchy::new((0..levels).map(of).collect()).map(|_| ())
    };
    assert_eq!(deep(32), Ok(()));
    let limit = ModelError::LimitExceeded {
        limit: "hierarchy.depth",
    };
    assert_eq!(deep(33), Err(limit));
}

/// `HRC-002`, J1.3: what a value is; only numbers above zero have a size.
#[test]
fn hrc002_values_are_classified() {
    let data = spending();
    let amount = |name| node(&data, name).amount();
    assert_eq!(amount("c"), Amount::Value(50.0));
    assert_eq!(amount("zero"), Amount::Value(0.0));
    assert_eq!(amount("none"), Amount::Missing);
    assert_eq!(amount("minus"), Amount::Negative(-5.0));
    assert_eq!(amount("broken"), Amount::NotFinite);
    assert_eq!(Amount::of(Some(f64::INFINITY)), Amount::NotFinite);
    let sizes = ["c", "zero", "none", "minus", "broken"].map(|name| amount(name).size());
    assert_eq!(sizes, [50.0, 0.0, 0.0, 0.0, 0.0]);
}

/// `HRC-003`, `HRC-004`: a parent has the sum, or its own value where that is larger, and the difference.
#[test]
fn hrc003_a_parent_has_the_larger_of_sum_and_own_value() {
    let data = spending();
    let (north, south) = (node(&data, "north"), node(&data, "south"));
    assert_eq!(
        (north.total, north.parts, north.difference),
        (50.0, 50.0, None)
    );
    assert_eq!(
        (south.total, south.parts, south.difference),
        (60.0, 50.0, Some(10.0))
    );
    assert_eq!((north.rest(), south.rest()), (0.0, 10.0));
    assert_eq!(data.total(None), 110.0);
    assert_eq!(data.total(data.find(&id("north"))), 50.0);
    let parts = data.parts(data.find(&id("south")));
    let c = Part::Node(data.find(&id("c")).unwrap());
    assert_eq!(parts[0], (c, 50.0));
    let rest = parts.iter().find(|(part, _)| matches!(part, Part::Rest(_)));
    assert_eq!(rest.map(|(_, size)| *size), Some(10.0));
    // An own value below the sum: the sum counts, and nothing is left to assign.
    let data = tree(&[("g", "", Some(40.0)), ("a", "g", Some(50.0))]);
    let group = node(&data, "g");
    assert_eq!((group.total, group.difference), (50.0, Some(-10.0)));
    assert_eq!(group.rest(), 0.0);
}

/// `HRC-004`: a difference counts from more than one part in 10^9.
#[test]
fn hrc004_small_differences_do_not_count() {
    let with = |own| {
        let data = tree(&[
            ("g", "", Some(own)),
            ("a", "g", Some(0.5)),
            ("b", "g", Some(0.5)),
        ]);
        node(&data, "g").difference
    };
    assert_eq!(with(1.0 + 1e-10), None);
    assert_eq!(with(1.0 - 1e-10), None);
    close(with(1.0 + 1e-8).unwrap(), 1e-8, 1e-15);
    close(with(1.0 - 1e-8).unwrap(), -1e-8, 1e-15);
}

/// `HRC-005`: a sum that is not finite.
#[test]
fn hrc005_a_sum_that_is_not_finite_is_an_error() {
    let half = Some(f64::MAX);
    let all = vec![
        item("g", "", None),
        item("a", "g", half),
        item("b", "g", half),
    ];
    assert_eq!(Hierarchy::new(all).map(|_| ()), Err(ModelError::Overflow));
    let all = vec![item("a", "", half), item("b", "", half)];
    assert_eq!(Hierarchy::new(all).map(|_| ()), Err(ModelError::Overflow));
}

fn flat(values: &[f64]) -> Hierarchy {
    let of = |(n, v): (usize, &f64)| item(&format!("i{n}"), "", Some(*v));
    Hierarchy::new(values.iter().enumerate().map(of).collect()).unwrap()
}

fn apart(a: [f64; 4], b: [f64; 4]) -> bool {
    let e = 1e-6;
    a[0] + a[2] <= b[0] + e
        || b[0] + b[2] <= a[0] + e
        || a[1] + a[3] <= b[1] + e
        || b[1] + b[3] <= a[1] + e
}

fn within(a: [f64; 4], b: [f64; 4]) -> bool {
    let e = 1e-6;
    a[0] >= b[0] - e
        && a[1] >= b[1] - e
        && a[0] + a[2] <= b[0] + b[2] + e
        && a[1] + a[3] <= b[1] + b[3] + e
}

/// `HRC-010`: the largest first, ties as given, and the same layout for the same data.
#[test]
fn hrc010_parts_are_ordered_by_size() {
    let data = flat(&[5.0, 20.0, 5.0, 50.0, 20.0]);
    let order = |parts: Vec<(Part, f64)>| -> Vec<usize> {
        let of = |(part, _)| match part {
            Part::Node(n) => n,
            other => panic!("{other:?}"),
        };
        parts.into_iter().map(of).collect()
    };
    assert_eq!(order(data.parts(None)), [3, 1, 4, 0, 2]);
    let make = || treemap(&data, None, [300.0, 200.0], 10.0, 16.0);
    assert_eq!(make(), make());
    let make = || sunburst(&data, None, &[40.0, 80.0, 120.0, 160.0], 10.0);
    assert_eq!(make(), make());
}

/// `HRC-011`, J1.1: areas follow the sizes, tiles do not overlap, and none is long and thin. For these
/// sizes in 600 by 400 the squarified layout has no side more than 3 times the other.
#[test]
fn hrc011_a_treemap_is_squarified() {
    let sizes = [6.0, 6.0, 4.0, 3.0, 2.0, 2.0, 1.0];
    let tiles = treemap(&flat(&sizes), None, [600.0, 400.0], 10.0, 16.0);
    assert_eq!(tiles.len(), 7);
    for (n, tile) in tiles.iter().enumerate() {
        // 240,000 square points for 24 units.
        close(tile.rect[2] * tile.rect[3] / tile.value, 10_000.0, 1.0);
        let long = tile.rect[2].max(tile.rect[3]) / tile.rect[2].min(tile.rect[3]);
        assert!(long <= 3.0 + 1e-9, "{tile:?}");
        assert!(within(tile.rect, [0.0, 0.0, 600.0, 400.0]));
        assert!(
            tiles[n + 1..].iter().all(|o| apart(tile.rect, o.rect)),
            "{tile:?}"
        );
    }
    let mut values: Vec<_> = tiles.iter().map(|t| t.value).collect();
    values.sort_by(|a, b| b.total_cmp(a));
    assert_eq!(values, sizes);
}

/// `HRC-011`, `HRC-004`: the children of the focus and theirs below a band, each inside its parent.
#[test]
fn hrc011_children_lie_inside_their_parent() {
    let data = spending();
    let tiles = treemap(&data, None, [600.0, 400.0], 10.0, 20.0);
    let at = |name| {
        let part = Part::Node(data.find(&id(name)).unwrap());
        let found = tiles.iter().find(|t| t.part == part);
        found.unwrap_or_else(|| panic!("{name} in {tiles:#?}"))
    };
    let (north, south) = (at("north"), at("south"));
    close(
        south.rect[2] * south.rect[3] / (north.rect[2] * north.rect[3]),
        1.2,
        0.01,
    );
    assert!(apart(north.rect, south.rect));
    for (name, parent) in [("a", north), ("b", north), ("c", south)] {
        let tile = at(name);
        assert!(within(tile.rect, parent.rect), "{name}");
        assert!(
            tile.rect[1] >= parent.rect[1] + 20.0 - 1e-6,
            "{name} under the band"
        );
        assert!(tile.level > parent.level);
    }
    let area = |tile: &Tile| tile.rect[2] * tile.rect[3];
    close(area(at("b")) / area(at("a")), 1.5, 0.01);
    let rest = tiles
        .iter()
        .find(|t| matches!(t.part, Part::Rest(_)))
        .expect("not assigned");
    close(area(at("c")) / area(rest), 5.0, 0.05);
    for name in ["none", "minus", "broken", "zero"] {
        let part = Part::Node(data.find(&id(name)).unwrap());
        assert!(tiles.iter().all(|t| t.part != part), "{name} takes no area");
    }
    // With the focus on north only its parts are shown.
    let tiles = treemap(&data, data.find(&id("north")), [600.0, 400.0], 10.0, 20.0);
    close(tiles.iter().map(area).sum::<f64>(), 240_000.0, 1.0);
    assert_eq!(tiles.len(), 2);
}

/// The share of the whole turn that each sector takes.
fn share(sectors: &[Sector], sector: &Sector) -> f64 {
    let end = sectors.iter().map(|s| s.turn[1]).fold(0.0, f64::max);
    (sector.turn[1] - sector.turn[0]) / end
}

/// `HRC-012`: angles follow the sizes inside the angle of the parent, from the top on, a ring for each level.
#[test]
fn hrc012_a_sunburst_gives_angles_by_size() {
    let data = spending();
    let all = sunburst(&data, None, &[40.0, 80.0, 120.0, 160.0], 5.0);
    let at = |name| {
        let part = Part::Node(data.find(&id(name)).unwrap());
        all.iter().find(|s| s.part == part).unwrap()
    };
    let (north, south) = (at("north"), at("south"));
    close(share(&all, south), 60.0 / 110.0, 1e-9);
    close(share(&all, north), 50.0 / 110.0, 1e-9);
    // South is the largest, so it begins at the top; north follows clockwise.
    close(south.turn[0], 0.0, 1e-9);
    close(north.turn[0], south.turn[1], 1e-9);
    assert_eq!(north.ring, south.ring);
    for (name, parent, size) in [("a", north, 20.0), ("b", north, 30.0), ("c", south, 50.0)] {
        let sector = at(name);
        assert_eq!(sector.ring, parent.ring + 1, "{name}");
        close(share(&all, sector), size / 110.0, 1e-9);
        assert!(sector.turn[0] >= parent.turn[0] - 1e-9, "{name}");
        assert!(sector.turn[1] <= parent.turn[1] + 1e-9, "{name}");
    }
}

/// `HRC-012`, `limits.rings`: of eight levels at most four are drawn.
#[test]
fn hrc012_a_sunburst_has_at_most_four_rings() {
    let names = ["a", "b", "c", "d", "e", "f", "g", "h"];
    let items: Vec<_> = (0..8)
        .map(|n| item(names[n], if n == 0 { "" } else { names[n - 1] }, Some(1.0)))
        .collect();
    let data = Hierarchy::new(items).unwrap();
    let all = sunburst(&data, None, &[40.0, 80.0, 120.0, 160.0], 5.0);
    let mut rings: Vec<_> = all.iter().map(|s| s.ring).collect();
    rings.sort_unstable();
    rings.dedup();
    assert!((2..=4).contains(&rings.len()), "{rings:?}");
}

/// The parts that stand for others: how many, and their value.
fn others(tiles: &[Tile]) -> Vec<(usize, f64)> {
    let of = |t: &Tile| match t.part {
        Part::Other { count, .. } => Some((count, t.value)),
        _ => None,
    };
    tiles.iter().filter_map(of).collect()
}

/// `HRC-013`, J1.1. In 100 by 100 a part needs 24 * 24 = 576 square points. Of 740 units that are 42.6:
/// 30, 20 and 10 are merged to 60. Of 700 units it is 40.3: 10 and 10 are not enough, so 80 joins them.
#[test]
fn hrc013_small_parts_are_merged() {
    let of = |values: &[f64]| treemap(&flat(values), None, [100.0, 100.0], 24.0, 16.0);
    let tiles = of(&[500.0, 100.0, 80.0, 30.0, 20.0, 10.0]);
    assert_eq!(others(&tiles), [(3, 60.0)]);
    assert_eq!(tiles.len(), 4);
    let tiles = of(&[500.0, 100.0, 80.0, 10.0, 10.0]);
    assert_eq!(others(&tiles), [(3, 100.0)]);
    assert!(others(&of(&[500.0, 100.0, 80.0])).is_empty());
    let data = flat(&[1000.0, 1.0, 1.0]);
    let all = sunburst(&data, None, &[40.0, 80.0, 120.0, 160.0], 24.0);
    let merged = all
        .iter()
        .any(|s| matches!(s.part, Part::Other { count, .. } if count >= 2));
    assert!(merged, "{all:?}");
}

pub fn graph(nodes: &[&str], links: &[(&str, &str, Option<f64>)]) -> FlowGraph {
    let (nodes, links) = parts(nodes, links);
    FlowGraph::new(nodes, links).unwrap()
}

fn parts(nodes: &[&str], links: &[(&str, &str, Option<f64>)]) -> (Vec<FlowNode>, Vec<FlowLink>) {
    let nodes = nodes.iter().map(|n| FlowNode::new(*n, n.to_uppercase()));
    let links = links.iter().map(|(from, to, value)| {
        let mut link = FlowLink::new(*from, *to, 0.0);
        link.value = *value;
        link
    });
    (nodes.collect(), links.collect())
}

const SIZES: FlowSizes = FlowSizes {
    node: 12.0,
    gap: 8.0,
    least: 1.0,
};

/// `HRC-030`, `errors`, J4.1: what a flow graph refuses.
#[test]
fn hrc030_wrong_graphs_are_refused() {
    let error = |nodes: &[&str], links: &[_]| {
        let (nodes, links) = parts(nodes, links);
        FlowGraph::new(nodes, links).map(|_| ()).unwrap_err()
    };
    let one = Some(1.0);
    assert_eq!(
        error(&["a", "a"], &[]),
        ModelError::DuplicateId { id: id("a") }
    );
    assert_eq!(error(&["a"], &[("a", "z", one)]).code(), "unknown_id");
    assert_eq!(error(&["a"], &[("z", "a", one)]).code(), "unknown_id");
    let round = [("a", "b", one), ("b", "c", one), ("c", "a", one)];
    assert_eq!(error(&["a", "b", "c"], &round).code(), "dependency_cycle");
    assert_eq!(error(&["a"], &[("a", "a", one)]).code(), "dependency_cycle");
    let large = Some(f64::MAX);
    let links = [("a", "c", large), ("b", "c", large)];
    assert_eq!(error(&["a", "b", "c"], &links), ModelError::Overflow);
}

/// `HRC-030`, `limits`, the quality of capacity: 500 nodes, 2,000 links, 32 layers, and not one more.
#[test]
fn hrc030_nodes_links_and_layers_are_limited() {
    assert_eq!((FLOW_NODES, FLOW_LINKS, FLOW_LAYERS), (500, 2000, 32));
    let node = |n: usize| FlowNode::new(n.to_string(), n.to_string());
    let link = |from: usize, to: usize| FlowLink::new(from.to_string(), to.to_string(), 1.0);
    let of = |nodes: usize, links: usize| {
        let links = (0..links).map(|n| link(n % 250, 250 + n / 250));
        FlowGraph::new((0..nodes).map(node).collect(), links.collect()).map(|_| ())
    };
    assert_eq!(of(500, 2000), Ok(()));
    let limit = |limit| Err(ModelError::LimitExceeded { limit });
    assert_eq!(of(501, 0), limit("flow.nodes"));
    assert_eq!(of(500, 2001), limit("flow.links"));
    let chain = |nodes: usize| {
        let links = (1..nodes).map(|n| link(n - 1, n));
        FlowGraph::new((0..nodes).map(node).collect(), links.collect()).map(|_| ())
    };
    assert_eq!(chain(32), Ok(()));
    assert_eq!(chain(33), limit("flow.layers"));
}

/// `HRC-031`, `HRC-035`, J3.1: values are classified, and only numbers above zero count. 10 enter b, 7 leave.
#[test]
fn hrc031_links_are_classified() {
    let found = graph(
        &["a", "b", "c", "d"],
        &[
            ("a", "b", Some(10.0)),
            ("b", "c", Some(7.0)),
            ("b", "d", None),
            ("a", "d", Some(-1.0)),
            ("c", "d", Some(f64::NAN)),
            ("a", "c", Some(0.0)),
        ],
    );
    let amounts: Vec<_> = found.links().iter().map(|l| l.amount).collect();
    let value = Amount::Value;
    let wanted = [
        value(10.0),
        value(7.0),
        Amount::Missing,
        Amount::Negative(-1.0),
        Amount::NotFinite,
        value(0.0),
    ];
    assert_eq!(amounts, wanted);
    let of = |name| &found.nodes()[found.find(&id(name)).unwrap()];
    assert_eq!(
        (of("b").inflow, of("b").outflow, of("b").size()),
        (10.0, 7.0, 10.0)
    );
    assert_eq!(of("b").difference(), Some(3.0));
    assert_eq!((of("a").difference(), of("c").difference()), (None, None));

    let layout = flow_layout(&found, [400.0, 200.0], SIZES);
    let mut drawn: Vec<_> = layout.ribbons.iter().map(|r| r.link).collect();
    drawn.sort_unstable();
    assert_eq!(drawn, [0, 1]);
}

/// `HRC-035`: a difference counts from more than one part in 10^9.
#[test]
fn hrc035_small_differences_do_not_count() {
    let with = |out| {
        let found = graph(
            &["a", "b", "c"],
            &[("a", "b", Some(1.0)), ("b", "c", Some(out))],
        );
        found.nodes()[1].difference()
    };
    assert_eq!(with(1.0 - 1e-10), None);
    close(with(1.0 - 1e-8).unwrap(), 1e-8, 1e-15);
    close(with(1.0 + 1e-8).unwrap(), -1e-8, 1e-15);
}

/// `HRC-032`: the layer is the longest path; one order avoids the crossing that the given one has.
#[test]
fn hrc032_layers_and_order() {
    let one = Some(5.0);
    let found = graph(
        &["a", "b", "c", "d"],
        &[
            ("a", "b", one),
            ("b", "c", one),
            ("a", "c", one),
            ("c", "d", one),
            ("a", "d", None),
        ],
    );
    let layers: Vec<_> = found.nodes().iter().map(|n| n.layer).collect();
    assert_eq!(layers, [0, 1, 2, 3]);
    // As given, a to d and b to c cross once.
    let crossed = graph(&["a", "b", "c", "d"], &[("a", "d", one), ("b", "c", one)]);
    let make = || flow_layout(&crossed, [400.0, 200.0], SIZES);
    assert_eq!(make(), make());
    assert_eq!(make().crossings, 0);
    // A given order without a crossing stays without one.
    let calm = graph(
        &["a", "b", "c", "d", "e", "f"],
        &[
            ("a", "d", one),
            ("a", "e", one),
            ("b", "e", one),
            ("b", "f", one),
            ("c", "f", one),
        ],
    );
    assert_eq!(flow_layout(&calm, [400.0, 200.0], SIZES).crossings, 0);
}

fn rect(layout: &FlowLayout, node: usize) -> [f64; 4] {
    layout.nodes.iter().find(|n| n.node == node).unwrap().rect
}

fn ribbon(layout: &FlowLayout, link: usize) -> &Ribbon {
    layout.ribbons.iter().find(|r| r.link == link).unwrap()
}

/// `HRC-033`, J3.1: one scale for links and nodes; a node is as high as the larger sum; no overlap.
#[test]
fn hrc033_widths_follow_the_values() {
    let found = graph(
        &["in", "b", "c", "d"],
        &[
            ("in", "b", Some(40.0)),
            ("in", "c", Some(20.0)),
            ("b", "d", Some(25.0)),
        ],
    );
    let layout = flow_layout(&found, [400.0, 200.0], SIZES);
    assert_eq!(layout.widened, 0);
    assert!(layout.scale > 0.0);
    for (link, value) in [40.0, 20.0, 25.0].into_iter().enumerate() {
        close(ribbon(&layout, link).width, value * layout.scale, 1e-6);
    }
    for (node, size) in [(0, 60.0), (1, 40.0), (2, 20.0), (3, 25.0)] {
        close(rect(&layout, node)[3], size * layout.scale, 1e-6);
        assert!(within(rect(&layout, node), [0.0, 0.0, 400.0, 200.0]));
    }
    assert!(apart(rect(&layout, 1), rect(&layout, 2)));
    close(rect(&layout, 1)[0], rect(&layout, 2)[0], 1e-6);
    assert!(rect(&layout, 0)[0] < rect(&layout, 1)[0] && rect(&layout, 1)[0] < rect(&layout, 3)[0]);
}

/// `HRC-032`: a link over several layers takes room in the layer between: it does not go through the node
/// that stands there.
#[test]
fn hrc032_long_links_take_room_between() {
    let found = graph(
        &["a", "b", "c"],
        &[
            ("a", "b", Some(10.0)),
            ("b", "c", Some(10.0)),
            ("a", "c", Some(10.0)),
        ],
    );
    let layout = flow_layout(&found, [400.0, 200.0], SIZES);
    let (b, long) = (rect(&layout, 1), ribbon(&layout, 2));
    let middle = b[0] + b[2] / 2.0;
    let pair = long
        .edge
        .windows(2)
        .find(|p| p[0][0] <= middle && middle <= p[1][0]);
    if let Some(pair) = pair {
        let part = (middle - pair[0][0]) / (pair[1][0] - pair[0][0]).max(1e-9);
        let y = pair[0][1] + (pair[1][1] - pair[0][1]) * part;
        assert!(
            y <= b[1] + 1e-6 || y >= b[1] + b[3] - 1e-6,
            "{y} goes through {b:?}"
        );
    }
}

/// `HRC-034`: a link that would be too thin has the smallest width and is counted; where all does not fit,
/// widths and gaps shrink.
#[test]
fn hrc034_thin_links_are_widened() {
    let found = graph(
        &["a", "b", "c"],
        &[("a", "b", Some(1000.0)), ("a", "c", Some(0.001))],
    );
    let layout = flow_layout(&found, [400.0, 200.0], SIZES);
    assert_eq!(layout.widened, 1);
    close(ribbon(&layout, 1).width, 1.0, 1e-6);
    close(ribbon(&layout, 0).width, 1000.0 * layout.scale, 1e-6);

    let names: Vec<_> = (0..200).map(|n| format!("n{n}")).collect();
    let mut nodes = vec!["a"];
    nodes.extend(names.iter().map(String::as_str));
    let links: Vec<_> = names.iter().map(|n| ("a", n.as_str(), Some(1.0))).collect();
    let layout = flow_layout(&graph(&nodes, &links), [400.0, 100.0], SIZES);
    assert_eq!(layout.nodes.len(), 201);
    for n in 1..=200 {
        let one = rect(&layout, n);
        assert!(within(one, [0.0, 0.0, 400.0, 100.0]), "{one:?}");
        assert!(
            (n + 1..=200).all(|m| apart(one, rect(&layout, m))),
            "{one:?}"
        );
    }
}
