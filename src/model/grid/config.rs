//! `ViewConfig`: how the user arranged a table, apart from its data.

use std::cmp::Ordering;
use std::fmt;
use std::sync::Arc;

use super::CellValue;
use crate::model::base::effort::Sum;
use crate::model::base::{Id, ModelError};

/// The version of [`ViewConfig`] that this release writes.
pub const SCHEMA_VERSION: u32 = 1;

/// One column of the sort order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortSpec {
    /// The column.
    pub column: Id,
    /// Whether the largest value comes first. Missing values are last either way.
    pub descending: bool,
}

/// What a filter accepts. A missing value passes only `Missing` and an `Is` that lists it.
#[derive(Clone)]
pub enum Filter {
    /// One of these values; numbers are equal whatever their scale.
    Is(Vec<CellValue>),
    /// The text of the value contains this text, without regard to case.
    Contains(String),
    /// This value or a larger one of the same kind.
    AtLeast(CellValue),
    /// This value or a smaller one of the same kind.
    AtMost(CellValue),
    /// No value.
    Missing,
    /// Any value.
    Present,
    /// A test of the host, under a name that tells tests apart.
    Custom(String, Arc<dyn Fn(&CellValue) -> bool + Send + Sync>),
}

impl PartialEq for Filter {
    fn eq(&self, other: &Filter) -> bool {
        match (self, other) {
            (Filter::Is(a), Filter::Is(b)) => a == b,
            (Filter::Contains(a), Filter::Contains(b)) => a == b,
            (Filter::AtLeast(a), Filter::AtLeast(b)) | (Filter::AtMost(a), Filter::AtMost(b)) => {
                a == b
            }
            (Filter::Missing, Filter::Missing) | (Filter::Present, Filter::Present) => true,
            (Filter::Custom(a, _), Filter::Custom(b, _)) => a == b,
            _ => false,
        }
    }
}

impl fmt::Debug for Filter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Filter::Is(v) => f.debug_tuple("Is").field(v).finish(),
            Filter::Contains(v) => f.debug_tuple("Contains").field(v).finish(),
            Filter::AtLeast(v) => f.debug_tuple("AtLeast").field(v).finish(),
            Filter::AtMost(v) => f.debug_tuple("AtMost").field(v).finish(),
            Filter::Missing => f.write_str("Missing"),
            Filter::Present => f.write_str("Present"),
            Filter::Custom(name, _) => f.debug_tuple("Custom").field(name).finish(),
        }
    }
}

/// Whether two values have an order that means something to a user.
fn same_kind(a: &CellValue, b: &CellValue) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
        || (a.exact().is_some() && b.exact().is_some())
}

/// Whether the text of the value contains `needle`, which is in lower case.
pub(super) fn contains(value: &CellValue, needle: &str) -> bool {
    !value.is_missing() && value.to_string().to_lowercase().contains(needle)
}

impl Filter {
    /// Whether the value passes.
    pub fn accepts(&self, value: &CellValue) -> bool {
        let within = |limit: &CellValue, wrong: Ordering| {
            !value.is_missing() && same_kind(value, limit) && value.compare(limit) != wrong
        };
        match self {
            Filter::Is(all) => all.iter().any(|v| v.compare(value) == Ordering::Equal),
            Filter::Contains(text) => contains(value, &text.to_lowercase()),
            Filter::AtLeast(limit) => within(limit, Ordering::Less),
            Filter::AtMost(limit) => within(limit, Ordering::Greater),
            Filter::Missing => value.is_missing(),
            Filter::Present => !value.is_missing(),
            Filter::Custom(_, test) => !value.is_missing() && test(value),
        }
    }
}

/// A filter prepared for many rows, so that the work does not grow with rows times values.
pub(super) enum Prepared<'a> {
    /// The values in ascending order.
    Is(Vec<&'a CellValue>),
    /// The text in lower case.
    Contains(String),
    Other(&'a Filter),
}

impl<'a> Prepared<'a> {
    pub(super) fn new(filter: &'a Filter) -> Prepared<'a> {
        match filter {
            Filter::Is(all) => {
                let mut all: Vec<&CellValue> = all.iter().collect();
                all.sort_by(|a, b| a.compare(b));
                Prepared::Is(all)
            }
            Filter::Contains(text) => Prepared::Contains(text.to_lowercase()),
            other => Prepared::Other(other),
        }
    }

    /// The same as [`Filter::accepts`].
    pub(super) fn accepts(&self, value: &CellValue) -> bool {
        match self {
            Prepared::Is(all) => all.binary_search_by(|v| v.compare(value)).is_ok(),
            Prepared::Contains(needle) => contains(value, needle),
            Prepared::Other(filter) => filter.accepts(value),
        }
    }
}

/// A filter of one column.
#[derive(Clone, Debug, PartialEq)]
pub struct FilterSpec {
    /// The column.
    pub column: Id,
    /// What passes.
    pub filter: Filter,
}

/// How one column is shown.
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnView {
    /// The column.
    pub id: Id,
    /// Whether it is shown.
    pub visible: bool,
    /// Its width in points.
    pub width: f32,
    /// Whether it stays while the others scroll.
    pub frozen: bool,
}

/// How the user arranged a table. The host can store it apart from the data.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewConfig {
    /// The version of this layout of fields.
    pub schema_version: u32,
    /// The sort order; later columns decide ties.
    pub sort: Vec<SortSpec>,
    /// The filters, which all have to pass.
    pub filters: Vec<FilterSpec>,
    /// Text that a visible column has to contain; empty for none.
    pub search: String,
    /// The columns to group by, the outermost first.
    pub group: Vec<Id>,
    /// The columns in the order they are shown. Columns that are not listed follow, visible.
    pub columns: Vec<ColumnView>,
}

/// The most filters of an arrangement, and the most columns in its sort order.
const MOST_FILTERS: usize = 256;

/// The most values of all filters together.
const MOST_VALUES: usize = 100_000;

/// Whether the filters may come from a stored file: they are few enough to apply, and their texts and
/// `search` are quick to draw.
pub(super) fn check_filters(filters: &[FilterSpec], search: &str) -> Result<(), ModelError> {
    let over = |limit| Err(ModelError::LimitExceeded { limit });
    if filters.len() > MOST_FILTERS {
        return over("filters");
    }
    let (mut values, mut effort) = (0, Sum::default());
    let mut slow = effort.text(search);
    for spec in filters {
        match &spec.filter {
            Filter::Is(all) => {
                values += all.len();
                if values > MOST_VALUES {
                    return over("filter_values");
                }
            }
            Filter::Contains(text) => slow |= effort.text(text),
            _ => {}
        }
    }
    if slow {
        return over("paragraph_effort");
    }
    Ok(())
}

/// The widths, in points, that a stored arrangement can give a column.
pub const COLUMN_WIDTHS: std::ops::RangeInclusive<f32> = 24.0..=4000.0;

impl Default for ViewConfig {
    fn default() -> ViewConfig {
        ViewConfig {
            schema_version: SCHEMA_VERSION,
            sort: Vec::new(),
            filters: Vec::new(),
            search: String::new(),
            group: Vec::new(),
            columns: Vec::new(),
        }
    }
}

impl ViewConfig {
    /// Whether this release can use the arrangement, which may come from a file: the version is known
    /// and each width is a number. More than 256 filters or sorted columns, more than 100,000 values to
    /// filter by, or a search text that would stop the application exceed a limit.
    pub fn check(&self) -> Result<(), ModelError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(ModelError::UnsupportedVersion {
                version: self.schema_version,
            });
        }
        if self.sort.len() > MOST_FILTERS {
            return Err(ModelError::LimitExceeded { limit: "sort" });
        }
        check_filters(&self.filters, &self.search)?;
        match self.columns.iter().position(|c| !c.width.is_finite()) {
            Some(index) => Err(ModelError::NonFinite { index }),
            None => Ok(()),
        }
    }

    /// Every column that the arrangement names.
    pub(crate) fn named(&self) -> impl Iterator<Item = &Id> {
        let sorts = self.sort.iter().map(|s| &s.column);
        let filters = self.filters.iter().map(|f| &f.column);
        let views = self.columns.iter().map(|c| &c.id);
        sorts.chain(filters).chain(&self.group).chain(views)
    }
}
