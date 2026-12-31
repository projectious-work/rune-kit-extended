//! The German texts of [`CanvasMindMessages`].

use crate::view::messages::CanvasMindMessages;

impl CanvasMindMessages {
    /// The same texts in German.
    pub fn german() -> CanvasMindMessages {
        CanvasMindMessages {
            name: "Mindmap".into(),
            help: "Die Pfeiltasten gehen zu anderen Themen, Tab legt ein Unterthema an, Eingabe ein Thema daneben, F2 schreibt, die Leertaste klappt ein und aus, Alt mit den Pfeiltasten verschiebt ein Thema, Alt und F10 gehen zu den Knöpfen, Escape verlässt die Mindmap.".into(),
            topic: "Thema".into(),
            toolbar: "Werkzeuge der Mindmap".into(),
            add_below: "Unterthema anlegen (Tab)".into(),
            add_beside: "Thema daneben anlegen (Eingabe)".into(),
            fold: "Einklappen (Leertaste)".into(),
            unfold: "Ausklappen (Leertaste)".into(),
            remove: "Thema löschen".into(),
            color: "Farbe des Zweigs".into(),
            no_color: "Automatisch".into(),
            flow_right: "Nach rechts anordnen".into(),
            flow_both: "Auf beiden Seiten anordnen".into(),
            flow_down: "Nach unten anordnen".into(),
            full: "Mehr passt nicht in diese Mindmap.".into(),
        }
    }
}
