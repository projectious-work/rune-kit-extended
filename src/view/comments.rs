//! Module `view.comments`: conversations about a place in a document or a record (`comments`).
//!
//! The host owns the conversations and the words that they are about. In a document of the editors
//! the words are marked, and the marks move along with the text.

mod badge;
mod card;
mod state;
#[cfg(all(feature = "editors", feature = "stories"))]
mod story;
mod view;

#[cfg(any(feature = "canvas", feature = "editors"))]
pub(in crate::view) use badge::COMMENT;
pub use badge::CommentBadge;
pub use state::{Comment, CommentFilter, CommentLimits, CommentThread, CommentsState};
#[cfg(all(feature = "editors", feature = "stories"))]
pub(in crate::view) use story::story_comments;
pub use view::{CommentEvent, Comments};
