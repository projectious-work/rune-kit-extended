//! The German texts of [`CanvasCreateMessages`] and of the templates.

use crate::model::canvas::TemplateWords;
use crate::view::messages::CanvasCreateMessages;

german_texts! {
    CanvasCreateMessages {
        title: "Einfügen",
        search: "Formen und Vorlagen suchen",
        kinds: "Was eingefügt wird",
        shapes: "Formen",
        objects: "Objekte",
        templates: "Vorlagen",
        group_basic: "Grundformen",
        group_flow: "Flussdiagramm",
        group_arrows: "Pfeile",
        group_remarks: "Sprechblasen und Klammern",
        found: "Gefunden: {count}",
        nothing: "Nichts gefunden",
        reset: "Suche leeren",
        rectangle: "Rechteck",
        diamond: "Raute",
        ellipse: "Ellipse",
        note: "Haftnotiz",
        card: "Karte",
        table: "Tabelle",
        board: "Kanban-Board",
        timeline: "Zeitleiste",
        mind: "Mindmap",
        rectangle_words: "kasten prozess schritt quadrat",
        diamond_words: "entscheidung verzweigung",
        ellipse_words: "kreis verbinder oval",
        triangle: "Dreieck",
        right_triangle: "Rechtwinkliges Dreieck",
        parallelogram: "Eingabe oder Ausgabe",
        trapezoid: "Trapez",
        pentagon: "Fünfeck",
        hexagon: "Sechseck, Vorbereitung",
        octagon: "Achteck",
        star: "Stern",
        cross: "Kreuz",
        cloud: "Wolke",
        cube: "Würfel",
        person: "Person",
        terminator: "Start oder Ende",
        subprocess: "Unterprogramm",
        document: "Dokument",
        documents: "Mehrere Dokumente",
        cylinder: "Datenbank",
        direct_data: "Direktzugriff",
        stored_data: "Gespeicherte Daten",
        internal_storage: "Interner Speicher",
        paper_tape: "Lochstreifen",
        punched_card: "Lochkarte",
        manual_input: "Eingabe von Hand",
        manual_operation: "Arbeit von Hand",
        display: "Anzeige",
        delay: "Warten",
        loop_limit: "Schleifengrenze",
        off_page: "Andere Seite",
        merge: "Zusammenführen",
        junction: "Und-Verknüpfung",
        or: "Oder",
        collate: "Mischen",
        sort: "Sortieren",
        arrow_right: "Pfeil rechts",
        arrow_left: "Pfeil links",
        arrow_up: "Pfeil oben",
        arrow_down: "Pfeil unten",
        arrow_both: "Pfeil beidseitig",
        chevron: "Schritt",
        chevron_start: "Erster Schritt",
        speech_box: "Sprechblase",
        speech_oval: "Runde Sprechblase",
        folded_paper: "Anmerkung",
        brace_left: "Klammer { links",
        brace_right: "Klammer } rechts",
        bracket_left: "Klammer [ links",
        bracket_right: "Klammer ] rechts",
        brainstorming: "Ideen sammeln",
        retrospective: "Retrospektive",
        kanban: "Kanban",
        flowchart: "Flussdiagramm",
        mind_map: "Mindmap",
        story_map: "User Story Map",
        customer_journey: "Kundenreise",
        swot: "SWOT-Analyse",
        business_model: "Geschäftsmodell",
        week_plan: "Wochenplan",
        decision_matrix: "Entscheidungsmatrix",
        org_chart: "Organigramm",
    }
}

/// Gives [`TemplateWords`] its German texts; the compiler counts them.
macro_rules! german_words {
    ($($field:ident: [$($text:literal),+ $(,)?];)+) => {
        impl TemplateWords {
            /// The same texts in German.
            pub fn german() -> TemplateWords {
                TemplateWords {
                    $($field: [$($text),+].map(String::from),)+
                }
            }
        }
    };
}

german_words! {
    brainstorming: [
        "Ideen sammeln", "Wie könnten wir …?", "Eine Idee je Notiz", "Schnell umgesetzt", "Mutig",
        "Zu klären",
    ];
    retrospective: [
        "Retrospektive", "Was gut lief", "Was nicht gut lief", "Was wir gelernt haben",
        "Was wir tun werden", "Ein Gedanke je Notiz",
    ];
    kanban: [
        "Kanban", "Zu tun", "In Arbeit", "In Prüfung", "Fertig", "Erste Aufgabe",
        "Zweite Aufgabe", "Dritte Aufgabe",
    ];
    flowchart: [
        "Flussdiagramm", "Start", "Arbeit erledigen", "Prüfen", "Stimmt es?", "Ja", "Nein",
        "Korrigieren", "Ende",
    ];
    mind_map: [
        "Mindmap", "Hauptthema", "Wer", "Was", "Wann", "Warum", "Punkt",
    ];
    story_map: [
        "User Story Map", "Aktivität", "Schritt", "Story", "Erste Version", "Zweite Version",
        "Später",
    ];
    journey: [
        "Kundenreise", "Entdecken", "Vergleichen", "Kaufen", "Nutzen", "Empfehlen", "Was sie tun",
        "Was sie denken", "Wo wir sie treffen", "Was wir verbessern können",
    ];
    swot: [
        "SWOT-Analyse", "Stärken", "Schwächen", "Chancen", "Risiken",
    ];
    business_model: [
        "Geschäftsmodell", "Partner", "Aktivitäten", "Ressourcen", "Wert für Kunden",
        "Kundenbeziehungen", "Kanäle", "Kundengruppen", "Kosten", "Einnahmen",
    ];
    week: [
        "Wochenplan", "Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag",
        "Sonntag", "Vormittag", "Nachmittag", "Abend",
    ];
    decision: [
        "Entscheidungsmatrix", "Kriterium", "Gewicht", "Option A", "Option B", "Option C",
        "Nutzen", "Kosten", "Zeit", "Risiko", "Summe",
    ];
    org_chart: [
        "Organigramm", "Leitung", "Vertrieb", "Entwicklung", "Betrieb", "Name",
    ];
}
