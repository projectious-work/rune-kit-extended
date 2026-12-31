//! Module `view.files`: a file manager on a list of files that the host gives (`file-manager`,
//! `RKE-106`). It reads no files itself.

mod dialogs;
mod state;
mod view;

pub use state::{FileManagerEvent, FileManagerState};
pub use view::FileManager;
#[cfg(feature = "stories")]
pub(in crate::view) use view::story_files as story_file_manager;
