//! Module `model.editor`: how documents are written (`markdown-editor`).
//!
//! Every action is a function from a text and a selection to one [`TextChange`], so that a view
//! applies it as one step of undo. What a document means is decided by Rune's reader alone; this
//! module only knows the signs at the start of a line and around a word.

mod change;
mod inline;
mod lines;
mod links;
mod markdown;
mod source;
mod spans;
#[cfg(test)]
mod tests;

pub use change::TextChange;
pub use markdown::{
    ActiveFormats, MarkdownFormat, active_formats, apply_format, continue_line, indent_lines,
    insert_block, insert_image, insert_link, insert_table,
};
pub use source::{SourceMark, SourceSign, TextCounts, count_text, source_signs};
