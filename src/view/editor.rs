//! Module `view.editor`: editors for documents (`markdown-editor`, `block-editor`).
//!
//! The host owns the state of an editor and stores the text. Rune Kit draws the source and the
//! preview; this module adds what the buttons and keys do, the limits and the way to save.

mod address;
#[cfg(feature = "block-editor")]
mod blocks;
mod carets;
mod foot;
#[cfg(feature = "formulas")]
mod formula;
mod icons;
mod line;
#[cfg(feature = "markdown-editor")]
mod link;
mod places;
#[cfg(feature = "markdown-editor")]
mod source;
#[cfg(feature = "markdown-editor")]
mod state;
#[cfg(all(feature = "editors", feature = "stories"))]
mod story;
#[cfg(feature = "markdown-editor")]
mod together;
#[cfg(feature = "markdown-editor")]
mod tools;
#[cfg(feature = "markdown-editor")]
mod view;

#[cfg(feature = "block-editor")]
pub use blocks::{
    BlockEditor, BlockEditorEvent, BlockEditorState, MentionChoice, ReadBlocks, read_blocks,
};
#[cfg(feature = "markdown-editor")]
pub use state::{EditorLayout, EditorLimits, MarkdownEditorState};
#[cfg(all(feature = "editors", feature = "stories"))]
pub(in crate::view) use story::{story_blocks, story_markdown};
#[cfg(feature = "markdown-editor")]
pub use view::{MarkdownEditor, MarkdownEditorEvent};
