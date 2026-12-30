//! The German texts of [`CanvasSlidesMessages`].

use crate::view::messages::CanvasSlidesMessages;

impl CanvasSlidesMessages {
    /// The same texts in German.
    pub fn german() -> CanvasSlidesMessages {
        CanvasSlidesMessages {
            slides: "Folien".into(),
            no_slides: "Noch keine Folien".into(),
            no_slides_detail: "Jeder Rahmen auf der Zeichenfläche ist eine Folie.".into(),
            unnamed: "Folie {number}".into(),
            left_out: "Ausgelassen".into(),
            has_notes: "Notizen".into(),
            present: "Präsentieren".into(),
            present_here: "Ab hier präsentieren".into(),
            move_up: "Nach oben".into(),
            move_down: "Nach unten".into(),
            leave_out: "Auslassen".into(),
            take_in: "Wieder zeigen".into(),
            notes: "Sprechernotizen".into(),
            no_notes: "Keine Notizen zu dieser Folie.".into(),
            moved: "{name} ist jetzt Folie {number} von {count}".into(),
            presentation: "Präsentation".into(),
            place: "{number} von {count}".into(),
            shows: "Folie {number} von {count}: {name}".into(),
            back: "Vorherige Folie".into(),
            next: "Nächste Folie".into(),
            laser: "Laserpointer".into(),
            full_screen: "Vollbild".into(),
            end: "Präsentation beenden".into(),
            coming: "Als Nächstes".into(),
            last: "Das ist die letzte Folie.".into(),
            overview: "Übersichtskarte".into(),
            overview_keys: "Die Pfeiltasten verschieben den Ausschnitt.".into(),
            contents: "Inhalt".into(),
            nothing: "Die Zeichenfläche ist leer".into(),
            named: "{kind}: {name}".into(),
            between: "{line}, von {from} nach {to}".into(),
            from: "{line}, von {from}".into(),
            to: "{line}, nach {to}".into(),
            pen_lines: "Zeichnung aus {count} Linien".into(),
            kinds: [
                "Rahmen",
                "Rechteck",
                "Raute",
                "Ellipse",
                "Form",
                "Linie",
                "Pfeil",
                "Zeichnung",
                "Text",
                "Bild",
                "Notiz",
                "Karte",
                "Tabelle",
                "Einträge",
                "Mindmap",
                "Ansicht",
            ]
            .map(Into::into),
        }
    }
}
