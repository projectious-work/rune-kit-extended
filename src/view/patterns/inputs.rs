//! The newer inputs: a list with columns (`record-picker`).

mod record_picker;

#[cfg(feature = "stories")]
pub(in crate::view) use record_picker::story_records;
pub use record_picker::{RecordDraft, RecordEvent, RecordPicker};
