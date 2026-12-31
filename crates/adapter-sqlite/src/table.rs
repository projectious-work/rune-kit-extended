//! What of the database may be used: the list of the host.

use std::collections::BTreeSet;

use rune_kit_extended::model::base::Id;

use crate::SqliteError;

/// How a column stores its values. A value that is stored in another way is shown as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Text.
    Text,
    /// 0 for no, 1 for yes.
    Boolean,
    /// A whole number.
    Integer,
    /// An exact number. Only a column of type `TEXT` keeps it exact; SQLite rounds the others.
    Decimal,
    /// A measured number.
    Float,
    /// A date as text, such as `2026-03-01`.
    Date,
    /// A point in time as text: `2026-03-01T10:00:00Z`, or `2026-03-01 10:00:00` as SQLite writes it,
    /// which is UTC.
    Instant,
    /// A point in time as whole seconds since 1970, UTC.
    InstantSeconds,
    /// A point in time as whole milliseconds since 1970, UTC.
    InstantMillis,
}

#[derive(Clone, Debug)]
pub(crate) struct Column {
    pub(crate) id: Id,
    pub(crate) name: String,
    pub(crate) kind: Kind,
}

/// A table or view, and the columns of it that may be read. The names are written into statements as
/// quoted names; they must not come from a user.
#[derive(Clone, Debug)]
pub struct Table {
    pub(crate) name: String,
    pub(crate) key: String,
    pub(crate) columns: Vec<Column>,
}

impl Table {
    /// The table `name`. The column `key` tells its rows apart: a whole number or text that no two
    /// rows share.
    pub fn new(name: impl Into<String>, key: impl Into<String>) -> Table {
        Table {
            name: name.into(),
            key: key.into(),
            columns: Vec::new(),
        }
    }

    /// Adds the column that the grid knows as `id` and the database as `name`.
    #[must_use]
    pub fn column(mut self, id: Id, name: impl Into<String>, kind: Kind) -> Table {
        self.columns.push(Column {
            id,
            name: name.into(),
            kind,
        });
        self
    }

    pub(crate) fn check(&self) -> Result<(), SqliteError> {
        let mut ids = BTreeSet::new();
        if let Some(twice) = self.columns.iter().find(|c| !ids.insert(&c.id)) {
            return Err(SqliteError::Column {
                column: twice.id.clone(),
            });
        }
        let mut names = [&self.name, &self.key]
            .into_iter()
            .chain(self.columns.iter().map(|c| &c.name));
        if names.any(|n| n.is_empty() || n.contains('\0')) {
            return Err(SqliteError::Name);
        }
        Ok(())
    }

    pub(crate) fn find(&self, id: &Id) -> Result<&Column, SqliteError> {
        let unknown = || SqliteError::Column { column: id.clone() };
        self.columns
            .iter()
            .find(|c| c.id == *id)
            .ok_or_else(unknown)
    }
}
