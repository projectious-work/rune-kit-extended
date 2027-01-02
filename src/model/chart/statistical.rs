//! The description of statistical and business charts and the numbers computed from it
//! (`statistical-charts`): histogram, box plot, heatmap, waterfall and Pareto.
//!
//! Every number that a chart shows comes from [`StatSpec::figures`], from all data.

mod boxes;
mod flow;
mod heatmap;
mod histogram;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use crate::model::base::ModelError;

pub(super) use boxes::quantile;
pub use boxes::{BoxFigures, BoxGroup, Spread};
pub use flow::{
    FlowBar, ParetoBar, ParetoFigures, ParetoItem, WaterfallFigures, WaterfallKind, WaterfallStep,
};
pub use heatmap::{ColorScale, HeatAxis, HeatCell, HeatData, HeatFigures, Heatmap};
pub use histogram::{Binning, HistogramFigures};

/// The most bins of a histogram or of a heatmap axis.
const BINS: usize = 1000;
/// The most groups, cells, steps and categories.
const GROUPS: usize = 1000;
const CELLS: usize = 10_000;
const STEPS: usize = 1000;
const CATEGORIES: usize = 1000;

fn limit(count: usize, most: usize, limit: &'static str) -> Result<(), ModelError> {
    if count > most {
        return Err(ModelError::LimitExceeded { limit });
    }
    Ok(())
}

/// Edges of bins: at least two, finite and strictly increasing.
fn check_edges(edges: &[f64]) -> Result<(), ModelError> {
    limit(edges.len().saturating_sub(1), BINS, "statistical.bins")?;
    let rising = edges.windows(2).all(|p| p[0] < p[1]);
    let finite = edges.iter().all(|e| e.is_finite());
    // The last check rules out a width that no number can hold.
    let wide = edges.len() >= 2 && (edges[edges.len() - 1] - edges[0]).is_finite();
    if rising && finite && wide {
        Ok(())
    } else {
        Err(ModelError::InvalidDomain)
    }
}

/// The bin of `value`: each includes its lower edge and not its upper one, the last both
/// (`STA-010`).
pub(crate) fn bin_of(edges: &[f64], value: f64) -> Option<usize> {
    let last = edges.len().checked_sub(2)?;
    if !(edges[0]..=edges[last + 1]).contains(&value) {
        return None;
    }
    Some(
        edges
            .partition_point(|&e| e <= value)
            .saturating_sub(1)
            .min(last),
    )
}

/// What one place of the data holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reading {
    /// No value.
    Missing,
    /// A value that is not finite.
    NotFinite,
    /// A finite value.
    Value(f64),
}

impl Reading {
    pub(crate) fn of(value: Option<f64>) -> Reading {
        match value {
            None => Reading::Missing,
            Some(v) if v.is_finite() => Reading::Value(v),
            Some(_) => Reading::NotFinite,
        }
    }

    /// The finite value, if there is one.
    pub fn value(self) -> Option<f64> {
        match self {
            Reading::Value(v) => Some(v),
            _ => None,
        }
    }
}

/// The data of one kind of chart.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum StatData {
    /// Raw values in bins.
    Histogram {
        /// The values as the host has them.
        values: Arc<[Option<f64>]>,
        /// How the bins are made.
        binning: Binning,
    },
    /// Raw values by category.
    Boxes(Vec<BoxGroup>),
    /// A value for each pair of two axes.
    Heatmap(Heatmap),
    /// A start, changes and totals.
    Waterfall(Arc<[WaterfallStep]>),
    /// Categories by value.
    Pareto(Arc<[ParetoItem]>),
}

/// The numbers computed from the data of one kind.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Figures {
    /// Of a histogram.
    Histogram(HistogramFigures),
    /// Of a box plot: one for each group, in order.
    Boxes(Vec<BoxFigures>),
    /// Of a heatmap.
    Heatmap(HeatFigures),
    /// Of a waterfall.
    Waterfall(WaterfallFigures),
    /// Of a Pareto chart.
    Pareto(ParetoFigures),
}

/// What a statistical chart shows.
#[derive(Clone, Debug)]
pub struct StatSpec {
    title: String,
    x_title: String,
    y_title: String,
    data: StatData,
}

impl StatSpec {
    /// A chart of this data.
    pub fn new(title: impl Into<String>, data: StatData) -> StatSpec {
        StatSpec {
            title: title.into(),
            x_title: String::new(),
            y_title: String::new(),
            data,
        }
    }

    /// A histogram of `values` in bins made by `binning`.
    pub fn histogram(
        title: impl Into<String>,
        values: impl Into<Arc<[Option<f64>]>>,
        binning: Binning,
    ) -> StatSpec {
        let values = values.into();
        StatSpec::new(title, StatData::Histogram { values, binning })
    }

    /// A box plot with one box for each group.
    pub fn box_plot(title: impl Into<String>, groups: Vec<BoxGroup>) -> StatSpec {
        StatSpec::new(title, StatData::Boxes(groups))
    }

    /// A heatmap.
    pub fn heatmap(title: impl Into<String>, heatmap: Heatmap) -> StatSpec {
        StatSpec::new(title, StatData::Heatmap(heatmap))
    }

    /// A waterfall.
    pub fn waterfall(title: impl Into<String>, steps: Vec<WaterfallStep>) -> StatSpec {
        StatSpec::new(title, StatData::Waterfall(steps.into()))
    }

    /// A Pareto chart.
    pub fn pareto(title: impl Into<String>, items: Vec<ParetoItem>) -> StatSpec {
        StatSpec::new(title, StatData::Pareto(items.into()))
    }

    /// The title beside the horizontal axis.
    #[must_use]
    pub fn x_title(mut self, title: impl Into<String>) -> StatSpec {
        self.x_title = title.into();
        self
    }

    /// The title beside the vertical axis.
    #[must_use]
    pub fn y_title(mut self, title: impl Into<String>) -> StatSpec {
        self.y_title = title.into();
        self
    }

    /// The title of the chart.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The titles of both axes.
    pub fn axis_titles(&self) -> (&str, &str) {
        (&self.x_title, &self.y_title)
    }

    /// The data.
    pub fn data(&self) -> &StatData {
        &self.data
    }

    /// Every number that the chart shows (`STA-002`).
    ///
    /// # Errors
    ///
    /// The first error of the description, as `errors` of `statistical-charts`.
    pub fn figures(&self) -> Result<Figures, ModelError> {
        Ok(match &self.data {
            StatData::Histogram { values, binning } => {
                Figures::Histogram(histogram::figures(values, binning)?)
            }
            StatData::Boxes(groups) => Figures::Boxes(boxes::figures(groups)?),
            StatData::Heatmap(map) => Figures::Heatmap(heatmap::figures(map)?),
            StatData::Waterfall(steps) => Figures::Waterfall(flow::waterfall(steps)?),
            StatData::Pareto(items) => Figures::Pareto(flow::pareto(items)?),
        })
    }
}
