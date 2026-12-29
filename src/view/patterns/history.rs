//! `VersionHistory`: earlier versions of a record or document, compared with the present one
//! (`version-history`).
//!
//! The host stores the versions and restores them. Rune Kit's `DiffView` draws a compared text;
//! this module adds the list, the comparison of records, the question before restoring and the
//! limits.

mod compared;
mod fields;
mod list;
mod restore;
mod state;
mod view;

pub use state::{VersionComparison, VersionHistoryState, VersionLimits};
#[cfg(feature = "stories")]
pub(in crate::view) use view::story_history;
pub use view::{VersionHistory, VersionHistoryEvent};
