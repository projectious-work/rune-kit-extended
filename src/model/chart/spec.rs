//! The description of a chart and its errors (`CHT-001`).

use std::collections::HashSet;
use std::sync::Arc;

use crate::model::base::{Id, ModelError};
use crate::model::plot::{Along, Axis, Layer, Sample, Samples};

/// How a series is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
        }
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
            Mark::Line | Mark::Step => Layer::line(self.id.clone(), none),
            Mark::Area => Layer::area(self.id.clone(), none, 0.0),
            Mark::Bars => Layer::bars(self.id.clone(), none, width),
            Mark::Points => Layer::scatter(self.id.clone(), none),
        }?;
        layer.check_samples(&samples)?;
        layer.with_samples(samples, None);
        Ok(if self.bridged { layer.bridged() } else { layer })
    }
}

/// What an axis measures.
#[derive(Clone, Debug, PartialEq)]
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

/// What a chart shows.
#[derive(Clone, Debug)]
pub struct ChartSpec {
    title: String,
    x: AxisSpec,
    y: AxisSpec,
    series: Vec<Series>,
    references: Vec<Reference>,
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
        }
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
        }
        for r in &self.references {
            Layer::reference(r.id.clone(), r.along, r.from, r.to)?;
        }
        Ok(())
    }
}
