//! Entry into a block of cells as in a spreadsheet: fill, clear and paste (`range-entry`). Each gives
//! one list of proposed changes, or an error and no change.

use super::edit::{lines_of, propose};
use super::{Aggregate, CellChange, CellValue, ColumnSpec, Decimal, RowSource};
use crate::model::base::{Id, ModelError};
use crate::model::export::ReadLimits;
use crate::model::time::Date;

/// A block of cells by two of its corners, each a row and a column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellBlock {
    /// The corner where the user began.
    pub from: (Id, Id),
    /// The corner across from it.
    pub to: (Id, Id),
}

/// Where a fill goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toward {
    /// To later rows.
    Down,
    /// To earlier rows.
    Up,
    /// To later columns.
    Right,
    /// To earlier columns.
    Left,
}

/// How a row of values goes on.
enum Step {
    /// By the same difference, exactly.
    Exact(Decimal),
    /// By the same number of days.
    Days(i64),
    /// By starting over.
    Again,
}

fn difference(a: Decimal, b: Decimal) -> Option<Decimal> {
    let minus = Decimal::new(a.mantissa().checked_neg()?, a.scale()).ok()?;
    b.checked_add(minus).ok()
}

/// The common step of two or more values, if there is one.
fn step_of(seeds: &[CellValue]) -> Step {
    let exact: Option<Vec<Decimal>> = seeds.iter().map(CellValue::exact).collect();
    if let Some(exact) = exact {
        let mut steps = exact.windows(2).map(|w| difference(w[0], w[1]));
        if let Some(Some(first)) = steps.next()
            && steps.all(|s| s.is_some_and(|s| s.compare(first).is_eq()))
        {
            return Step::Exact(first);
        }
        return Step::Again;
    }
    let day = |v: &CellValue| match v {
        CellValue::Date(date) => Some(date.day_number()),
        _ => None,
    };
    let days: Option<Vec<i64>> = seeds.iter().map(day).collect();
    if let Some(days) = days {
        let mut steps = days.windows(2).map(|w| w[1] - w[0]);
        if let Some(first) = steps.next()
            && steps.all(|s| s == first)
        {
            return Step::Days(first);
        }
    }
    Step::Again
}

/// The `count` values after `seeds`: two or more numbers or dates with the same step go on by it,
/// anything else starts over.
fn continued(seeds: &[CellValue], count: usize) -> Result<Vec<CellValue>, ModelError> {
    let Some(last) = seeds.last() else {
        return Ok(Vec::new());
    };
    let step = step_of(seeds);
    let whole = seeds.iter().all(|v| matches!(v, CellValue::Integer(_)));
    let mut out: Vec<CellValue> = Vec::with_capacity(count);
    for at in 0..count {
        let before = out.last().unwrap_or(last);
        let next = match (&step, before) {
            (Step::Exact(step), value) => {
                let value = value.exact().ok_or(ModelError::Overflow)?;
                let sum = value.checked_add(*step)?;
                if whole {
                    let sum = i64::try_from(sum.mantissa());
                    CellValue::Integer(sum.map_err(|_| ModelError::Overflow)?)
                } else {
                    CellValue::Decimal(sum)
                }
            }
            (Step::Days(step), CellValue::Date(date)) => {
                let day = date.day_number().checked_add(*step);
                let date = day.and_then(Date::from_day_number);
                CellValue::Date(date.ok_or(ModelError::Overflow)?)
            }
            _ => seeds[at % seeds.len()].clone(),
        };
        out.push(next);
    }
    Ok(out)
}

/// Continues the first `seeds` rows or columns of a block over the rest of it.
///
/// `rows` and `columns` are the whole block in the order it is shown, with the seeds at the end that
/// the fill comes from: the top for [`Toward::Down`], the bottom for [`Toward::Up`], and likewise for
/// columns. Two or more numbers or dates with the same step go on by it; other values are repeated.
/// A value that goes into another column is read by the editor of that column.
///
/// # Errors
///
/// [`ModelError::PasteShape`] for a column that cannot be edited and for a block without seeds,
/// [`ModelError::InvalidNumber`] for a value that a column cannot read, and [`ModelError::Overflow`].
pub fn fill(
    source: &impl RowSource,
    rows: &[usize],
    columns: &[&ColumnSpec],
    seeds: usize,
    toward: Toward,
) -> Result<Vec<CellChange>, ModelError> {
    let vertical = matches!(toward, Toward::Down | Toward::Up);
    let back = matches!(toward, Toward::Up | Toward::Left);
    let length = if vertical { rows.len() } else { columns.len() };
    if seeds == 0 || seeds > length {
        return Err(ModelError::PasteShape);
    }
    // The position along the fill, counted from the end that it comes from.
    let along = |step: usize| if back { length - 1 - step } else { step };
    let lanes = if vertical { columns.len() } else { rows.len() };
    let mut out = Vec::new();
    for lane in 0..lanes {
        let place = |step: usize| {
            if vertical {
                (rows[along(step)], columns[lane])
            } else {
                (rows[lane], columns[along(step)])
            }
        };
        let values = (0..seeds).map(|step| {
            let (row, column) = place(step);
            source.value(row, &column.id)
        });
        let values: Vec<CellValue> = values.collect();
        for (step, value) in continued(&values, length - seeds)?.into_iter().enumerate() {
            let (row, column) = place(seeds + step);
            let editor = column.editor.ok_or(ModelError::PasteShape)?;
            let after = if vertical {
                value
            } else {
                let index = lane * length + along(seeds + step);
                let read = editor.read(&value.to_string());
                read.ok_or(ModelError::InvalidNumber { index })?
            };
            push(source, row, column, after, &mut out);
        }
    }
    Ok(out)
}

fn push(
    source: &impl RowSource,
    row: usize,
    column: &ColumnSpec,
    after: CellValue,
    out: &mut Vec<CellChange>,
) {
    let before = source.value(row, &column.id);
    if before != after {
        out.push(CellChange {
            row: source.id(row).clone(),
            column: column.id.clone(),
            before,
            after,
        });
    }
}

/// Empties every cell of a block.
///
/// # Errors
///
/// [`ModelError::PasteShape`] for a column that cannot be edited.
pub fn clear(
    source: &impl RowSource,
    rows: &[usize],
    columns: &[&ColumnSpec],
) -> Result<Vec<CellChange>, ModelError> {
    if columns.iter().any(|c| c.editor.is_none()) {
        return Err(ModelError::PasteShape);
    }
    let mut out = Vec::new();
    for &row in rows {
        for column in columns {
            push(source, row, column, CellValue::Missing, &mut out);
        }
    }
    Ok(out)
}

/// What a block of cells holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockFacts {
    /// How many cells have a value.
    pub filled: usize,
    /// The sum, where every value is a number and the sum fits.
    pub sum: Option<CellValue>,
    /// The mean, where there is a sum.
    pub mean: Option<CellValue>,
}

/// Counts the values of a block and adds them up.
pub fn block_facts(source: &impl RowSource, rows: &[usize], columns: &[&ColumnSpec]) -> BlockFacts {
    let all = rows
        .iter()
        .flat_map(|&row| columns.iter().map(move |c| source.value(row, &c.id)));
    let values: Vec<CellValue> = all.filter(|value| !value.is_missing()).collect();
    let numbers = values
        .iter()
        .all(|v| v.exact().is_some() || matches!(v, CellValue::Float(_)));
    let present: Vec<&CellValue> = values.iter().filter(|_| numbers).collect();
    let of = |aggregate: Aggregate| {
        let value = aggregate.of_present(&present).ok();
        value.filter(|value| !present.is_empty() && !value.is_missing())
    };
    let sum = of(Aggregate::Sum);
    BlockFacts {
        filled: values.len(),
        mean: sum.as_ref().and_then(|_| of(Aggregate::Mean)),
        sum,
    }
}

/// Pastes text over a block of `size` rows and columns.
///
/// `rows` and `columns` hold every row and column from the first one of the block on. A text whose
/// shape fits into the block a whole number of times is repeated until the block is full; any other is
/// pasted once, as [`paste`](super::paste) does.
///
/// # Errors
///
/// Those of [`paste`](super::paste).
pub fn paste_over(
    source: &impl RowSource,
    rows: &[usize],
    columns: &[&ColumnSpec],
    size: [usize; 2],
    text: &str,
    limits: ReadLimits,
) -> Result<Vec<CellChange>, ModelError> {
    let lines = lines_of(text, limits)?;
    let (height, width) = (lines.len(), lines.first().map_or(0, Vec::len));
    let fits =
        height > 0 && width > 0 && size[0].is_multiple_of(height) && size[1].is_multiple_of(width);
    let shape = if fits { size } else { [height, width] };
    // The block may be far larger than its text, so the limit counts the cells that are filled.
    if shape[0].saturating_mul(shape[1]) > limits.cells {
        return Err(ModelError::LimitExceeded { limit: "cells" });
    }
    propose(source, rows, columns, &lines, shape)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::grid::Editor;

    struct Rows {
        ids: Vec<Id>,
        cells: Vec<[&'static str; 3]>,
    }

    const EDITORS: [Editor; 3] = [Editor::Integer, Editor::Decimal, Editor::Date];

    impl RowSource for Rows {
        fn len(&self) -> usize {
            self.ids.len()
        }
        fn id(&self, row: usize) -> &Id {
            &self.ids[row]
        }
        fn value(&self, row: usize, column: &Id) -> CellValue {
            let at: usize = column.as_str().parse().unwrap();
            EDITORS[at % 3].read(self.cells[row][at]).unwrap()
        }
    }

    fn source() -> Rows {
        let cells = vec![
            ["1", "0.5", "2026-01-30"],
            ["3", "0.75", "2026-01-31"],
            ["", "9", ""],
            ["8", "", ""],
        ];
        let ids = ["a", "b", "c", "d"].map(Id::new).into();
        Rows { ids, cells }
    }

    fn columns() -> Vec<ColumnSpec> {
        let column = |at: usize| ColumnSpec {
            id: Id::new(at.to_string()),
            title: at.to_string(),
            width: 80.0,
            editor: Some(EDITORS[at]),
            aggregate: None,
        };
        (0..3).map(column).collect()
    }

    fn seen(changes: Result<Vec<CellChange>, ModelError>) -> Vec<String> {
        let line = |c: &CellChange| format!("{}{}={}", c.row, c.column, c.after);
        changes.unwrap().iter().map(line).collect()
    }

    #[test]
    fn rge001_numbers_and_dates_with_a_step_go_on() {
        let (source, all) = (source(), columns());
        let all: Vec<&ColumnSpec> = all.iter().collect();
        let down = fill(&source, &[0, 1, 2, 3], &all, 2, Toward::Down);
        let wanted = [
            "c0=5",
            "d0=7",
            "c1=1.00",
            "d1=1.25",
            "c2=2026-02-01",
            "d2=2026-02-02",
        ];
        assert_eq!(seen(down), wanted);
        let up = fill(&source, &[2, 0, 1], &all[..1], 2, Toward::Up);
        assert_eq!(seen(up), ["c0=-1"], "from the bottom to the top");
    }

    #[test]
    fn rge002_other_values_start_over() {
        let (source, all) = (source(), columns());
        let all: Vec<&ColumnSpec> = all.iter().collect();
        let one = fill(&source, &[0, 1, 2], &all, 1, Toward::Down);
        let wanted = [
            "b0=1",
            "c0=1",
            "b1=0.5",
            "c1=0.5",
            "b2=2026-01-30",
            "c2=2026-01-30",
        ];
        assert_eq!(seen(one), wanted);
        // 1, 3 and nothing have no step.
        let mixed = fill(&source, &[0, 1, 2, 3], &all[..1], 3, Toward::Down);
        assert_eq!(seen(mixed), ["d0=1"]);
    }

    #[test]
    fn rge003_a_fill_across_is_read_by_each_column() {
        let (source, all) = (source(), columns());
        let all: Vec<&ColumnSpec> = all.iter().collect();
        let right = fill(&source, &[0, 3], &all[..2], 1, Toward::Right);
        assert_eq!(seen(right), ["a1=1", "d1=8"]);
        let left = fill(&source, &[0], &all[..2], 1, Toward::Left);
        assert_eq!(left, Err(ModelError::InvalidNumber { index: 0 }));
        let mut fixed = columns();
        fixed[1].editor = None;
        let fixed: Vec<&ColumnSpec> = fixed.iter().collect();
        let none = fill(&source, &[0, 1], &fixed, 1, Toward::Down);
        assert_eq!(none, Err(ModelError::PasteShape));
        assert_eq!(clear(&source, &[0], &fixed), Err(ModelError::PasteShape));
        for seeds in [0, 3] {
            let none = fill(&source, &[0, 1], &all, seeds, Toward::Down);
            assert_eq!(none, Err(ModelError::PasteShape));
        }
    }

    #[test]
    fn rge004_a_step_past_the_end_is_an_error() {
        let ids: Vec<Id> = (0..3).map(|n| Id::new(n.to_string())).collect();
        let cells = vec![
            ["9223372036854775805", "", "9999-12-29"],
            ["9223372036854775806", "", "9999-12-30"],
            ["", "", ""],
        ];
        let source = Rows { ids, cells };
        let all = columns();
        for column in [&all[0], &all[2]] {
            assert!(fill(&source, &[0, 1, 2], &[column], 2, Toward::Down).is_ok());
            let far = fill(&source, &[0, 1, 2, 2], &[column], 2, Toward::Down);
            assert_eq!(far, Err(ModelError::Overflow));
        }
    }

    #[test]
    fn rge006_a_block_is_counted_and_added_up() {
        let (source, all) = (source(), columns());
        let all: Vec<&ColumnSpec> = all.iter().collect();
        let facts = block_facts(&source, &[0, 1, 2], &all[..2]);
        assert_eq!(facts.filled, 5);
        assert_eq!(facts.sum.unwrap().to_string(), "14.25");
        let dates = block_facts(&source, &[0, 1], &all);
        assert_eq!((dates.filled, dates.sum, dates.mean), (6, None, None));
        assert_eq!(block_facts(&source, &[2], &all[2..]), BlockFacts::default());
    }

    #[test]
    fn rge005_a_paste_fills_the_block_it_fits_into() {
        let (source, all) = (source(), columns());
        let all: Vec<&ColumnSpec> = all.iter().collect();
        let over = |size, text: &str| {
            let limits = ReadLimits::default();
            paste_over(&source, &[0, 1, 2, 3], &all, size, text, limits)
        };
        assert_eq!(seen(over([3, 1], "4")), ["a0=4", "b0=4", "c0=4"]);
        let twice = over([4, 2], "4\t6\n5\t7");
        let wanted = [
            "a0=4", "a1=6", "b0=5", "b1=7", "c0=4", "c1=6", "d0=5", "d1=7",
        ];
        assert_eq!(seen(twice), wanted);
        assert_eq!(seen(over([3, 1], "4\n5")), ["a0=4", "b0=5"], "does not fit");
        assert_eq!(over([1, 1], "1\t1\t\t"), Err(ModelError::PasteShape));
        let few = ReadLimits {
            cells: 2,
            ..ReadLimits::default()
        };
        let many = paste_over(&source, &[0, 1, 2], &all, [3, 1], "4", few);
        assert_eq!(many.unwrap_err().code(), "limit_exceeded");
        assert_eq!(seen(clear(&source, &[2, 3], &all[..2])), ["c1=", "d0="]);
    }
}
