//! `GraphTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

/// Tokens of the feature `diagrams`.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphTokens {
    /// Node.
    pub node_bg: Color,
    /// Outline of a node.
    pub node_border: Color,
    /// Name of a node.
    pub node_text: Color,
    /// Line between nodes.
    pub edge: Color,
    /// Name of an edge.
    pub edge_label: Color,
    /// Group of nodes.
    pub group_bg: Color,
    /// Selected node or path.
    pub highlight: Color,
    /// Node or edge with an error.
    pub error: Color,
}

impl KitExt for GraphTokens {
    fn derive(kit: &Kit) -> Self {
        let c = &kit.c;
        GraphTokens {
            node_bg: c.layer_01,
            node_border: c.icon_muted,
            node_text: c.text_base,
            edge: c.icon_muted,
            edge_label: c.text_muted,
            group_bg: c.layer_02,
            highlight: c.border_focus,
            error: c.danger.icon,
        }
    }
}
