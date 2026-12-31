//! `EntryTable`: a small table that a user fills beside what is drawn from it (`edit-beside`).

use std::collections::VecDeque;
use std::rc::Rc;

use super::{CellChange, CellValue, ColumnSpec, Editor, RowSource};
use crate::model::base::{Id, ModelError};

/// The most rows of an [`EntryTable`].
pub const MOST_ENTRY_ROWS: usize = 2_000;
/// The steps that can be taken back.
const STEPS: usize = 100;

#[derive(Clone, Debug, PartialEq)]
struct EntryRow {
    id: Id,
    cells: Vec<CellValue>,
}

type Rows = Vec<Rc<EntryRow>>;

/// Rows of values with a history. Unlike the rows of a large table they belong to the table itself: a
/// host reads them after each change and draws them.
#[derive(Clone)]
pub struct EntryTable {
    columns: Vec<ColumnSpec>,
    rows: Rows,
    first: Rows,
    undo: VecDeque<Rows>,
    redo: Vec<Rows>,
    /// How many rows were made, for their identities.
    made: u64,
}

impl std::fmt::Debug for EntryTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EntryTable")
            .field("rows", &self.rows.len())
            .finish_non_exhaustive()
    }
}

impl EntryTable {
    /// A table with these columns and rows, to which a reset leads back. A short row has empty cells at
    /// its end.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_ENTRY_ROWS`], [`ModelError::DuplicateId`] for a
    /// column that comes twice, and [`ModelError::PasteShape`] for a row with more cells than columns.
    pub fn new(
        columns: Vec<ColumnSpec>,
        rows: Vec<Vec<CellValue>>,
    ) -> Result<EntryTable, ModelError> {
        if rows.len() > MOST_ENTRY_ROWS {
            return Err(ModelError::LimitExceeded { limit: "rows" });
        }
        for (at, column) in columns.iter().enumerate() {
            if columns[..at].iter().any(|c| c.id == column.id) {
                let id = column.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
        }
        if rows.iter().any(|row| row.len() > columns.len()) {
            return Err(ModelError::PasteShape);
        }
        let mut table = EntryTable {
            columns,
            rows: Vec::new(),
            first: Vec::new(),
            undo: VecDeque::new(),
            redo: Vec::new(),
            made: 0,
        };
        table.rows = rows.into_iter().map(|cells| table.make(cells)).collect();
        table.first.clone_from(&table.rows);
        Ok(table)
    }

    /// The same from texts, each read as the editor of its column reads it.
    ///
    /// # Errors
    ///
    /// Those of [`EntryTable::new`], and [`ModelError::InvalidNumber`] with the number of the cell for a
    /// text that is no value of its column.
    pub fn read(columns: Vec<ColumnSpec>, rows: &[&[&str]]) -> Result<EntryTable, ModelError> {
        let mut index = 0;
        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            let mut cells = Vec::with_capacity(row.len());
            for (at, text) in row.iter().enumerate() {
                let editor = columns
                    .get(at)
                    .and_then(|c| c.editor)
                    .unwrap_or(Editor::Text);
                let value = editor.read(text);
                cells.push(value.ok_or(ModelError::InvalidNumber { index })?);
                index += 1;
            }
            out.push(cells);
        }
        EntryTable::new(columns, out)
    }

    fn make(&mut self, mut cells: Vec<CellValue>) -> Rc<EntryRow> {
        cells.resize(self.columns.len(), CellValue::Missing);
        self.made += 1;
        let id = Id::new(format!("row-{}", self.made));
        Rc::new(EntryRow { id, cells })
    }

    /// The columns.
    pub fn columns(&self) -> &[ColumnSpec] {
        &self.columns
    }

    /// The cells of each row, in the order of the columns.
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &[CellValue]> {
        self.rows.iter().map(|row| row.cells.as_slice())
    }

    /// The values of a column that are numbers, with nothing where there is none; `None` if there is no
    /// such column.
    pub fn numbers(&self, column: &Id) -> Option<Vec<Option<f64>>> {
        let at = self.columns.iter().position(|c| c.id == *column)?;
        let number = |row: &Rc<EntryRow>| row.cells[at].number();
        Some(self.rows.iter().map(number).collect())
    }

    /// Writes the changes of one edit or paste as one step. Those of rows and columns that are not there
    /// are left out; `false` if nothing is left.
    pub fn apply(&mut self, changes: &[CellChange]) -> bool {
        let mut rows = self.rows.clone();
        let mut some = false;
        for change in changes {
            let row = rows.iter_mut().find(|row| row.id == change.row);
            let at = self.columns.iter().position(|c| c.id == change.column);
            if let (Some(row), Some(at)) = (row, at)
                && row.cells[at] != change.after
            {
                Rc::make_mut(row).cells[at] = change.after.clone();
                some = true;
            }
        }
        if some {
            self.step(rows);
        }
        some
    }

    /// Adds an empty row below another one, or at the end, and gives its identity; `None` at the limit.
    pub fn add_row(&mut self, below: Option<&Id>) -> Option<Id> {
        if self.rows.len() >= MOST_ENTRY_ROWS {
            return None;
        }
        let at = below.and_then(|id| self.place(id));
        let at = at.map_or(self.rows.len(), |at| at + 1);
        let row = self.make(Vec::new());
        let id = row.id.clone();
        let mut rows = self.rows.clone();
        rows.insert(at, row);
        self.step(rows);
        Some(id)
    }

    /// Takes a row away; `false` if it is not there.
    pub fn remove_row(&mut self, id: &Id) -> bool {
        let Some(at) = self.place(id) else {
            return false;
        };
        let mut rows = self.rows.clone();
        rows.remove(at);
        self.step(rows);
        true
    }

    /// Takes back the last step; `false` if there is none.
    pub fn undo(&mut self) -> bool {
        let Some(rows) = self.undo.pop_back() else {
            return false;
        };
        self.redo.push(std::mem::replace(&mut self.rows, rows));
        true
    }

    /// Takes the last step again that was taken back; `false` if there is none.
    pub fn redo(&mut self) -> bool {
        let Some(rows) = self.redo.pop() else {
            return false;
        };
        self.undo.push_back(std::mem::replace(&mut self.rows, rows));
        true
    }

    /// Brings back the first rows, as one step; `false` if they are there.
    pub fn reset(&mut self) -> bool {
        let changed = self.is_changed();
        if changed {
            self.step(self.first.clone());
        }
        changed
    }

    /// Whether the rows are other ones than at first.
    pub fn is_changed(&self) -> bool {
        self.rows != self.first
    }

    /// How many steps can be taken back, and how many taken again.
    pub fn steps(&self) -> [usize; 2] {
        [self.undo.len(), self.redo.len()]
    }

    pub(crate) fn place(&self, id: &Id) -> Option<usize> {
        self.rows.iter().position(|row| row.id == *id)
    }

    fn step(&mut self, rows: Rows) {
        self.redo.clear();
        self.undo.push_back(std::mem::replace(&mut self.rows, rows));
        while self.undo.len() > STEPS {
            self.undo.pop_front();
        }
    }
}

impl RowSource for EntryTable {
    fn len(&self) -> usize {
        self.rows.len()
    }

    fn id(&self, row: usize) -> &Id {
        &self.rows[row].id
    }

    fn value(&self, row: usize, column: &Id) -> CellValue {
        let at = self.columns.iter().position(|c| c.id == *column);
        let cell = at.and_then(|at| self.rows.get(row)?.cells.get(at));
        cell.cloned().unwrap_or(CellValue::Missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(id: &str, editor: Editor) -> ColumnSpec {
        ColumnSpec {
            id: Id::new(id),
            title: id.into(),
            width: 80.0,
            editor: Some(editor),
            aggregate: None,
        }
    }

    fn columns() -> Vec<ColumnSpec> {
        vec![column("name", Editor::Text), column("n", Editor::Decimal)]
    }

    fn table() -> EntryTable {
        EntryTable::read(columns(), &[&["a", "1.5"], &["b"]]).unwrap()
    }

    fn change(table: &EntryTable, row: usize, text: &str) -> CellChange {
        CellChange {
            row: table.id(row).clone(),
            column: Id::new("n"),
            before: table.value(row, &Id::new("n")),
            after: Editor::Decimal.read(text).unwrap(),
        }
    }

    #[test]
    fn each_change_is_one_step_there_and_back() {
        let mut table = table();
        let number = |table: &EntryTable| table.numbers(&Id::new("n")).unwrap();
        assert_eq!(number(&table), [Some(1.5), None]);
        let changes = [change(&table, 0, "2"), change(&table, 1, "3")];
        assert!(table.apply(&changes) && !table.apply(&changes));
        assert_eq!(
            (number(&table), table.steps()),
            (vec![Some(2.0), Some(3.0)], [1, 0])
        );
        let first = table.id(0).clone();
        let new = table.add_row(Some(&first)).unwrap();
        assert_eq!(table.place(&new), Some(1));
        assert!(table.remove_row(&first) && !table.remove_row(&first));
        assert_eq!(number(&table), [None, Some(3.0)]);
        assert!(table.undo() && table.undo() && table.undo() && !table.undo());
        assert!(!table.is_changed() && !table.reset());
        assert!(table.redo() && table.is_changed() && table.reset());
        assert_eq!(number(&table), [Some(1.5), None]);
        assert!(table.undo(), "a reset can be taken back");
        assert_eq!(number(&table), [Some(2.0), Some(3.0)]);
    }

    #[test]
    fn faults_and_limits_are_refused() {
        let twice = vec![column("a", Editor::Text), column("a", Editor::Text)];
        let error = EntryTable::new(twice, Vec::new()).err();
        assert!(matches!(error, Some(ModelError::DuplicateId { .. })));
        let error = EntryTable::read(columns(), &[&["a", "x"]]).err();
        assert_eq!(error, Some(ModelError::InvalidNumber { index: 1 }));
        let wide = EntryTable::read(columns(), &[&["a", "1", "2"]]).err();
        assert_eq!(wide, Some(ModelError::PasteShape));
        let full = vec![Vec::new(); MOST_ENTRY_ROWS];
        let mut full = EntryTable::new(columns(), full).unwrap();
        assert_eq!(full.add_row(None), None);
        assert!(EntryTable::new(columns(), vec![Vec::new(); MOST_ENTRY_ROWS + 1]).is_err());
    }
}
