//! Contract tests of docking, ribbon and the other frames of an application, of a conversation with
//! an assistant, of views for operation and of the workbenches of the gallery, written from the
//! contracts and the public interface alone (`SDD-035`).

// The gallery needs every feature of the library.
#![cfg(all(
    feature = "algorithms",
    feature = "assistant",
    feature = "bibliography",
    feature = "biology",
    feature = "canvas",
    feature = "charts-core",
    feature = "charts-financial",
    feature = "charts-network",
    feature = "charts-special",
    feature = "charts-statistical",
    feature = "chemistry",
    feature = "chess",
    feature = "chords",
    feature = "data-grid",
    feature = "diagrams",
    feature = "document-view",
    feature = "drawings",
    feature = "editors",
    feature = "embeds",
    feature = "exchange",
    feature = "export",
    feature = "maps",
    feature = "math",
    feature = "mobile",
    feature = "node-editor",
    feature = "notices",
    feature = "operations",
    feature = "patterns",
    feature = "planning",
    feature = "print",
    feature = "scheduling",
    feature = "serde",
    feature = "special-inputs",
    feature = "stories",
    feature = "theme-projectious",
    feature = "themes",
    feature = "viewers",
    feature = "workbench"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../examples/gallery/app.rs"]
mod app;
#[path = "../contract_support/mod.rs"]
mod support;

mod access_overview;
mod action_approval;
mod action_check;
mod activity_history;
mod ai_conversation;
mod conversation_state;
mod dashboard;
mod docking;
mod docking_model;
mod guided_tours;
mod helpers;
mod linked_workbench;
mod linking;
mod log_model;
mod log_view;
mod notification_center;
mod pages;
mod purposeful_motion;
mod resource_catalog;
mod ribbon;
mod workbench_analytics;
mod workbench_project;
mod workbench_report;
