//! Contract tests of the plan, its critical path, its network, portfolios and the board, written from
//! the contracts and the public interface alone (`SDD-035`).

#![cfg(all(feature = "planning", feature = "patterns"))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../contract_support/mod.rs"]
mod support;

mod common;
mod critical_path;
mod gantt_edit_details;
mod gantt_edit_keys;
mod gantt_edit_model;
mod gantt_edit_pointer;
mod gantt_edit_tree;
mod gantt_host;
mod gantt_view_layout;
mod gantt_view_model;
mod gantt_view_names;
mod gantt_view_screen;
mod kanban_board;
mod kanban_host;
mod kanban_lanes;
mod network_host;
mod portfolio_model;
mod portfolio_view;
mod task_network_edit;
mod task_network_model;
mod task_network_view;
