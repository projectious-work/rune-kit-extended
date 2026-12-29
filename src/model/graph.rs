//! Module `model.graph`: where the nodes of a graph stand (`network-layouts`), the shape of a tree
//! diagram (`tree-diagram`), systems with their groups and states (`topology-view`) and the graph
//! that a node editor changes (`node-editor`).
//!
//! Everything here is a plain function over data that can move between threads (`RKA-019`). The same
//! input always gives the same places.

mod arrange;
mod boxes;
mod circle;
mod forces;
mod layers;
mod network;
mod pack;
#[cfg(test)]
mod tests_arrange;
#[cfg(test)]
mod tests_boxes;
#[cfg(test)]
mod tests_tree;
mod topology;
mod tree;

pub use arrange::{
    ArrangeWork, Arranged, Arrangement, Direction, MOST_ARRANGED_LINKS, MOST_ARRANGED_NODES,
    arrange,
};
pub use boxes::{BoxLine, BoxSizes, Boxes};
pub use network::{Network, NetworkNode, NetworkWork};
pub use topology::{
    Connection, Health, MOST_CONNECTIONS, MOST_SYSTEM_GROUPS, MOST_SYSTEMS, System, SystemGroup,
    Topology,
};
pub use tree::{MOST_TREE_ITEMS, Tree, TreeItem, TreePlaces};
