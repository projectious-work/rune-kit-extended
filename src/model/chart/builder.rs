//! Charts that the user puts together from the columns of a table, without Rune (`chart-builder`):
//! the table, the recipe of a chart and the chart that follows from both.

mod make;
#[cfg(feature = "serde")]
mod stored;
#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::sync::Arc;

pub use make::{Built, BuiltChange, BuiltChart};

use super::{ChartSpec, SpecialSpec, StatSpec};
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

/// The kinds of charts that a user can build.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChartChoice {
    /// A line for each group.
    Line,
    /// A line for each group with the area below it.
    Area,
    /// The areas of the groups on top of each other.
    StackedAreas,
    /// A bar for each group.
    Bars,
    /// The bars of the groups on top of each other.
    StackedBars,
    /// The same as shares of the whole at each place.
    ShareBars,
    /// Bars from left to right, for long names.
    HorizontalBars,
    /// A sign for each row; with a column for the size, bubbles.
    Points,
    /// A sign for each group, those at one name connected.
    ConnectedPoints,
    /// Lines from the first of two groups to the second.
    Slope,
    /// The parts of a whole as a ring.
    Donut,
    /// How often values occur.
    Histogram,
    /// A value for each day.
    Calendar,
    /// Boxes with whiskers.
    Boxes,
    /// Densities by group.
    Violins,
    /// Stages.
    Funnel,
    /// Profiles over several axes.
    Radar,
    /// Shares in two directions.
    Marimekko,
    /// Points counted in hexagons.
    Hexagons,
}

/// What a column is for in a chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    /// The horizontal axis, the stages, the axes of a profile or the boxes.
    X,
    /// The values.
    Y,
    /// What parts the values into series.
    Group,
    /// The size of each sign.
    Size,
}

impl Role {
    /// All of them.
    pub(crate) const ALL: [Role; 4] = [Role::X, Role::Y, Role::Group, Role::Size];
}

/// Which columns a role takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Want {
    names: bool,
    numbers: bool,
    times: bool,
    pub(crate) needed: bool,
}

impl Want {
    fn takes(self, values: &BuilderValues) -> bool {
        match values {
            BuilderValues::Names(_) => self.names,
            BuilderValues::Numbers(_) => self.numbers,
            BuilderValues::Times(_) => self.times,
        }
    }
}

impl ChartChoice {
    /// All kinds, in the order in which they are offered.
    pub const ALL: [ChartChoice; 19] = [
        ChartChoice::Line,
        ChartChoice::Area,
        ChartChoice::StackedAreas,
        ChartChoice::Bars,
        ChartChoice::StackedBars,
        ChartChoice::ShareBars,
        ChartChoice::HorizontalBars,
        ChartChoice::Points,
        ChartChoice::ConnectedPoints,
        ChartChoice::Slope,
        ChartChoice::Donut,
        ChartChoice::Histogram,
        ChartChoice::Calendar,
        ChartChoice::Boxes,
        ChartChoice::Violins,
        ChartChoice::Funnel,
        ChartChoice::Radar,
        ChartChoice::Marimekko,
        ChartChoice::Hexagons,
    ];

    /// What the kind takes for a role; `None` where it has no such role.
    pub(crate) fn want(self, role: Role) -> Option<Want> {
        use ChartChoice as C;
        let want = |names, numbers, needed| {
            Some(Want {
                names,
                numbers,
                // A time is a place along an axis; its sum or mean says nothing.
                times: numbers && role == Role::X,
                needed,
            })
        };
        match (self, role) {
            (C::Points, Role::Size) => want(false, true, false),
            (_, Role::Size) | (C::Histogram, Role::X | Role::Group) => None,
            (_, Role::Y) => want(false, true, true),
            (
                C::Line | C::Area | C::StackedAreas | C::Bars | C::StackedBars | C::ShareBars,
                Role::X,
            ) => want(true, true, true),
            (C::Calendar, Role::X) => Some(Want {
                names: false,
                numbers: false,
                times: true,
                needed: true,
            }),
            (C::Points | C::Hexagons, Role::X) => want(false, true, true),
            (C::Boxes | C::Violins, Role::X) => want(true, false, false),
            (_, Role::X) => want(true, false, true),
            (
                C::Boxes | C::Violins | C::Funnel | C::Hexagons | C::Donut | C::Calendar,
                Role::Group,
            ) => None,
            (
                C::Marimekko
                | C::StackedAreas
                | C::StackedBars
                | C::ShareBars
                | C::ConnectedPoints
                | C::Slope,
                Role::Group,
            ) => want(true, false, true),
            (_, Role::Group) => want(true, false, false),
        }
    }

    /// Whether the kind has a role.
    pub fn has(self, role: Role) -> bool {
        self.want(role).is_some()
    }

    /// Whether the kind needs a column for a role.
    pub fn needs(self, role: Role) -> bool {
        self.want(role).is_some_and(|w| w.needed)
    }

    /// Whether several rows at one place become one value.
    pub fn has_total(self) -> bool {
        use ChartChoice as C;
        !matches!(
            self,
            C::Points | C::Histogram | C::Boxes | C::Violins | C::Hexagons
        )
    }

    /// How several rows can become one value. Parts of a whole are sums or counts: means, smallest and
    /// largest values add up to nothing.
    pub fn totals(self) -> &'static [Total] {
        match self {
            _ if !self.has_total() => &[],
            ChartChoice::Donut | ChartChoice::Marimekko | ChartChoice::ShareBars => {
                &[Total::Sum, Total::Count]
            }
            _ => &Total::ALL,
        }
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
        }
    }

    /// The column of a role.
    pub fn column(&self, role: Role) -> Option<&Id> {
        match role {
            Role::X => self.x.as_ref(),
            Role::Y => self.y.as_ref(),
            Role::Group => self.group.as_ref(),
            Role::Size => self.size.as_ref(),
        }
    }

    /// Chooses the column of a role, or none.
    pub fn set_column(&mut self, role: Role, column: Option<Id>) {
        match role {
            Role::X => self.x = column,
            Role::Y => self.y = column,
            Role::Group => self.group = column,
            Role::Size => self.size = column,
        }
    }

    /// The same for another kind of chart: columns that it cannot take make room for the first ones
    /// that it can, and a column that it needs is chosen.
    #[must_use]
    pub fn fitted(mut self, table: &BuilderTable) -> Recipe {
        for role in [Role::Y, Role::X, Role::Group, Role::Size] {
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

built!(Core(ChartSpec), Statistical(StatSpec), Special(SpecialSpec));
