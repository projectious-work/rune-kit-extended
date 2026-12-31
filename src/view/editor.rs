//! Module `view.editor`: editors for documents (`markdown-editor`, `block-editor`).
//!
//! The host owns the state of an editor and stores the text. Rune Kit draws the source and the
//! preview; this module adds what the buttons and keys do, the limits and the way to save.

mod blocks;
mod foot;
#[cfg(feature = "math")]
mod formula;
mod icons;
mod link;
mod places;
mod source;
mod state;
#[cfg(feature = "stories")]
mod story;
mod together;
mod tools;
mod view;

pub use blocks::{
    BlockEditor, BlockEditorEvent, BlockEditorState, MentionChoice, ReadBlocks, read_blocks,
};
pub use state::{EditorLayout, EditorLimits, MarkdownEditorState};
#[cfg(feature = "stories")]
pub(in crate::view) use story::{story_blocks, story_markdown};
pub use view::{MarkdownEditor, MarkdownEditorEvent};
