//! Module `model.editor`: how documents are written (`markdown-editor`, `block-editor`).
//!
//! Every action is a function from a text and a selection to one [`TextChange`], so that a view
//! applies it as one step of undo. What a document means is decided by Rune's reader alone; this
//! module only knows the signs at the start of a line and around a word.

mod blocks;
mod change;
mod delta;
#[cfg(feature = "formulas")]
mod formulas;
mod inline;
mod lines;
mod links;
mod markdown;
mod places;
mod references;
mod rich;
mod rich_delta;
mod source;
mod spans;
#[cfg(test)]
mod tests;

pub use blocks::{
    BlockChange, BlockDocument, BlockHistory, BlockId, BlockKind, BlockLimits, BlockPlace,
    BlockTable, CellAlign, DEEPEST, DocumentBlock, JointBlocks, MENTION,
};
pub use change::TextChange;
pub use delta::{JointText, TextDelta, TextPart};
pub use markdown::{
    ActiveFormats, MarkdownFormat, active_formats, apply_format, continue_line, indent_lines,
    insert_block, insert_image, insert_link, insert_table,
};
pub use places::TextPlace;
pub(crate) use places::TextPlaces;
pub(crate) use references::BlockReferences;
pub use rich::{RichText, StyledRange, TextStyle};
pub use rich_delta::{RichDelta, StyleChange};
pub use source::{SourceMark, SourceSign, TextCounts, count_text, source_signs};
