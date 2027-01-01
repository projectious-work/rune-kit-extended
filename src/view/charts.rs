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

#[cfg(feature = "charts-special")]
mod builder;
#[cfg(feature = "charts-statistical")]
mod calendar;
mod chart;
#[cfg(feature = "charts-statistical")]
mod delivery;
mod donut;
#[cfg(feature = "export")]
mod export;
#[cfg(feature = "export")]
mod exportable;
#[cfg(feature = "charts-financial")]
mod financial;
mod free;
mod grip;
mod group;
mod head;
mod index;
mod link;
#[cfg(feature = "charts-network")]
mod network;
mod notes;
mod overview;
mod parts;
#[cfg(feature = "marks")]
mod places;
#[cfg(feature = "export")]
mod sheets;
mod slope;
mod sparkline;
#[cfg(feature = "charts-special")]
mod special;
mod state;
#[cfg(feature = "charts-statistical")]
mod statistical;
#[cfg(feature = "stories")]
mod story;
mod table;
mod text;
#[cfg(any(feature = "charts-statistical", feature = "charts-network"))]
mod texts;
mod whole;
mod window;

/// What a chart shows in words, for a text beside it.
#[cfg(feature = "embeds")]
pub(in crate::view) fn chart_summary(state: &ChartState, kit: &rune_kit::Kit) -> String {
    let messages = kit.ext::<crate::view::messages::Messages>();
    let more = kit.ext::<crate::view::messages::ChartMessages>();
    text::Formats::default().summary(&messages, &more, state.spec(), state.summary())
}

#[cfg(feature = "charts-special")]
pub use builder::{BuilderEvent, BuilderState, ChartBuilder};
/// The head, the card and the table of a chart, for maps, which look and work like charts.
#[cfg(feature = "maps")]
pub(in crate::view) mod shared {
    pub(in crate::view) use crate::view::charts::grip::{arrows, grip, is_press, on_handle};
    pub(in crate::view) use crate::view::charts::head::{Bar, Tool, head, tool};
    pub(in crate::view) use crate::view::charts::parts::{beside, card};
    pub(in crate::view) use crate::view::charts::table::{data_row, frame, header_row};
}

#[cfg(feature = "charts-statistical")]
pub use calendar::{CalendarHeatmap, CalendarHeatmapEvent, CalendarHeatmapState};
pub use chart::ChartView;
#[cfg(all(feature = "stories", feature = "charts-statistical"))]
pub(in crate::view) use delivery::story_delivery;
#[cfg(feature = "charts-statistical")]
pub use delivery::{
    FlowChart, FlowEvent, FlowState, burn_down_spec, burn_up_spec, cycle_time_spec, delivery_notes,
    throughput_spec,
};
pub use donut::{DonutChart, DonutEvent, DonutState};
#[cfg(feature = "export")]
pub use export::ChartPicture;
#[cfg(all(feature = "stories", feature = "charts-financial"))]
pub(in crate::view) use financial::story_financial;
#[cfg(feature = "charts-financial")]
pub use financial::{FinancialChart, FinancialEvent, FinancialState};
pub use group::ChartGroup;
pub use index::{IndexChart, IndexEvent, IndexState};
#[cfg(feature = "charts-network")]
pub use network::{
    FlowItem, HierarchyChart, HierarchyEvent, HierarchyKind, HierarchyState, SankeyChart,
    SankeyEvent, SankeyState,
};
#[cfg(all(feature = "stories", feature = "charts-network"))]
pub(in crate::view) use network::{story_hierarchy, story_sankey};
pub use notes::NoteMode;
#[cfg(feature = "marks")]
pub(in crate::view) use places::{ChartPlace, ChartPlaces};
pub use slope::{Change, SlopeChart, SlopeEvent, SlopeState};
pub use sparkline::{Sparkline, SparklineData};
#[cfg(all(feature = "stories", feature = "charts-special"))]
pub(in crate::view) use special::story_special;
#[cfg(feature = "charts-special")]
pub use special::{MovedPart, SpecialChart, SpecialEvent, SpecialItem, SpecialMove, SpecialState};
pub use state::{ChartEvent, ChartNote, ChartState, ValueMove};
#[cfg(all(feature = "stories", feature = "charts-statistical"))]
pub(in crate::view) use statistical::story_statistical;
#[cfg(feature = "charts-statistical")]
pub use statistical::{StatItem, StatisticalChart, StatisticalEvent, StatisticalState};
#[cfg(all(feature = "stories", feature = "embeds"))]
pub(in crate::view) use story::story_block_chart;
#[cfg(all(feature = "stories", feature = "charts-statistical"))]
pub(in crate::view) use story::story_days;
#[cfg(feature = "stories")]
pub(in crate::view) use story::{
    story_chart, story_donut, story_live, story_slope, story_sparklines,
};
