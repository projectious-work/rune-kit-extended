//! The description of a chart and its errors (`CHT-001`).

use std::collections::HashSet;
use std::sync::Arc;

use super::stack;
use crate::model::base::{Id, ModelError};
use crate::model::plot::{Along, Axis, Layer, Range, Sample, Samples};

/// How a series is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Mark {
    /// Straight from sample to sample.
    Line,
    /// Each value holds until the next sample.
    Step,
    /// A line with the area down to zero.
    Area,
    /// A bar from zero per sample.
    Bars,
    /// A marker per sample.
    Points,
    /// The area between a lowest and a highest value per sample; made with [`Series::band`].
    Band,
    /// A marker per sample, whose area is a third value; made with [`Series::bubbles`].
    Bubbles,
}

/// How bars and areas of several series stand together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Stacking {
    /// Bars side by side, areas each from zero.
    #[default]
    None,
    /// Each on top of the one before, so that the whole can be read.
    Values,
    /// The same as shares of the whole at each place, from 0 to 100 percent.
    Shares,
}

/// A sample of [`Series::band`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BandSample {
    /// Where it is on the x axis.
    pub x: f64,
    /// The lowest and the highest value, if there are any.
    pub range: Option<(f64, f64)>,
}

/// A sample of [`Series::bubbles`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bubble {
    /// Where it is on the x axis.
    pub x: f64,
    /// Its value, if it has one.
    pub y: Option<f64>,
    /// The value that the area of its marker shows, zero or more.
    pub size: f64,
}

/// The area between two lines (`BND-010`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    /// The line that is compared.
    pub of: Id,
    /// The line that it is compared with.
    pub to: Id,
}

/// One series of a chart. The samples are the host's own, shared without a copy.
#[derive(Clone, Debug)]
pub struct Series {
    /// Its identity, unique among the series and references of its chart.
    pub id: Id,
    /// Its name in the legend, tooltip and table.
    pub title: String,
    /// How it is drawn.
    pub mark: Mark,
    /// Its values; a `y` of `None` is missing. Lines, steps and areas need an `x` that does not
    /// decrease.
    pub samples: Samples,
    /// Whether a line, step or area connects the neighbours of a missing value.
    pub bridged: bool,
    /// Whether the library computed the values, so that texts write them shorter (`CHT-008`).
    pub computed: bool,
    /// The lowest and highest value of a band, or the error bar of each sample.
    pub(crate) ranges: Option<Arc<[Range]>>,
    /// The third value of bubbles.
    pub(crate) sizes: Option<Arc<[f64]>>,
    /// The series whose color it has.
    alike: Option<Id>,
    /// Whether each value of a line has a marker.
    pub(crate) marked: bool,
    /// Whether its values are read at the second value axis.
    pub(crate) second: bool,
    /// Whether a line bends at its values instead of having corners there.
    pub(crate) smooth: bool,
    /// The course of a computed line between its values.
    pub(crate) course: Option<Samples>,
}

impl Series {
    /// A series with a gap at every missing value.
    pub fn new(
        id: Id,
        title: impl Into<String>,
        mark: Mark,
        samples: impl Into<Samples>,
    ) -> Series {
        Series {
            id,
            title: title.into(),
            mark,
            samples: samples.into(),
            bridged: false,
            computed: false,
            ranges: None,
            sizes: None,
            alike: None,
            marked: false,
            second: false,
            smooth: false,
            course: None,
        }
    }

    /// The same line with a marker at each value (`SPR-003`). The markers stand only where they
    /// have room beside each other. Only for lines.
    #[must_use]
    pub fn marked(mut self) -> Series {
        self.marked = true;
        self
    }

    /// The same line without corners (`SPR-004`): it bends at its values and never goes higher or
    /// lower between two of them than they are. Only for lines that do not stand on each other.
    #[must_use]
    pub fn smoothed(mut self) -> Series {
        self.smooth = true;
        self
    }

    /// Whether the line has no corners.
    pub fn is_smoothed(&self) -> bool {
        self.smooth
    }

    /// The same series, read at the second value axis of its chart (`SPR-010`).
    #[must_use]
    pub fn on_second_axis(mut self) -> Series {
        self.second = true;
        self
    }

    /// Whether each value has a marker on its line.
    pub fn is_marked(&self) -> bool {
        self.marked
    }

    /// Whether the series is read at the second value axis.
    pub fn is_on_second_axis(&self) -> bool {
        self.second
    }

    /// The same series in the color of another one, because it belongs to that one: a band
    /// around its line, or the trend of its values (`BND-004`). Its pattern stays its own. Not for
    /// bars, which only their color and sign tell apart.
    #[must_use]
    pub fn colored_like(mut self, series: Id) -> Series {
        self.alike = Some(series);
        self
    }

    /// The area between the lowest and the highest value of each sample (`BND-001`). The `y` of
    /// its samples is the highest value.
    pub fn band(id: Id, title: impl Into<String>, samples: &[BandSample]) -> Series {
        let highest = samples.iter().map(|s| Sample {
            x: s.x,
            y: s.range.map(|(_, high)| high),
        });
        let mut series = Series::new(id, title, Mark::Band, highest.collect::<Samples>());
        series.ranges = Some(samples.iter().map(|s| s.range).collect());
        series
    }

    /// Markers whose area shows a third value (`PTC-001`).
    pub fn bubbles(id: Id, title: impl Into<String>, samples: &[Bubble]) -> Series {
        let places = samples.iter().map(|s| Sample { x: s.x, y: s.y });
        let mut series = Series::new(id, title, Mark::Bubbles, places.collect::<Samples>());
        series.sizes = Some(samples.iter().map(|s| s.size).collect());
        series
    }

    /// The same series with an error bar from the lowest to the highest value of each sample, in
    /// the order of the samples; `None` for a sample without one (`BND-020`).
    #[must_use]
    pub fn errors(mut self, ranges: impl IntoIterator<Item = Option<(f64, f64)>>) -> Series {
        self.ranges = Some(ranges.into_iter().collect());
        self
    }

    /// The range of the sample at `index`: of a band, or its error bar.
    pub fn range(&self, index: usize) -> Option<(f64, f64)> {
        self.ranges.as_ref()?.get(index).copied().flatten()
    }

    /// The third value of the bubble at `index`.
    pub fn size(&self, index: usize) -> Option<f64> {
        self.sizes.as_ref()?.get(index).copied()
    }

    /// The errors of the values beside the samples.
    fn check_extras(&self) -> Result<(), ModelError> {
        if (self.mark == Mark::Band && self.ranges.is_none())
            || (self.mark == Mark::Bubbles) != self.sizes.is_some()
        {
            return Err(ModelError::InvalidDomain);
        }
        if (self.marked || self.smooth) && self.mark != Mark::Line {
            return Err(ModelError::InvalidDomain);
        }
        if let Some(sizes) = &self.sizes {
            if sizes.len() != self.samples.len() || self.ranges.is_some() {
                return Err(ModelError::InvalidDomain);
            }
            if let Some(index) = sizes.iter().position(|s| !s.is_finite()) {
                return Err(ModelError::NonFinite { index });
            }
            if sizes.iter().any(|&s| s < 0.0) {
                return Err(ModelError::InvalidDomain);
            }
        }
        let Some(ranges) = &self.ranges else {
            return Ok(());
        };
        let drawn = matches!(
            self.mark,
            Mark::Band | Mark::Line | Mark::Points | Mark::Bars
        );
        if ranges.len() != self.samples.len() || !drawn {
            return Err(ModelError::InvalidDomain);
        }
        for (index, (range, sample)) in ranges.iter().zip(self.samples.iter()).enumerate() {
            let Some((low, high)) = *range else { continue };
            if !low.is_finite() || !high.is_finite() {
                return Err(ModelError::NonFinite { index });
            }
            // An error bar without its value would say something about nothing.
            if low > high || sample.y.is_none_or(|y| y < low || y > high) {
                return Err(ModelError::InvalidInterval { index });
            }
        }
        Ok(())
    }

    /// The same series, connected across missing values.
    #[must_use]
    pub fn bridged(mut self) -> Series {
        self.bridged = true;
        self
    }

    /// The layer of `samples` in this series' mark, before any place on the axis is changed.
    pub(super) fn layer(&self, samples: Samples, width: f64) -> Result<Layer, ModelError> {
        let none = Arc::from([]);
        let mut layer = match self.mark {
            Mark::Line | Mark::Step | Mark::Band => Layer::line(self.id.clone(), none),
            Mark::Area => Layer::area(self.id.clone(), none, 0.0),
            Mark::Bars => Layer::bars(self.id.clone(), none, width),
            Mark::Points | Mark::Bubbles => Layer::scatter(self.id.clone(), none),
        }?;
        layer.check_samples(&samples)?;
        layer.with_samples(samples, None);
        Ok(if self.bridged { layer.bridged() } else { layer })
    }
}

/// What an axis measures.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum AxisKind {
    /// Plain numbers.
    Linear,
    /// Positive numbers by their decimal logarithm.
    Log,
    /// Milliseconds since the Unix epoch, shown in UTC.
    Time,
    /// Named categories; the sample at position `i` belongs to the `i`-th. The x axis only.
    Categories(Arc<[String]>),
}

/// The title and kind of an axis.
#[derive(Clone, Debug, PartialEq)]
pub struct AxisSpec {
    /// The title beside the axis; empty for none.
    pub title: String,
    /// What it measures.
    pub kind: AxisKind,
}

impl AxisSpec {
    /// An axis with this title.
    pub fn new(title: impl Into<String>, kind: AxisKind) -> AxisSpec {
        AxisSpec {
            title: title.into(),
            kind,
        }
    }

    /// The axis of the plot engine that draws this one: categories are bands.
    pub(crate) fn plot_axis(&self) -> Axis {
        match self.kind {
            AxisKind::Linear => Axis::Linear,
            AxisKind::Log => Axis::Log,
            AxisKind::Time => Axis::Time,
            AxisKind::Categories(_) => Axis::Band,
        }
    }
}

/// A labelled line or band behind the series: a line where `from` equals `to`.
#[derive(Clone, Debug, PartialEq)]
pub struct Reference {
    /// Its identity, unique among the series and references of its chart.
    pub id: Id,
    /// What it says.
    pub label: String,
    /// Which axis `from` and `to` belong to.
    pub along: Along,
    /// The first value.
    pub from: f64,
    /// The last value.
    pub to: f64,
}

impl Reference {
    /// A line at one value of an axis.
    pub fn new(id: Id, label: impl Into<String>, along: Along, at: f64) -> Reference {
        Reference {
            id,
            label: label.into(),
            along,
            from: at,
            to: at,
        }
    }
}

/// What a chart shows.
#[derive(Clone, Debug)]
pub struct ChartSpec {
    title: String,
    x: AxisSpec,
    y: AxisSpec,
    series: Vec<Series>,
    references: Vec<Reference>,
    stacking: Stacking,
    horizontal: bool,
    connected: bool,
    difference: Option<Difference>,
    size_title: String,
    /// Which marks stand on each other where the chart is stacked.
    stacks: [bool; 3],
    leftward: bool,
    second_y: Option<AxisSpec>,
}

/// The place of a mark among those that can be stacked.
pub(crate) fn stack_of(mark: Mark) -> Option<usize> {
    match mark {
        Mark::Bars => Some(0),
        Mark::Area => Some(1),
        Mark::Line => Some(2),
        _ => None,
    }
}

impl ChartSpec {
    /// A chart without series.
    pub fn new(title: impl Into<String>, x: AxisSpec, y: AxisSpec) -> ChartSpec {
        ChartSpec {
            title: title.into(),
            x,
            y,
            series: Vec::new(),
            references: Vec::new(),
            stacking: Stacking::None,
            horizontal: false,
            connected: false,
            difference: None,
            size_title: String::new(),
            stacks: [true, true, false],
            leftward: false,
            second_y: None,
        }
    }

    /// Puts all bars on top of each other, and all areas (`STK-001`).
    #[must_use]
    pub fn stacked(mut self, stacking: Stacking) -> ChartSpec {
        self.stacking = stacking;
        self
    }

    /// The marks that stand on each other in a stacked chart, instead of all bars and all areas
    /// (`SPR-001`): lines too, or only the areas behind bars that stand side by side. Only bars,
    /// areas and lines can be stacked; other marks are not.
    #[must_use]
    pub fn stacked_marks(mut self, marks: &[Mark]) -> ChartSpec {
        self.stacks = [false; 3];
        for place in marks.iter().filter_map(|&m| stack_of(m)) {
            self.stacks[place] = true;
        }
        self
    }

    /// Whether series of this mark stand on each other.
    pub fn stacks(&self, mark: Mark) -> bool {
        self.stacking != Stacking::None && stack_of(mark).is_some_and(|place| self.stacks[place])
    }

    /// A second value axis at the right, with a scale of its own for the series that are read
    /// there (`SPR-010`). Its labels stand at the grid lines of the first one. Both axes are of
    /// plain numbers, and reference marks belong to the first.
    #[must_use]
    pub fn second_y(mut self, axis: AxisSpec) -> ChartSpec {
        self.second_y = Some(axis);
        self
    }

    /// The second value axis, if the chart has one.
    pub fn second_axis(&self) -> Option<&AxisSpec> {
        self.second_y.as_ref()
    }

    /// As [`ChartSpec::horizontal`], with the values from right to left: the bars begin at the
    /// right edge, where the names stand (`SPR-005`). Only for an axis of plain numbers.
    #[must_use]
    pub fn leftward(mut self) -> ChartSpec {
        self.horizontal = true;
        self.leftward = true;
        self
    }

    /// Whether the values run from right to left.
    pub fn is_leftward(&self) -> bool {
        self.horizontal && self.leftward
    }

    /// Draws the categories from top to bottom and the values from left to right (`STK-010`),
    /// for rankings and long names. Only for categories with bars and points.
    #[must_use]
    pub fn horizontal(mut self) -> ChartSpec {
        self.horizontal = true;
        self
    }

    /// Connects the points of each category by a line, so that the eye goes from one value to the
    /// other (`PTC-020`). Only for categories with nothing but points.
    #[must_use]
    pub fn connected(mut self) -> ChartSpec {
        self.connected = true;
        self
    }

    /// Fills the area between two lines, in one color where `of` is above `to` and in another
    /// where it is below (`BND-010`).
    #[must_use]
    pub fn difference(mut self, of: Id, to: Id) -> ChartSpec {
        self.difference = Some(Difference { of, to });
        self
    }

    /// What the size of the bubbles stands for, for the tooltip and the table.
    #[must_use]
    pub fn size_title(mut self, title: impl Into<String>) -> ChartSpec {
        self.size_title = title.into();
        self
    }

    /// How bars and areas stand together.
    pub fn stacking(&self) -> Stacking {
        self.stacking
    }

    /// Whether the values run from left to right.
    pub fn is_horizontal(&self) -> bool {
        self.horizontal
    }

    /// Whether the points of each category are connected.
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    /// The lines whose difference is filled.
    pub fn compared(&self) -> Option<&Difference> {
        self.difference.as_ref()
    }

    /// What the size of the bubbles stands for; empty where the host does not say.
    pub fn sizes_mean(&self) -> &str {
        &self.size_title
    }

    /// The axes of the plot: the horizontal and the vertical one as they are drawn.
    pub(crate) fn plot_axes(&self) -> [Axis; 2] {
        let axes = [self.x.plot_axis(), self.y.plot_axis()];
        if self.horizontal {
            [axes[1], axes[0]]
        } else {
            axes
        }
    }

    /// Whether the chart shows only what appended samples can be added to (`LIV-001`).
    pub(crate) fn is_plain(&self) -> bool {
        let plain = |s: &Series| {
            s.ranges.is_none() && s.sizes.is_none() && !s.marked && !s.smooth && s.course.is_none()
        };
        self.stacking == Stacking::None
            && !self.horizontal
            && !self.connected
            && self.difference.is_none()
            && self.second_y.is_none()
            && self.series.iter().all(plain)
    }

    /// The number of the series whose color `series` has, if that is another one.
    pub(crate) fn color_of(&self, series: &Series) -> Option<usize> {
        let alike = series.alike.as_ref()?;
        self.series.iter().position(|s| &s.id == alike)
    }

    fn check_colors(&self) -> Result<(), ModelError> {
        for (series, alike) in self
            .series
            .iter()
            .filter_map(|s| Some((s, s.alike.as_ref()?)))
        {
            let of = self.series.iter().find(|s| &s.id == alike);
            let of = of.ok_or_else(|| ModelError::UnknownId { id: alike.clone() })?;
            if series.mark == Mark::Bars || of.id == series.id || of.alike.is_some() {
                return Err(ModelError::InvalidDomain);
            }
        }
        Ok(())
    }

    /// The two lines that are compared.
    pub(crate) fn compared_lines(&self) -> Option<(&Series, &Series)> {
        let difference = self.difference.as_ref()?;
        let find = |id: &Id| self.series.iter().find(|s| &s.id == id);
        Some((find(&difference.of)?, find(&difference.to)?))
    }

    fn check_difference(&self) -> Result<(), ModelError> {
        let Some(difference) = &self.difference else {
            return Ok(());
        };
        for id in [&difference.of, &difference.to] {
            let line = self.series.iter().find(|s| &s.id == id);
            let line = line.ok_or_else(|| ModelError::UnknownId { id: id.clone() })?;
            // Between its values a curved line has more places than the other one.
            let curved = line.smooth || line.course.is_some();
            let apart = line.bridged || line.second || self.stacks(Mark::Line);
            if line.mark != Mark::Line || curved || apart {
                return Err(ModelError::InvalidDomain);
            }
        }
        match self.compared_lines() {
            Some((of, to)) if of.id != to.id => stack::same_places(of, to),
            _ => Err(ModelError::InvalidDomain),
        }
    }

    fn check_horizontal(&self) -> Result<(), ModelError> {
        let fits = |s: &Series| matches!(s.mark, Mark::Bars | Mark::Points);
        let ok = self.categories().is_some() && self.series.iter().all(fits);
        let points =
            self.categories().is_some() && self.series.iter().all(|s| s.mark == Mark::Points);
        ((ok || !self.horizontal) && (points || !self.connected))
            .then_some(())
            .ok_or(ModelError::InvalidDomain)
    }

    /// The rules of the direction and of the second axis (`errors` of `spreadsheet-charts`).
    fn check_values(&self) -> Result<(), ModelError> {
        let plain = self.y.kind == AxisKind::Linear;
        let second = match &self.second_y {
            Some(axis) => {
                let shares = |s: &Series| {
                    s.second && self.stacking == Stacking::Shares && self.stacks(s.mark)
                };
                axis.kind == AxisKind::Linear
                    && plain
                    && !self.horizontal
                    && !self.series.iter().any(shares)
            }
            None => self.series.iter().all(|s| !s.second),
        };
        (second && (plain || !self.leftward))
            .then_some(())
            .ok_or(ModelError::InvalidDomain)
    }

    /// Adds a series above the others.
    #[must_use]
    pub fn series(mut self, series: Series) -> ChartSpec {
        self.series.push(series);
        self
    }

    /// Adds a reference line or band.
    #[must_use]
    pub fn reference(mut self, reference: Reference) -> ChartSpec {
        self.references.push(reference);
        self
    }

    /// The title of the chart.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The horizontal axis.
    pub fn x(&self) -> &AxisSpec {
        &self.x
    }

    /// The vertical axis.
    pub fn y(&self) -> &AxisSpec {
        &self.y
    }

    /// The series, in order.
    pub fn all_series(&self) -> &[Series] {
        &self.series
    }

    /// The series, to append to.
    pub(crate) fn series_mut(&mut self) -> &mut [Series] {
        &mut self.series
    }

    /// The reference marks, in order.
    pub fn references(&self) -> &[Reference] {
        &self.references
    }

    /// The names of the categories of the x axis, if it has them.
    pub(crate) fn categories(&self) -> Option<&Arc<[String]>> {
        match &self.x.kind {
            AxisKind::Categories(names) => Some(names),
            _ => None,
        }
    }

    /// The first error of the description: a repeated identity, categories on the y axis, a
    /// sample at a position without a category, then the errors of the layers.
    ///
    /// # Errors
    ///
    /// As `errors` of `core-charts`.
    pub fn check(&self) -> Result<(), ModelError> {
        let mut seen = HashSet::new();
        let ids = self.series.iter().map(|s| &s.id);
        for id in ids.chain(self.references.iter().map(|r| &r.id)) {
            if !seen.insert(id) {
                return Err(ModelError::DuplicateId { id: id.clone() });
            }
        }
        if matches!(self.y.kind, AxisKind::Categories(_)) {
            return Err(ModelError::InvalidDomain);
        }
        if let Some(names) = self.categories() {
            // A position that is not finite is an error of its layer.
            let outside = |s: &Sample| {
                s.x.is_finite() && (s.x < 0.0 || s.x.fract() != 0.0 || s.x >= names.len() as f64)
            };
            if let Some(series) = self.series.iter().find(|s| s.samples.iter().any(outside)) {
                return Err(ModelError::UnknownId {
                    id: series.id.clone(),
                });
            }
        }
        for series in &self.series {
            // The widths of the bars come from the data, so they are checked with one that holds.
            series.layer(series.samples.clone(), 1.0)?;
            series.check_extras()?;
        }
        for r in &self.references {
            Layer::reference(r.id.clone(), r.along, r.from, r.to)?;
        }
        self.check_horizontal()?;
        self.check_values()?;
        self.check_difference()?;
        self.check_colors()?;
        stack::check(self)
    }
}
