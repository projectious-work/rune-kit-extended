//! Module `view.tokens`: the design tokens of the components (`token-contract-and-stories`).
//!
//! Each group is compiled with the features that use it and derives neutral values from the host's
//! `Kit`. The plot surface, which charts and planning views share, takes colors from both of their
//! groups. `Design` holds what several components share and is always compiled. A theme sets other values with `Kit::with_ext`; `docs/token-contract.md` says what each
//! field is for and how much contrast it needs.

#[cfg(feature = "patterns-base")]
mod arrow;
#[cfg(feature = "free-canvas")]
mod canvas;
#[cfg(any(
    feature = "charts-base",
    feature = "chord-sheets",
    feature = "node-editor-base",
    feature = "planning-base",
    feature = "special-inputs-base",
    feature = "viewers-base"
))]
mod chart;
#[cfg(feature = "chemical-formulas")]
mod chemistry;
#[cfg(feature = "chess-board")]
mod chess;
#[cfg(feature = "special-inputs-base")]
mod codes;
mod design;
#[cfg(feature = "document-reader")]
mod document;
#[cfg(feature = "editors-base")]
mod editor;
#[cfg(feature = "patterns-base")]
mod field;
#[cfg(feature = "diagrams-base")]
mod graph;
#[cfg(feature = "data-grid-base")]
mod grid;
#[cfg(feature = "data-grid-base")]
mod grid_formats;
#[cfg(feature = "patterns-base")]
mod legible;
#[cfg(feature = "map-view")]
mod map;
#[cfg(feature = "patterns-base")]
mod patterns;
#[cfg(feature = "patterns-base")]
mod people;
#[cfg(any(
    feature = "charts-base",
    feature = "node-editor-base",
    feature = "planning-base",
    feature = "special-inputs-base",
    feature = "viewers-base"
))]
mod planning;
#[cfg(feature = "patterns-base")]
mod readable;
#[cfg(feature = "viewers-base")]
mod viewers;

#[cfg(feature = "patterns-base")]
pub use arrow::ArrowTip;
#[cfg(feature = "free-canvas")]
pub use canvas::CanvasTokens;
#[cfg(feature = "free-canvas")]
pub(in crate::view) use canvas::exact;
#[cfg(any(
    feature = "charts-base",
    feature = "chord-sheets",
    feature = "node-editor-base",
    feature = "planning-base",
    feature = "special-inputs-base",
    feature = "viewers-base"
))]
pub use chart::ChartTokens;
#[cfg(feature = "chemical-formulas")]
pub use chemistry::ChemistryTokens;
#[cfg(feature = "chess-board")]
pub use chess::ChessTokens;
#[cfg(feature = "special-inputs-base")]
pub use codes::CodeTokens;
#[cfg(any(
    feature = "free-canvas",
    feature = "charts-network-base",
    feature = "charts-special-base",
    feature = "map-view",
    feature = "planning-base"
))]
pub(in crate::view) use design::overline;
#[cfg(any(
    feature = "free-canvas",
    feature = "charts-special-base",
    feature = "operations-base",
    feature = "formulas",
    feature = "planning-base",
    feature = "scheduling-base",
    feature = "viewers-base"
))]
pub(in crate::view) use design::scrolling;
pub use design::{
    Breakpoint, Density, Design, Families, FontPurpose, IconRoles, Level, MotionRoles, Scrim,
    ShapeRoles, Size, Space, StateRoles, TextRoles, TypeStyle, WidthClass,
};
#[cfg(feature = "patterns-base")]
pub(in crate::view) use design::{Measures, caption, measures, segments, text_roles};
#[cfg(any(feature = "free-canvas", feature = "drawings-base"))]
pub(in crate::view) use design::{blend, contrast};
#[cfg(feature = "document-reader")]
pub use document::DocumentTokens;
#[cfg(feature = "editors-base")]
pub use editor::EditorTokens;
#[cfg(feature = "patterns-base")]
pub(in crate::view) use field::Labelled;
#[cfg(feature = "diagrams-base")]
pub use graph::GraphTokens;
#[cfg(feature = "data-grid-base")]
pub use grid::GridTokens;
#[cfg(feature = "data-grid-base")]
pub use grid_formats::GridFormatTokens;
#[cfg(all(
    test,
    feature = "charts-statistical-base",
    any(feature = "themes", feature = "theme-projectious")
))]
pub(in crate::view) use legible::cells_hard_to_read;
#[cfg(feature = "charts-statistical-base")]
pub(in crate::view) use legible::under_words;
#[cfg(feature = "patterns-base")]
#[allow(unused_imports, reason = "not every feature uses all")]
pub(in crate::view) use legible::{edged, edged_as, ink_on, whole_copy};
#[cfg(feature = "map-view")]
pub use map::MapTokens;
#[cfg(feature = "patterns-base")]
pub use patterns::PatternTokens;
#[cfg(feature = "patterns-base")]
pub use people::PeopleTokens;
#[cfg(any(
    feature = "charts-base",
    feature = "node-editor-base",
    feature = "planning-base",
    feature = "special-inputs-base",
    feature = "viewers-base"
))]
pub use planning::PlanningTokens;
#[cfg(feature = "planning-base")]
pub(in crate::view) use planning::entry_ground;
#[cfg(feature = "patterns-base")]
#[allow(unused_imports, reason = "not every feature shows texts")]
pub(in crate::view) use readable::Readable;
#[cfg(feature = "viewers-base")]
pub use viewers::ViewerTokens;
