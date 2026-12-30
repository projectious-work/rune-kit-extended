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
        sprint_board: "Sprint-Board",
        sprint_planning: "Sprint-Planung",
        daily: "Daily",
        start_stop: "Start, Stop, Weiter",
        four_ls: "4L-Retrospektive",
        sailboat: "Segelboot",
        estimate_wall: "Schätzwand",
        risk_board: "Risiko-Board",
        eisenhower: "Eisenhower-Matrix",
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
        "Kanban",
        "Zu tun",
        "In Arbeit",
        "In Prüfung",
        "Fertig",
        "Erste Aufgabe",
        "Zweite Aufgabe",
        "Dritte Aufgabe",
        "Klasse",
        "Dringend",
        "Alles andere",
        "Heute arbeitet jemand daran",
        "Jemand anderes sieht es sich an",
        "Niemand muss mehr etwas tun",
    ];
    flowchart: [
        "Flussdiagramm", "Start", "Arbeit erledigen", "Prüfen", "Stimmt es?", "Ja", "Nein",
        "Korrigieren", "Ende",
    ];
    mind_map: [
        "Mindmap", "Hauptthema", "Wer", "Was", "Wann", "Warum", "Punkt",
    ];
    story_map: [
        "User Story Map",
        "Aktivität",
        "Schritt",
        "Story",
        "Erste Version",
        "Zweite Version",
        "Später",
        "Version",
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
    fields: [
        "Aufgabe",
        "Notizen",
        "Person",
        "Fällig",
        "Schätzung",
        "Schritte",
        "Spalte",
        "Notiz beschreiben und auf einer Spalte ablegen",
    ];
    sprint_board: [
        "Sprint-Board",
        "Sprint-Ziel: Was können Nutzende danach?",
        "Status",
        "Zu tun",
        "In Arbeit",
        "In Prüfung",
        "Fertig",
        "Klar, klein genug und geschätzt",
        "Tests laufen, jemand anderes liest es",
        "Geprüft, getestet und gezeigt",
        "Anmelden mit einem Link",
        "Liste exportieren",
        "Schneller starten",
        "Test schreiben",
        "Umsetzen",
    ];
    sprint_planning: [
        "Sprint-Planung",
        "Sprint-Ziel: Was können Nutzende danach?",
        "Planung",
        "Backlog",
        "Dieser Sprint",
        "Nicht jetzt",
        "Nicht mehr, als wir zuletzt geschafft haben",
        "Anmelden mit einem Link",
        "Liste exportieren",
        "Dunkle Ansicht anbieten",
        "Nutzende nach dem neuen Start fragen",
        "Wer da ist",
        "Tage",
        "Person 1",
        "Person 2",
        "Person 3",
    ];
    daily: [
        "Daily",
        "Wann",
        "Seit gestern",
        "Bis morgen",
        "Im Weg",
        "Person 1",
        "Person 2",
        "Person 3",
        "Eine Zeile genügt",
        "Später besprechen",
    ];
    start_stop: [
        "Start, Stop, Weiter",
        "Anfangen",
        "Aufhören",
        "Weitermachen",
        "Ein Gedanke je Notiz",
    ];
    four_ls: [
        "4L",
        "Gefallen",
        "Gelernt",
        "Gefehlt",
        "Gewünscht",
        "Ein Gedanke je Notiz",
    ];
    sailboat: [
        "Segelboot",
        "Unser Ziel",
        "Wind: Was treibt uns an?",
        "Anker: Was hält uns auf?",
        "Felsen: Was könnte schiefgehen?",
        "Was wir als Nächstes tun",
        "Zu tun",
        "Fertig",
        "Ein Gedanke je Notiz",
    ];
    estimate_wall: [
        "Schätzwand",
        "Größe",
        "Jede Story neben eine legen, die gleich groß ist. Kleine stehen links.",
        "Anmelden mit einem Link",
        "Liste exportieren",
        "Dunkle Ansicht anbieten",
        "Schneller starten",
    ];
    risk_board: [
        "Risiko-Board",
        "Schaden",
        "Gering",
        "Spürbar",
        "Schwer",
        "Wahrscheinlichkeit",
        "Wahrscheinlich",
        "Möglich",
        "Unwahrscheinlich",
        "Ein Lieferant fällt aus",
        "Zwei Personen sind zugleich krank",
        "Der Raum ist belegt",
    ];
    eisenhower: [
        "Eisenhower-Matrix",
        "Dringlichkeit",
        "Dringend",
        "Nicht dringend",
        "Wichtigkeit",
        "Wichtig",
        "Nicht wichtig",
        "Sofort tun",
        "Einen Tag im Kalender dafür festlegen",
        "Weitergeben",
        "Bleiben lassen",
    ];
}
