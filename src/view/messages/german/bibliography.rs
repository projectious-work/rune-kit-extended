//! The German texts of [`BibliographyMessages`].

use crate::view::messages::BibliographyMessages;

german_texts! {
    BibliographyMessages {
        title: "Literatur",
        copy: "Liste kopieren",
        copy_bibtex: "BibTeX kopieren",
        copied: "Kopiert",
        places: "Zitiert:",
        places_all: "von {count}",
        place: "Zum Zitat {number} von {count}",
        back: "Zurück zum Text",
        more: "Mehr anzeigen ({count})",
        missing: "Nicht im Literaturverzeichnis: {names}",
        faults: "Fehler in der Datei: {count}",
        faults_more: "und {count} weitere",
        fault: "Zeile {line}: {what}",
        fault_of: "Zeile {line}, {key}: {what}",
        fault_no_key: "Der Eintrag hat keinen Namen und fehlt deshalb.",
        fault_key_twice: "Den Namen gibt es schon; der erste Eintrag zählt.",
        fault_open: "Eine Klammer oder ein Anführungszeichen endet nicht, oder ein Wert ist zu lang; der Eintrag fehlt deshalb.",
        fault_separator: "Vor dem nächsten Feld fehlt ein Komma.",
        fault_field: "Hier steht kein Feld; der Rest des Eintrags fehlt deshalb.",
        fault_unknown_word: "Ein Wort ohne Anführungszeichen steht für keinen Text.",
        fault_field_twice: "Ein Feld gibt es zweimal; das erste zählt.",
        fault_many_fields: "Der Eintrag hat zu viele Felder.",
        fault_many: "Es sind zu viele Fehler; der Rest wurde nicht gelesen.",
    }
}
