//! Module `model.chart` (`core-charts`): what a chart shows and what can be asked about its data,
//! without Rune.
//!
//! A [`ChartSpec`] names the axes, the series and the reference marks. From it come the layers
//! that the plot engine draws, the viewport that shows everything, the values at a place, the
//! [`ChartSummary`] and the [`ChartTable`]. Every value that these report is the one the host
//! gave, whatever position the chart draws it at (`CHT-008`).

#[cfg(feature = "charts-special")]
mod builder;
#[cfg(feature = "charts-statistical")]
mod days;
#[cfg(feature = "charts-statistical")]
mod delivery;
mod facts;
#[cfg(feature = "charts-financial")]
mod financial;
mod fit;
mod frame;
mod index;
mod live;
pub(crate) mod moves;
#[cfg(feature = "charts-network")]
mod network;
mod parts;
mod second;
mod smooth;
mod spark;
mod spec;
#[cfg(feature = "charts-special")]
mod special;
mod stack;
#[cfg(feature = "charts-statistical")]
mod statistical;
mod trend;

#[cfg(feature = "charts-special")]
pub(crate) use builder::Family;
#[cfg(feature = "charts-special")]
pub use builder::{
    BarsToward, BuilderColumn, BuilderTable, BuilderValues, Built, BuiltChange, BuiltChart,
    ChartChoice, CombinedMark, LineLook, Recipe, RecipeGap, Role, Total,
};
#[cfg(feature = "charts-statistical")]
pub use days::DayValues;
#[cfg(feature = "charts-statistical")]
pub use delivery::{
    Audit, BurnDay, BurnValues, CyclePoint, CycleTimes, Delivery, DeliveryRange, Fault, FlowDay,
    Grain, Measure, PERCENTILES, Throughput, WorkItem, day_of,
};
pub use facts::{ChartCell, ChartSummary, ChartTable, SeriesSummary, SeriesValue};
#[cfg(feature = "charts-financial")]
pub use financial::{
    Average, FinancialSpec, FinancialSummary, Overlay, OverlaySummary, Period, PeriodMark,
    moving_average,
};
pub use fit::CurveFit;
pub use live::{Appended, Live};
pub(crate) use live::{Change, Feed, back_x, extent_x, follow, follow_y, width_of};
#[cfg(feature = "charts-network")]
pub use network::{
    Amount, FLOW_LAYERS, FLOW_LINKS, FLOW_NODES, FlowGraph, FlowLayout, FlowLink, FlowNode,
    FlowSizes, HIERARCHY_DEPTH, HIERARCHY_ITEMS, Hierarchy, HierarchyItem, HierarchyNode,
    LinkFacts, NodeBox, NodeFacts, Part, Ribbon, Sector, Tile, flow_layout, sunburst, treemap,
};
pub use parts::SharePart;
pub use spec::{
    AxisKind, AxisSpec, BandSample, Bubble, ChartSpec, Difference, Mark, Reference, Series,
    Stacking,
};
#[cfg(feature = "charts-special")]
pub(crate) use special::trace;
#[cfg(feature = "charts-special")]
pub use special::{
    Contour, Curve, Detail, Distribution, DistributionGroup, Dumbbell, Dumbbells, EventRow, Events,
    Field, FieldBand, Flow, Formula, FormulaError, FunctionTextError, Functions, Funnel, Gauge,
    Goal, GoalBand, Goals, HexCell, Hexbin, Horizon, Marimekko, MarimekkoCell, Pie, PieRest,
    PieSlice, Polar, PolarMark, PolarSeries, PolarZero, Quality, Radar, RadarAxis, Record, Records,
    Shade, Smith, SmithPoint, SmithSeries, SpecialData, SpecialSeries, SpecialSpec, Stage,
    StageFigures, Tally, TallyGroup, TallyTone, Ternary, TernaryPoint, Variable, Xy, XyAxis,
    XyMark, XySeries, spectrogram,
};
pub(crate) use stack::{Places, share};
#[cfg(feature = "charts-statistical")]
pub(crate) use statistical::bin_of;
#[cfg(feature = "charts-statistical")]
pub use statistical::{
    Binning, BoxFigures, BoxGroup, ColorScale, Figures, FlowBar, HeatAxis, HeatCell, HeatData,
    HeatFigures, Heatmap, HistogramFigures, ParetoBar, ParetoFigures, ParetoItem, Reading, Spread,
    StatData, StatSpec, WaterfallFigures, WaterfallKind, WaterfallStep,
};
pub use trend::{LinearFit, Trend};

// The types of the plot engine that a chart's data are made of.
#[cfg(feature = "embeds")]
pub(crate) use crate::model::plot::{Along, Sample};
pub(crate) use facts::{Orders, Reach, values_at};
#[cfg(feature = "charts-statistical")]
pub(crate) use frame::{BESIDE, wider};
pub(crate) use frame::{bar_width, drawn_x, home, layers};
pub(crate) use index::indexed;
pub(crate) use parts::{Piece, check as check_parts, pieces, total};
pub(crate) use spark::sparkline_primitives;

#[cfg(test)]
mod tests;
