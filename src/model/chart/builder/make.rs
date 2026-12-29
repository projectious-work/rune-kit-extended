//! From a recipe and a table to the chart.

use std::collections::HashMap;
use std::sync::Arc;

use super::{
    BuilderColumn, BuilderTable, BuilderValues, ChartChoice, Recipe, RecipeGap, Role, Total,
};
use crate::model::base::Id;
use crate::model::chart::{
    AxisKind, AxisSpec, Binning, BoxGroup, ChartSpec, Distribution, Funnel, Hexbin, Marimekko,
    Mark, Radar, RadarAxis, Series, SpecialData, SpecialSeries, SpecialSpec, Stage, StatSpec,
};
use crate::model::plot::Sample;

/// The most different names along an axis and of series that a reader can tell apart.
const PLACES: usize = 60;
const SERIES: usize = 12;
/// The least axes of a profile.
const AXES: usize = 3;
/// The hexagons beside each other.
const ACROSS: usize = 24;
/// The bins of a histogram: about the root of the number of values, within these.
const BINS: [usize; 2] = [5, 40];

/// The chart of a recipe.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum BuiltChart {
    /// Lines, areas, bars or points.
    Core(ChartSpec),
    /// A histogram or boxes.
    Statistical(StatSpec),
    /// A special chart.
    Special(SpecialSpec),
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

    fn value(&self, total: Total) -> Option<f64> {
        let value = match total {
            Total::Count => return Some(self.count as f64),
            Total::Sum => self.sum,
            Total::Mean => readable(self.sum / self.count as f64),
            Total::Least => self.least,
            Total::Most => self.most,
        };
        (self.count > 0 && value.is_finite()).then_some(value)
    }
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
    title: &'a str,
    x: Option<&'a BuilderColumn>,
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

pub(super) fn build(
    recipe: &Recipe,
    title: &str,
    table: &BuilderTable,
) -> Result<Built, RecipeGap> {
    let y = column(recipe, Role::Y, table)?.ok_or(RecipeGap::Needs(Role::Y))?;
    let x = column(recipe, Role::X, table)?;
    let group = column(recipe, Role::Group, table)?;
    let values = numbers(y);
    if !values.iter().any(|v| finite(*v).is_some()) {
        return Err(RecipeGap::Empty);
    }
    let groups = names(group, Role::Group, SERIES)?;
    let groups = groups.unwrap_or_else(|| Names::one(&y.title, table.rows()));
    let parts = Parts {
        recipe,
        title,
        x,
        y,
        values,
        groups,
    };
    match recipe.chart {
        ChartChoice::Line => parts.core(Mark::Line),
        ChartChoice::Area => parts.core(Mark::Area),
        ChartChoice::Bars => parts.core(Mark::Bars),
        ChartChoice::Points => parts.points(),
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
            spec.series(Series::new(Id::new(i.to_string()), name, mark, samples))
        });
        spec.check()?;
        Ok(self.built(spec, shown))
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

    fn core(&self, mark: Mark) -> Result<Built, RecipeGap> {
        let total = self.recipe.total;
        if let Some(names) = self.x_names()? {
            let sums = self.sums(&names);
            let samples = sums.iter().map(|places| {
                let places = places.iter().enumerate();
                places
                    .map(|(i, sum)| Sample {
                        x: i as f64,
                        y: sum.value(total),
                    })
                    .collect()
            });
            let spec = self.spec(AxisKind::Categories(names.all.into()));
            return self.with_series(spec, mark, samples.collect(), self.finite_count());
        }
        let pairs = self.pairs();
        let shown = pairs.iter().map(Vec::len).sum();
        let samples = pairs.into_iter().map(|all| {
            let mut out: Vec<Sample> = Vec::new();
            for same in all.chunk_by(|a, b| a[0] == b[0]) {
                let mut sum = Sum::default();
                same.iter().for_each(|p| sum.add(p[1]));
                out.push(Sample {
                    x: same[0][0],
                    y: sum.value(total),
                });
            }
            out
        });
        self.with_series(self.spec(self.axis()), mark, samples.collect(), shown)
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
        let total = self.recipe.total;
        let sums = self.sums(&names);
        let shown = self.finite_count();
        let series = || {
            let all = sums.iter().zip(&self.groups.all).enumerate();
            let series = all.map(|(i, (places, name))| {
                let values = places.iter().map(|s| s.value(total));
                SpecialSeries::new(i.to_string(), name, values.collect::<Vec<_>>())
            });
            series.collect()
        };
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
                self.special(Radar::new(axes, series())?)
            }
            ChartChoice::Marimekko => self.special(Marimekko::new(names.all.clone(), series())?),
            _ => {
                let stages = names.all.iter().zip(&sums[0]).enumerate();
                let stages = stages
                    .map(|(i, (name, sum))| Stage::new(i.to_string(), name, sum.value(total)));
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
