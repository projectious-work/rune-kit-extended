//! The German texts of [`MarkMessages`].

use crate::view::messages::MarkMessages;

german_texts! {
    MarkMessages {
        tools: "Marken",
        pin: "Punkt",
        circle: "Umkreisen",
        underline: "Unterstreichen",
        highlight: "Hervorheben",
        frame: "Rahmen",
        color: "Farbe",
        color_of: "Farbe {number}",
        show: "Marken anzeigen",
        list: "Kommentare",
        remove: "Marke löschen",
        place: "Marke verschieben",
        label: "Beschriftung des Rahmens",
        mark: "{kind} {number}: {about}",
        about: "{number} · {about}",
        place_only: "Stelle ohne Text",
        lost: "Was hier markiert war, gibt es nicht mehr.",
        help_press: "Drücken Sie auf eine Stelle, um sie zu markieren.",
        help_draw: "Ziehen Sie einen Rahmen um das, was Sie markieren möchten.",
        help_words: "Wählen Sie die Wörter aus, die Sie markieren möchten.",
        help_keys: "Die Tasten nach oben und unten wählen einen Teil, nach links und rechts seine Wörter, mit Umschalt kommen weitere dazu. Eingabe markiert, Escape beendet.",
        made: "Marke {number} gesetzt",
        nothing: "Hier gibt es nichts zu markieren.",
        failed: "Nicht erledigt: {reason}",
        dismiss: "Schließen",
        none: "Noch keine Marken",
        none_open: "Keine offenen Marken",
    }
}
