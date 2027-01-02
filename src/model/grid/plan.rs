//! `plan`: the rows of a table after filters, groups and sort; `facets`: the values of a column.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use super::config::{Prepared, contains};
use super::value::SortKey;
use super::{Aggregate, CellValue, ViewConfig};
use crate::model::base::{Id, ModelError};

/// The rows of the host.
pub trait RowSource {
    /// How many rows there are.
    fn len(&self) -> usize;

    /// Whether there are none.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The identity of the row at this position, which is below [`RowSource::len`].
    fn id(&self, row: usize) -> &Id;

    /// The value in a column, `Missing` where the row has none.
    fn value(&self, row: usize, column: &Id) -> CellValue;

    /// Whether the row is there. Only a grid whose rows a provider arranges asks this; it does not call
    /// `id` or `value` for a row that is not there.
    fn is_loaded(&self, row: usize) -> bool {
        let _ = row;
        true
    }

    /// The positions of the rows that are there, in order; only asked for a provider. A source that
    /// holds few of many rows names them itself, so that nothing looks at every position.
    fn loaded_positions(&self) -> Vec<usize> {
        (0..self.len()).filter(|&row| self.is_loaded(row)).collect()
    }

    /// The row that this one stands below in a table whose rows form a tree; none for a row at the
    /// top. Only a grid made with `DataGridState::tree` asks this.
    fn parent(&self, row: usize) -> Option<&Id> {
        let _ = row;
        None
    }

    /// The row that has an open editor, or none. A source that drops rows keeps this one.
    fn keep(&self, row: Option<&Id>) {
        let _ = row;
    }

    /// Whether a row that is not there could not be loaded, so that it is not on its way.
    fn is_failed(&self, row: usize) -> bool {
        let _ = row;
        false
    }
}

/// How the text of a user becomes a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Editor {
    /// Any text.
    Text,
    /// A whole number.
    Integer,
    /// An exact decimal number.
    Decimal,
    /// A measured number.
    Float,
    /// Yes or no.
    Boolean,
    /// A calendar date.
    Date,
}

/// A column of the host.
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnSpec {
    /// Its identity.
    pub id: Id,
    /// Its title.
    pub title: String,
    /// Its width in points until the user changes it.
    pub width: f32,
    /// How it is edited; `None` for a column that only shows.
    pub editor: Option<Editor>,
    /// What a group shows for it.
    pub aggregate: Option<Aggregate>,
}

impl ColumnSpec {
    /// A column that is only read and has no total.
    pub fn new(id: Id, title: impl Into<String>, width: f32) -> ColumnSpec {
        ColumnSpec {
            id,
            title: title.into(),
            width,
            editor: None,
            aggregate: None,
        }
    }
}

/// One line of the planned table.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PlanRow {
    /// A row of the source.
    Data {
        /// Its position in the source.
        row: usize,
    },
    /// The header of a group, before its rows or inner groups.
    Group {
        /// 0 for the outermost.
        depth: usize,
        /// The column that is grouped.
        column: Id,
        /// The value that the rows share.
        value: CellValue,
        /// How many rows it holds.
        count: usize,
        /// The aggregates of the columns that have one.
        aggregates: Vec<(Id, CellValue)>,
    },
}

/// The planned table.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RowPlan {
    /// The lines in order; empty for a provider, whose lines are its `count` rows.
    pub rows: Vec<PlanRow>,
    /// How many rows of the source passed the filters.
    pub count: usize,
    /// The aggregates of all rows that passed.
    pub totals: Vec<(Id, CellValue)>,
}

/// A value of a column and how many rows have it.
#[derive(Clone, Debug, PartialEq)]
pub struct Facet {
    /// The value; of equal numbers with other scales, the first.
    pub value: CellValue,
    /// How many rows have it.
    pub count: usize,
}

pub(super) fn unique<'a>(
    ids: impl Iterator<Item = &'a Id>,
) -> Result<BTreeSet<&'a Id>, ModelError> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
    }
    Ok(seen)
}

/// Checks the identities of the columns and of what the configuration names.
pub(super) fn check(columns: &[ColumnSpec], config: &ViewConfig) -> Result<(), ModelError> {
    let known = unique(columns.iter().map(|c| &c.id))?;
    unique(config.columns.iter().map(|c| &c.id))?;
    unique(config.group.iter())?;
    let named = (config.columns.iter().map(|c| &c.id))
        .chain(config.sort.iter().map(|s| &s.column))
        .chain(config.filters.iter().map(|f| &f.column))
        .chain(config.condition.tests().into_iter().map(|t| &t.column))
        .chain(&config.group);
    config.condition.check()?;
    match named.into_iter().find(|id| !known.contains(id)) {
        Some(id) => Err(ModelError::UnknownId { id: id.clone() }),
        None => Ok(()),
    }
}

/// The rows that pass the search, the condition and every filter, except those of the column `without`.
pub(super) fn passing(
    source: &impl RowSource,
    columns: &[ColumnSpec],
    config: &ViewConfig,
    without: Option<&Id>,
) -> Vec<usize> {
    let needle = config.search.to_lowercase();
    let hidden: BTreeSet<&Id> = config
        .columns
        .iter()
        .filter(|c| !c.visible)
        .map(|c| &c.id)
        .collect();
    let searched: Vec<&Id> = columns
        .iter()
        .map(|c| &c.id)
        .filter(|id| !hidden.contains(id))
        .collect();
    let found = |row| {
        needle.is_empty()
            || searched
                .iter()
                .any(|id| contains(&source.value(row, id), &needle))
    };
    let filters: Vec<_> = config
        .filters
        .iter()
        .filter(|f| Some(&f.column) != without)
        .map(|f| (&f.column, Prepared::new(&f.filter)))
        .collect();
    let condition = config.condition.prepared();
    let passes = |row| {
        filters
            .iter()
            .all(|(column, filter)| filter.accepts(&source.value(row, column)))
            && condition.accepts(&|id: &Id| source.value(row, id))
            && found(row)
    };
    (0..source.len()).filter(|&row| passes(row)).collect()
}

/// The plan of a provider, which filtered and sorted its rows already: its lines are the rows in their
/// order and are not listed, so that the work does not grow with the table. There are no groups and no
/// totals, because the grid does not know every row. The rows that are there are checked.
pub fn given(
    source: &impl RowSource,
    columns: &[ColumnSpec],
    config: &ViewConfig,
) -> Result<RowPlan, ModelError> {
    check(columns, config)?;
    let loaded = source.loaded_positions();
    unique(loaded.iter().map(|&row| source.id(row)))?;
    Ok(RowPlan {
        rows: Vec::new(),
        count: source.len(),
        totals: Vec::new(),
    })
}

/// The rows after filter, group and sort. Groups are in the order of the sort for their column, and
/// ascending without one.
pub fn plan(
    source: &impl RowSource,
    columns: &[ColumnSpec],
    config: &ViewConfig,
) -> Result<RowPlan, ModelError> {
    check(columns, config)?;
    unique((0..source.len()).map(|row| source.id(row)))?;
    let rows = passing(source, columns, config, None);
    let sorted = sorted(source, config, &rows);
    let mut out = RowPlan {
        count: rows.len(),
        totals: aggregates(source, columns, &rows)?,
        rows: Vec::with_capacity(rows.len()),
    };
    let maker = Maker {
        source,
        columns,
        group: &config.group,
    };
    maker.lines(&sorted, 0, &mut out.rows)?;
    Ok(out)
}

/// The rows in the order of the groups and the sort, each with the values that decide it.
pub(super) fn sorted(
    source: &impl RowSource,
    config: &ViewConfig,
    rows: &[usize],
) -> Vec<(Vec<SortKey>, usize)> {
    let descends = |id: &Id| config.sort.iter().any(|s| s.column == *id && s.descending);
    let groups = config.group.iter().map(|id| (id, descends(id)));
    let sorts = config
        .sort
        .iter()
        .filter(|s| !config.group.contains(&s.column));
    let keys: Vec<(&Id, bool)> = groups
        .chain(sorts.map(|s| (&s.column, s.descending)))
        .collect();
    // Each value is read once, not at every comparison.
    let mut sorted: Vec<(Vec<SortKey>, usize)> = rows
        .iter()
        .map(|&row| {
            (
                keys.iter()
                    .map(|(id, _)| SortKey::new(source.value(row, id)))
                    .collect(),
                row,
            )
        })
        .collect();
    sorted.sort_by(|(a, _), (b, _)| {
        let pairs = a.iter().zip(b).zip(&keys);
        pairs.fold(Ordering::Equal, |order, ((a, b), (_, down))| {
            order.then_with(|| a.compare_in(b, *down))
        })
    });
    sorted
}

pub(super) fn aggregates(
    source: &impl RowSource,
    columns: &[ColumnSpec],
    rows: &[usize],
) -> Result<Vec<(Id, CellValue)>, ModelError> {
    let with = columns.iter().filter_map(|c| Some((c, c.aggregate?)));
    with.map(|(column, aggregate)| {
        let values: Vec<_> = rows
            .iter()
            .map(|&row| source.value(row, &column.id))
            .collect();
        Ok((column.id.clone(), aggregate.of(&values)?))
    })
    .collect()
}

/// Turns sorted rows into lines.
struct Maker<'a, R> {
    source: &'a R,
    columns: &'a [ColumnSpec],
    group: &'a [Id],
}

impl<R: RowSource> Maker<'_, R> {
    /// Adds the lines of `rows`, whose first values are those of the groups.
    fn lines(
        &self,
        rows: &[(Vec<SortKey>, usize)],
        depth: usize,
        out: &mut Vec<PlanRow>,
    ) -> Result<(), ModelError> {
        let Some(column) = self.group.get(depth) else {
            out.extend(rows.iter().map(|(_, row)| PlanRow::Data { row: *row }));
            return Ok(());
        };
        let same = |a: &(Vec<SortKey>, usize), b: &(Vec<SortKey>, usize)| {
            a.0[depth].compare(&b.0[depth]) == Ordering::Equal
        };
        for part in rows.chunk_by(same) {
            let of: Vec<usize> = part.iter().map(|(_, row)| *row).collect();
            out.push(PlanRow::Group {
                depth,
                column: column.clone(),
                value: part[0].0[depth].value.clone(),
                count: part.len(),
                aggregates: aggregates(self.source, self.columns, &of)?,
            });
            self.lines(part, depth + 1, out)?;
        }
        Ok(())
    }
}

/// The values of `column` with their counts, in ascending order, among the rows that pass the search
/// and the filters of the other columns.
pub fn facets(
    source: &impl RowSource,
    columns: &[ColumnSpec],
    config: &ViewConfig,
    column: &Id,
) -> Result<Vec<Facet>, ModelError> {
    check(columns, config)?;
    if !columns.iter().any(|c| c.id == *column) {
        return Err(ModelError::UnknownId { id: column.clone() });
    }
    let rows = passing(source, columns, config, Some(column));
    let mut values: Vec<_> = rows.iter().map(|&row| source.value(row, column)).collect();
    values.sort_by(CellValue::compare);
    let same = values.chunk_by(|a, b| a.compare(b) == Ordering::Equal);
    Ok(same
        .map(|part| Facet {
            value: part[0].clone(),
            count: part.len(),
        })
        .collect())
}

#[cfg(test)]
mod tests;
