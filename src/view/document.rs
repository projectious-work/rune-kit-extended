//! Module `view.document`: reads a Markdown document that anyone may have written
//! (`document-viewer`).
//!
//! Rune Kit draws, parses and searches. This module adds the limits, the outline, the current match
//! and the rules for links and images. Nothing in a document opens or loads anything by itself.

mod block_state;
mod block_view;
mod blocks;
#[cfg(feature = "formulas")]
mod formulas;
mod parts;
#[cfg(feature = "ai-conversation")]
mod passage;
mod references;
mod state;
#[cfg(feature = "stories")]
mod story;
mod surface;
mod texts;

pub use crate::model::base::target::{LINK_SCHEMES, LinkTarget};
#[cfg(feature = "document-embeds")]
pub(in crate::view) use block_view::embed_height;
pub use block_view::{BlockFace, BlockPlace, BlockViews, Changed, Lens, LensMut};
pub use blocks::BlockKinds;
#[cfg(all(feature = "editors-base", feature = "formulas"))]
pub(in crate::view) use formulas::{in_text as formula_in_text, numbered, places};
pub use parts::{DocumentOutline, DocumentSearch};
#[cfg(feature = "ai-conversation")]
pub(in crate::view) use passage::passage;
#[cfg(feature = "editors-base")]
pub(in crate::view) use state::slow_source;
pub use state::{DocumentLimits, DocumentState, Heading};
#[cfg(any(feature = "citations", feature = "editors-base"))]
pub(in crate::view) use state::{dialect, line_breaks};
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_document;
#[cfg(feature = "editors-base")]
pub(in crate::view) use surface::fits;
#[cfg(feature = "citations")]
pub(in crate::view) use surface::style as document_style;
pub use surface::{DocumentEvent, DocumentView};
