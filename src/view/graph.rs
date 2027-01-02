//! Module `view.graph`: [`DiagramView`] for Mermaid text and [`GraphView`] for nodes and links
//! (`diagram-view@v3`). Both zoom, pan and fit in the same way.
//!
//! With the feature `drawings`, [`DrawingView`] shows any `Picture` of `model.drawing`.
//!
//! The views change no data of the host; where one lets the user edit, the host makes the changes. Zoom and pan are view state and report nothing.

#[cfg_attr(not(feature = "node-editor"), allow(dead_code))] // The other views use more of it.
mod board;
#[cfg(feature = "node-editor")]
mod branches;
mod data;
mod diagram;
#[cfg(feature = "node-editor")]
mod dots;
#[cfg(feature = "drawings")]
mod drawing;
#[cfg(all(feature = "stories", feature = "drawings"))]
pub(in crate::view) mod drawing_samples;
#[cfg(feature = "node-editor")]
mod editing;
#[cfg(feature = "node-editor")]
mod editing_view;
#[cfg(feature = "node-editor")]
mod editor;
#[cfg(feature = "export")]
mod export;
#[cfg(feature = "node-editor")]
mod inspector;
#[cfg(feature = "node-editor")]
mod listing;
mod look;
#[cfg(feature = "node-editor")]
mod map;
#[cfg(feature = "marks")]
mod marked;
mod network;
mod pane;
#[cfg(feature = "node-editor")]
mod parts;
mod picture;
mod routes;
#[cfg(all(feature = "stories", feature = "node-editor"))]
pub(in crate::view) mod samples;
#[cfg(feature = "node-editor")]
mod systems;
#[cfg(feature = "node-editor")]
mod topology;
#[cfg(feature = "node-editor")]
mod tree;

pub use data::{GraphItem, GraphLink, GraphNode};
pub use diagram::{DiagramLimits, DiagramProblem, DiagramState, DiagramView};
#[cfg(all(feature = "drawings", feature = "latex"))]
pub(in crate::view) use drawing::whole_drawing;
#[cfg(feature = "drawings")]
pub use drawing::{DrawingEvent, DrawingState, DrawingView, PartShift};
#[cfg(feature = "node-editor")]
pub use editing::GraphEdit;
#[cfg(feature = "node-editor")]
pub use editor::{NodeEditorEvent, NodeEditorState, NodeEditorView};
#[cfg(feature = "node-editor")]
pub use map::{NetworkMapEvent, NetworkMapState, NetworkMapView};
#[cfg(feature = "node-editor")]
pub use network::{GraphChange, GraphData};
pub use network::{GraphEvent, GraphState, GraphView};
#[cfg(feature = "node-editor")]
pub use topology::{TopologyEvent, TopologySelection, TopologyState, TopologyView};
#[cfg(feature = "node-editor")]
pub use tree::{TreeDiagramEvent, TreeDiagramState, TreeDiagramView};
#[cfg(feature = "stories")]
pub(in crate::view) use {diagram::story_diagram, network::story_graph};
