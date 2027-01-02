//! Module `view.graph`: [`DiagramView`] for Mermaid text and [`GraphView`] for nodes and links
//! (`diagram-view@v3`). Both zoom, pan and fit in the same way.
//!
//! With the feature `drawings`, [`DrawingView`] shows any `Picture` of `model.drawing`.
//!
//! The views change no data of the host; where one lets the user edit, the host makes the changes. Zoom and pan are view state and report nothing.

#[cfg_attr(not(feature = "node-editor-base"), allow(dead_code))] // The other views use more of it.
mod board;
#[cfg(feature = "tree-diagram")]
mod branches;
#[cfg(feature = "node-graph")]
mod data;
#[cfg(feature = "mermaid-diagrams")]
mod diagram;
#[cfg(feature = "network-map")]
mod dots;
#[cfg(feature = "drawings-base")]
mod drawing;
#[cfg(all(feature = "drawings", feature = "stories", feature = "drawings-base"))]
pub(in crate::view) mod drawing_samples;
#[cfg(feature = "node-editor-base")]
mod editing;
#[cfg(feature = "node-editor-base")]
mod editing_view;
#[cfg(feature = "flow-editor")]
mod editor;
#[cfg(feature = "file-export")]
mod export;
#[cfg(feature = "flow-editor")]
mod inspector;
#[cfg(feature = "node-editor-base")]
mod listing;
#[cfg(feature = "mermaid-diagrams")]
mod look;
#[cfg(feature = "network-map")]
mod map;
#[cfg(feature = "node-graph")]
mod network;
mod pane;
#[cfg(feature = "flow-editor")]
mod parts;
#[cfg(feature = "node-graph")]
mod picture;
#[cfg(feature = "node-graph")]
mod routes;
#[cfg(all(feature = "node-editor", feature = "stories"))]
pub(in crate::view) mod samples;
#[cfg(feature = "topology")]
mod systems;
#[cfg(feature = "topology")]
mod topology;
#[cfg(feature = "tree-diagram")]
mod tree;

#[cfg(feature = "node-graph")]
pub use data::{GraphItem, GraphLink, GraphNode};
#[cfg(feature = "mermaid-diagrams")]
pub use diagram::{DiagramLimits, DiagramProblem, DiagramState, DiagramView};
#[cfg(feature = "drawings-base")]
pub use drawing::{DrawingEvent, DrawingState, DrawingView, PartShift};
#[cfg(feature = "node-editor-base")]
pub use editing::GraphEdit;
#[cfg(feature = "flow-editor")]
pub use editor::{NodeEditorEvent, NodeEditorState, NodeEditorView};
#[cfg(feature = "network-map")]
pub use map::{NetworkMapEvent, NetworkMapState, NetworkMapView};
#[cfg(all(feature = "node-graph", feature = "node-editor-base"))]
pub use network::{GraphChange, GraphData};
#[cfg(feature = "node-graph")]
pub use network::{GraphEvent, GraphState, GraphView};
#[cfg(feature = "topology")]
pub use topology::{TopologyEvent, TopologySelection, TopologyState, TopologyView};
#[cfg(feature = "tree-diagram")]
pub use tree::{TreeDiagramEvent, TreeDiagramState, TreeDiagramView};
#[cfg(feature = "stories")]
pub(in crate::view) use {diagram::story_diagram, network::story_graph};
