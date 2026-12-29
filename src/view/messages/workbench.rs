//! `WorkbenchMessages`: the texts of docking.

use rune_kit::{Kit, KitExt};

/// The texts of [`Docking`](crate::view::workbench::Docking), in English by default. The `Kit`
/// carries them, so a host replaces them once with `Kit::with_ext`.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkbenchMessages {
    /// The button that hides everything of a ribbon but its tabs.
    pub ribbon_collapse: String,
    /// The button that shows it again.
    pub ribbon_expand: String,
    /// The button of a group of a ribbon that has no room; knows `{title}`.
    pub ribbon_group: String,
    /// Shown when no panel is docked.
    pub docking_empty: String,
    /// The name of the tabs of a group.
    pub docking_tabs: String,
    /// The button that closes a panel; knows `{title}`.
    pub docking_close: String,
    /// The button that opens a closed panel; knows `{title}`.
    pub docking_open: String,
    /// The button that opens the menu of a group; knows `{title}`, the panel that shows.
    pub docking_menu: String,
    /// The handle that moves a floating group; knows `{title}`.
    pub docking_move: String,
    /// How the handle is used.
    pub docking_move_hint: String,
    /// The grip that resizes a floating group; knows `{title}`.
    pub docking_resize: String,
    /// How the grip is used.
    pub docking_resize_hint: String,
    /// The part of the menu that divides a group.
    pub docking_split: String,
    /// The part of the menu that docks at an edge.
    pub docking_edge: String,
    /// The left side.
    pub docking_left: String,
    /// The right side.
    pub docking_right: String,
    /// The upper side.
    pub docking_top: String,
    /// The lower side.
    pub docking_bottom: String,
    /// The part of the menu that names other groups.
    pub docking_join: String,
    /// Another group in the menu; knows `{title}`, the panel that it shows.
    pub docking_join_group: String,
    /// The part of the menu for the panel itself.
    pub docking_panel: String,
    /// Lets a panel float.
    pub docking_float: String,
    /// Docks a floating group or one in a window.
    pub docking_dock: String,
    /// Moves a panel to a window of its own.
    pub docking_window: String,
    /// Lets a group fill the area.
    pub docking_maximize: String,
    /// Shows all groups again.
    pub docking_show_all: String,
    /// What is said when a group fills the area; knows `{title}`.
    pub docking_maximized: String,
    /// What is said when all groups show again.
    pub docking_all_shown: String,
    /// What is said when a panel has moved; knows `{title}`.
    pub docking_moved: String,
}

impl Default for WorkbenchMessages {
    fn default() -> WorkbenchMessages {
        WorkbenchMessages {
            ribbon_collapse: "Show only the tabs".into(),
            ribbon_expand: "Show the commands".into(),
            ribbon_group: "Commands: {title}".into(),
            docking_empty: "No panel is docked".into(),
            docking_tabs: "Panels".into(),
            docking_close: "Close {title}".into(),
            docking_open: "Open {title}".into(),
            docking_menu: "Arrange {title}".into(),
            docking_move: "Move {title}".into(),
            docking_move_hint: "Drag, or use the arrow keys".into(),
            docking_resize: "Resize {title}".into(),
            docking_resize_hint: "Drag, or use the arrow keys".into(),
            docking_split: "Split".into(),
            docking_edge: "Dock at an edge".into(),
            docking_left: "Left".into(),
            docking_right: "Right".into(),
            docking_top: "Above".into(),
            docking_bottom: "Below".into(),
            docking_join: "Add to the tabs of".into(),
            docking_join_group: "{title}".into(),
            docking_panel: "Panel".into(),
            docking_float: "Float".into(),
            docking_dock: "Dock".into(),
            docking_window: "Move to a new window".into(),
            docking_maximize: "Maximize".into(),
            docking_show_all: "Show all panels".into(),
            docking_maximized: "{title} fills the area. Escape shows all panels".into(),
            docking_all_shown: "All panels are shown".into(),
            docking_moved: "{title} moved".into(),
        }
    }
}

impl KitExt for WorkbenchMessages {
    fn derive(_: &Kit) -> WorkbenchMessages {
        WorkbenchMessages::default()
    }
}
