//! The page `node-editor`: the steps that make a report. The host keeps the history and accepts what
//! the graph allows.

use rune::El;
use rune_kit_extended::model::graph::{
    Flow, FlowChange, FlowHistory, FlowKind, FlowLink, FlowNode, FlowPort, PortRef,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{NodeEditorEvent, NodeEditorState, NodeEditorView};

use super::super::{Gallery, export, layout};

/// The state of the page.
pub struct Report {
    history: FlowHistory,
    state: NodeEditorState,
    said: String,
}

fn kinds() -> Vec<FlowKind> {
    let table = |port: FlowPort| port.carries("Table");
    let text = |port: FlowPort| port.carries("Text");
    let (input, output) = (FlowPort::input, FlowPort::output);
    vec![
        FlowKind::new("file", "File", vec![table(output("rows", "Rows"))]),
        FlowKind::new(
            "filter",
            "Filter",
            vec![
                table(input("in", "Rows")),
                table(output("yes", "Matching")),
                table(output("no", "Others")),
            ],
        ),
        FlowKind::new(
            "join",
            "Join",
            vec![
                table(input("a", "Left")),
                table(input("b", "Right")),
                table(output("out", "Rows")),
            ],
        ),
        FlowKind::new(
            "chart",
            "Chart",
            vec![
                table(input("in", "Rows")),
                text(input("title", "Title")),
                output("image", "Picture").carries("Picture"),
            ],
        ),
        FlowKind::new("text", "Text", vec![text(output("text", "Text"))]),
        FlowKind::new(
            "page",
            "Page",
            // It takes pictures and texts, as many as there are.
            vec![input("parts", "Parts").many(true)],
        ),
    ]
}

fn flow() -> Option<Flow> {
    let mut flow = Flow::new(kinds()).ok()?;
    let nodes = vec![
        FlowNode::new("orders", "file", "Orders", [0.0, 0.0]),
        FlowNode::new("customers", "file", "Customers", [0.0, 154.0]),
        FlowNode::new("open", "filter", "Open orders", [300.0, 0.0]),
        FlowNode::new("join", "join", "Orders by city", [600.0, 88.0]),
        FlowNode::new("title", "text", "Title", [600.0, 242.0]),
        FlowNode::new("chart", "chart", "Bars", [900.0, 110.0]),
        FlowNode::new("page", "page", "Report", [1_200.0, 110.0]),
    ];
    let port = PortRef::new;
    let links = [
        (port("orders", "rows"), port("open", "in")),
        (port("open", "yes"), port("join", "a")),
        (port("customers", "rows"), port("join", "b")),
        (port("join", "out"), port("chart", "in")),
        (port("title", "text"), port("chart", "title")),
    ];
    let links = links.into_iter().zip(1..);
    let links = links.map(|((from, to), n)| FlowLink::new(format!("link-{n}"), from, to));
    let links = links.collect();
    flow.apply(&FlowChange::Add { nodes, links }).ok()?;
    Some(flow)
}

impl Report {
    /// A report whose last step is not linked yet.
    pub fn new() -> Option<Report> {
        let history = FlowHistory::new(flow()?);
        let mut state = NodeEditorState::new("editor");
        state.show(&history);
        Some(Report {
            history,
            state,
            said: "Drag from Picture to Parts, or select Bars and press Link.".into(),
        })
    }

    fn event(&mut self, event: &NodeEditorEvent) {
        self.said = match event {
            NodeEditorEvent::Proposed(change) => match self.history.apply(change) {
                Ok(()) => said(change),
                Err(error) => format!("Refused: {error}"),
            },
            NodeEditorEvent::Undo if self.history.undo() => "Undone".into(),
            NodeEditorEvent::Redo if self.history.redo() => "Done again".into(),
            NodeEditorEvent::Activated(id) => {
                let node = self.history.flow().node(id);
                format!("Went to: {}", node.map_or("", |node| node.name()))
            }
            // Also what a later version adds.
            _ => return,
        };
        self.state.show(&self.history);
    }
}

fn said(change: &FlowChange) -> String {
    let some = |count: usize, what: &str| match count {
        1 => format!("1 {what}"),
        _ => format!("{count} {what}s"),
    };
    match change {
        FlowChange::Add { nodes, links } if nodes.is_empty() => {
            format!("Added {}", some(links.len(), "link"))
        }
        FlowChange::Add { nodes, .. } => format!("Added {}", some(nodes.len(), "node")),
        FlowChange::Remove { nodes, links } if nodes.is_empty() => {
            format!("Deleted {}", some(links.len(), "link"))
        }
        FlowChange::Remove { nodes, .. } => format!("Deleted {}", some(nodes.len(), "node")),
        FlowChange::Move(places) => format!("Moved {}", some(places.len(), "node")),
        FlowChange::Rename { name, .. } => format!("Renamed to {name}"),
        _ => "Changed".into(),
    }
}

fn own(g: &Gallery) -> &NodeEditorState {
    &g.graphs
        .editor
        .as_ref()
        .unwrap_or_else(|| unreachable!())
        .state
}

fn own_mut(g: &mut Gallery) -> &mut NodeEditorState {
    &mut g
        .graphs
        .editor
        .as_mut()
        .unwrap_or_else(|| unreachable!())
        .state
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> Option<El> {
    let report = state.graphs.editor.as_ref()?;
    let view = NodeEditorView::new("How the report is made", own, own_mut)
        .on_event(|g: &mut Gallery, event, _| {
            if let Some(report) = &mut g.graphs.editor {
                report.event(&event);
            }
        })
        .build_in(state, k, &mut state.layers.borrow_mut());
    let view = export::on(state, k, "node-editor", own, view);
    let said = layout::status(k, "editor/said", &report.said);
    Some(layout::told(k, None, said, layout::panel(k, view), None))
}
