//! `DeviceError`, with a stable code for each kind.

/// Why a device or a sound cannot be used. [`DeviceError::code`] never changes its text.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DeviceError {
    /// The computer has no such device, or does not give access to it.
    #[error("the device is not available")]
    Unavailable,
    /// A file cannot be read as a sound.
    #[error("the sound cannot be read: {reason}")]
    InvalidSound {
        /// What is wrong or not supported.
        reason: &'static str,
    },
    /// More than a limit allows.
    #[error("{what}: more than {limit}")]
    LimitExceeded {
        /// What there is too much of.
        what: &'static str,
        /// How many are allowed.
        limit: u64,
    },
}

impl DeviceError {
    /// The stable code of the kind.
    pub fn code(&self) -> &'static str {
        match self {
            DeviceError::Unavailable => "unavailable",
            DeviceError::InvalidSound { .. } => "invalid_sound",
            DeviceError::LimitExceeded { .. } => "limit_exceeded",
        }
    }
}
