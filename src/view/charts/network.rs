//! Treemap, sunburst and Sankey diagram (`hierarchy-charts`), each with readout, table, text
//! summary and keyboard. The host keeps a [`HierarchyState`] or a [`SankeyState`] and draws it
//! with [`HierarchyChart`] or [`SankeyChart`], which report each completed action as one event.

mod frame;
mod geometry;
mod hierarchy;
mod hierarchy_state;
mod sankey;
mod sankey_state;
#[cfg(feature = "stories")]
mod story;
mod words;

pub use hierarchy::HierarchyChart;
pub use hierarchy_state::{HierarchyEvent, HierarchyKind, HierarchyState};
pub use sankey::SankeyChart;
pub use sankey_state::{FlowItem, SankeyEvent, SankeyState};
#[cfg(feature = "stories")]
pub(in crate::view) use story::{story_hierarchy, story_sankey};
