//! Module `view.document`: reads a Markdown document that anyone may have written
//! (`document-viewer`).
//!
//! Rune Kit draws, parses and searches. This module adds the limits, the outline, the current match
//! and the rules for links and images. Nothing in a document opens or loads anything by itself.

mod block_state;
mod block_view;
mod blocks;
#[cfg(feature = "math")]
mod formulas;
mod parts;
#[cfg(any(feature = "assistant", feature = "mailbox"))]
mod passage;
mod references;
mod state;
#[cfg(feature = "stories")]
mod story;
mod surface;
mod texts;

pub use crate::model::base::target::{LINK_SCHEMES, LinkTarget};
#[cfg(feature = "embeds")]
pub(in crate::view) use block_view::embed_height;
pub use block_view::{BlockFace, BlockPlace, BlockViews, Changed, Lens, LensMut};
pub use blocks::BlockKinds;
#[cfg(all(feature = "editors", feature = "math"))]
pub(in crate::view) use formulas::{in_text as formula_in_text, numbered, places};
pub use parts::{DocumentOutline, DocumentSearch};
#[cfg(feature = "mailbox")]
pub(in crate::view) use passage::letter;
#[cfg(feature = "assistant")]
pub(in crate::view) use passage::passage;
#[cfg(feature = "editors")]
pub(in crate::view) use state::slow_source;
pub use state::{DocumentLimits, DocumentState, Heading};
#[cfg(any(feature = "bibliography", feature = "editors"))]
pub(in crate::view) use state::{dialect, line_breaks};
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_document;
#[cfg(feature = "editors")]
pub(in crate::view) use surface::fits;
#[cfg(feature = "bibliography")]
pub(in crate::view) use surface::style as document_style;
pub use surface::{DocumentEvent, DocumentView};
