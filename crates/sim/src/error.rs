//! `SimError`, with a stable code for each kind.

/// Why the simulation refused something. [`SimError::code`] never changes its text.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SimError {
    /// The length of a step is outside [`STEPS`](crate::STEPS).
    #[error("a step must last between 1 microsecond and 1 day")]
    InvalidStep,
    /// The speed is outside [`SPEEDS`](crate::SPEEDS) or not a number.
    #[error("the speed must be a number between 0.01 and 1,000,000")]
    InvalidSpeed,
    /// More than a limit allows.
    #[error("{what}: more than {limit}")]
    LimitExceeded {
        /// What there is too much of.
        what: &'static str,
        /// How many are allowed.
        limit: u64,
    },
    /// Commands cannot be sent to a run that repeats a recording.
    #[error("this run repeats a recording and takes no commands")]
    Replaying,
    /// The recording contradicts itself.
    #[error("the recording is not valid: {reason}")]
    InvalidRecording {
        /// What is wrong.
        reason: &'static str,
    },
    /// The stored form comes from a version that this one does not know.
    #[error("version {found} of the stored form is not known")]
    UnsupportedVersion {
        /// The version found.
        found: u32,
    },
    /// A number is not finite, or a size not positive.
    #[error("{what} must be a finite number in its range")]
    InvalidNumber {
        /// Which number.
        what: &'static str,
    },
    /// The identity is in use already.
    #[error("the identity is used twice")]
    DuplicateId,
    /// Nothing has this identity.
    #[error("nothing has this identity")]
    UnknownId,
    /// A message from another computer contradicts itself.
    #[error("the message is not valid: {reason}")]
    InvalidMessage {
        /// What is wrong.
        reason: &'static str,
    },
    /// The state has not come from the server yet.
    #[error("the state has not come from the server yet")]
    NotJoined,
    /// A node cannot stand below itself.
    #[error("a node cannot stand below itself")]
    Cycle,
    /// The points of a shape, or the parts of a branch, do not fit together.
    #[error("the shape is not valid: {reason}")]
    InvalidShape {
        /// What is wrong.
        reason: &'static str,
    },
    /// The body is of a kind that cannot do this.
    #[error("the body must be {needed}")]
    WrongKind {
        /// The kind that is needed.
        needed: &'static str,
    },
    /// A moment does not belong to this run.
    #[error("the moment does not belong to this run")]
    UnknownMoment,
    /// Steps that were made again gave another state, so the model is not repeatable.
    #[error("step {tick} gave another state when it was repeated")]
    Diverged {
        /// The first such step.
        tick: u64,
    },
    /// A map of another program cannot be read.
    #[error("the map cannot be read: {reason}")]
    InvalidMap {
        /// What is wrong or not supported.
        reason: &'static str,
    },
}

impl SimError {
    /// The stable code of the kind.
    pub fn code(&self) -> &'static str {
        match self {
            SimError::InvalidStep => "invalid_step",
            SimError::InvalidSpeed => "invalid_speed",
            SimError::LimitExceeded { .. } => "limit_exceeded",
            SimError::Replaying => "replaying",
            SimError::InvalidRecording { .. } => "invalid_recording",
            SimError::UnsupportedVersion { .. } => "unsupported_version",
            SimError::InvalidNumber { .. } => "invalid_number",
            SimError::DuplicateId => "duplicate_id",
            SimError::UnknownId => "unknown_id",
            SimError::InvalidMessage { .. } => "invalid_message",
            SimError::NotJoined => "not_joined",
            SimError::Cycle => "cycle",
            SimError::InvalidShape { .. } => "invalid_shape",
            SimError::WrongKind { .. } => "wrong_kind",
            SimError::UnknownMoment => "unknown_moment",
            SimError::Diverged { .. } => "diverged",
            SimError::InvalidMap { .. } => "invalid_map",
        }
    }
}
