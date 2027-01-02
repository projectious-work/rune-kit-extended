//! What a `DataGrid` knows about its cells.

use rune::Tx;

use super::map::{MarkMap, MarkPart, MarkShown};
use crate::model::base::Id;
use crate::model::grid::RowSource;
use crate::model::marks::{MarkAnchor, MarkSpot};
use crate::view::grid::{DataGrid, GridCells};

/// The cells of a `DataGrid` for a `MarkLayer`: a mark remembers the row and the column by their
/// identities, so it stays at its cell when rows are sorted, filtered or added and columns move.
#[must_use = "MarkLayer::map takes it"]
pub struct GridMarks<S, R> {
    cells: GridCells<S, R>,
}

impl<S: 'static, R: RowSource + 'static> GridMarks<S, R> {
    /// For this grid.
    pub fn new(grid: &DataGrid<S, R>) -> GridMarks<S, R> {
        GridMarks {
            cells: grid.cells(),
        }
    }

    fn cell(&self, s: &S, row: &Id, column: &Id) -> MarkPart {
        let [grid, line, cell] = self.cells.keys(s, row, column);
        let anchor = MarkAnchor::Cell {
            row: row.clone(),
            column: column.clone(),
        };
        MarkPart::new(anchor, grid).inside(line).inside(cell)
    }
}

impl<S: 'static, R: RowSource + 'static> MarkMap<S> for GridMarks<S, R> {
    fn parts(&self, s: &S, shown: &MarkShown<'_>) -> Vec<MarkPart> {
        let columns = self.cells.columns(s);
        let rows = shown.keys_in(self.cells.key(s));
        let rows = rows.filter_map(|key| self.cells.row(s, key));
        rows.flat_map(|row| {
            let cells = columns.iter().map(|column| self.cell(s, &row, column));
            cells.collect::<Vec<_>>()
        })
        .collect()
    }

    fn part(&self, s: &S, anchor: &MarkAnchor) -> Option<MarkPart> {
        match anchor {
            MarkAnchor::Cell { row, column } => Some(self.cell(s, row, column)),
            _ => None,
        }
    }

    fn has(&self, s: &S, anchor: &MarkAnchor) -> Option<bool> {
        match anchor {
            MarkAnchor::Cell { row, column } => self.cells.has(s, row, column),
            _ => None,
        }
    }

    fn reveal(&self, s: &mut S, spot: &MarkSpot, tx: &mut Tx) -> bool {
        match &spot.anchor {
            MarkAnchor::Cell { row, column } => self.cells.show(s, row, column, tx),
            _ => false,
        }
    }
}
