//! The German texts of [`CommentMessages`].

use crate::view::messages::CommentMessages;

german_texts! {
    CommentMessages {
        title: "Kommentare",
        filter: "Anzeigen",
        open: "Offen",
        resolved: "Erledigt",
        all: "Alle",
        none_open: "Keine offenen Kommentare",
        none_resolved: "Keine erledigten Kommentare",
        none: "Noch keine Kommentare",
        add: "Kommentieren",
        reply: "Antworten",
        cancel: "Abbrechen",
        edit: "Bearbeiten",
        save: "Speichern",
        delete: "Löschen",
        delete_question: "Diesen Kommentar löschen?",
        delete_all_question: "Das ganze Gespräch löschen?",
        resolve: "Erledigt",
        reopen: "Wieder öffnen",
        edited: "bearbeitet",
        lost: "Der Text zu diesem Kommentar steht nicht mehr im Dokument.",
        too_long: "Dieser Kommentar ist zu lang.",
        failed: "Nicht ausgeführt: {reason}",
        dismiss: "Ausblenden",
        count: "Kommentare: {count}",
        conversation: "Gespräch, begonnen von {name}",
    }
}
