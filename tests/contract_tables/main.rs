//! Contract tests of the tables, written from the contracts and the public interface alone (`SDD-035`).
#![cfg(all(
    feature = "data-grid",
    feature = "patterns",
    feature = "workbench",
    feature = "charts-core",
    feature = "serde"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../contract_support/mod.rs"]
mod support;

mod analysis_model;
mod analysis_view;
mod data_grid_look;
mod data_grid_model;
mod data_grid_view;
mod delimited_text;
mod fixture;
mod picture;
mod remote_model;
mod remote_view;
#[cfg(all(
    feature = "charts-network",
    feature = "charts-special",
    feature = "editors",
    feature = "maps",
    feature = "planning",
    feature = "scheduling",
    feature = "viewers"
))]
mod table_columns;
