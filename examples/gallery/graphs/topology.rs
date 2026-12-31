//! The page `topology`: the systems of a made-up shop. The host decides what a new report says,
//! and the user what there is and what is connected.

use rune::El;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::graph::{
    Connection, EditHistory, Health, System, SystemGroup, Topology, TopologyChange,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{
    GraphEdit, TopologyEvent, TopologySelection, TopologyState, TopologyView,
};

use super::super::{Gallery, export, layout};
use super::{choice, edit, reset, some};

const REPORTS: [&str; 3] = ["All well", "Full disk", "No contact"];

/// Identity, name and the group around it.
const GROUPS: [(&str, &str, &str); 5] = [
    ("edge", "Edge", ""),
    ("eu", "Europe", ""),
    ("apps", "Applications", "eu"),
    ("data", "Data", "eu"),
    ("us", "America", ""),
];
/// Identity, name, what it is and its group.
const SYSTEMS: [(&str, &str, &str, &str); 12] = [
    ("dns", "Names", "2 zones", ""),
    ("proxy", "Entry", "2 instances", "edge"),
    ("images", "Images", "Cache", "edge"),
    ("web", "Website", "12 instances", "apps"),
    ("api", "Orders API", "6 instances", "apps"),
    ("jobs", "Jobs", "4 workers", "apps"),
    ("orders", "Orders", "Database", "data"),
    ("sessions", "Sessions", "Memory store", "data"),
    ("search", "Search", "Index", "data"),
    ("us-web", "Website US", "8 instances", "us"),
    ("us-orders", "Copy of orders", "Database", "us"),
    ("mail", "Mail", "External", ""),
];
const LINKS: [(&str, &str, &str); 12] = [
    ("dns", "proxy", "Names"),
    ("proxy", "web", "HTTPS"),
    ("proxy", "us-web", "HTTPS"),
    ("proxy", "images", "HTTP"),
    ("web", "api", "Calls"),
    ("api", "orders", "SQL"),
    ("web", "sessions", "TCP"),
    ("api", "search", "HTTP"),
    ("jobs", "orders", "SQL"),
    ("jobs", "mail", "SMTP"),
    ("orders", "us-orders", "Copy"),
    ("us-web", "us-orders", "SQL"),
];

/// The state of the page.
pub struct Systems {
    history: EditHistory<Topology>,
    state: TopologyState,
    report: usize,
    said: String,
}

/// What a report says about a system: its state, and what is wrong.
fn health(report: usize, id: &str) -> (Health, Option<&'static str>) {
    match (report, id) {
        (1, "orders") => (Health::Failed, Some("Disk is full")),
        (1, "api") => (Health::Warning, Some("Answers in 2.1 s")),
        (1, "us-orders") => (Health::Warning, Some("9 minutes behind")),
        (2, "us-web" | "us-orders") => (Health::Unknown, Some("No report since 09:14")),
        _ => (Health::Ok, None),
    }
}

fn shop(report: usize) -> Option<Topology> {
    let groups = GROUPS.iter().map(|(id, name, within)| {
        let group = SystemGroup::new(*id, *name);
        if within.is_empty() {
            group
        } else {
            group.within(*within)
        }
    });
    let systems = SYSTEMS.iter().map(|(id, name, what, within)| {
        let (health, wrong) = health(report, id);
        let system = System::new(*id, *name, health).detail(wrong.unwrap_or(what));
        if within.is_empty() {
            system
        } else {
            system.within(*within)
        }
    });
    let links = LINKS.iter().map(|(from, to, name)| {
        let state = match (report, *from, *to) {
            (1, "api", "orders") => Health::Failed,
            (1, "orders", "us-orders") => Health::Warning,
            (2, _, "us-web" | "us-orders") => Health::Unknown,
            _ => Health::Ok,
        };
        Connection::new(format!("{from}-{to}"), *from, *to, state).name(*name)
    });
    Topology::new(groups.collect(), systems.collect(), links.collect()).ok()
}

impl Systems {
    /// The shop on the day when its database failed.
    pub fn new() -> Option<Systems> {
        let shop = shop(1)?;
        let mut state = TopologyState::new("topology");
        state.set_topology(shop.clone());
        // The overview comes first: the group with the failure is open, those beside it are closed.
        for group in ["edge", "apps", "us"] {
            state.set_folded(&Id::new(group), true);
        }
        Some(Systems {
            history: EditHistory::new(shop),
            state,
            report: 1,
            said: "A new report changes the states and leaves what you changed as it is.".into(),
        })
    }

    /// New states for what is still there.
    fn report(&mut self, report: usize) {
        if let Some(shop) = shop(report) {
            self.report = report;
            self.history.revise(|now| now.take_report(&shop));
            self.state.show(&self.history);
        }
    }

    fn reset(&mut self) {
        if let Some(shop) = shop(self.report) {
            self.state.set_topology(shop.clone());
            self.state.select(None);
            self.history = EditHistory::new(shop);
            self.said = "As at the start".into();
        }
    }

    fn edit(&mut self, change: &GraphEdit<TopologyChange>) {
        let said = edit(&mut self.history, change, |change| {
            let links = |count| some(count, "connection", "connections");
            match change {
                TopologyChange::Add {
                    groups,
                    systems,
                    connections,
                } => match (groups.len(), systems.len()) {
                    (0, 0) => format!("Added {}", links(connections.len())),
                    (0, count) => format!("Added {}", some(count, "system", "systems")),
                    (count, _) => format!("Added {}", some(count, "group", "groups")),
                },
                TopologyChange::Remove { parts, connections } if parts.is_empty() => {
                    format!("Deleted {}", links(connections.len()))
                }
                TopologyChange::Remove { parts, .. } => {
                    format!("Deleted {}", some(parts.len(), "part", "parts"))
                }
                TopologyChange::Place { within: None, .. } => "Moved out of the groups".into(),
                TopologyChange::Place { .. } => "Moved into another group".into(),
                TopologyChange::Rename { name, .. } => format!("Renamed to {name}"),
                TopologyChange::Label { .. } => "Renamed the connection".into(),
            }
        });
        if let Some(said) = said {
            self.said = said;
        }
        // What comes back may have been away during a report.
        if let Some(shop) = shop(self.report) {
            self.history.revise(|now| now.take_report(&shop));
        }
        self.state.show(&self.history);
    }

    fn name(&self, selection: &TopologySelection) -> String {
        let topology = self.state.topology();
        let part = |id: &Id| {
            let at = topology.parts().position(id);
            at.map_or("", |at| topology.parts().items()[at].name())
        };
        match selection {
            TopologySelection::Part(id) => part(id).to_owned(),
            TopologySelection::Connection(id) => {
                let link = topology.connections().iter().find(|link| link.id() == id);
                link.map_or_else(String::new, |link| {
                    format!("{} to {}", part(link.from()), part(link.to()))
                })
            }
        }
    }

    fn event(&mut self, event: &TopologyEvent) {
        self.said = match event {
            TopologyEvent::Activated(what) => format!("Went to: {}", self.name(what)),
            TopologyEvent::Folded { id, folded } => {
                let name = self.name(&TopologySelection::Part(id.clone()));
                format!("{}: {name}", if *folded { "Closed" } else { "Opened" })
            }
            TopologyEvent::FoldedAll(true) => "All groups closed".into(),
            TopologyEvent::FoldedAll(false) => "All groups opened".into(),
            TopologyEvent::OnlyProblems(true) => "Only what does not work is shown".into(),
            TopologyEvent::OnlyProblems(false) => "Everything is shown".into(),
            // The view shows what is selected. Also what a later version adds.
            _ => return,
        };
    }
}

fn own(g: &Gallery) -> &TopologyState {
    &g.graphs
        .topology
        .as_ref()
        .unwrap_or_else(|| unreachable!())
        .state
}

fn own_mut(g: &mut Gallery) -> &mut TopologyState {
    &mut g
        .graphs
        .topology
        .as_mut()
        .unwrap_or_else(|| unreachable!())
        .state
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> Option<El> {
    let systems = state.graphs.topology.as_ref()?;
    let report = choice(
        k,
        "topology/report",
        ("Report", 115.0),
        &REPORTS,
        systems.report,
        |g, at| {
            if let Some(systems) = &mut g.graphs.topology {
                systems.report(at);
            }
        },
    );
    let reset = reset(k, "topology/reset", &systems.history, |g| {
        if let Some(systems) = &mut g.graphs.topology {
            systems.reset();
        }
    });
    let said = layout::status(k, "topology/said", &systems.said);
    let view = TopologyView::new("The systems of the shop", own, own_mut)
        .on_event(|g: &mut Gallery, event, _| {
            if let Some(systems) = &mut g.graphs.topology {
                systems.event(&event);
            }
        })
        .on_edit(|g: &mut Gallery, change, _| {
            if let Some(systems) = &mut g.graphs.topology {
                systems.edit(&change);
            }
        })
        .build_in(state, k, &mut state.layers.borrow_mut());
    let view = export::on(state, k, "topology", own, view);
    Some(layout::told(
        k,
        Some(layout::controls(k, [report, reset])),
        said,
        layout::panel(k, view),
        None,
    ))
}
