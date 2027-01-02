//! The German texts of [`LatexMessages`].

use crate::view::messages::LatexMessages;

german_texts! {
    LatexMessages {
        tools: "Seiten",
        build: "Seiten erstellen",
        building: "Seiten werden erstellt…",
        show: "Auf der Seite zeigen",
        old: "Die Seiten zeigen einen älteren Text.",
        whole: "Keine offenen Klammern oder Umgebungen",
        unchecked: "Dieser Text ist zu lang, um nach offenen Klammern zu suchen",
        open_brace: "Diese Klammer wird nicht geschlossen",
        loose_brace: "Diese Klammer wurde nicht geöffnet",
        open_environment: "„{name}“ wird nicht beendet",
        loose_end: "„{name}“ endet hier, hat aber nicht begonnen",
        other_end: "„{end}“ endet hier, offen ist aber „{open}“",
        open_formula: "Diese Formel endet nicht in ihrem Absatz",
        preview: "An der Schreibmarke",
        drawing_later: "Diese Zeichnung erscheint auf den Seiten, sobald sie erstellt sind.",
        drawing_fault: "Keine Vorschau dieser Zeichnung: {reason}",
        drawing_part: "Hier ist nicht alles zu sehen: {reason}",
        formula_later: "Keine Vorschau dieser Formel: {reason}",
        not_built: "Noch nicht erstellt",
        no_problems: "Keine Probleme",
        problems: "Fehler: {errors}, Warnungen: {warnings}",
        more: "Und {count} weitere",
        error: "Fehler",
        warning: "Warnung",
        layout: "Satz",
        line: "Zeile {line}",
        place: "{file}, Zeile {line}",
        near: "{words} ({near})",
    }
}
