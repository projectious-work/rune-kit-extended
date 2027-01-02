//! Contract tests of the further kinds of charts and of moving their values, written from the contracts and the public interface alone (`SDD-035`).

#![cfg(all(
    feature = "charts-core",
    feature = "charts-financial",
    feature = "charts-special",
    feature = "charts-statistical",
    feature = "export",
    feature = "maps",
    feature = "planning",
    feature = "serde"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../contract_support/mod.rs"]
mod support;

mod band_charts;
mod calendar_heatmap;
mod chart_builder;
mod chart_notes;
mod desk;
mod plane;
mod point_charts;
mod range_charts;
mod range_overview;
mod spreadsheet_charts;
mod stacked_charts;
mod touch_input;
mod value_dragging;
mod xy_charts;
