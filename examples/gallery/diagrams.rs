//! The page `diagrams`: two Mermaid diagrams, one that cannot be drawn and a graph to move,
//! link, rename, add and delete (`diagram-view@v3`). The gallery is the host.

use rune::{El, col};
use rune_kit_extended::model::graph::EditHistory;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{
    DiagramLimits, DiagramState, DiagramView, GraphChange, GraphData, GraphEdit, GraphEvent,
    GraphItem, GraphLink, GraphNode, GraphState, GraphView,
};

use super::Gallery;
use super::export;
use super::graphs::{edit, reset, some};
use super::patterns::{note, section};

/// The height of a diagram, and of the graph with its list.
const HEIGHT: f32 = 380.0;
const GRAPH_HEIGHT: f32 = 620.0;
/// The distance between the columns and the rows of the graph.
const APART: [f32; 2] = [220.0, 120.0];

const FLOW: &str = "flowchart LR
  order[Order received] --> stock{In stock?}
  stock -- yes --> pack[Pack]
  stock -- no --> supplier[Order from supplier]
  supplier --> pack
  pack --> send[Send]
  send --> invoice[Invoice]
";
const SEQUENCE: &str = "sequenceDiagram
  participant App
  participant Server
  participant Store
  App->>Server: Save the note
  Server->>Store: Write
  Store-->>Server: Written
  Server-->>App: Saved
";
/// A kind of diagram that Rune does not draw.
const UNDRAWN: &str = "kanban
  Todo
    [Write the guide]
  Done
    [Set up the build]
";

/// Name, second line, column and row of each node.
const SERVICES: [(&str, &str, &str, u8, u8); 12] = [
    ("browser", "Browser", "client", 0, 0),
    ("phone", "Phone app", "client", 0, 1),
    ("partner", "Partner", "client", 0, 2),
    ("gateway", "Gateway", "entry", 1, 1),
    ("accounts", "Accounts", "service", 2, 0),
    ("orders", "Orders", "service", 2, 1),
    ("search", "Search", "service", 2, 2),
    ("billing", "Billing", "service", 3, 1),
    ("users", "User data", "store", 3, 0),
    ("index", "Index", "store", 3, 2),
    ("ledger", "Ledger", "store", 4, 1),
    ("mail", "Mail", "service", 4, 0),
];
const LINKS: [(&str, &str); 13] = [
    ("browser", "gateway"),
    ("phone", "gateway"),
    ("partner", "gateway"),
    ("gateway", "accounts"),
    ("gateway", "orders"),
    ("gateway", "search"),
    ("accounts", "users"),
    ("orders", "billing"),
    ("orders", "users"),
    ("search", "index"),
    ("billing", "ledger"),
    ("billing", "mail"),
    ("accounts", "mail"),
];

/// The state of the page.
pub struct Diagrams {
    flow: DiagramState,
    sequence: DiagramState,
    source: DiagramState,
    graph: GraphState,
    services: EditHistory<GraphData>,
    said: String,
}

fn diagram(key: &str, title: &str, source: &str) -> DiagramState {
    let mut state = DiagramState::new(key);
    state.set_title(title);
    // The texts above are far below the limit.
    let _ = state.set_source(source, &DiagramLimits::default());
    state
}

fn services() -> GraphData {
    let nodes = SERVICES.iter().map(|&(id, name, kind, column, row)| {
        let at = [f32::from(column) * APART[0], f32::from(row) * APART[1]];
        GraphNode::new(id, name, at).detail(kind)
    });
    let links = LINKS
        .iter()
        .map(|&(from, to)| GraphLink::new(format!("{from}-{to}"), from, to));
    // The nodes and links above agree with each other.
    GraphData::new(nodes.collect(), links.collect()).unwrap_or_default()
}

impl Diagrams {
    /// The diagrams and the graph as the page opens them.
    pub fn new() -> Diagrams {
        let services = EditHistory::new(services());
        let mut graph = GraphState::new("diagrams/graph");
        graph.show(&services);
        Diagrams {
            flow: diagram("diagrams/flow", "From order to invoice", FLOW),
            sequence: diagram("diagrams/sequence", "Saving a note", SEQUENCE),
            source: diagram("diagrams/source", "A board", UNDRAWN),
            graph,
            services,
            said: "Reported: nothing yet".into(),
        }
    }

    fn name(&self, item: &GraphItem) -> String {
        let node = |id| {
            let found = self.graph.nodes().iter().find(|n| n.id() == id);
            found.map_or_else(String::new, |n| n.name().to_owned())
        };
        match item {
            GraphItem::Node(id) => node(id),
            GraphItem::Link(id) => {
                let link = self.graph.links().iter().find(|l| l.id() == id);
                link.map_or_else(String::new, |l| {
                    format!("{} to {}", node(l.from()), node(l.to()))
                })
            }
        }
    }

    /// Begins again with the services as they come.
    fn start(&mut self) {
        let start = Diagrams::new();
        (self.graph, self.services) = (start.graph, start.services);
        self.said = "Reported: as at the start".into();
    }

    fn edit(&mut self, change: &GraphEdit<GraphChange>) {
        let said = edit(&mut self.services, change, |change| {
            let services = |count| some(count, "service", "services");
            let links = |count| some(count, "link", "links");
            match change {
                GraphChange::Add { nodes, links: new } if nodes.is_empty() => {
                    format!("added {}", links(new.len()))
                }
                GraphChange::Add { nodes, .. } => format!("added {}", services(nodes.len())),
                GraphChange::Remove { nodes, links: old } if nodes.is_empty() => {
                    format!("deleted {}", links(old.len()))
                }
                GraphChange::Remove { nodes, .. } => format!("deleted {}", services(nodes.len())),
                GraphChange::Move(nodes) => format!("moved {}", services(nodes.len())),
                GraphChange::Rename { name, .. } => format!("renamed to {name}"),
                GraphChange::Label { .. } => "named a link".into(),
                // What a later version adds.
                _ => "changed".into(),
            }
        });
        if let Some(said) = said {
            self.said = format!("Reported: {said}");
        }
        self.graph.show(&self.services);
    }

    fn event(&mut self, event: &GraphEvent) {
        self.said = match event {
            GraphEvent::Selected(Some(item)) => format!("Reported: selected {}", self.name(item)),
            // It went with what was deleted, which says more.
            GraphEvent::Selected(None) if self.said.starts_with("Reported: deleted") => return,
            GraphEvent::Selected(None) => "Reported: selection cleared".into(),
            GraphEvent::Activated(item) => format!("Reported: opened {}", self.name(item)),
            // What a later version adds.
            _ => return,
        };
    }
}

fn tall(height: f32, view: El) -> El {
    col().h(height).self_stretch().child(view)
}

fn drawn(
    state: &Gallery,
    k: &Kit,
    label: &str,
    get: fn(&Gallery) -> &DiagramState,
    get_mut: fn(&mut Gallery) -> &mut DiagramState,
) -> El {
    let layers = &state.layers;
    let view = DiagramView::new(label, get, get_mut).build_in(state, k, &mut layers.borrow_mut());
    let key = format!("diagrams/{label}");
    tall(HEIGHT, export::on(state, k, &key, get, view))
}

/// The example `flow`.
pub(super) fn flow(state: &Gallery, k: &Kit) -> El {
    drawn(
        state,
        k,
        "Flowchart",
        |g| &g.diagrams.flow,
        |g| &mut g.diagrams.flow,
    )
}

/// The example `sequence`.
pub(super) fn sequence(state: &Gallery, k: &Kit) -> El {
    drawn(
        state,
        k,
        "Sequence",
        |g| &g.diagrams.sequence,
        |g| &mut g.diagrams.sequence,
    )
}

/// The example `source`.
pub(super) fn source(state: &Gallery, k: &Kit) -> El {
    drawn(
        state,
        k,
        "Diagram as text",
        |g| &g.diagrams.source,
        |g| &mut g.diagrams.source,
    )
}

/// The example `graph`.
pub(super) fn graph(state: &Gallery, k: &Kit) -> El {
    let view = GraphView::new(
        "Services",
        |g: &Gallery| &g.diagrams.graph,
        |g: &mut Gallery| &mut g.diagrams.graph,
    )
    .on_event(|g: &mut Gallery, event, _| g.diagrams.event(&event))
    .on_edit(|g: &mut Gallery, edit, _| g.diagrams.edit(&edit))
    .build_in(state, k, &mut state.layers.borrow_mut());
    let view = export::on(state, k, "diagrams/graph", |g| &g.diagrams.graph, view);
    section(
        k,
        vec![
            tall(GRAPH_HEIGHT, view),
            reset(k, "diagrams/graph/reset", &state.diagrams.services, |g| {
                g.diagrams.start();
            }),
            note(k, "diagrams/graph-said", &state.diagrams.said),
        ],
    )
}
