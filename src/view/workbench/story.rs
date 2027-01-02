//! What the story of the dashboard shows.
//!
//! A story is built from a `Kit` alone, so its layout is made here and the dashboard takes no
//! input: its handlers expect the state in the host, which a story has not.

use crate::view::tokens::Readable;
use rune::{El, col, text};
use rune_kit::Kit;

use super::{Dashboard, DashboardLayout, DashboardState};
use crate::model::base::{Id, ModelError};
use crate::view::tokens::measures;

/// The size of the story.
const VIEW: [f32; 2] = [388.0, 340.0];

const PANELS: [(&str, &str, &str); 4] = [
    ("orders", "Orders", "128 open"),
    ("revenue", "Revenue", "12 % above plan"),
    ("plan", "Plan", "Two tasks late"),
    ("notes", "Notes", ""),
];

fn state() -> Result<DashboardState, ModelError> {
    let [orders, revenue, plan, notes] = PANELS.map(|(id, ..)| Id::new(id));
    let shown = [revenue, plan];
    let mut layout = DashboardLayout::main_and_side(orders.clone(), shown.clone());
    let all = [orders, shown[0].clone(), shown[1].clone(), notes];
    // One panel is closed, so that the way back to it shows.
    layout.closed.push(super::ClosedPanel {
        id: all[3].clone(),
        beside: None,
        side: super::PanelSide::Right,
        share: 0.5,
    });
    DashboardState::new("dashboard", all, layout)
}

/// A dashboard of three panels and a closed one, for the stories.
pub(in crate::view) fn story_dashboard(kit: &Kit) -> El {
    let state = match state() {
        Ok(state) => state,
        Err(error) => return text(error.to_string()),
    };
    let mut dashboard = Dashboard::<DashboardState>::new(
        "Overview",
        |s| s,
        |s| s,
        |panel, kit| {
            let found = PANELS.iter().find(|(id, ..)| *id == panel.as_str());
            let line = found.map_or("", |(.., line)| line);
            col().padding(measures(kit).space.control).child(
                text(line)
                    .readable(kit)
                    .font(kit.ty.ui)
                    .color(kit.c.text_base),
            )
        },
    );
    for (id, title, _) in PANELS {
        dashboard = dashboard.title(Id::new(id), title);
    }
    let dashboard = dashboard.build(&state, kit);
    col().size(VIEW[0], VIEW[1]).child(dashboard.inert())
}
