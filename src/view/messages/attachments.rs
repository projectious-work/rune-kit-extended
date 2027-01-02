//! The texts of a list of attachments (`talks`).

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// What an [`AttachmentStrip`](crate::view::patterns::AttachmentStrip) says. `{name}` stands
    /// for the name of the file.
    AttachmentMessages {
        /// Name of the list.
        list: "Attachments",
        /// Opens the file.
        open: "Open {name}",
        /// Saves the file.
        save: "Save {name}",
        /// Takes the file away.
        remove: "Remove {name}",
        /// Tries to bring the file again.
        retry: "Try {name} again",
        /// The file is on its way.
        running: "Loading",
        /// The file is on its way; `{percent}` of it is done.
        running_share: "Loading, {percent}%",
        /// The file could not be brought; `{reason}`.
        failed: "Failed: {reason}",
    }
}
