//! Module `view.charts` (`core-charts`): line, step, area, bar and scatter charts that the user
//! explores by pointer and keyboard or reads as a table, and sparklines.
//!
//! The host keeps a [`ChartState`] and draws it with [`ChartView`], which reports each completed
//! action as one [`ChartEvent`].
//!
//! ```
//! use rune_kit_extended::model::base::Id;
//! use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Series};
//! use rune_kit_extended::model::plot::Sample;
//! use rune_kit_extended::rune::{Cx, El};
//! use rune_kit_extended::rune_kit::Kit;
//! use rune_kit_extended::view::charts::{ChartView, ChartState};
//!
//! struct App {
//!     chart: ChartState,
//! }
//!
//! fn view(app: &App, _: &mut Cx<App>) -> El {
//!     ChartView::new(|a: &App| &a.chart, |a: &mut App| &mut a.chart).build(app, &Kit::neutral(false))
//! }
//!
//! let samples: Vec<Sample> = (0..3).map(|i| Sample { x: f64::from(i), y: Some(1.0) }).collect();
//! let spec = ChartSpec::new(
//!     "Sales",
//!     AxisSpec::new("Day", AxisKind::Linear),
//!     AxisSpec::new("Amount", AxisKind::Linear),
//! )
//! .series(Series::new(Id::new("north"), "North", Mark::Line, samples));
//! let chart = ChartState::new("sales", spec)?;
//! assert_eq!(chart.summary().series[0].count, 3);
//! # let _ = view;
//! # Ok::<(), rune_kit_extended::model::base::ModelError>(())
//! ```

#[cfg(all(feature = "chart-builder", feature = "charts-special-base"))]
mod builder;
#[cfg(all(feature = "calendar-heatmap", feature = "charts-statistical-base"))]
mod calendar;
#[cfg(feature = "series-chart")]
mod chart;
#[cfg(all(feature = "delivery-charts", feature = "charts-statistical-base"))]
mod delivery;
#[cfg(feature = "donut-chart")]
mod donut;
#[cfg(all(feature = "file-export", feature = "series-chart"))]
mod export;
#[cfg(feature = "file-export")]
mod exportable;
#[cfg(feature = "financial-chart")]
mod financial;
mod free;
mod grip;
#[cfg(feature = "series-chart")]
mod group;
mod head;
#[cfg(feature = "index-chart")]
mod index;
mod link;
#[cfg(feature = "charts-network-base")]
mod network;
mod notes;
mod overview;
mod parts;
#[cfg(feature = "file-export")]
mod sheets;
#[cfg(feature = "slope-chart")]
mod slope;
#[cfg(feature = "sparklines")]
mod sparkline;
#[cfg(feature = "charts-special-base")]
mod special;
mod state;
#[cfg(all(feature = "statistical-chart", feature = "charts-statistical-base"))]
mod statistical;
#[cfg(all(feature = "charts-core", feature = "stories"))]
mod story;
mod table;
mod text;
#[cfg(any(feature = "charts-statistical-base", feature = "charts-network-base"))]
mod texts;
mod whole;
mod window;

/// What a chart shows in words, for a text beside it.
#[cfg(feature = "document-embeds")]
pub(in crate::view) fn chart_summary(state: &ChartState, kit: &rune_kit::Kit) -> String {
    let messages = kit.ext::<crate::view::messages::Messages>();
    let more = kit.ext::<crate::view::messages::ChartMessages>();
    text::Formats::default().summary(&messages, &more, state.spec(), state.summary())
}

#[cfg(all(feature = "chart-builder", feature = "charts-special-base"))]
pub use builder::{BuilderEvent, BuilderState, ChartBuilder};
/// The head, the card and the table of a chart, for maps, which look and work like charts.
#[cfg(feature = "map-view")]
pub(in crate::view) mod shared {
    pub(in crate::view) use crate::view::charts::grip::{arrows, grip, is_press, on_handle};
    pub(in crate::view) use crate::view::charts::head::{Bar, Tool, head, tool};
    pub(in crate::view) use crate::view::charts::parts::{beside, card};
    pub(in crate::view) use crate::view::charts::table::{Sheet, scroll_table};
}

#[cfg(all(feature = "calendar-heatmap", feature = "charts-statistical-base"))]
pub use calendar::{CalendarHeatmap, CalendarHeatmapEvent, CalendarHeatmapState};
#[cfg(feature = "series-chart")]
pub use chart::ChartView;
#[cfg(all(
    feature = "delivery-charts",
    feature = "stories",
    feature = "charts-statistical-base"
))]
pub(in crate::view) use delivery::story_delivery;
#[cfg(all(feature = "delivery-charts", feature = "charts-statistical-base"))]
pub use delivery::{
    FlowChart, FlowEvent, FlowState, burn_down_spec, burn_up_spec, cycle_time_spec, delivery_notes,
    throughput_spec,
};
#[cfg(feature = "donut-chart")]
pub use donut::{DonutChart, DonutEvent, DonutState};
#[cfg(all(feature = "file-export", feature = "series-chart"))]
pub use export::ChartPicture;
#[cfg(all(feature = "stories", feature = "financial-chart"))]
pub(in crate::view) use financial::story_financial;
#[cfg(feature = "financial-chart")]
pub use financial::{FinancialChart, FinancialEvent, FinancialState};
#[cfg(feature = "series-chart")]
pub use group::ChartGroup;
#[cfg(feature = "index-chart")]
pub use index::{IndexChart, IndexEvent, IndexState};
#[cfg(feature = "sankey-chart")]
pub use network::{FlowItem, SankeyChart, SankeyEvent, SankeyState};
#[cfg(feature = "hierarchy-chart")]
pub use network::{HierarchyChart, HierarchyEvent, HierarchyKind, HierarchyState};
#[cfg(all(feature = "charts-network", feature = "stories"))]
pub(in crate::view) use network::{story_hierarchy, story_sankey};
pub use notes::NoteMode;
#[cfg(feature = "slope-chart")]
pub use slope::{Change, SlopeChart, SlopeEvent, SlopeState};
#[cfg(feature = "sparklines")]
pub use sparkline::{Sparkline, SparklineData};
#[cfg(all(feature = "charts-special-base", feature = "stories"))]
pub(in crate::view) use special::story_special;
#[cfg(feature = "charts-special-base")]
pub use special::{MovedPart, SpecialChart, SpecialEvent, SpecialItem, SpecialMove, SpecialState};
pub use state::{ChartEvent, ChartNote, ChartState, ValueMove};
#[cfg(all(
    feature = "statistical-chart",
    feature = "stories",
    feature = "charts-statistical-base"
))]
pub(in crate::view) use statistical::story_statistical;
#[cfg(all(feature = "statistical-chart", feature = "charts-statistical-base"))]
pub use statistical::{StatItem, StatisticalChart, StatisticalEvent, StatisticalState};
#[cfg(all(
    feature = "charts-core",
    feature = "stories",
    feature = "document-embeds"
))]
pub(in crate::view) use story::story_block_chart;
#[cfg(all(
    feature = "charts-core",
    feature = "stories",
    feature = "charts-statistical-base"
))]
pub(in crate::view) use story::story_days;
#[cfg(all(feature = "charts-core", feature = "stories"))]
pub(in crate::view) use story::{
    story_chart, story_donut, story_live, story_slope, story_sparklines,
};
