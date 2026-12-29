//! The texts of the editors (`markdown-editor`).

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
}

impl KitExt for EditorMessages {
    fn derive(_: &Kit) -> EditorMessages {
        EditorMessages::default()
    }
}
