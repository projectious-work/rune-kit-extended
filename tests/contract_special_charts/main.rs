//! Contract tests of the special charts, maps, export, print and project files, written from the
//! contracts and the public interface alone (`SDD-035`).
#![cfg(all(
    feature = "charts-special",
    feature = "charts-core",
    feature = "maps",
    feature = "export",
    feature = "print",
    feature = "exchange",
    feature = "planning",
    feature = "scheduling",
    feature = "diagrams",
    feature = "data-grid",
    feature = "math"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

#[path = "../contract_support/mod.rs"]
mod support;

mod harness;

mod archive;
mod chart_export;
mod distribution_charts;
mod excel_export;
mod export_sheets;
mod function_text;
mod gauge_charts;
mod maps;
mod polar_charts;
mod print_view;
mod project_exchange;
mod scientific_charts;
mod tally_and_lens;
