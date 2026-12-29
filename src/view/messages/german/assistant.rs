//! The German texts of [`AssistantMessages`].

use crate::view::messages::AssistantMessages;

german_texts! {
    AssistantMessages {
        conversation: "Unterhaltung",
        you: "Sie",
        assistant: "Assistent",
        empty: "Noch keine Nachrichten",
        empty_detail: "Stellen Sie eine Frage, um zu beginnen.",
        question: "Ihre Frage",
        send: "Senden",
        stop: "Anhalten",
        attach: "Datei anhängen",
        files: "Angehängte Dateien",
        remove_file: "{name} entfernen",
        too_long: "Die Frage ist um {count} Zeichen zu lang.",
        refused: "Dieser Text lässt sich hier nicht zeigen. Es wurde nichts geändert.",
        answering: "Antwortet",
        waiting: "Wartet auf die Antwort",
        done: "Antwort vollständig",
        stopped: "Antwort angehalten",
        failed: "Die Antwort ist abgebrochen: {reason}",
        cut: "Der Rest der Antwort wird nicht gezeigt.",
        copy: "Kopieren",
        copied: "Kopiert",
        retry: "Erneut versuchen",
        newest: "Neueste Nachricht",
        steps: "Schritte: {count}",
        steps_failed: "fehlgeschlagen: {count}",
        step_running: "Läuft",
        step_done: "Erledigt",
        step_failed: "Fehlgeschlagen",
        step_rejected: "Abgelehnt",
        step_skipped: "Übersprungen",
        sources: "Quellen: {count}",
        source: "Quelle {number}: {title}",
        open_source: "Quelle öffnen",
        close_source: "Schließen",
        no_passage: "Zu dieser Quelle gibt es hier keine Textstelle.",
    }
}
