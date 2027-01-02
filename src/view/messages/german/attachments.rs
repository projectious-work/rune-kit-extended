//! The German texts of [`AttachmentMessages`].

use crate::view::messages::AttachmentMessages;

german_texts! {
    AttachmentMessages {
        list: "Anhänge",
        open: "{name} öffnen",
        save: "{name} speichern",
        remove: "{name} entfernen",
        retry: "{name} noch einmal versuchen",
        running: "Wird geladen",
        running_share: "Wird geladen, {percent} %",
        failed: "Fehlgeschlagen: {reason}",
    }
}
