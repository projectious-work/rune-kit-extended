//! Module `view.tokens`: the design tokens of the components (`token-contract-and-stories`).
//!
//! Each group is compiled with the features that use it and derives neutral values from the host's
//! `Kit`. The plot surface, which charts and planning views share, takes colors from both of their
//! groups. `Design` holds what several components share and is always compiled. A theme sets other values with `Kit::with_ext`; `docs/token-contract.md` says what each
//! field is for and how much contrast it needs.

#[cfg(any(
    feature = "charts-core",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
mod chart;
mod design;
#[cfg(feature = "document-view")]
mod document;
#[cfg(feature = "diagrams")]
mod graph;
#[cfg(feature = "data-grid")]
mod grid;
#[cfg(feature = "patterns")]
mod patterns;
#[cfg(any(
    feature = "charts-core",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
mod planning;
#[cfg(feature = "viewers")]
mod viewers;

#[cfg(any(
    feature = "charts-core",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
pub use chart::ChartTokens;
#[cfg(any(feature = "charts-network", feature = "planning"))]
pub(in crate::view) use design::overline;
pub use design::{
    Breakpoint, Density, Design, Families, FontPurpose, IconRoles, Level, MotionRoles, Scrim,
    ShapeRoles, Size, Space, StateRoles, TextRoles, TypeStyle, WidthClass,
};
#[cfg(feature = "patterns")]
pub(in crate::view) use design::{Measures, caption, measures, text_roles};
#[cfg(feature = "document-view")]
pub use document::DocumentTokens;
#[cfg(feature = "diagrams")]
pub use graph::GraphTokens;
#[cfg(feature = "data-grid")]
pub use grid::GridTokens;
#[cfg(feature = "patterns")]
pub use patterns::PatternTokens;
#[cfg(any(
    feature = "charts-core",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
pub use planning::PlanningTokens;
#[cfg(feature = "viewers")]
pub use viewers::ViewerTokens;
#[cfg(feature = "viewers")]
pub(in crate::view) use viewers::segments;
