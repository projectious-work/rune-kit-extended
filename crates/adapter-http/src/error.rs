//! What can go wrong. No text or debug text names a value, the address or a credential.

use rune_kit_extended::model::base::Id;

/// Why a table could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum HttpError {
    /// The host's list has no such column.
    #[error("the column {column} is not in the list of the host")]
    Column {
        /// The column.
        column: Id,
    },
    /// A filter that is a function of the host. The service cannot carry it out.
    #[error("the filter of the column {column} is a function of the host")]
    Filter {
        /// The column.
        column: Id,
    },
    /// A new value of another kind than the column has.
    #[error("the new value does not fit the column {column}")]
    Value {
        /// The column.
        column: Id,
    },
    /// The request or the answer is too large.
    #[error("the request or its answer exceeds the limit of {limit}")]
    TooLarge {
        /// The name of the limit.
        limit: &'static str,
    },
    /// The service did not answer in time.
    #[error("the service did not answer in time")]
    Timeout,
    /// The service cannot be reached, or the connection broke.
    #[error("the service cannot be reached")]
    Connection,
    /// The service refused the credentials.
    #[error("the service refused access")]
    Denied,
    /// A cell changed since the user saw it.
    #[error("a row has changed in the meantime")]
    Conflict,
    /// The service answered with another status than success.
    #[error("the service answered with the status {status}")]
    Status {
        /// The status.
        status: u16,
    },
    /// The answer is no JSON of the expected form.
    #[error("the service did not answer in the expected form")]
    Answer,
    /// A value of the answer does not fit its column.
    #[error("the value at row {row} does not fit the column {column}")]
    Cell {
        /// The row of the answer, from 0.
        row: usize,
        /// The column.
        column: Id,
    },
}

impl HttpError {
    /// The stable code of the error.
    pub fn code(&self) -> &'static str {
        match self {
            HttpError::Column { .. } => "unknown_column",
            HttpError::Filter { .. } => "unsupported_filter",
            HttpError::Value { .. } => "invalid_value",
            HttpError::TooLarge { .. } => "limit_exceeded",
            HttpError::Timeout => "timeout",
            HttpError::Connection => "connection",
            HttpError::Denied => "access_denied",
            HttpError::Conflict => "conflict",
            HttpError::Status { .. } => "status",
            HttpError::Answer => "invalid_answer",
            HttpError::Cell { .. } => "invalid_cell",
        }
    }
}

/// The text of the client can repeat the address, so only the kind of the error is kept.
impl From<ureq::Error> for HttpError {
    fn from(error: ureq::Error) -> HttpError {
        match error {
            ureq::Error::Timeout(_) => HttpError::Timeout,
            ureq::Error::BodyExceedsLimit(_) => HttpError::TooLarge { limit: "bytes" },
            ureq::Error::StatusCode(status) => HttpError::Status { status },
            ureq::Error::Io(e) if e.kind() == std::io::ErrorKind::TimedOut => HttpError::Timeout,
            _ => HttpError::Connection,
        }
    }
}
