//! `BuilderState`: what the host keeps of a chart builder.

use rune_kit::SelectState;

use super::choices::PLACES;
use crate::model::base::ModelError;
use crate::model::chart::{
    AxisKind, AxisSpec, BuilderTable, Built, BuiltChange, BuiltChart, ChartChoice, ChartSpec,
    DayValues, FinancialSpec, Funnel, Hierarchy, Recipe, RecipeGap, SpecialSpec, StatSpec,
};
use crate::model::time::Date;
use crate::view::charts::{
    CalendarHeatmapState, Change, ChartState, DonutState, FinancialState, HierarchyKind,
    HierarchyState, SlopeState, SpecialState, StatisticalState,
};

/// What the user did with a chart builder. The [`BuilderState`] has it already when it is reported.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum BuilderEvent {
    /// The recipe is another one now.
    Changed(Recipe),
}

/// Which chart is shown.
#[derive(Clone, Debug)]
pub(super) enum Shown {
    Core,
    Statistical,
    Special,
    Donut,
    Calendar,
    Slope,
    Prices,
    Hierarchy,
    /// The map of the host.
    Map,
    Gap(RecipeGap),
}

/// The chart of each family. All of them are always there, so that a late input for a chart that another
/// one has replaced still finds its state.
#[derive(Clone, Debug)]
pub(super) struct Charts {
    pub(super) core: ChartState,
    pub(super) statistical: StatisticalState,
    pub(super) special: SpecialState,
    pub(super) donut: DonutState,
    pub(super) calendar: CalendarHeatmapState,
    pub(super) slope: SlopeState,
    pub(super) prices: FinancialState,
    pub(super) hierarchy: HierarchyState,
}

impl Charts {
    fn empty() -> Result<Charts, ModelError> {
        let axis = || AxisSpec::new("", AxisKind::Linear);
        let nothing = StatSpec::box_plot("", Vec::new());
        let day = Date::from_day_number(0).ok_or(ModelError::InvalidDomain)?;
        Ok(Charts {
            core: ChartState::new("", ChartSpec::new("", axis(), axis()))?,
            statistical: StatisticalState::new("", nothing)?,
            special: SpecialState::new("", SpecialSpec::new("", Funnel::new(Vec::new())?)),
            donut: DonutState::new("", "", Vec::new())?,
            calendar: CalendarHeatmapState::new("", "", DayValues::new(day, day, &[])?),
            slope: SlopeState::new("", "", Default::default(), Vec::new())?,
            prices: FinancialState::new("", FinancialSpec::new("", Vec::new()))?,
            hierarchy: HierarchyState::new("", "", Hierarchy::new(Vec::new())?),
        })
    }
}

/// The state of one chart builder. The host keeps it and passes it to [`ChartBuilder`].
///
/// [`ChartBuilder`]: super::ChartBuilder
#[derive(Clone, Debug)]
pub struct BuilderState {
    pub(super) key: String,
    title: String,
    table: BuilderTable,
    recipe: Recipe,
    /// The names of the ends of a slope chart. A search through all rows for each picture would be slow.
    ends: Option<[String; 2]>,
    built: Result<Built, RecipeGap>,
    pub(super) shown: Shown,
    pub(super) charts: Charts,
    /// Which choices are open.
    pub(super) open: [SelectState; PLACES],
    pub(super) size: [f32; 2],
    /// Whether the host shows maps.
    maps: bool,
}

impl BuilderState {
    /// The builder under the element key `key` for a table, with a first recipe that fits it.
    ///
    /// # Errors
    ///
    /// Those of an empty chart, which has none today.
    pub fn new(
        key: impl Into<String>,
        title: impl Into<String>,
        table: BuilderTable,
    ) -> Result<BuilderState, ModelError> {
        let recipe = Recipe::suggested(&table);
        let mut state = BuilderState {
            key: key.into(),
            title: title.into(),
            table,
            recipe,
            ends: None,
            built: Err(RecipeGap::Empty),
            shown: Shown::Gap(RecipeGap::Empty),
            charts: Charts::empty()?,
            open: [SelectState::new(); PLACES],
            size: [0.0; 2],
            maps: false,
        };
        state.build();
        Ok(state)
    }

    /// Offers maps too. The host draws them: it gives [`ChartBuilder::map`] a picture of the
    /// [`BuiltChart::Map`] that [`BuilderState::chart`] has.
    ///
    /// [`ChartBuilder::map`]: super::ChartBuilder::map
    #[must_use]
    pub fn with_maps(mut self) -> BuilderState {
        self.maps = true;
        self
    }

    /// The kinds that the user can choose, in their order.
    pub(super) fn kinds(&self) -> impl Iterator<Item = ChartChoice> + use<> {
        let maps = self.maps;
        let all = ChartChoice::ALL.into_iter();
        all.filter(move |c| maps || *c != ChartChoice::Map)
    }

    /// The columns that the user chooses from.
    pub fn table(&self) -> &BuilderTable {
        &self.table
    }

    /// Replaces the table. The recipe stays; where the table lacks its columns, the builder says so.
    pub fn set_table(&mut self, table: BuilderTable) {
        self.table = table;
        self.build();
    }

    /// The title of the chart.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Gives the chart another title.
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
        self.build();
    }

    /// What the user chose.
    pub fn recipe(&self) -> &Recipe {
        &self.recipe
    }

    /// Shows another recipe, such as a stored one.
    pub fn set_recipe(&mut self, recipe: Recipe) {
        self.recipe = recipe;
        self.build();
    }

    /// The chart, for a place of its own.
    ///
    /// # Errors
    ///
    /// Why the recipe gives no chart.
    pub fn chart(&self) -> Result<&BuiltChart, &RecipeGap> {
        self.built.as_ref().map(|b| &b.chart)
    }

    /// How many rows the chart does not show, for their place or value is missing.
    pub fn left_out(&self) -> usize {
        self.built.as_ref().map_or(0, |b| b.left_out)
    }

    /// The names of the two ends of a slope chart, in the order without a choice of the user.
    pub(super) fn ends(&self) -> Option<&[String; 2]> {
        self.ends.as_ref()
    }

    fn build(&mut self) {
        self.ends = self.recipe.ends(&self.table);
        self.built = self.recipe.build(&self.title, &self.table);
        // Each kind has a key of its own, so that nothing of one stays in another.
        let key = format!("{}/chart/{:?}", self.key, self.recipe.chart).to_lowercase();
        let charts = &mut self.charts;
        let shown = self.built.as_ref().map(|b| b.chart.clone());
        let shown = shown.map_err(Clone::clone).and_then(|chart| {
            Ok(match chart {
                BuiltChart::Core(spec) => {
                    charts.core = ChartState::new(key, spec)?;
                    Shown::Core
                }
                BuiltChart::Statistical(spec) => {
                    charts.statistical = StatisticalState::new(key, spec)?;
                    Shown::Statistical
                }
                BuiltChart::Special(spec) => {
                    charts.special = SpecialState::new(key, spec);
                    Shown::Special
                }
                BuiltChart::Donut { title, parts } => {
                    charts.donut = DonutState::new(key, title, parts)?;
                    Shown::Donut
                }
                BuiltChart::Calendar { title, days } => {
                    charts.calendar = CalendarHeatmapState::new(key, title, days);
                    Shown::Calendar
                }
                BuiltChart::Prices(spec) => {
                    charts.prices = FinancialState::new(key, spec)?;
                    Shown::Prices
                }
                BuiltChart::Hierarchy {
                    title,
                    data,
                    sunburst,
                } => {
                    charts.hierarchy = HierarchyState::new(key, title, data);
                    if sunburst {
                        charts.hierarchy.set_kind(HierarchyKind::Sunburst);
                    }
                    Shown::Hierarchy
                }
                BuiltChart::Map { .. } => Shown::Map,
                BuiltChart::Slope {
                    title,
                    ends,
                    changes,
                } => {
                    let changes = changes.into_iter().map(change).collect();
                    charts.slope = SlopeState::new(key, title, ends, changes)?;
                    Shown::Slope
                }
            })
        });
        self.shown = shown.unwrap_or_else(|gap| {
            self.built = Err(gap.clone());
            Shown::Gap(gap)
        });
    }
}

fn change(from: BuiltChange) -> Change {
    Change {
        id: from.id,
        title: from.title,
        before: from.before,
        after: from.after,
        marked: from.marked,
    }
}

/// The export of the chart that is shown (`chart-export`).
#[cfg(feature = "file-export")]
impl crate::view::export::Exportable for BuilderState {
    fn export_name(&self, _: &rune_kit::Kit) -> String {
        self.title.clone()
    }

    fn export_sheet(
        &self,
        zone: &crate::model::time::Zone,
        kit: &rune_kit::Kit,
    ) -> Option<crate::model::export::Sheet> {
        match self.shown {
            Shown::Core => self.charts.core.export_sheet(zone, kit),
            Shown::Statistical => self.charts.statistical.export_sheet(zone, kit),
            Shown::Special => self.charts.special.export_sheet(zone, kit),
            Shown::Donut => self.charts.donut.export_sheet(zone, kit),
            Shown::Calendar => self.charts.calendar.export_sheet(zone, kit),
            Shown::Slope => self.charts.slope.export_sheet(zone, kit),
            Shown::Prices => self.charts.prices.export_sheet(zone, kit),
            Shown::Hierarchy => self.charts.hierarchy.export_sheet(zone, kit),
            Shown::Map | Shown::Gap(_) => None,
        }
    }
}
