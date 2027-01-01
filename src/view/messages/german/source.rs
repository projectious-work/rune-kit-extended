//! The German texts of [`SourceMessages`].

use crate::view::messages::SourceMessages;

german_texts! {
    SourceMessages {
        tools: "Bearbeiten: {label}",
        undo: "Rückgängig",
        redo: "Wiederholen",
        reset: "Zurücksetzen",
        copy: "Text kopieren",
        copied: "Kopiert",
        help: "So wird es geschrieben",
        next: "Hier kann stehen",
        nothing: "Hier steht freier Text",
        options: "Vorschläge",
        keys: "Strg+Leertaste oder Alt+Pfeil nach unten zeigt alle Vorschläge an der Schreibmarke, Tab übernimmt den ersten.",
        fine: "Gezeichnet wie geschrieben",
        mistake: "Zeile {line}, Spalte {column}: {words}",
        kept: "Die Zeichnung zeigt den letzten Stand ohne Fehler.",
        refused: "Das wurde nicht übernommen: Eine Zeile hat zu viele Zeichen, die sich nicht schnell zeichnen lassen.",
        shortened: "Dieser Text lässt sich nur lesen, und nur sein Anfang ist zu sehen: Er hat zu viele Zeichen, die sich nicht schnell zeichnen lassen.",
        add_row: "Zeile einfügen",
        remove_row: "Zeile entfernen",
    }
}
