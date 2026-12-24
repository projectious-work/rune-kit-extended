//! Module `model.chart` (`core-charts`): what a chart shows and what can be asked about its data,
//! without Rune.
//!
//! A [`ChartSpec`] names the axes, the series and the reference marks. From it come the layers
//! that the plot engine draws, the viewport that shows everything, the values at a place, the
//! [`ChartSummary`] and the [`ChartTable`]. Every value that these report is the one the host
//! gave, whatever position the chart draws it at (`CHT-008`).

mod facts;
#[cfg(feature = "charts-financial")]
mod financial;
mod frame;
mod spark;
mod spec;

pub use facts::{ChartCell, ChartSummary, ChartTable, SeriesSummary, SeriesValue};
#[cfg(feature = "charts-financial")]
pub use financial::{
    Average, FinancialSpec, FinancialSummary, Overlay, OverlaySummary, Period, PeriodMark,
    moving_average,
};
pub use spec::{AxisKind, AxisSpec, ChartSpec, Mark, Reference, Series};

pub(crate) use facts::{Orders, Reach, values_at};
pub(crate) use frame::{drawn_x, home, layers};
pub(crate) use spark::sparkline_primitives;

#[cfg(test)]
mod tests;
