//! The page `network`: the tasks of the Project workbench as a network of their dependencies
//! (`task-network@v1`). What the workbench changes shows here too. The gallery is the host: it
//! says which tasks and links are critical.

use std::collections::BTreeSet;

use rune::{El, col};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plan::{Critical, Plan};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{NetworkEvent, NetworkItem, NetworkState, NetworkView};

use super::patterns::note;
use super::{Gallery, space};

/// The tasks that decide when the design is done, and the links between them.
const CRITICAL_TASKS: [&str; 4] = ["research", "sketches", "approval", "interface"];
const CRITICAL_LINKS: [&str; 3] = ["1", "2", "3"];

/// The state of the page.
pub struct Dependencies {
    state: NetworkState,
    said: String,
}

/// What of the critical tasks and links the plan still has.
fn critical(plan: &Plan) -> Critical {
    let tasks = CRITICAL_TASKS.iter().map(|id| Id::new(*id));
    let links: BTreeSet<&str> = CRITICAL_LINKS.into();
    Critical {
        tasks: tasks.filter(|id| plan.task(id).is_some()).collect(),
        links: plan
            .dependencies()
            .iter()
            .map(|d| d.id())
            .filter(|id| links.contains(id.as_str()))
            .cloned()
            .collect(),
    }
}

impl Dependencies {
    /// The network of this plan; `None` for a plan beyond the limits of the view.
    pub fn new(plan: Plan) -> Option<Dependencies> {
        let marks = critical(&plan);
        let mut state = NetworkState::new("network", plan, Zone::utc()).ok()?;
        state.set_critical(marks).ok()?;
        Some(Dependencies {
            state,
            said: "Critical tasks and links carry ! and heavier lines. Drag to pan; Fit shows all."
                .into(),
        })
    }

    /// Takes the plan as it is now.
    pub fn show(&mut self, plan: &Plan) {
        if self.state.set_plan(plan.clone()).is_ok() {
            let _ = self.state.set_critical(critical(plan));
        }
    }

    fn name(&self, item: &NetworkItem) -> String {
        let plan = self.state.plan();
        let title = |id: &Id| {
            let task = plan.task(id);
            task.map_or_else(|| id.to_string(), |t| t.title().to_owned())
        };
        match item {
            NetworkItem::Task(id) => title(id),
            NetworkItem::Link(id) => {
                let link = plan.dependencies().iter().find(|d| d.id() == id);
                link.map_or_else(String::new, |d| {
                    format!("{} to {}", title(d.from()), title(d.to()))
                })
            }
        }
    }

    fn event(&mut self, event: &NetworkEvent) {
        self.said = match event {
            NetworkEvent::Selected(Some(item)) => format!("Selected: {}", self.name(item)),
            NetworkEvent::Selected(None) => "Nothing selected".into(),
            NetworkEvent::Activated(item) => format!("Went to: {}", self.name(item)),
            NetworkEvent::FilterChanged(true) => "Only the critical tasks are shown".into(),
            NetworkEvent::FilterChanged(false) => "All tasks are shown".into(),
            NetworkEvent::ListChanged(true) => "Shown as a list".into(),
            NetworkEvent::ListChanged(false) => "Shown as a network".into(),
            // Also what a later version adds.
            _ => return,
        };
    }
}

/// The state of the page. The page asks only while the network is there.
fn own(g: &Gallery) -> &NetworkState {
    &g.network.as_ref().unwrap_or_else(|| unreachable!()).state
}

fn own_mut(g: &mut Gallery) -> &mut NetworkState {
    &mut g.network.as_mut().unwrap_or_else(|| unreachable!()).state
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let Some(network) = &state.network else {
        return col();
    };
    let view = NetworkView::new("Task dependencies", own, own_mut)
        .on_event(|g: &mut Gallery, event, _| {
            if let Some(network) = &mut g.network {
                network.event(&event);
            }
        })
        .build(state, k);
    col()
        .gap(space::S)
        .self_stretch()
        .grow(1.0)
        .min_h(0.0)
        .child(note(k, "network/said", &network.said))
        .child(view.grow(1.0).min_h(0.0).self_stretch())
}
