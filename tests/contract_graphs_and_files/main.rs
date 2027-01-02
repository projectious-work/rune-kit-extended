//! Contract tests of networks, files and images, written from the contracts and the public interface
//! alone (`SDD-035`).
#![cfg(all(
    feature = "diagrams",
    feature = "node-editor",
    feature = "viewers",
    feature = "mobile"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../contract_support/mod.rs"]
mod support;
mod tools;

mod diagram_view;
mod file_manager;
mod graph_edits;
mod graph_edits_network;
mod graph_edits_topology;
mod graph_edits_tree;
mod graph_view;
mod graph_view_edits;
mod image_editing;
mod json_tree;
mod media_views;
mod mobile_shell;
mod network_layouts;
mod node_editor;
mod page_view;
mod topology_view;
mod tree_diagram;
