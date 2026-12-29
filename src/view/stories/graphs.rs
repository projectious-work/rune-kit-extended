//! The stories of large networks, tree diagrams, topologies and the node editor.

use super::Story;
use crate::view::graph::samples::{network, parts, topology, tree};

pub(super) fn stories() -> Vec<Story> {
    let story = |id, component, variant, build| Story {
        id,
        component,
        variant,
        states: &[],
        feature: "node-editor",
        fixture: "fixed data",
        seed: 0,
        controls: &["+", "-", "0", "1", "Arrows", "Enter", "Escape"],
        expected: &[],
        build,
    };
    vec![
        Story {
            states: &["node selected"],
            expected: &[("figure", "Core, C")],
            ..story("graph.network.rings", "NetworkMapView", "rings", network)
        },
        Story {
            states: &["entry selected", "entry closed"],
            expected: &[("tree-item", "Ben Ali, Product, open")],
            ..story("graph.tree.down", "TreeDiagramView", "down", tree)
        },
        Story {
            states: &["connection selected", "failed", "warning", "unknown"],
            expected: &[("tree-item", "Orders, Failed")],
            ..story("graph.topology.states", "TopologyView", "states", topology)
        },
        Story {
            states: &["node selected"],
            expected: &[("group", "Open orders")],
            ..story("graph.editor.nodes", "NodeEditorView", "nodes", parts)
        },
    ]
}
