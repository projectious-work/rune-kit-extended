//! Charts for special questions, without Rune: goals, stages and profiles (`gauge-charts`),
//! distributions and shares (`distribution-charts`), many variables and fields
//! (`scientific-charts`), the coordinates of engineers (`polar-charts`), two values or many events
//! for each name (`range-charts`), and points and functions over two axes (`xy-charts`), which can
//! be written as text (`function-text`).
//!
//! Each kind of data is checked once, when it is made, and computes what the chart shows then.
//! A value that cannot be drawn is kept and named, never left out silently.

mod distribution;
mod dumbbells;
mod events;
mod field;
mod flow;
mod formula;
mod functions;
mod funnel;
mod goals;
mod hexbin;
mod horizon;
mod lens;
mod marimekko;
mod pie;
mod polar;
mod radar;
mod records;
mod smith;
mod spectrum;
mod tally;
mod ternary;
#[cfg(test)]
mod tests;
mod trace;
mod xy;

use std::collections::HashSet;
use std::sync::Arc;

pub use distribution::{Curve, Distribution, DistributionGroup};
pub use dumbbells::{Dumbbell, Dumbbells};
pub use events::{EventRow, Events};
pub use field::{Contour, Field, FieldBand};
pub use flow::Flow;
pub use formula::{Formula, FormulaError};
pub use functions::{FunctionTextError, Functions};
pub use funnel::{Funnel, Stage, StageFigures};
pub use goals::{Gauge, Goal, GoalBand, Goals, Quality};
pub use hexbin::{HexCell, Hexbin};
pub use horizon::Horizon;
pub use lens::Detail;
pub use marimekko::{Marimekko, MarimekkoCell};
pub use pie::{Pie, PieRest, PieSlice};
pub use polar::{Polar, PolarMark, PolarSeries, PolarZero};
pub use radar::{Radar, RadarAxis};
pub use records::{Record, Records, Variable};
pub use smith::{Smith, SmithPoint, SmithSeries};
pub use spectrum::spectrogram;
pub use tally::{Tally, TallyGroup, TallyTone};
pub use ternary::{Ternary, TernaryPoint};
pub(crate) use trace::trace;
pub use xy::{Shade, Xy, XyAxis, XyMark, XySeries};

use crate::model::base::{Id, ModelError};

/// The most series, axes, stages, goals, columns or groups of one chart.
const PARTS: usize = 100;
/// The most values of one chart whose values are drawn one by one.
const VALUES: usize = 20_000;
/// The most values of a distribution or of points that are counted in cells.
const MANY: usize = 100_000;

/// Values under one name: a line of a radar chart, a row of a horizon chart or a color of a
/// Marimekko chart.
#[derive(Clone, Debug, PartialEq)]
pub struct SpecialSeries {
    /// Its identity, unique within its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// Its values as the host has them.
    pub values: Arc<[Option<f64>]>,
}

impl SpecialSeries {
    /// A series of values.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        values: impl Into<Arc<[Option<f64>]>>,
    ) -> SpecialSeries {
        SpecialSeries {
            id: Id::new(id),
            title: title.into(),
            values: values.into(),
        }
    }
}

/// The data of one chart.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum SpecialData {
    /// One value against its goal, on a dial.
    Gauge(Gauge),
    /// Several values against their goals, one bar each.
    Goals(Goals),
    /// What is left after each stage.
    Funnel(Funnel),
    /// Profiles over several axes.
    Radar(Radar),
    /// Raw values by group: violins, ridges or a swarm.
    Distribution(Distribution),
    /// Shares in two directions.
    Marimekko(Marimekko),
    /// Many courses in little room.
    Horizon(Horizon),
    /// Records of several variables: a matrix of scatter plots or parallel coordinates.
    Records(Records),
    /// Values on a grid: contours or cells.
    Field(Field),
    /// Many points, counted in hexagons.
    Hexbin(Hexbin),
    /// Values by angle.
    Polar(Polar),
    /// Shares of three parts.
    Ternary(Ternary),
    /// Impedances.
    Smith(Smith),
    /// Two values for each name on one scale.
    Dumbbells(Dumbbells),
    /// Single moments or places in rows.
    Events(Events),
    /// Points in any order and functions over two axes of numbers.
    Xy(Xy),
    /// Vectors on a grid: arrows or lines that follow them.
    Flow(Flow),
    /// Counted things as the segments of a ring.
    Tally(Tally),
    /// Shares of a whole as slices of a circle or of rings.
    Pie(Pie),
}

macro_rules! data {
    ($($kind:ident),+) => {$(
        impl From<$kind> for SpecialData {
            fn from(data: $kind) -> SpecialData {
                SpecialData::$kind(data)
            }
        }
    )+};
}

data!(
    Gauge,
    Goals,
    Funnel,
    Radar,
    Distribution,
    Marimekko,
    Horizon,
    Records,
    Field,
    Hexbin,
    Polar,
    Ternary,
    Smith,
    Dumbbells,
    Events,
    Xy,
    Flow,
    Tally,
    Pie
);

/// What a special chart shows: its data under a title.
#[derive(Clone, Debug)]
pub struct SpecialSpec {
    title: String,
    x_title: String,
    y_title: String,
    unit: String,
    data: SpecialData,
    detail: Option<Detail>,
    shape: usize,
}

impl SpecialSpec {
    /// A chart of this data.
    pub fn new(title: impl Into<String>, data: impl Into<SpecialData>) -> SpecialSpec {
        SpecialSpec {
            title: title.into(),
            x_title: String::new(),
            y_title: String::new(),
            unit: String::new(),
            data: data.into(),
            detail: None,
            shape: 0,
        }
    }

    /// Which of its pictures the chart shows at first, by their order, such as the lines of a
    /// [`Radar`] without their areas. The user can choose another one.
    #[must_use]
    pub fn shown_as(mut self, shape: usize) -> SpecialSpec {
        self.shape = shape;
        self
    }

    /// Which picture is shown at first.
    pub fn first_shape(&self) -> usize {
        self.shape
    }

    /// The titles of the horizontal and the vertical axis, where the chart has them.
    #[must_use]
    pub fn axes(mut self, x: impl Into<String>, y: impl Into<String>) -> SpecialSpec {
        self.x_title = x.into();
        self.y_title = y.into();
        self
    }

    /// What stands after each value, such as `%` or `kWh`.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> SpecialSpec {
        self.unit = unit.into();
        self
    }

    /// Shows a part of the plane a second time, larger and beside the first.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for data other than an [`Xy`], and for a part that begins at or
    /// below zero on a logarithmic axis.
    pub fn detail(mut self, detail: Detail) -> Result<SpecialSpec, ModelError> {
        let SpecialData::Xy(xy) = &self.data else {
            return Err(ModelError::InvalidDomain);
        };
        let [x, y] = detail.ends();
        // Both ends are in their order, so the first says it for both.
        if !xy.shows(x[0], y[0]) {
            return Err(ModelError::InvalidDomain);
        }
        self.detail = Some(detail);
        Ok(self)
    }

    /// The part that is shown a second time.
    pub fn detail_shown(&self) -> Option<&Detail> {
        self.detail.as_ref()
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The titles of both axes.
    pub fn axis_titles(&self) -> (&str, &str) {
        (&self.x_title, &self.y_title)
    }

    /// What stands after each value.
    pub fn unit_text(&self) -> &str {
        &self.unit
    }

    /// The data.
    pub fn data(&self) -> &SpecialData {
        &self.data
    }
}

fn limit(count: usize, most: usize, limit: &'static str) -> Result<(), ModelError> {
    if count > most {
        return Err(ModelError::LimitExceeded { limit });
    }
    Ok(())
}

/// The first identity that occurs twice is an error.
fn unique<'a>(ids: impl Iterator<Item = &'a Id>) -> Result<(), ModelError> {
    let mut seen = HashSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
    }
    Ok(())
}

/// Whether `from` to `to` is a range that numbers can divide.
fn range(from: f64, to: f64) -> Result<(), ModelError> {
    if from.is_finite() && to.is_finite() && to > from && (to - from).is_finite() {
        Ok(())
    } else {
        Err(ModelError::InvalidDomain)
    }
}

/// The value, if there is a finite one.
fn finite(value: Option<f64>) -> Option<f64> {
    value.filter(|v| v.is_finite())
}

/// The smallest and largest finite value. Without a value, or with values too far apart for a
/// number, `None`.
fn extent(values: impl Iterator<Item = f64>) -> Option<[f64; 2]> {
    let ends = values
        .filter(|v| v.is_finite())
        .fold(None, |ends: Option<[f64; 2]>, v| {
            Some(ends.map_or([v, v], |[a, b]| [a.min(v), b.max(v)]))
        })?;
    (ends[1] - ends[0]).is_finite().then_some(ends)
}

/// Ends that are apart: around a single value as much as it is large, or one.
fn widened([from, to]: [f64; 2]) -> [f64; 2] {
    if to > from {
        return [from, to];
    }
    let by = (from.abs() / 2.0).max(0.5);
    [from - by, to + by]
}

/// The series with a value for each of `count` places: what a series does not have is missing. One
/// with more values than places is an error.
fn full(series: Vec<SpecialSeries>, count: usize) -> Result<Vec<SpecialSeries>, ModelError> {
    let filled = |mut s: SpecialSeries| {
        limit(s.values.len(), count, "special.places")?;
        if s.values.len() < count {
            let missing = std::iter::repeat_n(None, count - s.values.len());
            s.values = s.values.iter().copied().chain(missing).collect();
        }
        Ok(s)
    };
    series.into_iter().map(filled).collect()
}

/// Whether there is a group at this position; without named groups there is one.
fn known(group: usize, groups: &[String]) -> Result<(), ModelError> {
    if group < groups.len().max(1) {
        return Ok(());
    }
    Err(ModelError::UnknownId {
        id: Id::new(group.to_string()),
    })
}
