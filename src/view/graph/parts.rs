//! The nodes and links of a [`Flow`] as Rune's node graph draws them, and their cards.

use crate::view::tokens::Readable;
use rune::{El, col, row, text};
use rune_kit::Kit;
use rune_kit::node_graph::{
    GraphEdge, GraphNode, NodeGraphState, PortEndpoint, PortSide, PortSpec,
};

use crate::model::base::Id;
use crate::model::base::effort;
use crate::model::graph::{Flow, FlowLink, FlowNode, PortRef, PortWay};
use crate::view::tokens::{GraphTokens, Measures, caption, measures};

/// The sizes that a card is made of. They follow the design and the kind of input.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CardSizes {
    width: f32,
    head: f32,
    /// The height of a row with a port on each side. The ports stand apart at half the size too.
    port: f32,
    foot: f32,
}

impl CardSizes {
    pub(super) fn of(layout: &Measures) -> CardSizes {
        CardSizes {
            width: layout.size.touch * 5.0,
            head: layout.size.row * 1.6,
            port: layout.size.row.max(layout.target) + layout.space.related * 2.0,
            foot: layout.space.control,
        }
    }

    /// The size of a card with so many inputs and outputs.
    pub(super) fn card(self, ports: [usize; 2]) -> [f32; 2] {
        let rows = ports[0].max(ports[1]) as f32;
        [self.width, self.head + self.port * rows + self.foot]
    }

    /// The size of the card of a node.
    pub(super) fn node(self, flow: &Flow, node: &FlowNode) -> [f32; 2] {
        let ports = flow.kind_of(node).map_or(&[][..], |kind| kind.ports());
        let count = |way| ports.iter().filter(|port| port.way() == way).count();
        self.card([count(PortWay::In), count(PortWay::Out)])
    }
}

/// The step of the grid that nodes snap to.
pub(super) fn grid(layout: &Measures) -> f32 {
    layout.size.touch / 2.0
}

fn node(flow: &Flow, node: &FlowNode, sizes: CardSizes) -> GraphNode {
    let [w, h] = sizes.node(flow, node);
    let mut rows = [0_u16; 2];
    let kind = flow.kind_of(node);
    let ports = kind
        .map_or(&[][..], |kind| kind.ports())
        .iter()
        .map(|port| {
            let id = port.id().as_str();
            let (row, spec) = match port.way() {
                PortWay::In => (&mut rows[0], PortSpec::input(id, port.name())),
                PortWay::Out => (&mut rows[1], PortSpec::output(id, port.name())),
            };
            let middle = sizes.head + sizes.port * (f32::from(*row) + 0.5);
            *row += 1;
            let spec = spec.offset(middle / h);
            let spec = match port.content() {
                Some(content) => spec.data_type(content),
                None => spec,
            };
            if port.takes_many() {
                spec
            } else {
                spec.max_connections(1)
            }
        });
    let ports: Vec<PortSpec> = ports.collect();
    let kind = kind.map(|kind| kind.name()).filter(|k| *k != node.name());
    GraphNode::new(node.id().as_str(), node.name(), node.at())
        .subtitle(kind.unwrap_or_default())
        .size(w, h)
        .ports(ports)
}

fn end(port: &PortRef) -> PortEndpoint {
    PortEndpoint::new(port.node.as_str(), port.port.as_str())
}

/// The port that an end of Rune's node graph means.
pub(super) fn port_ref(end: &PortEndpoint) -> PortRef {
    PortRef::new(end.node.as_str(), end.port.as_str())
}

fn edge(link: &FlowLink) -> GraphEdge {
    GraphEdge::new(link.id().as_str(), end(link.from()), end(link.to()))
}

/// Lets `graph` show `flow`, and changes only what differs: what is selected and the look stay.
pub(super) fn mirror(graph: &mut NodeGraphState, flow: &Flow, sizes: CardSizes) {
    graph.set_allow_cycles(flow.allows_circles());
    graph.set_allow_self_loops(flow.allows_circles());
    let id = |id: &str| Id::new(id);
    let gone = graph.edges().iter().map(|edge| edge.id.clone());
    let gone = gone.filter(|e| flow.link(&id(e.as_str())).is_none());
    let gone: Vec<_> = gone.collect();
    graph.remove_edges(&gone);
    let gone = graph.nodes().iter().map(|node| node.id.clone());
    let gone = gone.filter(|n| flow.node(&id(n.as_str())).is_none());
    let gone: Vec<_> = gone.collect();
    graph.remove_nodes(&gone);
    for new in flow.nodes().map(|n| node(flow, n, sizes)) {
        if graph.node(&new.id) != Some(&new) {
            graph.add_node(new);
        }
    }
    for new in flow.links().map(edge) {
        let old = graph.edge(&new.id);
        if !old.is_some_and(|old| old.from == new.from && old.to == new.to) {
            graph.add_edge(new);
        }
    }
}

/// The card of a node: its name and kind, and the names of its ports beside them.
pub(super) fn card(node: &GraphNode, selected: bool, kit: &Kit) -> El {
    let layout = measures(kit);
    let sizes = CardSizes::of(&layout);
    let tokens = kit.ext::<GraphTokens>();
    let (width, border) = if selected {
        (layout.shape.line_strong, tokens.highlight)
    } else {
        (layout.shape.line, tokens.node_border)
    };
    let quiet = |words: String| {
        let words = text(effort::name(&words))
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_muted);
        words.truncate().min_w(0.0)
    };
    let name = text(effort::name(&node.title))
        .readable(kit)
        .font(kit.ty.ui_medium)
        .color(tokens.node_text)
        .truncate()
        .min_w(0.0);
    let head = row()
        .h(sizes.head)
        .items_center()
        .gap(layout.space.control)
        .px(layout.space.group)
        .child(name.grow(1.0))
        .children(node.subtitle.clone().map(quiet));
    // The names keep clear of the ports, which stand on the edge.
    let names = |side: PortSide| {
        let ports = node.ports.iter().filter(move |port| port.side == side);
        let ports = ports.map(|port| {
            let name = row().h(sizes.port).items_center().min_w(0.0);
            let name = name.child(quiet(port.label.clone()));
            if side == PortSide::Right {
                name.justify_end()
            } else {
                name
            }
        });
        col()
            .grow(1.0)
            .flex_basis(0.0)
            .min_w(0.0)
            .children(ports.collect::<Vec<_>>())
    };
    col()
        .radius(layout.shape.control)
        .fill(tokens.node_bg)
        .border(width, border)
        .child(head)
        .child(
            row()
                .px(layout.space.group)
                .gap(layout.space.control)
                .child(names(PortSide::Left))
                .child(names(PortSide::Right)),
        )
}

/// The cards of a graph where they stand, without handlers, for the stories.
#[cfg(feature = "stories")]
pub(super) fn story_parts(flow: &Flow, selected: &Id, kit: &Kit) -> El {
    let sizes = CardSizes::of(&measures(kit));
    let cards = flow.nodes().map(|n| {
        let shown = node(flow, n, sizes);
        let [x, y] = shown.position;
        let [w, h] = shown.size;
        card(&shown, n.id() == selected, kit)
            .role("group")
            .label(shown.title.clone())
            .absolute(x, y)
            .size(w, h)
    });
    let far = flow.nodes().map(|n| {
        let ([x, y], [w, h]) = (n.at(), sizes.node(flow, n));
        [x + w, y + h]
    });
    let far = far.fold([0.0_f32; 2], |a, b| [a[0].max(b[0]), a[1].max(b[1])]);
    rune::el()
        .size(far[0], far[1])
        .children(cards.collect::<Vec<_>>())
}
