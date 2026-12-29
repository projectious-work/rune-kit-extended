//! `ViewConfig`: how the user arranged a table, apart from its data.

use std::cmp::Ordering;
use std::fmt;
use std::sync::Arc;

use super::{CellValue, ConditionGroup};
use crate::model::base::{Id, ModelError};

/// The version of [`ViewConfig`] that this release writes.
pub const SCHEMA_VERSION: u32 = 2;

/// One column of the sort order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortSpec {
    /// The column.
    pub column: Id,
    /// Whether the largest value comes first. Missing values are last either way.
    pub descending: bool,
}

/// What a filter accepts. A missing value passes `Missing`, an `Is` that lists it and the opposites
/// `IsNot` and `NotContains`.
#[derive(Clone)]
pub enum Filter {
    /// One of these values; numbers are equal whatever their scale.
    Is(Vec<CellValue>),
    /// The exact opposite of [`Filter::Is`], so a missing value passes unless it is listed.
    IsNot(Vec<CellValue>),
    /// The text of the value contains this text, without regard to case.
    Contains(String),
    /// The exact opposite of [`Filter::Contains`], so a missing value passes.
    NotContains(String),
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
            (Filter::Is(a), Filter::Is(b)) | (Filter::IsNot(a), Filter::IsNot(b)) => a == b,
            (Filter::Contains(a), Filter::Contains(b))
            | (Filter::NotContains(a), Filter::NotContains(b)) => a == b,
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
            Filter::IsNot(v) => f.debug_tuple("IsNot").field(v).finish(),
            Filter::Contains(v) => f.debug_tuple("Contains").field(v).finish(),
            Filter::NotContains(v) => f.debug_tuple("NotContains").field(v).finish(),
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
        let listed = |all: &[CellValue]| all.iter().any(|v| v.compare(value) == Ordering::Equal);
        match self {
            Filter::Is(all) => listed(all),
            Filter::IsNot(all) => !listed(all),
            Filter::Contains(text) => contains(value, &text.to_lowercase()),
            Filter::NotContains(text) => !contains(value, &text.to_lowercase()),
            Filter::AtLeast(limit) => within(limit, Ordering::Less),
            Filter::AtMost(limit) => within(limit, Ordering::Greater),
            Filter::Missing => value.is_missing(),
            Filter::Present => !value.is_missing(),
            Filter::Custom(_, test) => !value.is_missing() && test(value),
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
    /// Conditions joined by and and or, which have to hold besides the filters; empty for none.
    pub condition: ConditionGroup,
    /// Text that a visible column has to contain; empty for none.
    pub search: String,
    /// The columns to group by, the outermost first.
    pub group: Vec<Id>,
    /// The columns in the order they are shown. Columns that are not listed follow, visible.
    pub columns: Vec<ColumnView>,
}

/// The widths, in points, that a stored arrangement can give a column.
pub const COLUMN_WIDTHS: std::ops::RangeInclusive<f32> = 24.0..=4000.0;

impl Default for ViewConfig {
    fn default() -> ViewConfig {
        ViewConfig {
            schema_version: SCHEMA_VERSION,
            sort: Vec::new(),
            filters: Vec::new(),
            condition: ConditionGroup::default(),
            search: String::new(),
            group: Vec::new(),
            columns: Vec::new(),
        }
    }
}

impl ViewConfig {
    /// Whether this release can use the arrangement, which may come from a file: the version is known,
    /// each width is a number and the condition is within its limits.
    pub fn check(&self) -> Result<(), ModelError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(ModelError::UnsupportedVersion {
                version: self.schema_version,
            });
        }
        self.condition.check()?;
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
        let tests = self.condition.tests().into_iter().map(|t| &t.column);
        sorts
            .chain(filters)
            .chain(&self.group)
            .chain(views)
            .chain(tests)
    }

    /// Whether something keeps rows out: a filter, a condition or the search.
    pub fn is_filtered(&self) -> bool {
        !(self.filters.is_empty() && self.condition.is_empty() && self.search.is_empty())
    }

    /// The arrangement without what names a column that `known` does not have, such as one stored
    /// before the host removed a column, and whether anything was left out.
    #[must_use]
    pub fn fitted(mut self, known: impl Fn(&Id) -> bool) -> (ViewConfig, bool) {
        let before = self.clone();
        self.sort.retain(|s| known(&s.column));
        self.filters.retain(|f| known(&f.column));
        self.group.retain(&known);
        self.columns.retain(|c| known(&c.id));
        self.condition = self.condition.fitted(&known);
        let changed = self != before;
        (self, changed)
    }
}
