//! `BlockTable`: the cells of a table in a document.

use std::ops::Range;

use super::super::rich::RichText;

/// Where the text of a column stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CellAlign {
    /// Where the language begins its lines.
    #[default]
    Start,
    /// In the middle.
    Center,
    /// Where the language ends its lines, as for numbers.
    End,
}

/// A table whose first row is its header. Every row has the same number of cells, at least one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockTable {
    rows: Vec<Vec<RichText>>,
    align: Vec<CellAlign>,
}

impl BlockTable {
    /// A table of these rows, the first being the header. Short rows get empty cells, so one long row among
    /// many short ones makes a table that is far larger than what was given.
    ///
    /// Before this takes rows from a file or a network, compare their number times the longest of them with
    /// [`BlockLimits::table_cells`](super::BlockLimits::table_cells).
    pub fn new(mut rows: Vec<Vec<RichText>>) -> BlockTable {
        if rows.is_empty() {
            rows.push(Vec::new());
        }
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0).max(1);
        for row in &mut rows {
            for cell in row.iter_mut() {
                if cell.text().contains(['\n', '\r']) {
                    *cell = cell.one_line();
                }
            }
            row.resize(columns, RichText::default());
        }
        BlockTable {
            rows,
            align: vec![CellAlign::Start; columns],
        }
    }

    /// Where the text of the columns stands, from the first one on.
    pub fn aligned(mut self, align: &[CellAlign]) -> BlockTable {
        for (own, new) in self.align.iter_mut().zip(align) {
            *own = *new;
        }
        self
    }

    /// Where the text of a column stands.
    pub fn align(&self, column: usize) -> CellAlign {
        self.align.get(column).copied().unwrap_or_default()
    }

    /// Changes where the text of a column stands.
    pub fn set_align(&mut self, column: usize, align: CellAlign) {
        if let Some(own) = self.align.get_mut(column) {
            *own = align;
        }
    }

    /// An empty table with a header.
    pub fn empty(columns: usize, rows: usize) -> BlockTable {
        BlockTable::new(vec![vec![RichText::default(); columns.max(1)]; rows + 1])
    }

    /// How many rows there are, with the header.
    pub fn rows(&self) -> usize {
        self.rows.len()
    }

    /// How many columns there are.
    pub fn columns(&self) -> usize {
        self.rows.first().map_or(0, Vec::len)
    }

    /// A cell; row 0 is the header.
    pub fn cell(&self, row: usize, column: usize) -> Option<&RichText> {
        self.rows.get(row)?.get(column)
    }

    /// Writes a cell; line breaks become spaces.
    pub fn set_cell(&mut self, row: usize, column: usize, text: &RichText) {
        if let Some(cell) = self.rows.get_mut(row).and_then(|r| r.get_mut(column)) {
            *cell = text.one_line();
        }
    }

    /// Puts an empty row before the row `at`, never above the header.
    pub fn insert_row(&mut self, at: usize) {
        let row = vec![RichText::default(); self.columns()];
        self.rows.insert(at.clamp(1, self.rows.len()), row);
    }

    /// Takes a row away; the header stays.
    pub fn remove_row(&mut self, at: usize) -> bool {
        let there = at > 0 && at < self.rows.len();
        if there {
            self.rows.remove(at);
        }
        there
    }

    /// Puts an empty column before the column `at`.
    pub fn insert_column(&mut self, at: usize) {
        self.align
            .insert(at.min(self.align.len()), CellAlign::Start);
        for row in &mut self.rows {
            row.insert(at.min(row.len()), RichText::default());
        }
    }

    /// Takes a column away; the last one stays.
    pub fn remove_column(&mut self, at: usize) -> bool {
        let there = self.columns() > 1 && at < self.columns();
        if there {
            self.align.remove(at);
            for row in &mut self.rows {
                row.remove(at);
            }
        }
        there
    }

    /// The cells row by row, or column by column.
    pub(super) fn lines(&self, columns: bool) -> Vec<Vec<RichText>> {
        if columns {
            let column = |at: usize| self.rows.iter().map(|row| row[at].clone()).collect();
            (0..self.columns()).map(column).collect()
        } else {
            self.rows.clone()
        }
    }

    /// Puts other rows or columns in place of some. `None`, and nothing is different, if the header
    /// or the last column would go.
    pub(super) fn replace_lines(
        &mut self,
        columns: bool,
        range: Range<usize>,
        new: &[Vec<RichText>],
        align: &[CellAlign],
    ) -> Option<()> {
        let count = if columns { self.columns() } else { self.rows() };
        let whole = columns && range.len() == count && new.is_empty();
        if range.start > range.end
            || range.end > count
            || range.start < usize::from(!columns)
            || whole
        {
            return None;
        }
        let cell = |line: &Vec<RichText>, at: usize| {
            line.get(at).map(RichText::one_line).unwrap_or_default()
        };
        if columns {
            let sides = (0..new.len()).map(|at| align.get(at).copied().unwrap_or_default());
            self.align.splice(range.clone(), sides);
            for (at, row) in self.rows.iter_mut().enumerate() {
                row.splice(range.clone(), new.iter().map(|line| cell(line, at)));
            }
        } else {
            let width = self.columns();
            let new = new.iter();
            let new = new.map(|line| (0..width).map(|at| cell(line, at)).collect::<Vec<_>>());
            self.rows.splice(range, new);
        }
        Some(())
    }

    /// Bytes of all cells.
    /// All cells, row by row.
    pub(super) fn cells(&self) -> impl Iterator<Item = &RichText> {
        self.rows.iter().flatten()
    }

    pub(super) fn bytes(&self) -> usize {
        self.rows.iter().flatten().map(RichText::bytes).sum()
    }
}
