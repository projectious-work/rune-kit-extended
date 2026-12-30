//! The rows of a table that several people change at the same time (`co-editing`).

use super::{CellChange, CellValue, RowSource};
use crate::model::base::{Id, JointRows, RowChange};

/// A table can show such rows as they are.
impl RowSource for JointRows<CellValue> {
    fn len(&self) -> usize {
        self.rows().len()
    }

    fn id(&self, row: usize) -> &Id {
        &self.rows()[row]
    }

    fn value(&self, row: usize, column: &Id) -> CellValue {
        let row = self.rows().get(row);
        let value = row.and_then(|row| JointRows::value(self, row, column));
        value.cloned().unwrap_or(CellValue::Missing)
    }
}

/// What the user did in a table, for the others.
impl From<CellChange> for RowChange<CellValue> {
    fn from(change: CellChange) -> RowChange<CellValue> {
        RowChange::Set {
            row: change.row,
            column: change.column,
            value: Some(change.after).filter(|value| !value.is_missing()),
        }
    }
}
