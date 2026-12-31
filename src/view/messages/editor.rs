//! The texts of the editors (`markdown-editor`, `block-editor`).

use rune_kit::{Kit, KitExt};

/// Makes the type from a table, so that no text can be forgotten.
macro_rules! texts {
    ($($(#[$doc:meta])+ $field:ident: $text:literal,)+) => {
        /// The texts that the editors supply, in English by default. The `Kit` carries them, so a
        /// host replaces them once with `Kit::with_ext`.
        #[derive(Clone, Debug, PartialEq)]
        pub struct EditorMessages {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for EditorMessages {
            fn default() -> EditorMessages {
                EditorMessages {
                    $($field: $text.into(),)+
                }
            }
        }
    };
}

texts! {
    /// The name of the Markdown editor.
    markdown: "Markdown editor",
    /// The name of the field with the source.
    source: "Markdown text",
    /// What the empty source says.
    placeholder: "Write here",
    /// The name of the preview.
    preview: "Preview",
    /// The name of the choice between source and preview.
    layout: "View",
    /// Only the source.
    write: "Write",
    /// The source beside the preview.
    split: "Both",
    /// Only the preview.
    read: "Preview",
    /// The name of the toolbar.
    toolbar: "Formatting",
    /// The button that takes the last change back.
    undo: "Undo",
    /// The button that does it again.
    redo: "Redo",
    /// The menu of headings.
    heading_menu: "Text style",
    /// Text that is no heading.
    paragraph: "Text",
    /// A heading of a level.
    heading: "Heading {level}",
    /// Bold words.
    bold: "Bold",
    /// Italic words.
    italic: "Italic",
    /// Words struck out.
    strikethrough: "Strikethrough",
    /// Code within a line.
    code: "Code",
    /// A list with dots.
    bullet_list: "Bulleted list",
    /// A list with numbers.
    numbered_list: "Numbered list",
    /// A list with boxes to tick.
    task_list: "Task list",
    /// A quote.
    quote: "Quote",
    /// Lines of code.
    code_block: "Code block",
    /// A formula on a line of its own.
    formula: "Formula",
    /// The button and the box for a link.
    link: "Link",
    /// The field for the address of a link.
    link_address: "Address",
    /// An address that a link may not have.
    link_refused: "This address cannot be used for a link",
    /// The button that inserts the link.
    link_insert: "Insert link",
    /// The button for a picture.
    image: "Image",
    /// The button for a table.
    table: "Table",
    /// The name of a column in a new table.
    column: "Column {number}",
    /// The button for a dividing line.
    rule: "Divider",
    /// The button that saves.
    save: "Save",
    /// All changes are saved.
    saved: "Saved",
    /// There are changes that are not saved.
    unsaved: "Not saved yet",
    /// The host is saving.
    saving: "Saving…",
    /// Saving failed.
    save_failed: "Not saved: {reason}",
    /// The length of the text.
    counts: "Words: {words}, characters: {characters}",
    /// A paste above a limit.
    too_long: "This would be too much text. Nothing was changed.",
    /// The preview cannot draw this text.
    no_preview: "The preview cannot show this text because a part of it is too large. The text itself is safe.",
    /// The name of the editor of blocks.
    blocks: "Document editor",
    /// What an empty paragraph says while the caret is in it.
    block_placeholder: "Write, or type / for blocks",
    /// The menu that acts on the block with the caret.
    block_menu: "Block",
    /// Puts the block before the one above it.
    move_up: "Move up",
    /// Puts the block behind the one below it.
    move_down: "Move down",
    /// Makes an item belong to the one above it.
    indent: "Indent",
    /// Moves an item one level out.
    outdent: "Outdent",
    /// Puts a copy below.
    duplicate: "Duplicate",
    /// Takes the block away.
    delete_block: "Delete",
    /// Puts a row below the one with the caret.
    row_insert: "Insert row below",
    /// Takes the row with the caret away.
    row_delete: "Delete row",
    /// Puts a column behind the one with the caret.
    column_insert: "Insert column after",
    /// Takes the column with the caret away.
    column_delete: "Delete column",
    /// The text of the column stands at the start.
    align_start: "Align column to start",
    /// The text of the column stands in the middle.
    align_center: "Center column",
    /// The text of the column stands at the end.
    align_end: "Align column to end",
    /// The name of a cell.
    cell: "Row {row}, column {column}",
    /// The box of a task.
    task_done: "Done",
    /// The button that names a person or a thing.
    mention: "Mention",
    /// The list of commands behind a slash.
    commands: "Blocks",
    /// No command has this name.
    no_command: "No block with this name",
    /// The list of names behind an at sign.
    mentions: "Mentions",
    /// The host is looking for names.
    mentions_loading: "Searching…",
    /// The host found no name.
    no_mention: "Nothing found",
    /// The field below a picture.
    caption: "Description of the image",
    /// Begins a comment on the selected words.
    comment: "Comment",
    /// The button in place of a picture that is not chosen.
    image_choose: "Choose an image",
    /// The host has no picture for the address.
    image_missing: "This image is not available",
    /// Opens the address of a link.
    link_open: "Open",
    /// Makes a link text again.
    link_remove: "Remove link",
    /// Some of the document that was opened cannot be shown as blocks.
    simplified: "Some of the formatting could not be read and was simplified.",
    /// A change above a limit of the document.
    too_large: "The document would be too large. Nothing was changed.",
}

impl KitExt for EditorMessages {
    fn derive(_: &Kit) -> EditorMessages {
        EditorMessages::default()
    }
}
