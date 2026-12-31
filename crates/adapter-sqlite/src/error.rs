//! What can go wrong. No text or debug text names a value, a statement or the file.

use rune_kit_extended::model::base::Id;
use rusqlite::ErrorCode;

/// Why a table could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SqliteError {
    /// The host's list has no such column, or has it twice.
    #[error("the column {column} is not in the list of the host, or is there twice")]
    Column {
        /// The column.
        column: Id,
    },
    /// A name that no table or column can have.
    #[error("the name of the table or of a column is empty or has a zero character")]
    Name,
    /// A filter that is a function of the host. SQLite cannot carry it out.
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
    /// A cell with raw bytes, or with a number that is not finite.
    #[error("a value in the column {column} cannot be shown")]
    Unreadable {
        /// The column.
        column: Id,
    },
    /// A row whose key is neither a whole number nor text.
    #[error("the key of a row is neither a whole number nor text")]
    Identity,
    /// The cell changed or its row is gone since the user saw it.
    #[error("the row {row} has changed in the meantime")]
    Conflict {
        /// The row.
        row: Id,
    },
    /// More than one answer may hold.
    #[error("the request exceeds the limit of {limit}")]
    TooLarge {
        /// The name of the limit.
        limit: &'static str,
    },
    /// The host stopped it.
    #[error("the host stopped the request")]
    Interrupted,
    /// Another connection holds the file.
    #[error("the database is in use")]
    Busy,
    /// SQLite refused the statement, for example because a column does not exist.
    #[error("the database refused the request (SQLite code {code})")]
    Database {
        /// The extended code of SQLite; 0 for none.
        code: i32,
    },
}

impl SqliteError {
    /// The stable code of the error.
    pub fn code(&self) -> &'static str {
        match self {
            SqliteError::Column { .. } => "unknown_column",
            SqliteError::Name => "invalid_name",
            SqliteError::Filter { .. } => "unsupported_filter",
            SqliteError::Value { .. } => "invalid_value",
            SqliteError::Unreadable { .. } => "unreadable_value",
            SqliteError::Identity => "invalid_identity",
            SqliteError::Conflict { .. } => "conflict",
            SqliteError::TooLarge { .. } => "limit_exceeded",
            SqliteError::Interrupted => "interrupted",
            SqliteError::Busy => "busy",
            SqliteError::Database { .. } => "database",
        }
    }
}

/// The text of SQLite can repeat values and names, so only its code is kept.
impl From<rusqlite::Error> for SqliteError {
    fn from(error: rusqlite::Error) -> SqliteError {
        let inner = error.sqlite_error();
        match inner.map(|e| e.code) {
            Some(ErrorCode::OperationInterrupted) => SqliteError::Interrupted,
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => SqliteError::Busy,
            _ => SqliteError::Database {
                code: inner.map_or(0, |e| e.extended_code.get()),
            },
        }
    }
}
