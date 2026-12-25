//! Hierarchies and flows and their layouts (`hierarchy-charts`): what treemaps, sunbursts and
//! Sankey diagrams show, without Rune.
//!
//! Every value that these report is the one the host gave, or a sum of such values. Layouts are
//! plain functions: the same data and size give the same result.

mod flow;
mod flow_layout;
mod hierarchy;
mod layout;
#[cfg(test)]
mod tests;

pub use flow::{FlowGraph, FlowLink, FlowNode, LinkFacts, NodeFacts};
pub use flow_layout::{FlowLayout, FlowSizes, NodeBox, Ribbon, flow_layout};
pub use hierarchy::{Amount, Hierarchy, HierarchyItem, HierarchyNode, Part};
pub use layout::{Sector, Tile, sunburst, treemap};

/// The most items of a hierarchy, and the most levels below a root.
pub const HIERARCHY_ITEMS: usize = 10_000;
/// The most levels of a hierarchy.
pub const HIERARCHY_DEPTH: usize = 32;
/// The most nodes of a flow.
pub const FLOW_NODES: usize = 500;
/// The most links of a flow.
pub const FLOW_LINKS: usize = 2_000;
/// The most layers of a flow.
pub const FLOW_LAYERS: usize = 32;

/// The part of a sum by which two sums may differ and still be equal: what adding numbers in
/// binary loses.
const TOLERANCE: f64 = 1e-9;

fn differs(a: f64, b: f64) -> bool {
    (a - b).abs() > TOLERANCE * a.abs().max(b.abs())
}
