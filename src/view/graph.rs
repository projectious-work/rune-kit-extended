//! Module `view.graph`: [`DiagramView`] for Mermaid text and [`GraphView`] for nodes and links
//! (`diagram-view@v1`). Both zoom, pan and fit in the same way.
//!
//! The views change no data of the host. Zoom and pan are view state and report nothing.

mod data;
mod diagram;
mod network;
mod pane;
mod picture;
mod routes;

pub use data::{GraphItem, GraphLink, GraphNode};
pub use diagram::{DiagramLimits, DiagramProblem, DiagramState, DiagramView};
pub use network::{GraphEvent, GraphState, GraphView};
#[cfg(feature = "stories")]
pub(in crate::view) use {diagram::story_diagram, network::story_graph};
