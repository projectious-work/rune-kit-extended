//! The page `network`: the tasks of the Project workbench as a network of their dependencies
//! (`task-network@v2`). It is the same plan: what changes here shows there too, and the other way
//! round. The library computes which tasks and links are critical.

use rune::{El, col};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plan::{Critical, Plan, SlackRules};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{
    NetworkEvent, NetworkItem, NetworkState, NetworkView, PlanProposal,
};

use super::{Gallery, dates, export, layout, shared_plan};

/// Five working days: a task that can slip no further is marked too. The slack counts 24 hours to
/// a working day.
const NEAR: u32 = 5 * 24 * 60;

/// The state of the page.
pub struct Dependencies {
    state: NetworkState,
    said: String,
}

/// The tasks and links that delay the end first (`critical-path@v1`). None where the
/// plan has no path, which the view then shows without marks.
fn critical(plan: &Plan) -> Critical {
    let rules = SlackRules {
        near_minutes: NEAR,
        ..SlackRules::default()
    };
    plan.critical_path(&Zone::utc(), &rules)
        .map(|path| path.marks(plan, true))
        .unwrap_or_default()
}

impl Dependencies {
    /// The network of this plan; `None` for a plan beyond the limits of the view.
    pub fn new(plan: Plan) -> Option<Dependencies> {
        let marks = critical(&plan);
        let mut state = NetworkState::new("network", plan, Zone::utc()).ok()?;
        state.set_critical(marks).ok()?;
        Some(Dependencies {
            state,
            said: "Drag from one task to another to link them. A warning sign marks what can slip by at most five working days.".into(),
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

/// Answers a change of the plan.
fn proposed(g: &mut Gallery, proposal: &PlanProposal) {
    let change = proposal.change.clone().into();
    let taken = shared_plan::change(g, &change, "Changed in the network");
    if let Some(network) = &mut g.network {
        let number = proposal.number;
        // The view holds the proposal open, so the answer cannot be late.
        let _ = if taken {
            network.state.accept(number)
        } else {
            network.state.reject(number, "The plan does not allow this")
        };
        let said = if taken {
            "Change accepted"
        } else {
            "Change refused"
        };
        network.said = said.into();
    }
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let Some(network) = &state.network else {
        return col();
    };
    let view = NetworkView::new("Task dependencies", own, own_mut)
        .format_date(dates::short)
        .editable(true)
        .structure(true)
        .on_proposal(|g: &mut Gallery, proposal, _| proposed(g, &proposal))
        .on_event(|g: &mut Gallery, event, _| {
            if let Some(network) = &mut g.network {
                network.event(&event);
            }
        })
        .build_in(state, k, &mut state.layers.borrow_mut());
    let said = layout::status(k, "network/said", &network.said);
    let view = export::on(state, k, "network", own, view);
    let view = view.grow(1.0).min_h(0.0).self_stretch();
    let tools = shared_plan::tools(state, k, ["network/undo", "network/reset"]);
    shared_plan::told(k, tools, said, view)
}
