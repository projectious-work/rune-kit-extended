//! `SankeyState`: what the host keeps of one Sankey diagram.

use std::rc::Rc;

use crate::model::base::Id;
use crate::model::chart::{FlowGraph, FlowLayout, FlowSizes, flow_layout};
use crate::view::patterns::columns::Widths;

/// One node or link of a Sankey diagram.
#[derive(Clone, Debug, PartialEq)]
pub enum FlowItem {
    /// A node.
    Node(Id),
    /// A link, by its position as given.
    Link(usize),
}

/// What the user did with a Sankey diagram. The table is in the [`SankeyState`] already when it
/// is reported.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum SankeyEvent {
    /// The user chose a node or a link.
    Activated(FlowItem),
    /// The table took the place of the diagram, or gave it back.
    TableToggled(bool),
}

/// One thing that the keyboard can be at: a drawn node or link, by its place in the layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Spot {
    Node(usize),
    Ribbon(usize),
}

/// The state of one Sankey diagram. The host keeps it and passes it to [`SankeyChart`].
///
/// [`SankeyChart`]: super::SankeyChart
#[derive(Clone, Debug)]
pub struct SankeyState {
    pub(super) key: String,
    pub(in crate::view::charts) title: String,
    graph: FlowGraph,
    table_shown: bool,
    /// How wide the columns of the table are.
    pub(super) widths: Widths,
    pub(super) current: Option<usize>,
    pub(super) pointer: Option<[f32; 2]>,
    pub(super) pressed: Option<Spot>,
    /// The size of the chart and of the box of its plot, as last laid out.
    pub(super) size: [f32; 2],
    pub(super) plot_box: [f32; 2],
    pub(super) area: [f32; 2],
    sizes: Option<FlowSizes>,
    layout: Rc<FlowLayout>,
    /// The nodes of the layout from left to right, each before the links that leave it.
    spots: Vec<Spot>,
}

impl SankeyState {
    /// The state of a diagram under the element key `key`, titled `title`.
    pub fn new(key: impl Into<String>, title: impl Into<String>, graph: FlowGraph) -> SankeyState {
        SankeyState {
            key: key.into(),
            title: title.into(),
            graph,
            table_shown: false,
            widths: Widths::default(),
            current: None,
            pointer: None,
            pressed: None,
            size: [0.0, 0.0],
            plot_box: [0.0, 0.0],
            area: [0.0, 0.0],
            sizes: None,
            layout: Rc::default(),
            spots: Vec::new(),
        }
    }

    /// The graph.
    pub fn graph(&self) -> &FlowGraph {
        &self.graph
    }

    /// Replaces the graph. The current item stays where the new one has it.
    pub fn set_graph(&mut self, graph: FlowGraph) {
        let item = self.current();
        self.graph = graph;
        self.pointer = None;
        self.pressed = None;
        self.lay_out();
        self.current = item.and_then(|item| {
            (0..self.spots.len()).find(|&i| self.item(self.spots[i]).as_ref() == Some(&item))
        });
    }

    /// The current node or link.
    pub fn current(&self) -> Option<FlowItem> {
        self.current_spot().and_then(|s| self.item(s))
    }

    /// Whether the table takes the place of the diagram.
    pub fn shows_table(&self) -> bool {
        self.table_shown
    }

    /// Shows the table or the diagram.
    pub fn set_table(&mut self, on: bool) {
        self.table_shown = on;
        self.pointer = None;
    }

    pub(super) fn item(&self, spot: Spot) -> Option<FlowItem> {
        Some(match spot {
            Spot::Node(i) => {
                let node = self.layout.nodes.get(i)?.node;
                FlowItem::Node(self.graph.nodes()[node].node.id.clone())
            }
            Spot::Ribbon(i) => FlowItem::Link(self.layout.ribbons.get(i)?.link),
        })
    }

    pub(super) fn current_spot(&self) -> Option<Spot> {
        self.current.and_then(|at| self.spots.get(at)).copied()
    }

    pub(super) fn layout(&self) -> &FlowLayout {
        &self.layout
    }

    pub(super) fn resize(&mut self, area: [f32; 2], sizes: FlowSizes) {
        if area == self.area && Some(sizes) == self.sizes {
            return;
        }
        self.area = area;
        self.sizes = Some(sizes);
        self.lay_out();
    }

    /// Computes the places, when data or size change (`HRC-055`).
    fn lay_out(&mut self) {
        let Some(sizes) = self.sizes else {
            return;
        };
        let area = self.area.map(f64::from);
        let layout = flow_layout(&self.graph, area, sizes);
        // The ribbons that leave each node, from the top.
        let mut leaving = vec![Vec::new(); self.graph.nodes().len()];
        for (i, ribbon) in layout.ribbons.iter().enumerate() {
            leaving[self.graph.links()[ribbon.link].from].push(i);
        }
        let top = |i: &usize| layout.ribbons[*i].edge.first().map_or(0.0, |p| p[1]);
        let mut spots = Vec::new();
        for (i, node) in layout.nodes.iter().enumerate() {
            spots.push(Spot::Node(i));
            let links = &mut leaving[node.node];
            links.sort_by(|a, b| top(a).total_cmp(&top(b)));
            spots.extend(links.iter().map(|&r| Spot::Ribbon(r)));
        }
        self.spots = spots;
        self.layout = Rc::new(layout);
        self.current = self.current.filter(|&c| c < self.spots.len());
    }

    /// Where a spot is among those the keyboard goes through.
    pub(super) fn place_of(&self, spot: Spot) -> Option<usize> {
        self.spots.iter().position(|&s| s == spot)
    }

    /// The node, or else the topmost link, under a place.
    pub(super) fn spot_under(&self, at: [f32; 2]) -> Option<Spot> {
        let [x, y] = at.map(f64::from);
        let inside = |r: [f64; 4]| x >= r[0] && x <= r[0] + r[2] && y >= r[1] && y <= r[1] + r[3];
        let node = self.layout.nodes.iter().position(|n| inside(n.rect));
        if let Some(i) = node {
            return Some(Spot::Node(i));
        }
        let ribbon = self.layout.ribbons.iter().rposition(|r| {
            r.edge.windows(2).any(|p| {
                let (a, b) = (p[0], p[1]);
                if x < a[0] || x > b[0] || b[0] <= a[0] {
                    return false;
                }
                let top = a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]);
                y >= top && y <= top + r.width
            })
        });
        ribbon.map(Spot::Ribbon)
    }

    /// Moves along all spots, `by` steps, or to the first or last. Whether there is one.
    pub(super) fn step(&mut self, by: isize) -> bool {
        let Some(last) = self.spots.len().checked_sub(1) else {
            return false;
        };
        self.pointer = None;
        self.current = Some(match self.current {
            Some(at) => at.saturating_add_signed(by).min(last),
            None if by == isize::MAX => last,
            None => 0,
        });
        true
    }

    /// Moves to the node above or below in the same column. From a link it starts at the node
    /// that the link leaves.
    pub(super) fn step_column(&mut self, down: bool) -> bool {
        let node = match self.current_spot() {
            Some(Spot::Node(i)) => i,
            Some(Spot::Ribbon(i)) => {
                let link = self.layout.ribbons[i].link;
                let from = self.graph.links()[link].from;
                let found = self.layout.nodes.iter().position(|n| n.node == from);
                found.unwrap_or(0)
            }
            None => return self.step(1),
        };
        let layer = |i: usize| self.graph.nodes()[self.layout.nodes[i].node].layer;
        // The nodes of a layer follow each other from the top.
        let next = match down {
            true => (node + 1 < self.layout.nodes.len()).then_some(node + 1),
            false => node.checked_sub(1),
        };
        let next = next.filter(|&n| layer(n) == layer(node)).unwrap_or(node);
        self.pointer = None;
        self.current = self.place_of(Spot::Node(next));
        true
    }
}
