//! Module `model.graph`: where the nodes of a graph stand (`network-layouts`), the shape of a tree
//! diagram (`tree-diagram`), systems with their groups and states (`topology-view`), the graph that a
//! node editor changes (`node-editor`), and how a user changes the others (`graph-editing`).
//!
//! Everything here is a plain function over data that can move between threads (`RKA-019`). The same
//! input always gives the same places.

mod arrange;
#[cfg(feature = "topology")]
mod boxes;
mod circle;
#[cfg(feature = "flow-editor")]
mod flow;
mod forces;
mod history;
mod layers;
#[cfg(feature = "network-map")]
mod network;
#[cfg(feature = "network-map")]
mod network_edit;
mod pack;
#[cfg(test)]
mod tests_arrange;
#[cfg(test)]
mod tests_boxes;
#[cfg(test)]
mod tests_edit;
#[cfg(test)]
mod tests_flow;
#[cfg(test)]
mod tests_tree;
#[cfg(feature = "flow-editor")]
mod together;
#[cfg(feature = "topology")]
mod topology;
#[cfg(feature = "topology")]
mod topology_edit;
mod tree;
mod tree_edit;

pub use arrange::{
    ArrangeWork, Arranged, Arrangement, Direction, MOST_ARRANGED_LINKS, MOST_ARRANGED_NODES,
    arrange,
};
#[cfg(feature = "topology")]
pub use boxes::{BoxLine, BoxSizes, Boxes};
#[cfg(feature = "flow-editor")]
pub use flow::{
    Flow, FlowChange, FlowError, FlowHistory, FlowKind, FlowLink, FlowNode, FlowPort,
    MOST_FLOW_KINDS, MOST_FLOW_LINKS, MOST_FLOW_NODES, MOST_FLOW_PORTS, PortRef, PortWay,
};
pub use history::{EditHistory, Editable, MOST_GRAPH_NAME};
// For the graph whose nodes and links belong to its view.
pub(crate) use history::{check_name, free_id, insert, take, unknown};
#[cfg(feature = "network-map")]
pub use network::{Network, NetworkNode, NetworkWork};
#[cfg(feature = "network-map")]
pub use network_edit::{NetworkChange, NetworkPlaces, PlacedLink, PlacedNode};
#[cfg(feature = "topology")]
pub use topology::{
    Connection, Health, MOST_CONNECTIONS, MOST_SYSTEM_GROUPS, MOST_SYSTEMS, System, SystemGroup,
    Topology,
};
#[cfg(feature = "topology")]
pub use topology_edit::TopologyChange;
pub use tree::{MOST_TREE_ITEMS, Tree, TreeItem, TreePlaces};
pub use tree_edit::TreeChange;
