//! The block editor (`block-editor`): a document of blocks, each written in a field of its own.

mod act;
mod choice;
mod field;
#[cfg(feature = "formulas")]
mod formula;
mod keys;
mod lost;
#[cfg_attr(
    not(feature = "formulas"),
    allow(dead_code, reason = "nothing is hidden without formulas")
)]
mod masked;
mod menu;
mod read;
mod rows;
#[cfg(feature = "formulas")]
mod shown;
mod state;
mod table;
mod together;
mod tools;
mod view;

pub use choice::MentionChoice;
pub use read::{ReadBlocks, read_blocks};
pub use state::BlockEditorState;
pub use view::{BlockEditor, BlockEditorEvent};
