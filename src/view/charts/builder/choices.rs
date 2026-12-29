//! The choices of a chart builder: what each is called, what it offers and what it changes.

use rune_kit::SelectOption;

use crate::model::base::Id;
use crate::model::chart::{BuilderTable, ChartChoice, Recipe, RecipeGap, Role, Total};
use crate::view::messages::{SpecialMessages, fill};

/// The number of choices.
pub(super) const PLACES: usize = 7;

/// One choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    Kind,
    Column(Role),
    Total,
    /// Which name stands at the first end of a slope chart.
    FirstEnd,
}

pub(super) const ALL: [Choice; PLACES] = [
    Choice::Kind,
    Choice::Column(Role::X),
    Choice::Column(Role::Y),
    Choice::Column(Role::Size),
    Choice::Total,
    Choice::Column(Role::Group),
    Choice::FirstEnd,
];

/// The identity of "no column". Those of the columns begin with another sign.
const NONE: &str = "none";

fn column_key(id: &Id) -> String {
    format!("/{id}")
}

fn kind_name(chart: ChartChoice, t: &SpecialMessages) -> &str {
    match chart {
        ChartChoice::Line => &t.kind_line,
        ChartChoice::Area => &t.kind_area,
        ChartChoice::StackedAreas => &t.kind_stacked_areas,
        ChartChoice::Bars => &t.kind_bars,
        ChartChoice::StackedBars => &t.kind_stacked_bars,
        ChartChoice::ShareBars => &t.kind_share_bars,
        ChartChoice::HorizontalBars => &t.kind_horizontal_bars,
        ChartChoice::Points => &t.kind_points,
        ChartChoice::ConnectedPoints => &t.kind_connected_points,
        ChartChoice::Slope => &t.kind_slope,
        ChartChoice::Donut => &t.kind_donut,
        ChartChoice::Calendar => &t.kind_calendar,
        ChartChoice::Histogram => &t.kind_histogram,
        ChartChoice::Boxes => &t.kind_boxes,
        ChartChoice::Violins => &t.kind_violins,
        ChartChoice::Funnel => &t.kind_funnel,
        ChartChoice::Radar => &t.kind_radar,
        ChartChoice::Marimekko => &t.kind_marimekko,
        ChartChoice::Hexagons => &t.kind_hexagons,
    }
}

fn total_name(total: Total, t: &SpecialMessages) -> &str {
    match total {
        Total::Sum => &t.total_sum,
        Total::Mean => &t.total_mean,
        Total::Least => &t.total_least,
        Total::Most => &t.total_most,
        Total::Count => &t.total_count,
    }
}

/// What a role is called in a kind of chart.
fn role_name(chart: ChartChoice, role: Role, t: &SpecialMessages) -> &str {
    match (role, chart) {
        (Role::X, ChartChoice::Boxes | ChartChoice::Violins) => &t.builder_groups,
        (Role::X, ChartChoice::Funnel) => &t.builder_stages,
        (Role::X, ChartChoice::Radar) => &t.builder_axes,
        (Role::X, ChartChoice::Marimekko) => &t.builder_columns,
        (
            Role::X,
            ChartChoice::HorizontalBars | ChartChoice::ConnectedPoints | ChartChoice::Slope,
        ) => &t.builder_names,
        (Role::X, ChartChoice::Donut) => &t.builder_parts,
        (Role::X, ChartChoice::Calendar) => &t.builder_days,
        (Role::X, _) => &t.builder_x,
        (Role::Y, ChartChoice::Points | ChartChoice::Hexagons) => &t.builder_y,
        (Role::Y, _) => &t.builder_values,
        (Role::Group, ChartChoice::Marimekko) => &t.builder_parts,
        (Role::Group, ChartChoice::Slope) => &t.builder_ends,
        (Role::Size, _) => &t.builder_size,
        (Role::Group, _) => &t.builder_series,
    }
}

impl Choice {
    /// The last part of its key.
    pub(super) fn part(self) -> &'static str {
        match self {
            Choice::Kind => "kind",
            Choice::Column(Role::X) => "x",
            Choice::Column(Role::Y) => "y",
            Choice::Column(Role::Group) => "group",
            Choice::Column(Role::Size) => "size",
            Choice::Total => "total",
            Choice::FirstEnd => "first-end",
        }
    }

    pub(super) fn applies(self, recipe: &Recipe, table: &BuilderTable) -> bool {
        let chart = recipe.chart;
        match self {
            Choice::Kind => true,
            Choice::Column(role) => chart.has(role),
            Choice::Total => chart.has_total(),
            Choice::FirstEnd => recipe.ends(table).is_some(),
        }
    }

    pub(super) fn name(self, chart: ChartChoice, t: &SpecialMessages) -> &str {
        match self {
            Choice::Kind => &t.builder_chart,
            Choice::Column(role) => role_name(chart, role, t),
            Choice::Total => &t.builder_total,
            Choice::FirstEnd => &t.builder_first_end,
        }
    }

    pub(super) fn options(
        self,
        recipe: &Recipe,
        table: &BuilderTable,
        t: &SpecialMessages,
    ) -> Vec<SelectOption> {
        let chart = recipe.chart;
        let place = |(i, name): (usize, &str)| SelectOption::new(i.to_string(), name);
        match self {
            Choice::Kind => {
                let names = ChartChoice::ALL.iter().map(|&c| kind_name(c, t));
                names.enumerate().map(place).collect()
            }
            Choice::Total => {
                let names = chart.totals().iter().map(|&how| total_name(how, t));
                names.enumerate().map(place).collect()
            }
            Choice::FirstEnd => {
                let ends = recipe.ends(table);
                let ends = ends.iter().flatten().map(String::as_str);
                ends.enumerate().map(place).collect()
            }
            Choice::Column(role) => {
                let none = SelectOption::new(NONE, t.builder_none.clone());
                let none = (!chart.needs(role)).then_some(none);
                let columns = table.fitting(chart, role);
                let columns = columns.into_iter();
                none.into_iter()
                    .chain(columns.map(|c| SelectOption::new(column_key(&c.id), c.title.clone())))
                    .collect()
            }
        }
    }

    /// The identity of the option that is chosen.
    pub(super) fn current(self, recipe: &Recipe, table: &BuilderTable) -> Option<String> {
        let place = |at: Option<usize>| at.map(|i| i.to_string());
        match self {
            Choice::Kind => place(ChartChoice::ALL.iter().position(|c| *c == recipe.chart)),
            Choice::Total => place({
                let totals = recipe.chart.totals();
                totals.iter().position(|t| *t == recipe.total)
            }),
            Choice::FirstEnd => {
                let ends = recipe.ends(table)?;
                let first = recipe.first_end.as_ref();
                let turned = first.is_some_and(|first| *first == ends[1]);
                place(Some(usize::from(turned)))
            }
            Choice::Column(role) => match recipe.column(role) {
                Some(id) => Some(column_key(id)),
                None => (!recipe.chart.needs(role)).then(|| NONE.to_owned()),
            },
        }
    }

    /// The recipe after an option was chosen; `None` for one that is not offered.
    pub(super) fn chosen(
        self,
        option: &str,
        recipe: &Recipe,
        table: &BuilderTable,
    ) -> Option<Recipe> {
        let mut recipe = recipe.clone();
        match self {
            Choice::Kind => {
                recipe.chart = *ChartChoice::ALL.get(option.parse::<usize>().ok()?)?;
                recipe = recipe.fitted(table);
            }
            Choice::Total => {
                let totals = recipe.chart.totals();
                recipe.total = *totals.get(option.parse::<usize>().ok()?)?;
            }
            Choice::FirstEnd => {
                let ends = recipe.ends(table)?;
                recipe.first_end = Some(ends.get(option.parse::<usize>().ok()?)?.clone());
            }
            Choice::Column(role) => {
                let id = option.strip_prefix('/').map(Id::new);
                recipe.set_column(role, id);
            }
        }
        Some(recipe)
    }
}

/// Why there is no chart, in words.
pub(super) fn gap_text(gap: &RecipeGap, chart: ChartChoice, t: &SpecialMessages) -> String {
    let named = |text: &str, role: Role, count: usize, limit: usize| {
        let (count, limit) = (count.to_string(), limit.to_string());
        let role = role_name(chart, role, t);
        fill(
            text,
            &[("role", role), ("count", &count), ("limit", &limit)],
        )
    };
    match *gap {
        RecipeGap::Needs(role) => named(&t.gap_needs, role, 0, 0),
        RecipeGap::Unfit(role) => named(&t.gap_unfit, role, 0, 0),
        RecipeGap::TooMany { role, count, limit } => named(&t.gap_many, role, count, limit),
        RecipeGap::TooLong { days, limit } => named(&t.gap_long, Role::X, days, limit),
        RecipeGap::TooFew { role, count, least } => named(&t.gap_few, role, count, least),
        RecipeGap::Empty => t.gap_empty.clone(),
        RecipeGap::Refused(_) => t.gap_refused.clone(),
    }
}
