//! The nodes and links of a graph, their checks and where they are. No Rune item is used here.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::routes::{Routes, routes};
use crate::model::base::{Id, ModelError};

/// The farthest a node may be from the origin.
pub(super) const REACH: f32 = 10_000_000.0;
/// The side of the smallest tile of the index, in points.
const TILE: f32 = 512.0;

/// A node: an identity, a name and the position of its top left corner at the natural size.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphNode {
    pub(super) id: Id,
    pub(super) name: String,
    pub(super) detail: Option<String>,
    pub(super) at: [f32; 2],
    error: bool,
}

impl GraphNode {
    /// A node at `at`.
    pub fn new(id: impl Into<String>, name: impl Into<String>, at: [f32; 2]) -> GraphNode {
        GraphNode {
            id: Id::new(id),
            name: name.into(),
            detail: None,
            at,
            error: false,
        }
    }

    /// A second line, such as a kind or state.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> GraphNode {
        self.detail = Some(detail.into());
        self
    }

    /// Whether something is wrong with it.
    #[must_use]
    pub fn error(mut self, error: bool) -> GraphNode {
        self.error = error;
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its second line.
    pub fn second_line(&self) -> Option<&str> {
        self.detail.as_deref()
    }

    /// Its top left corner.
    pub fn at(&self) -> [f32; 2] {
        self.at
    }

    /// Whether something is wrong with it.
    pub fn has_error(&self) -> bool {
        self.error
    }
}

/// A link from one node to another.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphLink {
    pub(super) id: Id,
    pub(super) from: Id,
    pub(super) to: Id,
    pub(super) label: Option<String>,
    error: bool,
}

impl GraphLink {
    /// A link from the node `from` to the node `to`.
    pub fn new(id: impl Into<String>, from: impl Into<String>, to: impl Into<String>) -> GraphLink {
        GraphLink {
            id: Id::new(id),
            from: Id::new(from),
            to: Id::new(to),
            label: None,
            error: false,
        }
    }

    /// A name on the line.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> GraphLink {
        self.label = Some(label.into());
        self
    }

    /// Whether something is wrong with it.
    #[must_use]
    pub fn error(mut self, error: bool) -> GraphLink {
        self.error = error;
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The node it starts at.
    pub fn from(&self) -> &Id {
        &self.from
    }

    /// The node it ends at.
    pub fn to(&self) -> &Id {
        &self.to
    }

    /// Its name.
    pub fn name(&self) -> Option<&str> {
        self.label.as_deref()
    }

    /// Whether something is wrong with it.
    pub fn has_error(&self) -> bool {
        self.error
    }
}

/// A node or a link, by identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphItem {
    /// A node.
    Node(Id),
    /// A link.
    Link(Id),
}

/// Boxes by the tiles they touch, each on the level whose tiles hold it in at most four.
#[derive(Debug, Default)]
struct Tiles {
    cells: BTreeMap<(u8, i32, i32), Vec<usize>>,
    levels: BTreeSet<u8>,
}

fn tile(value: f32, side: f32) -> i32 {
    // Positions are bounded, so the number of a tile fits.
    (value / side).floor() as i32
}

fn side(level: u8) -> f32 {
    TILE * f32::from(level).exp2()
}

impl Tiles {
    fn insert(&mut self, [x0, y0, x1, y1]: [f32; 4], item: usize) {
        let span = (x1 - x0).max(y1 - y0);
        let level = (0..u8::MAX).find(|&l| side(l) >= span).unwrap_or(0);
        let side = side(level);
        self.levels.insert(level);
        for x in tile(x0, side)..=tile(x1, side) {
            for y in tile(y0, side)..=tile(y1, side) {
                self.cells.entry((level, x, y)).or_default().push(item);
            }
        }
    }

    /// The items whose tiles touch the box, in order.
    fn query(&self, [x0, y0, x1, y1]: [f32; 4]) -> BTreeSet<usize> {
        let mut found = BTreeSet::new();
        for &level in &self.levels {
            let side = side(level);
            let rows = tile(y0, side)..=tile(y1, side);
            let (first, last) = (tile(x0, side), tile(x1, side));
            let mut x = first;
            // From one filled column to the next, so that an empty stretch costs nothing.
            while x <= last
                && let Some((&(_, column, _), _)) = self
                    .cells
                    .range((level, x, i32::MIN)..=(level, last, i32::MAX))
                    .next()
            {
                let from = (level, column, *rows.start());
                let to = (level, column, *rows.end());
                for (_, items) in self.cells.range(from..=to) {
                    found.extend(items.iter().copied());
                }
                x = column + 1;
            }
        }
        found
    }
}

/// The checked nodes and links with what finds them.
#[derive(Debug, Default)]
pub(super) struct Graph {
    pub(super) nodes: Rc<[GraphNode]>,
    pub(super) links: Rc<[GraphLink]>,
    node_at: BTreeMap<Id, usize>,
    link_at: BTreeMap<Id, usize>,
    /// The nodes at both ends of each link.
    pub(super) ends: Vec<[usize; 2]>,
    /// The links that start and that end at each node.
    pub(super) out: Vec<Vec<usize>>,
    pub(super) into: Vec<Vec<usize>>,
    /// The least and greatest positions of the corners of the nodes.
    pub(super) bounds: [f32; 4],
    node_tiles: Tiles,
    link_tiles: Tiles,
    /// The lines of the links for the size of the nodes that they were last asked for.
    lines: RefCell<Option<([f32; 2], Rc<Routes>)>>,
}

fn index<'a>(ids: impl Iterator<Item = &'a Id>) -> Result<BTreeMap<Id, usize>, ModelError> {
    let mut map = BTreeMap::new();
    for (at, id) in ids.enumerate() {
        if map.insert(id.clone(), at).is_some() {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
    }
    Ok(map)
}

fn check(nodes: &[GraphNode]) -> Result<(), ModelError> {
    for (at, node) in nodes.iter().enumerate() {
        if node.at.iter().any(|v| !v.is_finite()) {
            return Err(ModelError::NonFinite { index: at });
        }
        if node.at.iter().any(|v| v.abs() > REACH) {
            return Err(ModelError::InvalidDomain);
        }
    }
    Ok(())
}

impl Graph {
    pub(super) fn new(nodes: Vec<GraphNode>, links: Vec<GraphLink>) -> Result<Graph, ModelError> {
        check(&nodes)?;
        let node_at = index(nodes.iter().map(GraphNode::id))?;
        let link_at = index(links.iter().map(GraphLink::id))?;
        let find = |id: &Id| {
            let at = node_at.get(id).copied();
            at.ok_or_else(|| ModelError::UnknownId { id: id.clone() })
        };
        let mut ends = Vec::with_capacity(links.len());
        let mut out = vec![Vec::new(); nodes.len()];
        let mut into = vec![Vec::new(); nodes.len()];
        for (at, link) in links.iter().enumerate() {
            let (from, to) = (find(&link.from)?, find(&link.to)?);
            out[from].push(at);
            into[to].push(at);
            ends.push([from, to]);
        }
        let mut node_tiles = Tiles::default();
        let first = nodes.first().map_or([0.0; 2], |n| n.at);
        let mut bounds = [first[0], first[1], first[0], first[1]];
        for (at, node) in nodes.iter().enumerate() {
            let [x, y] = node.at;
            bounds = [
                bounds[0].min(x),
                bounds[1].min(y),
                bounds[2].max(x),
                bounds[3].max(y),
            ];
            node_tiles.insert([x, y, x, y], at);
        }
        let mut link_tiles = Tiles::default();
        for (at, &[from, to]) in ends.iter().enumerate() {
            let (a, b) = (nodes[from].at, nodes[to].at);
            let area = [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[0].max(b[0]),
                a[1].max(b[1]),
            ];
            link_tiles.insert(area, at);
        }
        Ok(Graph {
            nodes: nodes.into(),
            links: links.into(),
            node_at,
            link_at,
            ends,
            out,
            into,
            bounds,
            node_tiles,
            link_tiles,
            lines: RefCell::default(),
        })
    }

    /// The lines of the links between nodes of this size, up to `step` apart.
    pub(super) fn lines(&self, node: [f32; 2], step: f32) -> Rc<Routes> {
        let mut kept = self.lines.borrow_mut();
        match &*kept {
            Some((size, lines)) if *size == node => Rc::clone(lines),
            _ => {
                let lines = Rc::new(routes(self, node, step));
                *kept = Some((node, Rc::clone(&lines)));
                lines
            }
        }
    }

    pub(super) fn node(&self, id: &Id) -> Option<usize> {
        self.node_at.get(id).copied()
    }

    pub(super) fn link(&self, id: &Id) -> Option<usize> {
        self.link_at.get(id).copied()
    }

    pub(super) fn holds(&self, item: &GraphItem) -> bool {
        match item {
            GraphItem::Node(id) => self.node(id).is_some(),
            GraphItem::Link(id) => self.link(id).is_some(),
        }
    }

    pub(super) fn node_item(&self, at: usize) -> Option<GraphItem> {
        self.nodes.get(at).map(|n| GraphItem::Node(n.id.clone()))
    }

    fn link_item(&self, at: usize) -> Option<GraphItem> {
        self.links.get(at).map(|l| GraphItem::Link(l.id.clone()))
    }

    /// The nodes whose corner lies in `area`, and how many were looked at to find them.
    pub(super) fn nodes_in(&self, area: [f32; 4]) -> (usize, usize) {
        let found = self.node_tiles.query(area);
        let inside = |&&n: &&usize| {
            let [x, y] = self.nodes[n].at;
            x <= area[2] && x >= area[0] && y <= area[3] && y >= area[1]
        };
        (found.iter().filter(inside).count(), found.len())
    }

    /// The nodes whose corner lies in `area`, and the links whose box of corners touches it; the
    /// caller widens the area by the size of a node.
    pub(super) fn near(&self, area: [f32; 4]) -> (BTreeSet<usize>, BTreeSet<usize>) {
        let touches = |a: [f32; 2], b: [f32; 2]| {
            a[0].min(b[0]) <= area[2]
                && a[0].max(b[0]) >= area[0]
                && a[1].min(b[1]) <= area[3]
                && a[1].max(b[1]) >= area[1]
        };
        // The tiles answer roughly; the positions decide.
        let mut nodes = self.node_tiles.query(area);
        nodes.retain(|&n| touches(self.nodes[n].at, self.nodes[n].at));
        let mut links = self.link_tiles.query(area);
        links.retain(|&l| {
            let [a, b] = self.ends[l].map(|n| self.nodes[n].at);
            touches(a, b)
        });
        (nodes, links)
    }

    /// Where a key leads from `selected`. `anchor` is the node that a selected link was reached
    /// from; the answer gives the new one. `None` where there is nowhere to go.
    pub(super) fn walk(
        &self,
        selected: Option<&GraphItem>,
        anchor: Option<usize>,
        step: Walk,
    ) -> Option<(GraphItem, Option<usize>)> {
        let last = self.nodes.len().checked_sub(1)?;
        let node = |at: usize| Some((self.node_item(at)?, Some(at)));
        match (step, selected) {
            (Walk::Last, _) => node(last),
            (Walk::First, _) | (_, None) => node(0),
            (_, Some(GraphItem::Node(id))) => {
                let here = self.node(id)?;
                let along = |links: &[usize]| Some((self.link_item(*links.first()?)?, Some(here)));
                match step {
                    Walk::Forward => along(&self.out[here]),
                    Walk::Back => along(&self.into[here]),
                    Walk::Next => node(here + 1),
                    _ => node(here.checked_sub(1)?),
                }
            }
            (_, Some(GraphItem::Link(id))) => {
                let here = self.link(id)?;
                let [from, to] = self.ends[here];
                let anchor = anchor.filter(|&a| a == from || a == to).unwrap_or(from);
                match step {
                    Walk::Forward => node(to),
                    Walk::Back => node(from),
                    _ => {
                        let links = if anchor == from {
                            &self.out[anchor]
                        } else {
                            &self.into[anchor]
                        };
                        let at = links.iter().position(|&l| l == here)?;
                        let next = if step == Walk::Next {
                            at + 1
                        } else {
                            at.checked_sub(1)?
                        };
                        Some((self.link_item(*links.get(next)?)?, Some(anchor)))
                    }
                }
            }
        }
    }
}

/// A step of the keyboard through a graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Walk {
    Forward,
    Back,
    Next,
    Previous,
    First,
    Last,
}

#[cfg(test)]
mod tests {
    use crate::model::base::{Id, ModelError};
    use crate::view::graph::data::{Graph, GraphItem, GraphLink, GraphNode, Walk};

    fn node(id: &str, x: f32) -> GraphNode {
        GraphNode::new(id, id, [x, 0.0])
    }

    fn graph() -> Graph {
        let nodes = vec![node("a", 0.0), node("b", 300.0), node("c", 600.0)];
        let links = vec![
            GraphLink::new("ab", "a", "b"),
            GraphLink::new("ac", "a", "c"),
            GraphLink::new("cb", "c", "b"),
        ];
        Graph::new(nodes, links).unwrap()
    }

    #[test]
    fn dgm021_bad_data_is_refused() {
        let id = |s: &str| Id::new(s);
        let two = vec![node("a", 0.0), node("a", 1.0)];
        let error = Graph::new(two, Vec::new()).err();
        assert_eq!(error, Some(ModelError::DuplicateId { id: id("a") }));
        let link = vec![GraphLink::new("l", "a", "z")];
        let error = Graph::new(vec![node("a", 0.0)], link).err();
        assert_eq!(error, Some(ModelError::UnknownId { id: id("z") }));
        for bad in [f32::NAN, f32::INFINITY] {
            let error = Graph::new(vec![node("a", bad)], Vec::new()).err();
            assert_eq!(error, Some(ModelError::NonFinite { index: 0 }));
        }
        let error = Graph::new(vec![node("a", 1.0e9)], Vec::new()).err();
        assert_eq!(error, Some(ModelError::InvalidDomain));
    }

    #[test]
    fn dgm023_keys_walk_along_links() {
        let graph = graph();
        let mut at = None;
        let mut anchor = None;
        let mut seen = Vec::new();
        use Walk::{Back, Forward, Last, Next, Previous};
        for step in [Forward, Forward, Next, Forward, Back, Back, Last, Previous] {
            if let Some((item, from)) = graph.walk(at.as_ref(), anchor, step) {
                (at, anchor) = (Some(item), from);
            }
            seen.push(match &at {
                Some(GraphItem::Node(id) | GraphItem::Link(id)) => id.to_string(),
                None => String::new(),
            });
        }
        // a, link ab, link ac, c, its incoming ac, its source a, last c, before it b.
        assert_eq!(seen, ["a", "ab", "ac", "c", "ac", "a", "c", "b"]);
    }

    #[test]
    fn dgm026_the_search_for_ways_counts_what_it_looks_at() {
        // A link far across the graph touches the tiles of thousands of others.
        let count = 2_500;
        let place = |i: usize| [(i % 100) as f32 * 300.0, (i / 100) as f32 * 100.0];
        let nodes: Vec<_> = (0..count)
            .map(|i| GraphNode::new(format!("n{i}"), "n", place(i)))
            .collect();
        let links = (0..count * 3).map(|i| {
            let (from, to) = (i % count, (i * 7_919 + 1) % count);
            GraphLink::new(format!("l{i}"), format!("n{from}"), format!("n{to}"))
        });
        let graph = Graph::new(nodes, links.collect()).unwrap();
        let area = [0.0, -90.0, 29_700.0, 10.0];
        let (inside, looked) = graph.nodes_in(area);
        assert_eq!(inside, graph.near(area).0.len());
        // Of the 7,500 links none is looked at.
        assert!(inside <= looked && looked <= count, "{inside} of {looked}");
        // Uncounted looks made this take more than half a minute.
        assert_eq!(graph.lines([200.0, 48.0], 12.0).len(), count * 3);
    }

    #[test]
    fn dgm026_only_what_is_near_is_found() {
        let nodes: Vec<_> = (0..10_000)
            .map(|i| node(&format!("n{i}"), (i * 1_000) as f32))
            .collect();
        let links = vec![GraphLink::new("far", "n0", "n9999")];
        let graph = Graph::new(nodes, links).unwrap();
        let (nodes, links) = graph.near([5_000_000.0, -10.0, 5_002_000.0, 10.0]);
        assert!(nodes.contains(&5_001) && nodes.len() < 10, "{nodes:?}");
        assert!(links.contains(&0));
        let (nodes, links) = graph.near([0.0, 50_000.0, 1_000.0, 60_000.0]);
        assert!(nodes.is_empty() && links.is_empty());
    }
}
