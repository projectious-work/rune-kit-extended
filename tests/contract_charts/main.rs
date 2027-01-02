//! Contract tests of the basic charts (`plot-engine`, `core-charts`, `financial-charts`, `statistical-charts`,
//! `live-charts`, `delivery-charts`, `hierarchy-charts`), written from the contracts and the public interface
//! alone (`SDD-035`).
#![cfg(all(
    feature = "charts-core",
    feature = "charts-financial",
    feature = "charts-statistical",
    feature = "charts-network",
    feature = "planning"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../contract_support/mod.rs"]
mod support;

mod common;
mod core_charts;
mod core_charts_view;
mod delivery_charts;
mod financial_charts;
mod financial_charts_view;
mod hierarchy_charts;
mod hierarchy_charts_view;
mod live_charts;
mod live_charts_view;
mod plot_engine;
mod plot_engine_drawing;
mod statistical_charts;
mod statistical_charts_view;
