//! Why a scene, a mesh or a file is refused.

use rune_kit_extended::model::base::Id;

/// A refused input. [`SceneError::code`] is stable; the text may change.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum SceneError {
    /// More of something than the package accepts.
    #[error("too many {what}: at most {limit}")]
    TooMany {
        /// What there is too much of.
        what: &'static str,
        /// How many are accepted.
        limit: usize,
    },
    /// A number is not finite or beyond [`crate::MAX_NUMBER`].
    #[error("a number of {what} is not finite or too large")]
    BadNumber {
        /// Where the number is.
        what: &'static str,
    },
    /// Two objects have the same id.
    #[error("two objects have the id {0:?}")]
    DuplicateId(Id),
    /// There is no object with this id.
    #[error("no object has the id {0:?}")]
    UnknownObject(Id),
    /// A mesh, figure or picture does not fit together.
    #[error("the shape does not fit together: {reason}")]
    BadShape {
        /// What does not fit.
        reason: &'static str,
    },
    /// A scene file cannot be read.
    #[error("the file cannot be read: {reason}")]
    BadFile {
        /// What is wrong.
        reason: &'static str,
    },
    /// A scene file needs something that this package does not support.
    #[error("the file needs something that is not supported: {what}")]
    Unsupported {
        /// What it needs.
        what: String,
    },
}

impl SceneError {
    /// The stable name of the kind.
    pub fn code(&self) -> &'static str {
        match self {
            SceneError::TooMany { .. } => "limit_exceeded",
            SceneError::BadNumber { .. } => "bad_number",
            SceneError::DuplicateId(_) => "duplicate_id",
            SceneError::UnknownObject(_) => "unknown_object",
            SceneError::BadShape { .. } => "bad_shape",
            SceneError::BadFile { .. } => "bad_file",
            SceneError::Unsupported { .. } => "unsupported",
        }
    }
}

/// Refuses numbers that are not finite or that lose their precision in a scene.
pub(crate) fn check(numbers: &[f32], what: &'static str) -> Result<(), SceneError> {
    if numbers.iter().all(|n| n.abs() <= crate::MAX_NUMBER) {
        Ok(())
    } else {
        Err(SceneError::BadNumber { what })
    }
}
