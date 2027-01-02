//! Treemap, sunburst and Sankey diagram (`hierarchy-charts`), each with readout, table, text
//! summary and keyboard. The host keeps a [`HierarchyState`] or a [`SankeyState`] and draws it
//! with [`HierarchyChart`] or [`SankeyChart`], which report each completed action as one event.

mod frame;
#[cfg(feature = "hierarchy-chart")]
mod geometry;
#[cfg(feature = "hierarchy-chart")]
mod hierarchy;
#[cfg(feature = "hierarchy-chart")]
mod hierarchy_state;
mod label;
#[cfg(feature = "sankey-chart")]
mod sankey;
#[cfg(feature = "sankey-chart")]
mod sankey_state;
mod say;
#[cfg(all(feature = "charts-network", feature = "stories"))]
mod story;
#[cfg(feature = "hierarchy-chart")]
mod words;

#[cfg(feature = "hierarchy-chart")]
pub use hierarchy::HierarchyChart;
#[cfg(feature = "hierarchy-chart")]
pub use hierarchy_state::{HierarchyEvent, HierarchyKind, HierarchyState};
#[cfg(feature = "sankey-chart")]
pub use sankey::SankeyChart;
#[cfg(feature = "sankey-chart")]
pub use sankey_state::{FlowItem, SankeyEvent, SankeyState};
#[cfg(all(feature = "charts-network", feature = "stories"))]
pub(in crate::view) use story::{story_hierarchy, story_sankey};
