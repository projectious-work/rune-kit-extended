//! Module `view.tokens`: the design tokens of the components (`token-contract-and-stories`).
//!
//! Each group is compiled with the feature that uses it and derives neutral values from the host's
//! `Kit`. A theme sets other values with `Kit::with_ext`; `docs/token-contract.md` says what each
//! field is for and how much contrast it needs.

#[cfg(feature = "charts-core")]
mod chart;
#[cfg(feature = "document-view")]
mod document;
#[cfg(feature = "diagrams")]
mod graph;
#[cfg(feature = "data-grid")]
mod grid;
#[cfg(feature = "patterns")]
mod patterns;
#[cfg(feature = "planning")]
mod planning;

#[cfg(feature = "charts-core")]
pub use chart::ChartTokens;
#[cfg(feature = "document-view")]
pub use document::DocumentTokens;
#[cfg(feature = "diagrams")]
pub use graph::GraphTokens;
#[cfg(feature = "data-grid")]
pub use grid::GridTokens;
#[cfg(feature = "patterns")]
pub use patterns::PatternTokens;
#[cfg(feature = "planning")]
pub use planning::PlanningTokens;
