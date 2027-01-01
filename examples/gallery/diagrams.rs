//! The page `diagrams`: two Mermaid diagrams, one that cannot be drawn and a graph to move,
//! link, rename, add and delete, in the drawing or in its text (`diagram-view@v3`). The gallery is the
//! host.

use rune::{El, col};
use rune_kit_extended::model::base::SourceMistake;
use rune_kit_extended::model::graph::EditHistory;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{
    DiagramLimits, DiagramProblem, DiagramState, DiagramView, GraphChange, GraphData, GraphEdit,
    GraphEvent, GraphItem, GraphState, GraphView,
};

use super::graphs::{edit, reset_when, some};
use super::patterns::{note, section};
use super::wired::{self, NETWORK};
use super::written::{self, COLUMN_ROWS, Kind, Written};
use super::{Gallery, export, layout};

/// The height of a diagram, and of the graph with its list.
const HEIGHT: f32 = 380.0;
const GRAPH_HEIGHT: f32 = 620.0;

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

/// The services of an application: name, title, kind, column and row, and who asks whom.
const SERVICES: &str = r#"browser "Browser" client at 0, 0
phone "Phone app" client at 0, 1
partner "Partner" client at 0, 2
gateway "Gateway" entry at 1, 1
accounts "Accounts" service at 2, 0
orders "Orders" service at 2, 1
search "Search" service at 2, 2
billing "Billing" service at 3, 1
users "User data" store at 3, 0
index "Index" store at 3, 2
ledger "Ledger" store at 4, 1
mail "Mail" service at 4, 0

browser -> gateway
phone -> gateway
partner -> gateway
gateway -> accounts
gateway -> orders
gateway -> search
accounts -> users
orders -> billing
orders -> users
search -> index
billing -> ledger
billing -> mail
accounts -> mail
"#;

/// Texts in Mermaid that Rune draws.
static MERMAID: Kind<String> = Kind {
    label: "Diagram in Mermaid",
    read: |text| {
        let mut tried = DiagramState::new("diagrams/tried");
        let long = tried.set_source(text, &DiagramLimits::default()).is_err();
        if long {
            return Err(SourceMistake::anywhere("This text is too long."));
        }
        match tried.problem() {
            // In a browser the drawing comes later.
            None | Some(DiagramProblem::Unavailable) => Ok(text.to_owned()),
            Some(problem) => Err(problem.mistake(text, &str::to_owned)),
        }
    },
    suggest: |text, caret| DiagramState::suggest(text, caret, &str::to_owned),
    hints: |text| DiagramState::hints(text, &str::to_owned),
};

/// A diagram with its text.
struct Shown {
    text: Written<String>,
    state: DiagramState,
}

impl Shown {
    fn new(key: &str, title: &str, source: &str) -> Shown {
        let mut state = DiagramState::new(key);
        state.set_title(title);
        // The texts above are far below the limit.
        let _ = state.set_source(source, &DiagramLimits::default());
        let text = Written::new(&MERMAID, source);
        let mut shown = Shown { text, state };
        shown.draw();
        shown
    }

    fn draw(&mut self) {
        // A diagram that was never drawn shows its text, which follows then.
        let undrawn = self.state.problem().is_some();
        let read = self.text.read();
        if undrawn && let Some(mistake) = self.text.draft.mistake().cloned() {
            self.text.draft.set_mistake(Some(mistake.still_drawn()));
        }
        let source = read.or_else(|| undrawn.then(|| self.text.text().to_owned()));
        if let Some(source) = source {
            let _ = self.state.set_source(source, &DiagramLimits::default());
        }
    }
}

/// The state of the page.
pub struct Diagrams {
    flow: Shown,
    sequence: Shown,
    source: Shown,
    services: Written<GraphData>,
    /// The graph of the last text without a mistake, with what was done in the drawing since.
    history: EditHistory<GraphData>,
    graph: GraphState,
    said: String,
}

impl Diagrams {
    /// The diagrams and the graph as the page opens them.
    pub fn new() -> Diagrams {
        let mut services = Written::new(&NETWORK, SERVICES);
        let mut graph = GraphState::new("diagrams/graph");
        // The text above is right.
        let history = EditHistory::new(services.read().unwrap_or_default());
        graph.show(&history);
        let mut flow = Shown::new("diagrams/flow", "From order to invoice", FLOW);
        flow.text = flow.text.with_help();
        Diagrams {
            flow,
            sequence: Shown::new("diagrams/sequence", "Saving a note", SEQUENCE),
            source: Shown::new("diagrams/source", "A board", UNDRAWN),
            services,
            history,
            graph,
            said: "Reported: nothing yet".into(),
        }
    }

    /// Takes what was written. The steps of the drawing end with it; the field keeps its own, in
    /// which those of the drawing are too.
    fn connect(&mut self) {
        if let Some(data) = self.services.read() {
            self.history = EditHistory::new(data);
            self.graph.show(&self.history);
        }
    }

    /// Begins again with the services as they come.
    fn start(&mut self) {
        let start = Diagrams::new();
        (self.graph, self.history) = (start.graph, start.history);
        self.services.rewrite(SERVICES);
        self.services.read();
        self.said = "Reported: as at the start".into();
    }

    fn edit(&mut self, change: &GraphEdit<GraphChange>) {
        let before = self.history.now().clone();
        let said = edit(&mut self.history, change, |change| {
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
        self.graph.show(&self.history);
        let text = wired::rewritten(self.services.text(), &before, self.history.now());
        if text != self.services.text() {
            self.services.rewrite(&text);
            // With its mistake gone, the text may say more than was drawn.
            let read = self.services.read();
            if read.is_some_and(|data| !wired::same(&data, self.history.now())) {
                self.connect();
            }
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

/// A diagram with its text beside it.
macro_rules! drawn {
    ($state:ident, $k:ident, $field:ident, $label:literal) => {{
        let view = DiagramView::new(
            $label,
            |g: &Gallery| &g.diagrams.$field.state,
            |g: &mut Gallery| &mut g.diagrams.$field.state,
        );
        let view = view.build_in($state, $k, &mut $state.layers.borrow_mut());
        let key = concat!("diagrams/", $label);
        let view = export::on($state, $k, key, |g| &g.diagrams.$field.state, view);
        let text = written::editor(
            $state,
            $k,
            (
                concat!("diagrams/", stringify!($field), "-text"),
                COLUMN_ROWS,
            ),
            &$state.diagrams.$field.text,
            |g| Some(&mut g.diagrams.$field.text),
            |g| g.diagrams.$field.draw(),
        );
        layout::with_values($k, tall(HEIGHT, view), text)
    }};
}

/// The example `flow`.
pub(super) fn flow(state: &Gallery, k: &Kit) -> El {
    drawn!(state, k, flow, "Flowchart")
}

/// The example `sequence`.
pub(super) fn sequence(state: &Gallery, k: &Kit) -> El {
    drawn!(state, k, sequence, "Sequence")
}

/// The example `source`.
pub(super) fn source(state: &Gallery, k: &Kit) -> El {
    drawn!(state, k, source, "Diagram as text")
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
    let text = written::editor(
        state,
        k,
        ("diagrams/graph-text", (6, 14)),
        &state.diagrams.services,
        |g| Some(&mut g.diagrams.services),
        |g| g.diagrams.connect(),
    );
    section(
        k,
        vec![
            tall(GRAPH_HEIGHT, view),
            reset_when(
                k,
                "diagrams/graph/reset",
                state.diagrams.services.text() != SERVICES,
                |g| g.diagrams.start(),
            ),
            note(k, "diagrams/graph-said", &state.diagrams.said),
            text,
        ],
    )
}
