//! The texts of the editor for source texts and of the table beside a drawing (`edit-beside`).

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// The texts of [`SourceEditor`](crate::view::patterns::SourceEditor) and of the entry table, in
    /// English by default. The `Kit` carries them, so a host replaces them once with `Kit::with_ext`.
    SourceMessages {
        /// The buttons above a text or table; `{label}` is its name.
        tools: "Edit: {label}",
        /// Takes back the last change.
        undo: "Undo",
        /// Makes a change that was taken back again.
        redo: "Redo",
        /// Brings back what stood there at first. It can be undone.
        reset: "Reset",
        /// Copies the whole text.
        copy: "Copy text",
        /// What is said after that.
        copied: "Copied",
        /// Shows and hides how the text is written.
        help: "How to write it",
        /// The line of what can stand at the caret.
        next: "Can stand here",
        /// That line where the notation knows nothing.
        nothing: "Type freely here",
        /// The list at the caret.
        options: "Suggestions",
        /// The key that opens it, below the help.
        keys: "Ctrl+Space or Alt+Down shows all suggestions at the caret, Tab takes the first one.",
        /// The line below a text without a mistake.
        fine: "Drawn as written",
        /// A mistake with its place; `{line}` and `{column}` count from one.
        mistake: "Line {line}, column {column}: {words}",
        /// While there is a mistake.
        kept: "The drawing shows the last state without a mistake.",
        /// After a change that was taken back because drawing the text would take too long.
        refused: "This was not taken: a line has too many signs that cannot be drawn quickly.",
        /// Below a text of the host that has too many signs to be edited.
        shortened: "This text can only be read, and only its beginning shows: it has too many signs that cannot be drawn quickly.",
        /// Adds a row to a table.
        add_row: "Add row",
        /// Removes the row of the cursor.
        remove_row: "Remove row",
    }
}
