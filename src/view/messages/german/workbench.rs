//! The German texts of [`WorkbenchMessages`].

use crate::view::messages::WorkbenchMessages;

impl WorkbenchMessages {
    /// The same texts in German.
    pub fn german() -> WorkbenchMessages {
        WorkbenchMessages {
            ribbon_collapse: "Nur die Tabs zeigen".into(),
            ribbon_expand: "Befehle zeigen".into(),
            ribbon_group: "Befehle: {title}".into(),
            docking_empty: "Kein Bereich ist angedockt".into(),
            docking_tabs: "Bereiche".into(),
            docking_close: "{title} schließen".into(),
            docking_open: "{title} öffnen".into(),
            docking_menu: "{title} anordnen".into(),
            docking_move: "{title} verschieben".into(),
            docking_move_hint: "Ziehen oder Pfeiltasten drücken".into(),
            docking_resize: "Größe von {title} ändern".into(),
            docking_resize_hint: "Ziehen oder Pfeiltasten drücken".into(),
            docking_split: "Teilen".into(),
            docking_edge: "Am Rand andocken".into(),
            docking_left: "Links".into(),
            docking_right: "Rechts".into(),
            docking_top: "Oben".into(),
            docking_bottom: "Unten".into(),
            docking_join: "Hinzufügen zu den Tabs von".into(),
            docking_join_group: "{title}".into(),
            docking_panel: "Bereich".into(),
            docking_float: "Lösen".into(),
            docking_dock: "Andocken".into(),
            docking_window: "In ein neues Fenster verschieben".into(),
            docking_maximize: "Maximieren".into(),
            docking_show_all: "Alle Bereiche zeigen".into(),
            docking_maximized: "{title} füllt die Fläche. Escape zeigt alle Bereiche".into(),
            docking_all_shown: "Alle Bereiche werden gezeigt".into(),
            docking_moved: "{title} wurde verschoben".into(),
        }
    }
}
