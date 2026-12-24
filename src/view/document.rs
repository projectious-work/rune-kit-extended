//! Module `view.document`: reads a Markdown document that anyone may have written
//! (`document-viewer`).
//!
//! Rune Kit draws, parses and searches. This module adds the limits, the outline, the current match
//! and the rules for links and images. Nothing in a document opens or loads anything by itself.

mod link;
mod parts;
mod state;
#[cfg(feature = "stories")]
mod story;
mod surface;

pub use link::{LINK_SCHEMES, LinkTarget};
pub use parts::{DocumentOutline, DocumentSearch};
pub use state::{DocumentLimits, DocumentState, Heading};
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_document;
pub use surface::{DocumentEvent, DocumentView};
