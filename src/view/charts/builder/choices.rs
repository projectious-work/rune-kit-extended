//! The choices of a chart builder: what each is called, what it offers and what it changes.

use rune_kit::SelectOption;

use super::state::BuilderState;
use crate::model::base::{Id, effort};
use crate::model::chart::{
    BarsToward, BuilderValues, ChartChoice, CombinedMark, Family, LineLook, Recipe, RecipeGap,
    Role, Total,
};
use crate::view::messages::{SpecialMessages, fill};

/// The number of choices.
pub(super) const PLACES: usize = 18;

/// One choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    Kind,
    Column(Role),
    Total,
    /// Which name stands at the first end of a slope chart.
    FirstEnd,
    /// Which way bars grow.
    Toward,
    /// How lines are drawn.
    Look,
    /// How the first (0) and the second values (1) of a combination are drawn.
    Mark(usize),
    /// Whether the second values have an axis of their own.
    Axis,
}

pub(super) const ALL: [Choice; PLACES] = [
    Choice::Kind,
    Choice::Column(Role::X),
    Choice::Column(Role::Open),
    Choice::Column(Role::High),
    Choice::Column(Role::Low),
    Choice::Column(Role::Y),
    Choice::Column(Role::Volume),
    Choice::Column(Role::Height),
    Choice::Column(Role::Size),
    Choice::Mark(0),
    Choice::Column(Role::Group),
    Choice::Column(Role::Second),
    Choice::Mark(1),
    Choice::Axis,
    Choice::Total,
    Choice::FirstEnd,
    Choice::Toward,
    Choice::Look,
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
        ChartChoice::StackedLines => &t.kind_stacked_lines,
        ChartChoice::ShareLines => &t.kind_share_lines,
        ChartChoice::ShareAreas => &t.kind_share_areas,
        ChartChoice::LeftwardBars => &t.kind_leftward_bars,
        ChartChoice::Combination => &t.kind_combination,
        ChartChoice::Curves => &t.kind_curves,
        ChartChoice::Pie => &t.kind_pie,
        ChartChoice::Rings => &t.kind_rings,
        ChartChoice::PieOfPie => &t.kind_pie_of_pie,
        ChartChoice::BarOfPie => &t.kind_bar_of_pie,
        ChartChoice::Treemap => &t.kind_treemap,
        ChartChoice::Sunburst => &t.kind_sunburst,
        ChartChoice::Pareto => &t.kind_pareto,
        ChartChoice::Waterfall => &t.kind_waterfall,
        ChartChoice::Stock => &t.kind_stock,
        ChartChoice::Contours => &t.kind_contours,
        ChartChoice::Map => &t.kind_map,
    }
}

fn family_name(family: Family, t: &SpecialMessages) -> &str {
    match family {
        Family::Lines => &t.family_lines,
        Family::Areas => &t.family_areas,
        Family::Bars => &t.family_bars,
        Family::Points => &t.family_points,
        Family::Whole => &t.family_whole,
        Family::Spread => &t.family_spread,
        Family::Course => &t.family_course,
        Family::Other => &t.family_other,
    }
}

fn toward_name(toward: BarsToward, t: &SpecialMessages) -> &str {
    match toward {
        BarsToward::Up => &t.toward_up,
        BarsToward::Right => &t.toward_right,
        BarsToward::Left => &t.toward_left,
    }
}

fn look_name(look: LineLook, t: &SpecialMessages) -> &str {
    match look {
        LineLook::Plain => &t.look_plain,
        LineLook::Marked => &t.look_marked,
        LineLook::Smooth => &t.look_smooth,
        LineLook::SmoothMarked => &t.look_smooth_marked,
    }
}

fn mark_name(mark: CombinedMark, t: &SpecialMessages) -> &str {
    match mark {
        CombinedMark::Bars => &t.kind_bars,
        CombinedMark::StackedBars => &t.kind_stacked_bars,
        CombinedMark::Lines => &t.lines,
        CombinedMark::Areas => &t.areas,
        CombinedMark::StackedAreas => &t.kind_stacked_areas,
    }
}

/// How the first or the second values of a combination can be drawn.
fn marks(which: usize) -> &'static [CombinedMark] {
    match which {
        0 => &CombinedMark::ALL,
        _ => &CombinedMark::SECOND,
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
            ChartChoice::HorizontalBars
            | ChartChoice::LeftwardBars
            | ChartChoice::ConnectedPoints
            | ChartChoice::Slope
            | ChartChoice::Pareto
            | ChartChoice::Waterfall,
        ) => &t.builder_names,
        (
            Role::X,
            ChartChoice::Donut
            | ChartChoice::Pie
            | ChartChoice::PieOfPie
            | ChartChoice::BarOfPie
            | ChartChoice::Rings
            | ChartChoice::Treemap
            | ChartChoice::Sunburst,
        ) => &t.builder_parts,
        (Role::X, ChartChoice::Calendar) => &t.builder_days,
        (Role::X, ChartChoice::Stock) => &t.builder_time,
        (Role::X, ChartChoice::Map) => &t.builder_countries,
        (Role::X, _) => &t.builder_x,
        (
            Role::Y,
            ChartChoice::Points
            | ChartChoice::Hexagons
            | ChartChoice::Curves
            | ChartChoice::Contours,
        ) => &t.builder_y,
        (Role::Y, ChartChoice::Stock) => &t.builder_close,
        (Role::Y, ChartChoice::Combination) => &t.builder_first,
        (Role::Y, _) => &t.builder_values,
        (Role::Group, ChartChoice::Marimekko) => &t.builder_parts,
        (Role::Group, ChartChoice::Slope) => &t.builder_ends,
        (Role::Group, ChartChoice::Rings) => &t.builder_rings,
        (Role::Group, ChartChoice::Treemap | ChartChoice::Sunburst) => &t.builder_groups,
        (Role::Second, _) => &t.builder_second,
        (Role::Height, _) => &t.builder_values,
        (Role::High, _) => &t.builder_high,
        (Role::Low, _) => &t.builder_low,
        (Role::Open, _) => &t.builder_opening,
        (Role::Volume, _) => &t.builder_volume,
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
            Choice::Column(Role::Second) => "second",
            Choice::Column(Role::Height) => "height",
            Choice::Column(Role::High) => "high",
            Choice::Column(Role::Low) => "low",
            Choice::Column(Role::Open) => "open",
            Choice::Column(Role::Volume) => "volume",
            Choice::Toward => "toward",
            Choice::Look => "look",
            Choice::Mark(0) => "first-mark",
            Choice::Mark(_) => "second-mark",
            Choice::Axis => "axis",
        }
    }

    /// Whether the kind that is chosen has this choice.
    pub(super) fn applies(self, state: &BuilderState) -> bool {
        let recipe = state.recipe();
        let chart = recipe.chart;
        match self {
            Choice::Kind => true,
            Choice::Column(role) => chart.has(role),
            Choice::Total => chart.has_total(),
            Choice::FirstEnd => state.ends().is_some(),
            Choice::Toward => {
                // Only bars at names can lie.
                let column = recipe.x.as_ref().and_then(|id| state.table().column(id));
                let named = column.is_some_and(|c| matches!(c.values, BuilderValues::Names(_)));
                named && !chart.directions().is_empty()
            }
            Choice::Look if chart == ChartChoice::Combination => {
                recipe.marks.contains(&CombinedMark::Lines)
            }
            Choice::Look => !chart.looks().is_empty(),
            Choice::Mark(_) | Choice::Axis => chart == ChartChoice::Combination,
        }
    }

    pub(super) fn name(self, chart: ChartChoice, t: &SpecialMessages) -> &str {
        match self {
            Choice::Kind => &t.builder_chart,
            Choice::Column(role) => role_name(chart, role, t),
            Choice::Total => &t.builder_total,
            Choice::FirstEnd => &t.builder_first_end,
            Choice::Toward => &t.builder_toward,
            Choice::Look => &t.builder_look,
            Choice::Mark(0) => &t.builder_first_mark,
            Choice::Mark(_) => &t.builder_second_mark,
            Choice::Axis => &t.builder_second_axis,
        }
    }

    pub(super) fn options(self, state: &BuilderState, t: &SpecialMessages) -> Vec<SelectOption> {
        let chart = state.recipe().chart;
        let place = |(i, name): (usize, &str)| SelectOption::new(i.to_string(), effort::name(name));
        let listed = |names: Vec<&str>| names.into_iter().enumerate().map(place).collect();
        match self {
            Choice::Kind => {
                let kinds = state.kinds().enumerate();
                let option = |(i, c): (usize, ChartChoice)| {
                    let group = family_name(c.family(), t);
                    SelectOption::new(i.to_string(), kind_name(c, t)).group(group)
                };
                kinds.map(option).collect()
            }
            Choice::Total => {
                let totals = chart.totals().iter();
                listed(totals.map(|&how| total_name(how, t)).collect())
            }
            Choice::FirstEnd => {
                let ends = state.ends().into_iter().flatten();
                listed(ends.map(String::as_str).collect())
            }
            Choice::Toward => {
                let all = chart.directions().iter();
                listed(all.map(|&toward| toward_name(toward, t)).collect())
            }
            Choice::Look => {
                let all = chart.looks().iter();
                listed(all.map(|&look| look_name(look, t)).collect())
            }
            Choice::Mark(which) => {
                let all = marks(which).iter();
                listed(all.map(|&mark| mark_name(mark, t)).collect())
            }
            Choice::Axis => listed(vec![&t.axis_own, &t.axis_shared]),
            Choice::Column(role) => {
                let none = SelectOption::new(NONE, t.builder_none.clone());
                let none = (!chart.needs(role)).then_some(none);
                let columns = state.table().fitting(chart, role);
                let columns = columns.into_iter();
                none.into_iter()
                    .chain(
                        columns
                            .map(|c| SelectOption::new(column_key(&c.id), effort::name(&c.title))),
                    )
                    .collect()
            }
        }
    }

    /// The identity of the option that is chosen.
    pub(super) fn current(self, state: &BuilderState) -> Option<String> {
        let recipe = state.recipe();
        let chart = recipe.chart;
        let place = |at: Option<usize>| at.map(|i| i.to_string());
        match self {
            Choice::Kind => place(state.kinds().position(|c| c == chart)),
            Choice::Total => place(chart.totals().iter().position(|t| *t == recipe.total)),
            Choice::FirstEnd => {
                let ends = state.ends()?;
                let first = recipe.first_end.as_ref();
                let turned = first.is_some_and(|first| *first == ends[1]);
                place(Some(usize::from(turned)))
            }
            Choice::Toward => {
                let mut all = chart.directions().iter();
                place(all.position(|d| *d == recipe.toward))
            }
            Choice::Look => {
                let at = chart.looks().iter().position(|l| *l == recipe.look);
                place(Some(at.unwrap_or(0)))
            }
            Choice::Mark(which) => {
                let mut all = marks(which).iter();
                place(all.position(|m| *m == recipe.marks[which]))
            }
            Choice::Axis => place(Some(usize::from(!recipe.second_axis))),
            Choice::Column(role) => match recipe.column(role) {
                Some(id) => Some(column_key(id)),
                None => (!chart.needs(role)).then(|| NONE.to_owned()),
            },
        }
    }

    /// The recipe after an option was chosen; `None` for one that is not offered.
    pub(super) fn chosen(self, option: &str, state: &BuilderState) -> Option<Recipe> {
        let mut recipe = state.recipe().clone();
        let at = || option.parse::<usize>().ok();
        match self {
            Choice::Kind => {
                recipe.chart = state.kinds().nth(at()?)?;
                recipe = recipe.fitted(state.table());
            }
            Choice::Total => recipe.total = *recipe.chart.totals().get(at()?)?,
            Choice::FirstEnd => {
                let ends = recipe.ends(state.table())?;
                recipe.first_end = Some(ends.get(at()?)?.clone());
            }
            Choice::Toward => recipe.toward = *recipe.chart.directions().get(at()?)?,
            Choice::Look => recipe.look = *recipe.chart.looks().get(at()?)?,
            Choice::Mark(which) => recipe.marks[which] = *marks(which).get(at()?)?,
            Choice::Axis => recipe.second_axis = at()? == 0,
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
