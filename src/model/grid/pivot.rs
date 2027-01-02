//! The pivot of a table (`pivot-tables`): [`PivotLayout`] says what stands where, [`Pivot`] is what
//! the rows give for it.

use std::collections::BTreeSet;

use super::config::check_filters;
use super::{ColumnSpec, FilterSpec};
use crate::model::base::{Id, ModelError};

mod compute;
#[cfg(feature = "serde")]
mod stored;
mod text;
mod together;

#[cfg(test)]
mod tests;

pub use compute::{Pivot, PivotNode};
pub use text::PivotWords;
pub use together::PivotChange;

/// The version of [`PivotLayout`] that this release writes.
const VERSION: u32 = 1;

/// What a measure shows for the values of the rows behind a cell. Missing values are left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum PivotAggregate {
    /// How many values there are.
    Count,
    /// The sum: exact for Integer and Decimal.
    Sum,
    /// The smallest value.
    Min,
    /// The largest value.
    Max,
    /// The mean as a Float.
    Mean,
    /// How many different values there are.
    Distinct,
}

impl PivotAggregate {
    /// Every aggregate, in the order a user steps through them.
    pub const ALL: [PivotAggregate; 6] = [
        PivotAggregate::Sum,
        PivotAggregate::Count,
        PivotAggregate::Mean,
        PivotAggregate::Min,
        PivotAggregate::Max,
        PivotAggregate::Distinct,
    ];

    /// The one after this one in [`PivotAggregate::ALL`], the first after the last.
    #[must_use]
    pub fn next(self) -> PivotAggregate {
        let at = Self::ALL.iter().position(|a| *a == self).unwrap_or(0);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }
}

/// One measure: a column and what is shown for its values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Measure {
    /// The column.
    pub column: Id,
    /// What is computed.
    pub aggregate: PivotAggregate,
}

/// How the members of a field are ordered within their parent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PivotOrder {
    /// The measure whose totals order them, by its position; their values without one.
    pub measure: Option<usize>,
    /// Whether the largest comes first. Missing values and totals are last either way.
    pub descending: bool,
}

/// A field on rows or columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PivotField {
    /// The column.
    pub column: Id,
    /// The order of its members.
    pub order: PivotOrder,
}

impl PivotField {
    /// The field of this column, its members ascending by value.
    pub fn new(column: impl Into<String>) -> PivotField {
        PivotField {
            column: Id::new(column),
            order: PivotOrder::default(),
        }
    }
}

/// One of the two axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PivotAxis {
    /// Down the side.
    Rows,
    /// Along the top.
    Columns,
}

/// Where a field can stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PivotPlace {
    /// On rows.
    Rows,
    /// On columns.
    Columns,
    /// Among the measures.
    Values,
    /// Nowhere.
    Unused,
}

/// What stands where in a pivot. A plain value that the host can store.
#[derive(Clone, Debug, PartialEq)]
pub struct PivotLayout {
    /// The version of this layout of fields.
    pub schema_version: u32,
    /// The fields on rows, the outermost first.
    pub rows: Vec<PivotField>,
    /// The fields on columns, the outermost first.
    pub columns: Vec<PivotField>,
    /// The values, in the order of their columns.
    pub measures: Vec<Measure>,
    /// The filters, which all have to pass.
    pub filters: Vec<FilterSpec>,
}

impl Default for PivotLayout {
    fn default() -> PivotLayout {
        PivotLayout {
            schema_version: VERSION,
            rows: Vec::new(),
            columns: Vec::new(),
            measures: Vec::new(),
            filters: Vec::new(),
        }
    }
}

/// Bounds on the size of a pivot, so that large data ends in an error and not in a window that
/// stands still.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PivotLimits {
    /// Rows of the source.
    pub source_rows: usize,
    /// Headers on the row axis, at all levels.
    pub row_headers: usize,
    /// Headers on the column axis, at all levels.
    pub column_headers: usize,
    /// Cells that hold rows, totals among them.
    pub cells: usize,
    /// Fields on one axis.
    pub fields: usize,
    /// Measures.
    pub measures: usize,
}

impl Default for PivotLimits {
    fn default() -> PivotLimits {
        PivotLimits {
            source_rows: 1_000_000,
            row_headers: 200_000,
            column_headers: 2_000,
            cells: 2_000_000,
            fields: 8,
            measures: 16,
        }
    }
}

/// `limit_exceeded` with this name if `count` is above `most`.
fn within(count: usize, most: usize, limit: &'static str) -> Result<(), ModelError> {
    if count > most {
        return Err(ModelError::LimitExceeded { limit });
    }
    Ok(())
}

/// Takes the entry at `from` and puts it at `to`; whether that changed anything.
fn shift<T>(list: &mut Vec<T>, from: usize, to: usize) -> bool {
    if from >= list.len() || to.min(list.len() - 1) == from {
        return false;
    }
    let entry = list.remove(from);
    list.insert(to.min(list.len()), entry);
    true
}

impl PivotLayout {
    /// Whether this release can compute the layout for these columns. Its filters have the limits of
    /// [`ViewConfig::check`](super::ViewConfig::check).
    pub fn check(&self, columns: &[ColumnSpec], limits: PivotLimits) -> Result<(), ModelError> {
        if self.schema_version != VERSION {
            return Err(ModelError::UnsupportedVersion {
                version: self.schema_version,
            });
        }
        within(self.rows.len(), limits.fields, "fields")?;
        within(self.columns.len(), limits.fields, "fields")?;
        within(self.measures.len(), limits.measures, "measures")?;
        check_filters(&self.filters, "")?;
        let mut known = BTreeSet::new();
        for column in columns {
            if !known.insert(&column.id) {
                return Err(ModelError::DuplicateId {
                    id: column.id.clone(),
                });
            }
        }
        let fields = self.rows.iter().chain(&self.columns);
        let named = fields.clone().map(|f| &f.column);
        let measured = self.measures.iter().map(|m| &m.column);
        let filtered = self.filters.iter().map(|f| &f.column);
        if let Some(id) = named
            .clone()
            .chain(measured)
            .chain(filtered)
            .find(|id| !known.contains(id))
        {
            return Err(ModelError::UnknownId { id: id.clone() });
        }
        let mut placed = BTreeSet::new();
        if let Some(id) = named.into_iter().find(|id| !placed.insert(*id)) {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
        let mut measured = BTreeSet::new();
        let twice = self
            .measures
            .iter()
            .find(|m| !measured.insert((&m.column, m.aggregate)));
        if let Some(measure) = twice {
            return Err(ModelError::DuplicateId {
                id: measure.column.clone(),
            });
        }
        let measures = self.measures.len();
        match fields
            .into_iter()
            .position(|f| f.order.measure.is_some_and(|m| m >= measures))
        {
            Some(_) => Err(ModelError::InvalidDomain),
            None => Ok(()),
        }
    }

    /// The fields of an axis.
    pub fn fields(&self, axis: PivotAxis) -> &[PivotField] {
        match axis {
            PivotAxis::Rows => &self.rows,
            PivotAxis::Columns => &self.columns,
        }
    }

    fn list(&mut self, place: PivotPlace) -> Option<&mut Vec<PivotField>> {
        match place {
            PivotPlace::Rows => Some(&mut self.rows),
            PivotPlace::Columns => Some(&mut self.columns),
            PivotPlace::Values | PivotPlace::Unused => None,
        }
    }

    /// Moves the field of `column` to a place, before the entry at `at` or at the end. From rows or
    /// columns it leaves where it was; a field keeps its order. To [`PivotPlace::Values`] it is
    /// added as a measure with `aggregate`, or with the next one that is not there yet. Whether the
    /// layout changed.
    pub fn place(
        &mut self,
        column: &Id,
        to: PivotPlace,
        at: Option<usize>,
        aggregate: PivotAggregate,
    ) -> bool {
        let before = self.clone();
        let mut order = PivotOrder::default();
        for list in [&mut self.rows, &mut self.columns] {
            if let Some(found) = list.iter().position(|f| f.column == *column) {
                order = list.remove(found).order;
            }
        }
        if let Some(list) = self.list(to) {
            let at = at.map_or(list.len(), |at| at.min(list.len()));
            list.insert(
                at,
                PivotField {
                    column: column.clone(),
                    order,
                },
            );
        } else if to == PivotPlace::Values {
            self.add_measure(column, at, aggregate);
        }
        *self != before
    }

    fn add_measure(&mut self, column: &Id, at: Option<usize>, aggregate: PivotAggregate) {
        let taken = |a: PivotAggregate| {
            let mut all = self.measures.iter();
            all.any(|m| m.column == *column && m.aggregate == a)
        };
        let mut wanted = aggregate;
        for _ in PivotAggregate::ALL {
            if !taken(wanted) {
                break;
            }
            wanted = wanted.next();
        }
        if taken(wanted) {
            return;
        }
        let at = at.map_or(self.measures.len(), |at| at.min(self.measures.len()));
        self.renumber(|m| Some(if m >= at { m + 1 } else { m }));
        self.measures.insert(
            at,
            Measure {
                column: column.clone(),
                aggregate: wanted,
            },
        );
    }

    /// Keeps each order on its measure when the measures move; an order whose measure goes is by
    /// value again.
    fn renumber(&mut self, to: impl Fn(usize) -> Option<usize>) {
        for field in self.rows.iter_mut().chain(&mut self.columns) {
            field.order.measure = field.order.measure.and_then(&to);
        }
    }

    /// Removes the measure at `index`, and puts its column on rows or columns if `to` says so.
    /// Whether the layout changed.
    pub fn take_measure(&mut self, index: usize, to: PivotPlace, at: Option<usize>) -> bool {
        if index >= self.measures.len() || to == PivotPlace::Values {
            return false;
        }
        let measure = self.measures.remove(index);
        self.renumber(|m| match m.cmp(&index) {
            std::cmp::Ordering::Less => Some(m),
            std::cmp::Ordering::Equal => None,
            std::cmp::Ordering::Greater => Some(m - 1),
        });
        if to != PivotPlace::Unused {
            self.place(&measure.column, to, at, measure.aggregate);
        }
        true
    }

    /// Moves a field to another position in its list; whether the layout changed.
    pub fn move_field(&mut self, axis: PivotAxis, from: usize, to: usize) -> bool {
        let list = match axis {
            PivotAxis::Rows => &mut self.rows,
            PivotAxis::Columns => &mut self.columns,
        };
        shift(list, from, to)
    }

    /// Moves a measure to another position; whether the layout changed.
    pub fn move_measure(&mut self, from: usize, to: usize) -> bool {
        let before = self.measures.len();
        if !shift(&mut self.measures, from, to) {
            return false;
        }
        let to = to.min(before - 1);
        self.renumber(|m| {
            Some(match m {
                m if m == from => to,
                m if from < to && m > from && m <= to => m - 1,
                m if to < from && m >= to && m < from => m + 1,
                m => m,
            })
        });
        true
    }
}
