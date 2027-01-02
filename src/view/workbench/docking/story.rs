//! What the story of docking shows. As with the dashboard, it takes no input.

use crate::view::tokens::Readable;
use rune::{El, col, text};
use rune_kit::Kit;

use super::{
    ClosedPlace, ClosedTab, Docking, DockingLayout, DockingNode, DockingState, FloatPlace,
    FloatingGroup, PanelGroup,
};
use crate::model::base::{Id, ModelError};
use crate::view::tokens::text_roles;
use crate::view::workbench::PanelAxis;

/// The size of the story.
const VIEW: [f32; 2] = [660.0, 360.0];

const PANELS: [(&str, &str, &str); 5] = [
    ("files", "Files", "12 files"),
    ("editor", "Editor", "report.md"),
    ("preview", "Preview", ""),
    ("log", "Log", "No errors"),
    ("search", "Search", ""),
];

fn state() -> Result<DockingState, ModelError> {
    let [files, editor, preview, log, search] = PANELS.map(|(id, ..)| Id::new(id));
    let mut layout = DockingLayout::new(Some(DockingNode::split(
        PanelAxis::Horizontal,
        0.3,
        PanelGroup::new(1, files.clone(), []).into(),
        PanelGroup::new(2, editor.clone(), [preview.clone()]).into(),
    )));
    layout.floating.push(FloatingGroup {
        group: PanelGroup::new(3, log.clone(), []),
        place: FloatPlace {
            x: 380.0,
            y: 130.0,
            width: 240.0,
            height: 160.0,
        },
    });
    layout.closed.push(ClosedTab {
        id: search.clone(),
        beside: None,
        place: ClosedPlace::Tab,
    });
    let mut state = DockingState::new("docking", [files, editor, preview, log, search], layout)?;
    state.area = Some(VIEW);
    Ok(state)
}

/// Two docked groups, a floating one and a closed panel, for the stories.
pub(in crate::view) fn story_docking(kit: &Kit) -> El {
    let state = match state() {
        Ok(state) => state,
        Err(error) => return text(error.to_string()),
    };
    let mut docking = Docking::<DockingState>::new(
        "Workspace",
        |s| s,
        |s| s,
        |panel, kit| {
            let found = PANELS.iter().find(|(id, ..)| *id == panel.as_str());
            let roles = text_roles(kit);
            text(found.map_or("", |(.., line)| line))
                .readable(kit)
                .font(roles.style(roles.body))
                .color(kit.c.text_base)
        },
    );
    for (id, title, _) in PANELS {
        docking = docking.title(Id::new(id), title);
    }
    docking.measures = false;
    let docking = docking.build(&state, kit, &mut Vec::new());
    col().size(VIEW[0], VIEW[1]).child(docking.inert())
}
