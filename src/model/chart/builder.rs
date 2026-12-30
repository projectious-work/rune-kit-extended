//! Charts that the user puts together from the columns of a table, without Rune (`chart-builder`):
//! the table, the recipe of a chart and the chart that follows from both.

mod kind;
mod make;
#[cfg(feature = "serde")]
mod stored;
#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::sync::Arc;

pub(crate) use kind::Family;
pub use kind::{BarsToward, ChartChoice, CombinedMark, LineLook, Role};
pub use make::{Built, BuiltChange, BuiltChart};

use super::{ChartSpec, FinancialSpec, SpecialSpec, StatSpec};
use crate::model::base::{Id, ModelError};

/// The most columns and the most values of a table.
const COLUMNS: usize = 200;
const VALUES: usize = 2_000_000;

/// The values of a column.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum BuilderValues {
    /// Numbers.
    Numbers(Arc<[Option<f64>]>),
    /// Instants in milliseconds since 1970 in UTC.
    Times(Arc<[Option<f64>]>),
    /// Names.
    Names(Arc<[String]>),
}

impl BuilderValues {
    fn len(&self) -> usize {
        match self {
            BuilderValues::Numbers(v) | BuilderValues::Times(v) => v.len(),
            BuilderValues::Names(v) => v.len(),
        }
    }
}

/// A column of a table.
#[derive(Clone, Debug, PartialEq)]
pub struct BuilderColumn {
    /// Its identity, unique within its table.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// The unit of its numbers; may be empty.
    pub unit: String,
    /// Its values, one for each row.
    pub values: BuilderValues,
}

impl BuilderColumn {
    fn new(id: impl Into<String>, title: impl Into<String>, values: BuilderValues) -> Self {
        BuilderColumn {
            id: Id::new(id),
            title: title.into(),
            unit: String::new(),
            values,
        }
    }

    /// A column of numbers.
    pub fn numbers(
        id: impl Into<String>,
        title: impl Into<String>,
        values: impl Into<Arc<[Option<f64>]>>,
    ) -> BuilderColumn {
        BuilderColumn::new(id, title, BuilderValues::Numbers(values.into()))
    }

    /// A column of instants in milliseconds since 1970 in UTC.
    pub fn times(
        id: impl Into<String>,
        title: impl Into<String>,
        values: impl Into<Arc<[Option<f64>]>>,
    ) -> BuilderColumn {
        BuilderColumn::new(id, title, BuilderValues::Times(values.into()))
    }

    /// A column of names.
    pub fn names(
        id: impl Into<String>,
        title: impl Into<String>,
        values: impl Into<Arc<[String]>>,
    ) -> BuilderColumn {
        BuilderColumn::new(id, title, BuilderValues::Names(values.into()))
    }

    /// The same with a unit.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> BuilderColumn {
        self.unit = unit.into();
        self
    }

    /// Its name with its unit.
    fn full_title(&self) -> String {
        if self.unit.is_empty() {
            self.title.clone()
        } else {
            format!("{}, {}", self.title, self.unit)
        }
    }
}

/// The columns that the user chooses from, all of the same length.
#[derive(Clone, Debug, PartialEq)]
pub struct BuilderTable {
    columns: Vec<BuilderColumn>,
    rows: usize,
}

impl BuilderTable {
    /// A table of these columns.
    ///
    /// # Errors
    ///
    /// `duplicate_id` for two columns with one identity, `invalid_domain` for columns of different
    /// lengths, `limit_exceeded` for more than 200 columns or 2,000,000 values.
    pub fn new(columns: Vec<BuilderColumn>) -> Result<BuilderTable, ModelError> {
        let rows = columns.first().map_or(0, |c| c.values.len());
        let all = rows.saturating_mul(columns.len());
        if columns.len() > COLUMNS || all > VALUES {
            return Err(ModelError::LimitExceeded {
                limit: "builder.table",
            });
        }
        let mut seen = HashSet::new();
        if let Some(twice) = columns.iter().find(|c| !seen.insert(&c.id)) {
            return Err(ModelError::DuplicateId {
                id: twice.id.clone(),
            });
        }
        if columns.iter().any(|c| c.values.len() != rows) {
            return Err(ModelError::InvalidDomain);
        }
        Ok(BuilderTable { columns, rows })
    }

    /// The columns, in order.
    pub fn columns(&self) -> &[BuilderColumn] {
        &self.columns
    }

    /// The number of rows.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// The column with this identity.
    pub fn column(&self, id: &Id) -> Option<&BuilderColumn> {
        self.columns.iter().find(|c| c.id == *id)
    }

    /// The columns that a chart takes for a role, in order.
    pub fn fitting(&self, chart: ChartChoice, role: Role) -> Vec<&BuilderColumn> {
        let Some(want) = chart.want(role) else {
            return Vec::new();
        };
        let fits = |c: &&BuilderColumn| want.takes(&c.values);
        self.columns.iter().filter(fits).collect()
    }
}

/// How several rows at one place become one value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Total {
    /// Their sum.
    #[default]
    Sum,
    /// Their mean.
    Mean,
    /// The smallest.
    Least,
    /// The largest.
    Most,
    /// How many have a value.
    Count,
}

impl Total {
    /// All of them, in the order in which they are offered.
    pub const ALL: [Total; 5] = [
        Total::Sum,
        Total::Mean,
        Total::Least,
        Total::Most,
        Total::Count,
    ];
}

/// What the user chose. With the feature `serde` it can be stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    /// The kind of chart.
    pub chart: ChartChoice,
    /// The column of each role.
    pub x: Option<Id>,
    /// The column of the values.
    pub y: Option<Id>,
    /// The column of the series.
    pub group: Option<Id>,
    /// The column of the size of points.
    pub size: Option<Id>,
    /// The name at the first end of a slope chart. Without one, or with one that is gone, two numbers
    /// such as years stand in their order, and other names as the rows have them.
    pub first_end: Option<String>,
    /// How several rows become one value.
    pub total: Total,
    /// The column of the second values of a combination.
    pub second: Option<Id>,
    /// The column of the values at places in two directions.
    pub height: Option<Id>,
    /// The column of the highest prices.
    pub high: Option<Id>,
    /// The column of the lowest prices.
    pub low: Option<Id>,
    /// The column of the opening prices.
    pub open: Option<Id>,
    /// The column of the traded volumes.
    pub volume: Option<Id>,
    /// Which way bars grow. Only bars at names can lie.
    pub toward: BarsToward,
    /// How lines are drawn.
    pub look: LineLook,
    /// How the values of a combination are drawn, and then the second ones.
    pub marks: [CombinedMark; 2],
    /// Whether the second values of a combination have an axis of their own.
    pub second_axis: bool,
}

impl Recipe {
    /// A recipe without columns.
    pub fn new(chart: ChartChoice) -> Recipe {
        Recipe {
            chart,
            x: None,
            y: None,
            group: None,
            size: None,
            first_end: None,
            total: Total::default(),
            second: None,
            height: None,
            high: None,
            low: None,
            open: None,
            volume: None,
            toward: BarsToward::default(),
            look: LineLook::default(),
            marks: [CombinedMark::Bars, CombinedMark::Lines],
            second_axis: true,
        }
    }

    /// The column of a role.
    pub fn column(&self, role: Role) -> Option<&Id> {
        match role {
            Role::X => self.x.as_ref(),
            Role::Y => self.y.as_ref(),
            Role::Group => self.group.as_ref(),
            Role::Size => self.size.as_ref(),
            Role::Second => self.second.as_ref(),
            Role::Height => self.height.as_ref(),
            Role::High => self.high.as_ref(),
            Role::Low => self.low.as_ref(),
            Role::Open => self.open.as_ref(),
            Role::Volume => self.volume.as_ref(),
        }
    }

    /// Chooses the column of a role, or none.
    pub fn set_column(&mut self, role: Role, column: Option<Id>) {
        match role {
            Role::X => self.x = column,
            Role::Y => self.y = column,
            Role::Group => self.group = column,
            Role::Size => self.size = column,
            Role::Second => self.second = column,
            Role::Height => self.height = column,
            Role::High => self.high = column,
            Role::Low => self.low = column,
            Role::Open => self.open = column,
            Role::Volume => self.volume = column,
        }
    }

    /// The same for another kind of chart: columns that it cannot take make room for the first ones
    /// that it can, and a column that it needs is chosen.
    #[must_use]
    pub fn fitted(mut self, table: &BuilderTable) -> Recipe {
        self.find_prices(table);
        let mut order = Role::ALL;
        // A table of values has them before their places, one of places the first direction first.
        if !matches!(self.chart, ChartChoice::Curves | ChartChoice::Contours) {
            order.swap(0, 1);
        }
        for role in order {
            let mut fitting = table.fitting(self.chart, role);
            if self.chart == ChartChoice::Slope && role == Role::Group {
                // The two ends need exactly two names, if there is such a column.
                let ends = |c: &&BuilderColumn| make::two_names(c).is_some();
                if fitting.iter().any(ends) {
                    fitting.retain(ends);
                }
            }
            let has = self.column(role);
            if has.is_some_and(|id| fitting.iter().any(|c| c.id == *id)) || !self.chart.has(role) {
                // A column without a role now is kept for the way back.
                continue;
            }
            let others = Role::ALL
                .into_iter()
                .filter(|r| *r != role && self.chart.has(*r));
            let taken: Vec<&Id> = others.filter_map(|r| self.column(r)).collect();
            let free = fitting.iter().find(|c| !taken.contains(&&c.id));
            let first = free.or(fitting.first()).map(|c| c.id.clone());
            self.set_column(role, first.filter(|_| self.chart.needs(role)));
        }
        if self.chart.has_total() && !self.chart.totals().contains(&self.total) {
            self.total = Total::Sum;
        }
        self
    }

    /// Takes the columns of prices by their titles, since each of them is a number like the others.
    fn find_prices(&mut self, table: &BuilderTable) {
        if self.chart != ChartChoice::Stock {
            return;
        }
        for role in [Role::Y, Role::High, Role::Low, Role::Open, Role::Volume] {
            let named = |c: &&BuilderColumn| {
                let title = c.title.to_lowercase();
                role.words().iter().any(|word| title.starts_with(word))
            };
            let found = table.fitting(self.chart, role).into_iter().find(named);
            if let Some(column) = found {
                self.set_column(role, Some(column.id.clone()));
            }
        }
    }

    /// The first chart for a table: bars by the first names, a line over time, else points.
    pub fn suggested(table: &BuilderTable) -> Recipe {
        let is = |f: fn(&BuilderValues) -> bool| table.columns.iter().any(|c| f(&c.values));
        let mut recipe = if is(|v| matches!(v, BuilderValues::Times(_))) {
            Recipe::new(ChartChoice::Line)
        } else if is(|v| matches!(v, BuilderValues::Names(_))) {
            Recipe::new(ChartChoice::Bars)
        } else {
            Recipe::new(ChartChoice::Points)
        };
        let first = |f: fn(&BuilderValues) -> bool| {
            let column = table.columns.iter().find(|c| f(&c.values));
            column.map(|c| c.id.clone())
        };
        recipe.x = first(|v| matches!(v, BuilderValues::Times(_)))
            .or_else(|| first(|v| matches!(v, BuilderValues::Names(_))));
        recipe.y = first(|v| matches!(v, BuilderValues::Numbers(_)));
        recipe.fitted(table)
    }

    /// The names of the two ends of a slope chart, in the order without a choice of the user.
    pub(crate) fn ends(&self, table: &BuilderTable) -> Option<[String; 2]> {
        if self.chart != ChartChoice::Slope {
            return None;
        }
        make::two_names(table.column(self.group.as_ref()?)?)
    }

    /// The chart that follows from the table.
    ///
    /// # Errors
    ///
    /// What the recipe lacks, or why the chart refuses the data.
    pub fn build(&self, title: &str, table: &BuilderTable) -> Result<Built, RecipeGap> {
        make::build(self, title, table)
    }
}

/// Why a recipe gives no chart.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum RecipeGap {
    /// A role has no column yet.
    #[error("the chart needs a column for {0:?}")]
    Needs(Role),
    /// The table does not have the column, or the role cannot take it.
    #[error("the column for {0:?} does not fit")]
    Unfit(Role),
    /// More places or series than a chart shows in a readable way.
    #[error("{count} different values for {role:?}, at most {limit}")]
    TooMany {
        /// The role of the column.
        role: Role,
        /// How many different values it has.
        count: usize,
        /// The most that the chart shows.
        limit: usize,
    },
    /// Fewer places than the chart needs.
    #[error("{count} different values for {role:?}, at least {least}")]
    TooFew {
        /// The role of the column.
        role: Role,
        /// How many different values it has.
        count: usize,
        /// The least that the chart needs.
        least: usize,
    },
    /// The days of a calendar reach over a longer time than it shows.
    #[error("{days} days, at most {limit}")]
    TooLong {
        /// The days from the first to the last.
        days: usize,
        /// The most that the calendar shows.
        limit: usize,
    },
    /// No row has a value.
    #[error("no row has a value")]
    Empty,
    /// The chart refuses the data.
    #[error(transparent)]
    Refused(#[from] ModelError),
}

/// Turns the specs into a chart.
macro_rules! built {
    ($($kind:ident($spec:ident)),+) => {$(
        impl From<$spec> for BuiltChart {
            fn from(spec: $spec) -> BuiltChart {
                BuiltChart::$kind(spec)
            }
        }
    )+};
}

built!(
    Core(ChartSpec),
    Statistical(StatSpec),
    Special(SpecialSpec),
    Prices(FinancialSpec)
);
