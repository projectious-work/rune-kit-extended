//! The stories of the diagram and graph views (`diagram-view@v2`).

use rune::{El, col};
use rune_kit::Kit;

use super::Story;
use crate::model::base::Id;
use crate::view::graph::{
    DiagramLimits, DiagramState, GraphItem, GraphLink, GraphNode, GraphState, story_diagram,
    story_graph,
};
use crate::view::tokens::measures;

fn page(kit: &Kit, content: El) -> El {
    col()
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .child(content)
}

fn flowchart(kit: &Kit) -> El {
    let mut state = DiagramState::new("story-diagram");
    // A fixed short text is within every limit.
    let _ = state.set_source(
        "flowchart TD\n  A[Order] --> B{In stock?}\n  B -->|yes| C[Ship]\n  B -->|no| D[Reorder]",
        &DiagramLimits::default(),
    );
    state.set_title("How an order runs");
    page(kit, story_diagram(&state, kit))
}

fn selected(kit: &Kit) -> El {
    let mut state = GraphState::new("story-graph");
    let nodes = vec![
        GraphNode::new("web", "Web shop", [60.0, 0.0]).detail("frontend"),
        GraphNode::new("api", "Order API", [60.0, 130.0]),
        GraphNode::new("mail", "Mail", [60.0, 260.0]).error(true),
    ];
    let links = vec![
        GraphLink::new("w-a", "web", "api").label("HTTPS"),
        GraphLink::new("a-m", "api", "mail").error(true),
    ];
    // Fixed data without a fault is never refused.
    let _ = state.set_data(nodes, links);
    state.select(Some(GraphItem::Node(Id::new("api"))));
    page(kit, story_graph(&state, kit))
}

const fn story(
    id: &'static str,
    component: &'static str,
    variant: &'static str,
    build: fn(&Kit) -> El,
) -> Story {
    Story {
        id,
        component,
        variant,
        states: &[],
        feature: "diagrams",
        fixture: "fixed texts",
        seed: 0,
        controls: &["+", "-", "0", "1", "Arrows", "Enter", "Escape"],
        expected: &[],
        build,
    }
}

pub(super) fn stories() -> Vec<Story> {
    #[cfg_attr(
        not(any(feature = "node-editor", feature = "drawings")),
        expect(unused_mut)
    )]
    let mut all = own();
    #[cfg(feature = "node-editor")]
    all.extend(super::graphs::stories());
    #[cfg(feature = "drawings")]
    all.extend(super::drawings::stories());
    all
}

fn own() -> Vec<Story> {
    vec![
        Story {
            states: &["drawn"],
            expected: &[("figure", "How an order runs"), ("toolbar", "Zoom")],
            ..story(
                "diagram.view.flowchart",
                "DiagramView",
                "flowchart",
                flowchart,
            )
        },
        Story {
            states: &["node selected", "error"],
            expected: &[("button", "Order API"), ("button", "Mail, error")],
            ..story("diagram.graph.selected", "GraphView", "selected", selected)
        },
    ]
}
