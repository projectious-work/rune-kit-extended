//! Shows a table of an SQLite file as a remote table (`host-adapters`).
//!
//! The host opens the file and says which table and columns may be read. [`SqliteTable::read`] then
//! carries out a [`BlockRequest`], and [`SqliteTable::write`] the changes of the user. Both wait for
//! the database, so the host calls them on a thread of its own and hands the answers to
//! [`RemoteRows`](rune_kit_extended::model::grid::RemoteRows).
//!
//! Sorting, filters and search give the same rows as in a table that is in memory. Every value goes to
//! SQLite as a bound parameter; names come only from the [`Table`] of the host.
//!
//! ```
//! use rune_kit_extended::model::base::Id;
//! use rune_kit_extended::model::grid::{Capabilities, RemoteLimits, RemoteRows, RowSource};
//! use rune_kit_extended_adapter_sqlite::{Kind, SqliteTable, Table, rusqlite::Connection};
//!
//! let file = Connection::open_in_memory()?;
//! file.execute_batch("CREATE TABLE city (key INTEGER PRIMARY KEY, name TEXT);
//!     INSERT INTO city (name) VALUES ('Bonn'), ('Aachen');")?;
//! let table = Table::new("city", "key").column(Id::new("name"), "name", Kind::Text);
//! let cities = SqliteTable::new(file, table)?;
//!
//! let mut rows = RemoteRows::new(cities.columns(), Capabilities::ALL, RemoteLimits::default());
//! for request in rows.need(0, 20).load {
//!     let block = cities.read(&request)?; // on a thread of the host
//!     assert!(rows.answer(request.request_id, block).is_ok());
//! }
//! assert_eq!(rows.len(), 2);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
#![forbid(unsafe_code)]

mod error;
mod functions;
mod query;
mod table;
mod value;

use std::fmt;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{Block, BlockRequest, CellChange, RemoteRow};
use rusqlite::types::ValueRef;
use rusqlite::{Connection, InterruptHandle, params_from_iter};

pub use error::SqliteError;
pub use rusqlite;
pub use table::{Kind, Table};

/// The most rows of one block.
pub const MOST_ROWS: usize = 500;
/// The most bytes of the texts of one block.
pub const MOST_BYTES: usize = 16 * 1024 * 1024;

/// An open table: a connection of the host and what of it may be read.
pub struct SqliteTable {
    connection: Connection,
    table: Table,
}

/// Names neither the file nor the table.
impl fmt::Debug for SqliteTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SqliteTable").finish_non_exhaustive()
    }
}

/// A change that is undone unless it is kept. It also works within a transaction of the host.
struct Step<'a> {
    connection: &'a Connection,
    open: bool,
}

impl<'a> Step<'a> {
    fn begin(connection: &'a Connection) -> Result<Step<'a>, SqliteError> {
        connection.execute_batch("SAVEPOINT rke_step")?;
        Ok(Step {
            connection,
            open: true,
        })
    }

    fn keep(mut self) -> Result<(), SqliteError> {
        self.connection.execute_batch("RELEASE rke_step")?;
        self.open = false;
        Ok(())
    }
}

impl Drop for Step<'_> {
    fn drop(&mut self) {
        if self.open {
            // After a serious error SQLite has undone everything itself, and this fails.
            let _ = self
                .connection
                .execute_batch("ROLLBACK TO rke_step; RELEASE rke_step");
        }
    }
}

impl SqliteTable {
    /// Checks that the table and its columns exist, and adds the functions `rke_…` to the connection,
    /// which compare as the grid does.
    ///
    /// A table that is only shown needs a connection that was opened to read only.
    pub fn new(connection: Connection, table: Table) -> Result<SqliteTable, SqliteError> {
        table.check()?;
        functions::add(&connection)?;
        connection.prepare(&query::probe(&table))?;
        Ok(SqliteTable { connection, table })
    }

    /// The identities of the columns, in the order of the values.
    pub fn columns(&self) -> Vec<Id> {
        self.table.columns.iter().map(|c| c.id.clone()).collect()
    }

    /// Stops what the table is doing, from another thread. The interrupted call then gives
    /// [`SqliteError::Interrupted`].
    pub fn interrupt_handle(&self) -> InterruptHandle {
        self.connection.get_interrupt_handle()
    }

    /// Gives back the connection.
    pub fn into_connection(self) -> Connection {
        self.connection
    }

    /// Reads the rows of a request and counts all that pass its filters.
    pub fn read(&self, request: &BlockRequest) -> Result<Block, SqliteError> {
        if request.count > MOST_ROWS {
            return Err(SqliteError::TooLarge { limit: "rows" });
        }
        let query = query::Read::of(&self.table, &request.query)?;
        // Both statements have to see the same state of the table.
        let step = Step::begin(&self.connection)?;
        let mut count = self.connection.prepare(&query.count)?;
        let total: i64 = count.query_row(params_from_iter(&query.values), |row| row.get(0))?;
        let rows = self.rows(&query, request)?;
        step.keep()?;
        Ok(Block {
            rows,
            total: Some(usize::try_from(total).unwrap_or(usize::MAX)),
        })
    }

    fn rows(
        &self,
        query: &query::Read,
        request: &BlockRequest,
    ) -> Result<Vec<RemoteRow>, SqliteError> {
        let mut statement = self.connection.prepare(&query.rows)?;
        let whole =
            |n: usize| rusqlite::types::Value::Integer(i64::try_from(n).unwrap_or(i64::MAX));
        let place = [whole(request.count), whole(request.first)];
        let mut found = statement.query(params_from_iter(query.values.iter().chain(&place)))?;
        let mut rows = Vec::new();
        let mut bytes = 0;
        while let Some(row) = found.next()? {
            let id = match row.get_ref(0)? {
                ValueRef::Integer(i) => Id::new(i.to_string()),
                ValueRef::Text(text) => match std::str::from_utf8(text) {
                    Ok(text) => Id::new(text),
                    Err(_) => return Err(SqliteError::Identity),
                },
                _ => return Err(SqliteError::Identity),
            };
            bytes += id.as_str().len();
            let mut values = Vec::with_capacity(self.table.columns.len());
            for (at, column) in self.table.columns.iter().enumerate() {
                let value = row.get_ref(at + 1)?;
                if let ValueRef::Text(text) = value {
                    bytes += text.len();
                }
                if bytes > MOST_BYTES {
                    return Err(SqliteError::TooLarge { limit: "bytes" });
                }
                let read = value::read(column.kind, value);
                values.push(read.ok_or_else(|| SqliteError::Unreadable {
                    column: column.id.clone(),
                })?);
            }
            rows.push(RemoteRow { id, values });
        }
        Ok(rows)
    }

    /// Writes all changes or none. A cell that no longer has the value that the user saw is a
    /// [`SqliteError::Conflict`].
    pub fn write(&self, changes: &[CellChange]) -> Result<(), SqliteError> {
        let step = Step::begin(&self.connection)?;
        for change in changes {
            let update = query::update(&self.table, change)?;
            let mut statement = self.connection.prepare(&update.text)?;
            if statement.execute(params_from_iter(&update.values))? != 1 {
                return Err(SqliteError::Conflict {
                    row: change.row.clone(),
                });
            }
        }
        step.keep()
    }
}
