//! Tables: texts in rows and columns.

mod joint;

use std::ops::RangeInclusive;

use super::{CanvasColor, CanvasFont, TEXT, TextAlign};
use crate::model::base::ModelError;

mod exchange;
mod notes;
#[cfg(test)]
mod tests;

pub use exchange::{cells_from_text, cells_to_text};
pub use notes::{notes_to_table, table_to_notes};

/// The most rows of a table.
const ROWS: usize = 500;
/// The most columns of a table.
const COLUMNS: usize = 50;
/// The most cells of a table.
const CELLS: usize = 4_000;
/// The most bytes of all texts of a table together.
const TEXTS: usize = 1_000_000;
/// The least height of a row and the least width of a column, in points of the drawing.
const LEAST: [f32; 2] = [24.0, 32.0];
/// The largest height of a row and the largest width of a column.
const MOST: f32 = 4_000.0;
/// The height of a new row and the width of a new column.
const FRESH: [f32; 2] = [40.0, 160.0];

/// The two directions of a table. As a number, it is the place of the direction in a pair of row and
/// column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TableAxis {
    /// Its rows, from top to bottom.
    Rows = 0,
    /// Its columns, from left to right.
    Columns = 1,
}

/// A cell: a text and its look.
#[derive(Clone, Debug, PartialEq)]
pub struct TableCell {
    /// The text, with a line feed between lines.
    pub text: String,
    /// The color behind the text; without one it is that of the table.
    pub fill: Option<CanvasColor>,
    /// Where lines begin.
    pub align: TextAlign,
    /// Whether the letters are bold.
    pub bold: bool,
}

impl Default for TableCell {
    fn default() -> TableCell {
        TableCell::new("")
    }
}

impl TableCell {
    /// A text that begins at the left.
    pub fn new(text: impl Into<String>) -> TableCell {
        TableCell {
            text: text.into(),
            fill: None,
            align: TextAlign::Left,
            bold: false,
        }
    }
}

/// Cells that lie side by side, from the first row and column to the last ones, which belong to them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CellRange {
    /// The first row and column.
    pub from: [usize; 2],
    /// The last row and column.
    pub to: [usize; 2],
}

impl CellRange {
    /// The cells between two of them, in any order.
    pub fn new(a: [usize; 2], b: [usize; 2]) -> CellRange {
        CellRange {
            from: [a[0].min(b[0]), a[1].min(b[1])],
            to: [a[0].max(b[0]), a[1].max(b[1])],
        }
    }

    /// One cell, as row and column.
    pub fn one(at: [usize; 2]) -> CellRange {
        CellRange::new(at, at)
    }

    /// Its rows or columns.
    pub fn along(&self, axis: TableAxis) -> RangeInclusive<usize> {
        self.from[axis as usize]..=self.to[axis as usize]
    }

    /// How many rows or columns it has.
    pub fn count(&self, axis: TableAxis) -> usize {
        self.to[axis as usize] - self.from[axis as usize] + 1
    }

    /// Whether a cell is in it.
    pub fn contains(&self, at: [usize; 2]) -> bool {
        self.meets(&CellRange::one(at))
    }

    /// Whether both have a cell in common.
    pub fn meets(&self, other: &CellRange) -> bool {
        [0, 1]
            .iter()
            .all(|&i| self.from[i] <= other.to[i] && other.from[i] <= self.to[i])
    }

    /// The least range that holds both.
    #[must_use]
    pub fn with(&self, other: &CellRange) -> CellRange {
        CellRange {
            from: [0, 1].map(|i| self.from[i].min(other.from[i])),
            to: [0, 1].map(|i| self.to[i].max(other.to[i])),
        }
    }

    /// Its cells, row by row.
    pub fn cells(self) -> impl Iterator<Item = [usize; 2]> {
        self.along(TableAxis::Rows).flat_map(move |row| {
            self.along(TableAxis::Columns)
                .map(move |column| [row, column])
        })
    }

    fn single(&self) -> bool {
        self.from == self.to
    }
}

/// A table of texts. It has one row and one column at least; cells that lie side by side can be merged
/// into one. The text of merged cells is that of the first one.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// The least heights of the rows and the widths of the columns, in points of the drawing.
    sizes: [Vec<f32>; 2],
    cells: Vec<Vec<TableCell>>,
    /// Merged cells, which do not meet.
    merged: Vec<CellRange>,
    /// Whether the first row and the first column hold names.
    heads: [bool; 2],
    /// The font of all texts.
    pub font: CanvasFont,
    /// The size of the letters, in points of the drawing.
    pub letters: f32,
}

/// An empty table of four rows and three columns with names in the first row.
impl Default for Table {
    fn default() -> Table {
        Table::sized(4, 3)
    }
}

fn limit() -> ModelError {
    ModelError::LimitExceeded {
        limit: "canvas_table",
    }
}

/// Refuses more rows and columns than the limits allow, and none at all.
fn room(rows: usize, columns: usize) -> Result<(), ModelError> {
    if rows == 0 || columns == 0 {
        return Err(ModelError::InvalidDomain);
    }
    if rows > ROWS || columns > COLUMNS || rows * columns > CELLS {
        return Err(limit());
    }
    Ok(())
}

fn sized(axis: usize, size: f32) -> f32 {
    if size.is_finite() {
        size.clamp(LEAST[axis], MOST)
    } else {
        FRESH[axis]
    }
}

impl Table {
    /// The size that a new one has, in points of the drawing.
    pub const USUAL: [f32; 2] = [480.0, 160.0];

    fn sized(rows: usize, columns: usize) -> Table {
        Table {
            sizes: [vec![FRESH[0]; rows], vec![FRESH[1]; columns]],
            cells: vec![vec![TableCell::default(); columns]; rows],
            merged: Vec::new(),
            heads: [true, false],
            font: CanvasFont::Plain,
            letters: 16.0,
        }
    }

    /// An empty table with names in the first row.
    ///
    /// # Errors
    ///
    /// No row or no column, or more than 500 rows, 50 columns or 4,000 cells.
    pub fn new(rows: usize, columns: usize) -> Result<Table, ModelError> {
        room(rows, columns)?;
        Ok(Table::sized(rows, columns))
    }

    /// A table of these texts, row by row. Rows that are shorter than the longest one end with empty
    /// cells.
    ///
    /// # Errors
    ///
    /// As [`Table::new`], and texts that are too long.
    pub fn of_texts(
        rows: impl IntoIterator<Item = impl IntoIterator<Item = impl Into<String>>>,
    ) -> Result<Table, ModelError> {
        let mut cells: Vec<Vec<TableCell>> = Vec::new();
        for row in rows {
            // One more than allowed is enough to be refused.
            let row = row.into_iter().take(COLUMNS + 1).map(TableCell::new);
            cells.push(row.collect());
            if cells.len() > ROWS {
                break;
            }
        }
        Table::of_cells(cells)
    }

    /// A table of these cells, as [`Table::of_texts`].
    ///
    /// # Errors
    ///
    /// As [`Table::of_texts`].
    pub fn of_cells(mut cells: Vec<Vec<TableCell>>) -> Result<Table, ModelError> {
        let columns = cells.iter().map(Vec::len).max().unwrap_or_default();
        let rows = cells.len();
        room(rows, columns)?;
        for row in &mut cells {
            row.resize(columns, TableCell::default());
        }
        let table = Table {
            cells,
            ..Table::sized(rows, columns)
        };
        table.check()?;
        Ok(table)
    }

    /// Refuses more than the limits allow.
    pub(super) fn check(&self) -> Result<(), ModelError> {
        let texts = || self.cells.iter().flatten().map(|cell| cell.text.len());
        if texts().any(|len| len > TEXT) || texts().sum::<usize>() > TEXTS {
            return Err(limit());
        }
        if !(1.0..=1_000.0).contains(&self.letters) {
            return Err(ModelError::InvalidDomain);
        }
        Ok(())
    }

    /// How many rows or columns there are.
    pub fn count(&self, axis: TableAxis) -> usize {
        self.sizes[axis as usize].len()
    }

    /// All cells.
    pub fn all(&self) -> CellRange {
        let to = [TableAxis::Rows, TableAxis::Columns].map(|axis| self.count(axis) - 1);
        CellRange { from: [0; 2], to }
    }

    /// The least heights of the rows, or the widths of the columns, in points of the drawing. A row is
    /// higher where its texts need it.
    pub fn sizes(&self, axis: TableAxis) -> &[f32] {
        &self.sizes[axis as usize]
    }

    /// The width and the height that the table has before its texts are measured, in points of the
    /// drawing.
    pub fn extent(&self) -> [f32; 2] {
        [1, 0].map(|i| self.sizes[i].iter().sum())
    }

    /// Sets the least height of a row or the width of a column. Gives whether it changed.
    pub fn set_size(&mut self, axis: TableAxis, at: usize, size: f32) -> bool {
        let axis = axis as usize;
        let size = sized(axis, size);
        match self.sizes[axis].get_mut(at) {
            Some(old) if *old != size => {
                *old = size;
                true
            }
            _ => false,
        }
    }

    /// Whether the first row, or the first column, holds names.
    pub fn has_head(&self, axis: TableAxis) -> bool {
        self.heads[axis as usize]
    }

    /// Sets whether the first row, or the first column, holds names.
    pub fn set_head(&mut self, axis: TableAxis, on: bool) {
        self.heads[axis as usize] = on;
    }

    /// Whether a cell holds a name.
    pub fn is_head(&self, at: [usize; 2]) -> bool {
        let first = self.owner(at).from;
        [0, 1].iter().any(|&i| self.heads[i] && first[i] == 0)
    }

    /// The cell of a row and a column. One that a merged cell covers is empty.
    pub fn cell(&self, [row, column]: [usize; 2]) -> Option<&TableCell> {
        self.cells.get(row)?.get(column)
    }

    /// The merged cells.
    pub fn merged(&self) -> &[CellRange] {
        &self.merged
    }

    /// The merged cells that a cell belongs to, or the cell alone.
    pub fn owner(&self, at: [usize; 2]) -> CellRange {
        let own = self.merged.iter().find(|range| range.contains(at));
        own.copied().unwrap_or(CellRange::one(at))
    }

    /// The least range that holds these cells and cuts no merged ones. It ends where the table does.
    #[must_use]
    pub fn whole(&self, range: CellRange) -> CellRange {
        let last = self.all().to;
        let mut out = CellRange {
            from: [0, 1].map(|i| range.from[i].min(last[i])),
            to: [0, 1].map(|i| range.to[i].min(last[i])),
        };
        loop {
            let meets = self.merged.iter().filter(|m| m.meets(&out));
            let more = meets.fold(out, |all, m| all.with(m));
            if more == out {
                return out;
            }
            out = more;
        }
    }

    /// Takes over all cells and merged cells of a file at once. `None` where the cells do not fit the
    /// rows and columns, or merged cells lie over each other.
    pub(super) fn filled(
        mut self,
        cells: Vec<Vec<TableCell>>,
        merged: Vec<CellRange>,
    ) -> Option<Table> {
        let [rows, columns] = [TableAxis::Rows, TableAxis::Columns].map(|axis| self.count(axis));
        if cells.len() != rows || cells.iter().any(|row| row.len() != columns) {
            return None;
        }
        self.cells = cells;
        let mut taken = vec![false; rows * columns];
        for range in merged.into_iter().filter(|range| !range.single()) {
            for at in range.cells() {
                let taken = taken.get_mut(at[0] * columns + at[1])?;
                if std::mem::replace(taken, true) {
                    return None;
                }
                // Merged cells hold one text, that of the first one.
                if at != range.from {
                    self.cells.get_mut(at[0])?.get_mut(at[1])?.text.clear();
                }
            }
            self.merged.push(range);
        }
        self.check().ok()?;
        Some(self)
    }

    /// Changes the cells of a range that are not covered. Nothing changes where a text would become too
    /// long. Gives whether something did.
    pub fn change(&mut self, range: CellRange, mut f: impl FnMut(&mut TableCell)) -> bool {
        let mut new = self.clone();
        for at in new.whole(range).cells() {
            if new.owner(at).from == at {
                f(&mut new.cells[at[0]][at[1]]);
            }
        }
        self.take(new)
    }

    /// Takes over the changed table if the limits allow it and it differs.
    fn take(&mut self, new: Table) -> bool {
        let takes = new != *self && new.check().is_ok();
        if takes {
            *self = new;
        }
        takes
    }

    /// Writes the text of a cell, or of the merged cell that covers it. Gives whether it changed.
    pub fn write(&mut self, at: [usize; 2], text: &str) -> bool {
        let last = self.all().to;
        if at[0] > last[0] || at[1] > last[1] {
            return false;
        }
        let at = self.owner(at).from;
        self.change(CellRange::one(at), |cell| {
            // `change` goes over all of a merged cell, but only its first one is not covered.
            cell.text.clear();
            cell.text.push_str(text);
        })
    }

    /// Adds empty rows or columns before `at`, or at the end. They look like the one before them, or
    /// like the first one, and make merged cells larger that they fall into. Gives whether there was
    /// room for them.
    pub fn insert(&mut self, axis: TableAxis, at: usize, count: usize) -> bool {
        let i = axis as usize;
        let len = self.count(axis);
        let at = at.min(len);
        let mut now = [self.count(TableAxis::Rows), self.count(TableAxis::Columns)];
        now[i] = now[i].saturating_add(count.min(CELLS));
        if count == 0 || room(now[0], now[1]).is_err() {
            return false;
        }
        // What follows a row of names is not one of them.
        let like = match at.saturating_sub(1) {
            0 if self.heads[i] && len > 1 => 1,
            like => like,
        };
        let size = self.sizes[i][like];
        self.sizes[i].splice(at..at, std::iter::repeat_n(size, count));
        let blank = |cell: &TableCell| TableCell {
            text: String::new(),
            ..cell.clone()
        };
        match axis {
            TableAxis::Rows => {
                let row: Vec<TableCell> = self.cells[like].iter().map(blank).collect();
                self.cells.splice(at..at, vec![row; count]);
            }
            TableAxis::Columns => {
                for row in &mut self.cells {
                    let cell = blank(&row[like]);
                    row.splice(at..at, vec![cell; count]);
                }
            }
        }
        for range in &mut self.merged {
            if range.from[i] >= at {
                range.from[i] += count;
            }
            if range.to[i] >= at {
                range.to[i] += count;
            }
        }
        true
    }

    /// Takes rows or columns away. One of them stays always. The text of a merged cell stays as long
    /// as a part of the cell does. Gives whether something went.
    pub fn remove(&mut self, axis: TableAxis, from: usize, count: usize) -> bool {
        let i = axis as usize;
        let len = self.count(axis);
        let end = from.saturating_add(count).min(len);
        if from >= end || end - from == len {
            return false;
        }
        let gone = from..end;
        let merged = std::mem::take(&mut self.merged);
        for mut range in merged {
            let first = range.from;
            if gone.contains(&range.from[i]) {
                if range.to[i] < end {
                    continue;
                }
                // The first part that stays takes the text.
                let mut heir = first;
                heir[i] = end;
                let cell = std::mem::take(&mut self.cells[first[0]][first[1]]);
                self.cells[heir[0]][heir[1]] = cell;
                range.from[i] = end;
            }
            let shift = |v: usize| v - v.min(end).saturating_sub(from).min(end - from);
            let last = range.to[i];
            range.from[i] = shift(range.from[i]);
            // The last one that stays, if this one goes.
            range.to[i] = shift(last + 1) - 1;
            if !range.single() {
                self.merged.push(range);
            }
        }
        self.sizes[i].drain(gone.clone());
        match axis {
            TableAxis::Rows => {
                self.cells.drain(gone);
            }
            TableAxis::Columns => {
                for row in &mut self.cells {
                    row.drain(gone.clone());
                }
            }
        }
        true
    }

    /// Moves rows or columns so that they stand before the one that is at `to` now, or at the end.
    /// Merged cells stay whole: what belongs to them moves too, and nothing moves into them. Gives where
    /// the first of `from` is afterwards, or `None` if nothing moved.
    pub fn shift(
        &mut self,
        axis: TableAxis,
        from: RangeInclusive<usize>,
        to: usize,
    ) -> Option<usize> {
        let i = axis as usize;
        let len = self.count(axis);
        if from.is_empty() || *from.end() >= len {
            return None;
        }
        let asked = *from.start();
        let mut block = self.all();
        block.from[i] = asked;
        block.to[i] = *from.end();
        let block = self.whole(block);
        let (start, end) = (block.from[i], block.to[i] + 1);
        let mut to = to.min(len);
        // To the nearer edge of the merged cells that hang together there.
        let cut = self.merged.iter().find(|m| m.from[i] < to && to <= m.to[i]);
        if let Some(cut) = cut {
            let mut held = self.all();
            held.from[i] = cut.from[i];
            held.to[i] = cut.to[i];
            let held = self.whole(held);
            let (before, after) = (held.from[i], held.to[i] + 1);
            to = if to - before < after - to {
                before
            } else {
                after
            };
        }
        if (start..=end).contains(&to) {
            return None;
        }
        // The order of the old places in the new table.
        let mut order: Vec<usize> = (0..len).filter(|at| !(start..end).contains(at)).collect();
        let at = if to > start { to - (end - start) } else { to };
        order.splice(at..at, start..end);
        self.sizes[i] = order.iter().map(|&old| self.sizes[i][old]).collect();
        match axis {
            TableAxis::Rows => {
                let mut old = std::mem::take(&mut self.cells);
                self.cells = (order.iter())
                    .map(|&at| std::mem::take(&mut old[at]))
                    .collect();
            }
            TableAxis::Columns => {
                for row in &mut self.cells {
                    let mut old = std::mem::take(row);
                    *row = (order.iter())
                        .map(|&at| std::mem::take(&mut old[at]))
                        .collect();
                }
            }
        }
        let new = |old: usize| order.iter().position(|&o| o == old).unwrap_or(old);
        for range in &mut self.merged {
            range.from[i] = new(range.from[i]);
            range.to[i] = new(range.to[i]);
        }
        Some(new(asked))
    }

    /// Merges the cells of a range into one. Their texts stand below each other in it. Gives whether
    /// something changed.
    pub fn merge(&mut self, range: CellRange) -> bool {
        let range = self.whole(range);
        if range.single() || self.merged.contains(&range) {
            return false;
        }
        let mut new = self.clone();
        let mut texts = Vec::new();
        for [row, column] in range.cells() {
            let text = std::mem::take(&mut new.cells[row][column].text);
            if !text.trim().is_empty() {
                texts.push(text);
            }
        }
        new.cells[range.from[0]][range.from[1]].text = texts.join("\n");
        new.merged.retain(|m| !m.meets(&range));
        new.merged.push(range);
        self.take(new)
    }

    /// Takes merged cells apart that meet the range. Gives whether there were some.
    pub fn split(&mut self, range: CellRange) -> bool {
        let count = self.merged.len();
        let (gone, kept): (Vec<_>, Vec<_>) = (self.merged.drain(..)).partition(|m| m.meets(&range));
        self.merged = kept;
        for range in gone {
            let first = TableCell {
                text: String::new(),
                ..self.cells[range.from[0]][range.from[1]].clone()
            };
            for [row, column] in range.cells().skip(1) {
                self.cells[row][column] = first.clone();
            }
        }
        self.merged.len() != count
    }

    /// Writes texts into the cells from `at` on. The table grows where they need it, and merged cells
    /// come apart that they meet. One text alone goes into the cell as it is. Gives the cells that were
    /// written.
    ///
    /// # Errors
    ///
    /// More than the limits allow; the table stays as it was.
    pub fn paste(
        &mut self,
        at: [usize; 2],
        texts: &[Vec<String>],
    ) -> Result<CellRange, ModelError> {
        let wide = texts.iter().map(Vec::len).max().unwrap_or_default();
        if texts.is_empty() || wide == 0 {
            return Err(ModelError::InvalidDomain);
        }
        let last = self.all().to;
        let at = [at[0].min(last[0]), at[1].min(last[1])];
        let mut new = self.clone();
        let mut out = CellRange::one(at);
        if texts.len() == 1 && wide == 1 {
            out = new.owner(at);
            new.cells[out.from[0]][out.from[1]]
                .text
                .clone_from(&texts[0][0]);
        } else {
            let needs = [
                at[0].saturating_add(texts.len()),
                at[1].saturating_add(wide),
            ];
            for (axis, need) in [TableAxis::Rows, TableAxis::Columns].into_iter().zip(needs) {
                let now = new.count(axis);
                if need > now && !new.insert(axis, now, need - now) {
                    return Err(limit());
                }
            }
            out.to = [needs[0] - 1, needs[1] - 1];
            new.split(out);
            for (row, texts) in new.cells[at[0]..].iter_mut().zip(texts) {
                for (cell, text) in row[at[1]..].iter_mut().zip(texts) {
                    cell.text.clone_from(text);
                }
            }
        }
        new.check()?;
        *self = new;
        Ok(out)
    }

    /// The texts of a range, row by row. Covered cells are empty.
    pub fn texts(&self, range: CellRange) -> Vec<Vec<&str>> {
        let range = self.whole(range);
        self.cells[range.along(TableAxis::Rows)]
            .iter()
            .map(|row| {
                let cells = &row[range.along(TableAxis::Columns)];
                cells.iter().map(|cell| cell.text.as_str()).collect()
            })
            .collect()
    }
}
