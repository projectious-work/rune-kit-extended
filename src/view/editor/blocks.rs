//! The block editor (`block-editor`): a document of blocks, each written in a field of its own.

mod act;
mod choice;
mod field;
mod keys;
mod lost;
mod menu;
mod read;
mod rows;
mod state;
mod table;
mod together;
mod tools;
mod view;

pub use choice::MentionChoice;
pub use read::{ReadBlocks, read_blocks};
pub use state::BlockEditorState;
pub use view::{BlockEditor, BlockEditorEvent};
