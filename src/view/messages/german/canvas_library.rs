//! The German texts of [`CanvasLibraryMessages`].

use crate::view::messages::CanvasLibraryMessages;

impl CanvasLibraryMessages {
    /// The same texts in German.
    pub fn german() -> CanvasLibraryMessages {
        CanvasLibraryMessages {
            title: "Bibliothek".into(),
            search: "Bibliothek durchsuchen".into(),
            found: "Gefunden: {count}".into(),
            add: "Auswahl aufnehmen".into(),
            add_needs: "Erst etwas auf der Zeichenfläche auswählen".into(),
            open: "Bibliotheksdatei öffnen".into(),
            save: "Bibliotheksdatei speichern".into(),
            save_needs: "Die Bibliothek ist leer".into(),
            edit: "Zeichnungen bearbeiten".into(),
            choose: "Wähle eine Zeichnung, um sie umzubenennen oder zu löschen.".into(),
            name: "Name".into(),
            delete: "Löschen".into(),
            undo: "Rückgängig".into(),
            deleted: "Gelöscht: {name}".into(),
            read: "Neue Zeichnungen: {count}".into(),
            foreign: "Diese Datei ist keine lesbare Bibliothek.".into(),
            full: "Die Bibliothek ist voll. Lösche Zeichnungen, um Platz zu schaffen.".into(),
            pictures: "Eine Bibliothek kann keine Bilder enthalten.".into(),
            unnamed: "Zeichnung {number}".into(),
            empty: "Noch keine Zeichnungen".into(),
            empty_detail: "Wähle etwas auf der Zeichenfläche aus.".into(),
            starter: "Startsatz hinzufügen".into(),
            nothing: "Nichts gefunden".into(),
            reset: "Suche leeren".into(),
            more: "Mehr anzeigen ({count})".into(),
            drawings: [
                "Haftnotiz",
                "Dokument",
                "Ordner",
                "Checkliste",
                "Nachricht",
                "Person",
                "Team",
                "Datenbank",
                "Server",
                "Cloud",
                "Browser",
                "Telefon",
                "Laptop",
                "Schloss",
                "Idee",
                "Uhr",
                "Warnung",
                "Flagge",
            ]
            .map(Into::into),
        }
    }
}
