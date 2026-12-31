//! From a recipe and a table to the chart.

mod pairs;
mod places;
mod whole;

use std::collections::HashMap;
use std::sync::Arc;

use super::{
    BarsToward, BuilderColumn, BuilderTable, BuilderValues, ChartChoice, CombinedMark, LineLook,
    Recipe, RecipeGap, Role, Total,
};
use crate::model::base::{Id, ModelError};
use crate::model::chart::{
    AxisKind, AxisSpec, Binning, BoxGroup, Bubble, ChartSpec, DayValues, Distribution, Field,
    FinancialSpec, Funnel, Hexbin, Hierarchy, HierarchyItem, Marimekko, Mark, ParetoItem, Period,
    Pie, PieRest, PieSlice, Radar, RadarAxis, Series, SharePart, SpecialData, SpecialSeries,
    SpecialSpec, Stacking, Stage, StatSpec, WaterfallKind, WaterfallStep, Xy, XyMark, XySeries,
    check_parts,
};
use crate::model::plot::{Candle, Sample};
use crate::model::time::Date;

/// The most different names along an axis and of series that a reader can tell apart.
const PLACES: usize = 60;
const SERIES: usize = 12;
/// The most rings, and the most parts with a circle around them.
const RINGS: usize = 6;
const SLICES: usize = 24;
/// Of the parts of a circle with a second picture, so many stand there at least, or a third of all.
const REST: usize = 2;
/// The least places in each direction of a field, and the most.
const SIDES: [usize; 2] = [2, 400];
/// The least axes of a profile.
const AXES: usize = 3;
/// The ends of a slope chart, and how many of its lines stand out.
const ENDS: usize = 2;
const MARKED: usize = 5;
/// The most days of a calendar.
const DAYS: usize = 1830;
const DAY_MS: f64 = 86_400_000.0;
/// The hexagons beside each other.
const ACROSS: usize = 24;
/// The bins of a histogram: about the root of the number of values, within these.
const BINS: [usize; 2] = [5, 40];

/// The chart of a recipe.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum BuiltChart {
    /// Lines, areas, bars, points or bubbles.
    Core(ChartSpec),
    /// A histogram or boxes.
    Statistical(StatSpec),
    /// A special chart.
    Special(SpecialSpec),
    /// Prices.
    Prices(FinancialSpec),
    /// A treemap, or a sunburst.
    Hierarchy {
        /// Its title, which says what the values are.
        title: String,
        /// Its groups and parts.
        data: Hierarchy,
        /// Whether it is a sunburst.
        sunburst: bool,
    },
    /// Values of countries by the names or codes of the table. The host shows them on a map of its own:
    /// see `MapSpec::named_values`.
    Map {
        /// Its title, which says what the values are.
        title: String,
        /// The names and their values.
        values: Vec<(String, f64)>,
    },
    /// A donut.
    Donut {
        /// Its title, which says what the values are.
        title: String,
        /// Its parts.
        parts: Vec<SharePart>,
    },
    /// A calendar.
    Calendar {
        /// Its title, which says what the values are.
        title: String,
        /// Its days.
        days: DayValues,
    },
    /// A slope chart.
    Slope {
        /// Its title, which says what the values are.
        title: String,
        /// The names of both ends.
        ends: [String; 2],
        /// Its lines.
        changes: Vec<BuiltChange>,
    },
}

/// A line of a slope chart.
#[derive(Clone, Debug, PartialEq)]
pub struct BuiltChange {
    /// Its identity.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// The value at the first end.
    pub before: f64,
    /// The value at the second end.
    pub after: f64,
    /// Whether it stands out: the five that changed the most do.
    pub marked: bool,
}

/// A chart with what it does not show.
#[derive(Clone, Debug)]
pub struct Built {
    /// The chart.
    pub chart: BuiltChart,
    /// How many rows have no place in it: their place or value is missing or not finite.
    pub left_out: usize,
}

/// A mean without the digits that say nothing: at least two decimals and five digits.
fn readable(mean: f64) -> f64 {
    let size = if mean == 0.0 {
        0.0
    } else {
        mean.abs().log10().floor()
    };
    let decimals = (4.0 - size).max(2.0);
    // Where so many decimals cannot be counted, the value stays as it is.
    let rounded = (mean * 10f64.powf(decimals)).round() / 10f64.powf(decimals);
    if rounded.is_finite() { rounded } else { mean }
}

/// Several values that become one.
#[derive(Clone, Copy, Default)]
struct Sum {
    count: usize,
    sum: f64,
    least: f64,
    most: f64,
}

impl Sum {
    fn add(&mut self, value: f64) {
        if self.count == 0 {
            (self.least, self.most) = (value, value);
        }
        self.count += 1;
        self.sum += value;
        self.least = self.least.min(value);
        self.most = self.most.max(value);
    }

    /// The one value; `None` where there is no row.
    fn value(&self, total: Total) -> Result<Option<f64>, ModelError> {
        let value = match total {
            Total::Count => self.count as f64,
            Total::Sum => self.sum,
            Total::Mean => readable(self.sum / self.count as f64),
            Total::Least => self.least,
            Total::Most => self.most,
        };
        match self.count {
            0 if total != Total::Count => Ok(None),
            _ if value.is_finite() => Ok(Some(value)),
            _ => Err(ModelError::Overflow),
        }
    }
}

/// The two different names of a column, numbers such as years in their order and others as they come;
/// `None` where there are more or fewer.
pub(super) fn two_names(column: &BuilderColumn) -> Option<[String; 2]> {
    let BuilderValues::Names(all) = &column.values else {
        return None;
    };
    let first = all.first()?;
    let second = all.iter().find(|n| *n != first)?;
    if all.iter().any(|n| n != first && n != second) {
        return None;
    }
    let number = |name: &String| name.trim().parse::<f64>().ok();
    let turned = number(first)
        .zip(number(second))
        .is_some_and(|(a, b)| a > b);
    let ends = if turned {
        [second, first]
    } else {
        [first, second]
    };
    Some(ends.map(String::clone))
}

/// The different names of a column in the order in which they come, and the place of each row's name
/// among them.
struct Names {
    all: Vec<String>,
    of: Vec<usize>,
}

impl Names {
    fn new(names: &[String]) -> Names {
        let mut places: HashMap<&str, usize> = HashMap::new();
        let mut all = Vec::new();
        let of = names.iter().map(|name| {
            *places.entry(name).or_insert_with(|| {
                all.push(name.clone());
                all.len() - 1
            })
        });
        let of = of.collect();
        Names { all, of }
    }

    /// One name for all rows.
    fn one(name: &str, rows: usize) -> Names {
        Names {
            all: vec![name.to_owned()],
            of: vec![0; rows],
        }
    }
}

/// The columns of a recipe, all of the right kind.
struct Parts<'a> {
    recipe: &'a Recipe,
    table: &'a BuilderTable,
    title: &'a str,
    x: Option<&'a BuilderColumn>,
    size: Option<&'a BuilderColumn>,
    group: Option<&'a BuilderColumn>,
    y: &'a BuilderColumn,
    values: &'a [Option<f64>],
    groups: Names,
}

fn column<'a>(
    recipe: &Recipe,
    role: Role,
    table: &'a BuilderTable,
) -> Result<Option<&'a BuilderColumn>, RecipeGap> {
    let Some(want) = recipe.chart.want(role) else {
        return Ok(None);
    };
    let Some(id) = recipe.column(role) else {
        return if want.needed {
            Err(RecipeGap::Needs(role))
        } else {
            Ok(None)
        };
    };
    let column = table.column(id).filter(|c| want.takes(&c.values));
    column.map(Some).ok_or(RecipeGap::Unfit(role))
}

fn numbers(column: &BuilderColumn) -> &[Option<f64>] {
    match &column.values {
        BuilderValues::Numbers(v) | BuilderValues::Times(v) => v,
        BuilderValues::Names(_) => &[],
    }
}

fn names(
    column: Option<&BuilderColumn>,
    role: Role,
    limit: usize,
) -> Result<Option<Names>, RecipeGap> {
    let Some(BuilderValues::Names(all)) = column.map(|c| &c.values) else {
        return Ok(None);
    };
    let names = Names::new(all);
    if names.all.len() > limit {
        return Err(RecipeGap::TooMany {
            role,
            count: names.all.len(),
            limit,
        });
    }
    Ok(Some(names))
}

fn finite(value: Option<f64>) -> Option<f64> {
    value.filter(|v| v.is_finite())
}

/// The samples at all places, without a value where there is none. Both are in order.
fn at_all(places: &[f64], samples: &[Sample]) -> Vec<Sample> {
    let mut rest = samples.iter().peekable();
    let at = |&x: &f64| {
        let y = rest.next_if(|s| s.x == x).and_then(|s| s.y);
        Sample { x, y }
    };
    places.iter().map(at).collect()
}

pub(super) fn build(
    recipe: &Recipe,
    title: &str,
    table: &BuilderTable,
) -> Result<Built, RecipeGap> {
    if recipe.chart.has_total() && !recipe.chart.totals().contains(&recipe.total) {
        // The parts of a whole are not means.
        return Err(ModelError::InvalidDomain.into());
    }
    let y = column(recipe, Role::Y, table)?.ok_or(RecipeGap::Needs(Role::Y))?;
    let x = column(recipe, Role::X, table)?;
    let group = column(recipe, Role::Group, table)?;
    let size = column(recipe, Role::Size, table)?;
    let values = numbers(y);
    if !values.iter().any(|v| finite(*v).is_some()) {
        return Err(RecipeGap::Empty);
    }
    let groups = names(group, Role::Group, SERIES)?;
    let groups = groups.unwrap_or_else(|| Names::one(&y.title, table.rows()));
    let parts = Parts {
        recipe,
        table,
        title,
        x,
        size,
        group,
        y,
        values,
        groups,
    };
    let share = |s: ChartSpec| s.stacked(Stacking::Shares);
    match recipe.chart {
        ChartChoice::Line => parts.core(Mark::Line, |s| s),
        ChartChoice::StackedLines => parts.core(Mark::Line, |s| {
            s.stacked_marks(&[Mark::Line]).stacked(Stacking::Values)
        }),
        ChartChoice::ShareLines => {
            parts.core(Mark::Line, |s| share(s.stacked_marks(&[Mark::Line])))
        }
        ChartChoice::ShareAreas => parts.core(Mark::Area, share),
        ChartChoice::LeftwardBars => parts.core(Mark::Bars, ChartSpec::leftward),
        ChartChoice::Combination => parts.combination(),
        ChartChoice::Curves => parts.curves(),
        ChartChoice::Pie | ChartChoice::PieOfPie | ChartChoice::BarOfPie | ChartChoice::Rings => {
            parts.pie()
        }
        ChartChoice::Treemap | ChartChoice::Sunburst => parts.hierarchy(),
        ChartChoice::Pareto | ChartChoice::Waterfall => parts.steps(),
        ChartChoice::Stock => parts.prices(),
        ChartChoice::Contours => parts.field(),
        ChartChoice::Map => parts.map(),
        ChartChoice::Area => parts.core(Mark::Area, |s| s),
        ChartChoice::StackedAreas => parts.core(Mark::Area, |s| s.stacked(Stacking::Values)),
        ChartChoice::Bars => parts.core(Mark::Bars, |s| parts.toward(s)),
        ChartChoice::StackedBars => {
            parts.core(Mark::Bars, |s| parts.toward(s.stacked(Stacking::Values)))
        }
        ChartChoice::ShareBars => parts.core(Mark::Bars, |s| parts.toward(share(s))),
        ChartChoice::HorizontalBars => parts.core(Mark::Bars, ChartSpec::horizontal),
        ChartChoice::ConnectedPoints => parts.core(Mark::Points, |s| s.horizontal().connected()),
        ChartChoice::Points if parts.size.is_some() => parts.bubbles(),
        ChartChoice::Points => parts.points(),
        ChartChoice::Slope => parts.slope(),
        ChartChoice::Donut => parts.donut(),
        ChartChoice::Calendar => parts.calendar(),
        ChartChoice::Histogram => Ok(parts.histogram()),
        ChartChoice::Boxes | ChartChoice::Violins => parts.boxes(),
        ChartChoice::Funnel | ChartChoice::Radar | ChartChoice::Marimekko => parts.totals(),
        ChartChoice::Hexagons => parts.hexagons(),
    }
}

impl Parts<'_> {
    fn built(&self, chart: impl Into<BuiltChart>, shown: usize) -> Built {
        Built {
            chart: chart.into(),
            left_out: self.values.len() - shown,
        }
    }

    fn finite_count(&self) -> usize {
        self.values.iter().filter(|v| finite(**v).is_some()).count()
    }

    fn x_names(&self) -> Result<Option<Names>, RecipeGap> {
        names(self.x, Role::X, PLACES)
    }

    /// The pairs of each group whose both values are finite, by x.
    fn pairs(&self) -> Vec<Vec<[f64; 2]>> {
        let places = self.x.map_or(&[][..], numbers);
        let mut out = vec![Vec::new(); self.groups.all.len()];
        for (row, (&x, &y)) in places.iter().zip(self.values).enumerate() {
            if let (Some(x), Some(y)) = (finite(x), finite(y)) {
                out[self.groups.of[row]].push([x, y]);
            }
        }
        for pairs in &mut out {
            pairs.sort_by(|a, b| a[0].total_cmp(&b[0]));
        }
        out
    }

    fn spec(&self, kind: AxisKind) -> ChartSpec {
        let x = self.x.map_or_else(String::new, BuilderColumn::full_title);
        let y = AxisSpec::new(self.y.full_title(), AxisKind::Linear);
        ChartSpec::new(self.title, AxisSpec::new(x, kind), y)
    }

    fn axis(&self) -> AxisKind {
        match self.x.map(|x| &x.values) {
            Some(BuilderValues::Times(_)) => AxisKind::Time,
            _ => AxisKind::Linear,
        }
    }

    fn with_series(
        &self,
        spec: ChartSpec,
        mark: Mark,
        all: Vec<Vec<Sample>>,
        shown: usize,
    ) -> Result<Built, RecipeGap> {
        let all = all.into_iter().zip(&self.groups.all).enumerate();
        let spec = all.fold(spec, |spec, (i, (samples, name))| {
            // The place as the identity: a name may be empty or strange.
            let samples: Arc<[Sample]> = samples.into();
            let series = Series::new(Id::new(i.to_string()), name, mark, samples);
            spec.series(self.looking(series))
        });
        spec.check()?;
        Ok(self.built(spec, shown))
    }

    /// Bars that grow the way of the recipe.
    fn toward(&self, spec: ChartSpec) -> ChartSpec {
        let named = matches!(self.x.map(|x| &x.values), Some(BuilderValues::Names(_)));
        match self.recipe.toward {
            BarsToward::Right if named => spec.horizontal(),
            BarsToward::Left if named => spec.leftward(),
            _ => spec,
        }
    }

    /// The look of lines, as far as the kind has it.
    fn look(&self) -> LineLook {
        let looks = self.recipe.chart.looks();
        match self.recipe.look {
            look if looks.contains(&look) => look,
            LineLook::SmoothMarked if looks.contains(&LineLook::Marked) => LineLook::Marked,
            _ => LineLook::Plain,
        }
    }

    /// The series in the look of the recipe, if it is a line.
    fn looking(&self, series: Series) -> Series {
        if series.mark != Mark::Line {
            return series;
        }
        match self.look() {
            LineLook::Plain => series,
            LineLook::Marked => series.marked(),
            LineLook::Smooth => series.smoothed(),
            LineLook::SmoothMarked => series.smoothed().marked(),
        }
    }

    fn points(&self) -> Result<Built, RecipeGap> {
        let pairs = self.pairs();
        let shown = pairs.iter().map(Vec::len).sum();
        let samples = pairs.into_iter().map(|all| {
            all.into_iter()
                .map(|[x, y]| Sample { x, y: Some(y) })
                .collect()
        });
        self.with_series(
            self.spec(self.axis()),
            Mark::Points,
            samples.collect(),
            shown,
        )
    }

    /// Points with a size. A row whose size is missing or below zero has no place.
    fn bubbles(&self) -> Result<Built, RecipeGap> {
        let column = |of: Option<&BuilderColumn>| of.map_or(&[][..], |c| numbers(c)).to_vec();
        let mut all = vec![Vec::new(); self.groups.all.len()];
        let mut shown = 0;
        let rows = column(self.x).into_iter().zip(column(self.size));
        for (row, ((x, size), &y)) in rows.zip(self.values).enumerate() {
            let size = finite(size).filter(|s| *s >= 0.0);
            if let (Some(x), Some(y), Some(size)) = (finite(x), finite(y), size) {
                all[self.groups.of[row]].push(Bubble {
                    x,
                    y: Some(y),
                    size,
                });
                shown += 1;
            }
        }
        let title = self
            .size
            .map_or_else(String::new, BuilderColumn::full_title);
        let all = all.iter().zip(&self.groups.all).enumerate();
        let spec = self.spec(self.axis()).size_title(title);
        let spec = all.fold(spec, |spec, (i, (samples, name))| {
            spec.series(Series::bubbles(Id::new(i.to_string()), name, samples))
        });
        spec.check()?;
        Ok(self.built(spec, shown))
    }

    /// The one value of each place.
    fn values(&self, sums: &[Sum]) -> Result<Vec<Option<f64>>, ModelError> {
        let values = sums.iter().map(|s| s.value(self.recipe.total));
        values.collect()
    }

    /// The title of a chart without axes, which says what its values are.
    fn valued_title(&self) -> String {
        let values = self.y.full_title();
        if self.title.is_empty() {
            values
        } else {
            format!("{}: {values}", self.title)
        }
    }

    fn donut(&self) -> Result<Built, RecipeGap> {
        let names = self.x_names()?.ok_or(RecipeGap::Unfit(Role::X))?;
        let sums = self.sums(&names);
        let parts = names.all.iter().zip(self.values(&sums[0])?).enumerate();
        let parts = parts.filter_map(|(i, (name, value))| {
            let value = value?;
            Some(SharePart::new(Id::new(i.to_string()), name, value))
        });
        let parts: Vec<SharePart> = parts.collect();
        check_parts(&parts)?;
        let title = self.valued_title();
        Ok(self.built(BuiltChart::Donut { title, parts }, self.finite_count()))
    }

    fn slope(&self) -> Result<Built, RecipeGap> {
        let names = self.x_names()?.ok_or(RecipeGap::Unfit(Role::X))?;
        let count = self.groups.all.len();
        let role = Role::Group;
        if count > ENDS {
            return Err(RecipeGap::TooMany {
                role,
                count,
                limit: ENDS,
            });
        }
        let Some(ends) = self.group.and_then(two_names) else {
            return Err(RecipeGap::TooFew {
                role,
                count,
                least: ENDS,
            });
        };
        let ends = match &self.recipe.first_end {
            Some(first) if *first == ends[1] => [ends[1].clone(), ends[0].clone()],
            _ => ends,
        };
        let sums = self.sums(&names);
        let [first, second] = if self.groups.all[0] == ends[0] {
            [&sums[0], &sums[1]]
        } else {
            [&sums[1], &sums[0]]
        };
        let mut shown = 0;
        let mut changes = Vec::new();
        let both = first.iter().zip(second).zip(&names.all).enumerate();
        for (i, ((a, b), name)) in both {
            // Without one of its ends there is no line.
            if a.count == 0 || b.count == 0 {
                continue;
            }
            let total = self.recipe.total;
            if let (Some(before), Some(after)) = (a.value(total)?, b.value(total)?) {
                shown += a.count + b.count;
                changes.push(BuiltChange {
                    id: Id::new(i.to_string()),
                    title: name.clone(),
                    before,
                    after,
                    marked: false,
                });
            }
        }
        if changes.is_empty() {
            return Err(RecipeGap::Empty);
        }
        let by = |c: &BuiltChange| (c.after / 2.0 - c.before / 2.0).abs();
        let mut order: Vec<usize> = (0..changes.len()).collect();
        order.sort_by(|&a, &b| by(&changes[b]).total_cmp(&by(&changes[a])));
        order
            .into_iter()
            .take(MARKED)
            .for_each(|i| changes[i].marked = true);
        let chart = BuiltChart::Slope {
            title: self.valued_title(),
            ends,
            changes,
        };
        Ok(self.built(chart, shown))
    }

    /// One value for each day in UTC.
    fn calendar(&self) -> Result<Built, RecipeGap> {
        let pairs = self.pairs().concat();
        let day = |[at, _]: &[f64; 2]| (at / DAY_MS).floor() as i64;
        let (Some(first), Some(last)) = (pairs.first().map(day), pairs.last().map(day)) else {
            return Err(RecipeGap::Empty);
        };
        let date = |day| Date::from_day_number(day).ok_or(ModelError::InvalidDomain);
        let (from, to) = (date(first)?, date(last)?);
        let count = usize::try_from(last - first).unwrap_or(usize::MAX);
        let count = count.saturating_add(1);
        if count > DAYS {
            return Err(RecipeGap::TooLong {
                days: count,
                limit: DAYS,
            });
        }
        let mut values = Vec::new();
        for same in pairs.chunk_by(|a, b| day(a) == day(b)) {
            let mut sum = Sum::default();
            same.iter().for_each(|p| sum.add(p[1]));
            if let Some(value) = sum.value(self.recipe.total)? {
                values.push((date(day(&same[0]))?, value));
            }
        }
        let days = DayValues::new(from, to, &values)?;
        let title = self.valued_title();
        Ok(self.built(BuiltChart::Calendar { title, days }, pairs.len()))
    }

    fn core(&self, mark: Mark, shape: impl Fn(ChartSpec) -> ChartSpec) -> Result<Built, RecipeGap> {
        let names = self.x_names()?;
        let kind = match &names {
            Some(names) => AxisKind::Categories(names.all.clone().into()),
            None => self.axis(),
        };
        let spec = shape(self.spec(kind));
        let (all, shown) = self.series(names.as_ref(), mark != Mark::Bars && spec.stacks(mark))?;
        self.with_series(spec, mark, all, shown)
    }

    /// The samples of each group and how many rows they show. With `whole`, each group has a sample at
    /// every place, as lines and areas on top of each other need.
    fn series(
        &self,
        names: Option<&Names>,
        whole: bool,
    ) -> Result<(Vec<Vec<Sample>>, usize), RecipeGap> {
        if let Some(names) = names {
            let mut all = Vec::new();
            for places in &self.sums(names) {
                let places = self.values(places)?.into_iter().enumerate();
                all.push(places.map(|(i, y)| Sample { x: i as f64, y }).collect());
            }
            return Ok((all, self.finite_count()));
        }
        let pairs = self.pairs();
        let shown = pairs.iter().map(Vec::len).sum();
        let places = whole.then(|| {
            let mut places: Vec<f64> = pairs.iter().flatten().map(|p| p[0]).collect();
            places.sort_by(f64::total_cmp);
            places.dedup();
            places
        });
        let mut series = Vec::new();
        for all in pairs {
            let mut out: Vec<Sample> = Vec::new();
            for same in all.chunk_by(|a, b| a[0] == b[0]) {
                let mut sum = Sum::default();
                same.iter().for_each(|p| sum.add(p[1]));
                out.push(Sample {
                    x: same[0][0],
                    y: sum.value(self.recipe.total)?,
                });
            }
            series.push(match &places {
                Some(places) => at_all(places, &out),
                None => out,
            });
        }
        Ok((series, shown))
    }

    /// The column of a role that only some kinds have.
    fn column(&self, role: Role) -> Result<Option<&BuilderColumn>, RecipeGap> {
        column(self.recipe, role, self.table)
    }

    /// The column of a role that the kind needs.
    fn needed(&self, role: Role) -> Result<&BuilderColumn, RecipeGap> {
        self.column(role)?.ok_or(RecipeGap::Needs(role))
    }

    /// The values of each group at each name.
    fn sums(&self, names: &Names) -> Vec<Vec<Sum>> {
        let mut sums = vec![vec![Sum::default(); names.all.len()]; self.groups.all.len()];
        for (row, value) in self.values.iter().enumerate() {
            if let Some(value) = finite(*value) {
                sums[self.groups.of[row]][names.of[row]].add(value);
            }
        }
        sums
    }

    fn histogram(&self) -> Built {
        let count = self.finite_count();
        let bins = ((count as f64).sqrt().ceil() as usize).clamp(BINS[0], BINS[1]);
        let spec = StatSpec::histogram(self.title, self.values.to_vec(), Binning::Count(bins));
        self.built(spec.x_title(self.y.full_title()), count)
    }

    fn special(&self, data: impl Into<SpecialData>) -> SpecialSpec {
        SpecialSpec::new(self.title, data).unit(&self.y.unit)
    }

    fn boxes(&self) -> Result<Built, RecipeGap> {
        let names = self.x_names()?;
        let names = names.unwrap_or_else(|| Names::one(&self.y.title, self.values.len()));
        let mut values = vec![Vec::new(); names.all.len()];
        for (row, value) in self.values.iter().enumerate() {
            values[names.of[row]].push(*value);
        }
        let groups = values.into_iter().zip(&names.all).enumerate();
        let groups = groups.map(|(i, (v, name))| BoxGroup::new(Id::new(i.to_string()), name, v));
        let groups: Vec<BoxGroup> = groups.collect();
        let shown = self.finite_count();
        if self.recipe.chart == ChartChoice::Violins {
            let spec = self.special(Distribution::new(groups)?);
            return Ok(self.built(spec.axes(self.y.full_title(), ""), shown));
        }
        let spec = StatSpec::box_plot(self.title, groups).y_title(self.y.full_title());
        spec.figures()?;
        Ok(self.built(spec, shown))
    }

    /// The charts that show one value for each name of the horizontal axis and each group.
    fn totals(&self) -> Result<Built, RecipeGap> {
        let names = self.x_names()?.ok_or(RecipeGap::Unfit(Role::X))?;
        let sums = self.sums(&names);
        let shown = self.finite_count();
        let mut series = Vec::new();
        for (i, (places, name)) in sums.iter().zip(&self.groups.all).enumerate() {
            series.push(SpecialSeries::new(
                i.to_string(),
                name,
                self.values(places)?,
            ));
        }
        let spec = match self.recipe.chart {
            ChartChoice::Radar if names.all.len() < AXES => {
                return Err(RecipeGap::TooFew {
                    role: Role::X,
                    count: names.all.len(),
                    least: AXES,
                });
            }
            ChartChoice::Radar => {
                let axes = names.all.iter().map(RadarAxis::new).collect();
                self.special(Radar::new(axes, series)?)
            }
            ChartChoice::Marimekko => self.special(Marimekko::new(names.all.clone(), series)?),
            _ => {
                let stages = names.all.iter().zip(self.values(&sums[0])?).enumerate();
                let stages =
                    stages.map(|(i, (name, value))| Stage::new(i.to_string(), name, value));
                self.special(Funnel::new(stages.collect())?)
            }
        };
        Ok(self.built(spec, shown))
    }

    fn hexagons(&self) -> Result<Built, RecipeGap> {
        let pairs = self.pairs().concat();
        let spec = SpecialSpec::new(self.title, Hexbin::new(&pairs, ACROSS)?);
        let x = self.x.map_or_else(String::new, BuilderColumn::full_title);
        Ok(self.built(spec.axes(x, self.y.full_title()), pairs.len()))
    }
}
