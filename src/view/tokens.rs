//! Module `view.tokens`: the design tokens of the components (`token-contract-and-stories`).
//!
//! Each group is compiled with the features that use it and derives neutral values from the host's
//! `Kit`. The plot surface, which charts and planning views share, takes colors from both of their
//! groups. `Design` holds what several components share and is always compiled. A theme sets other values with `Kit::with_ext`; `docs/token-contract.md` says what each
//! field is for and how much contrast it needs.

#[cfg(feature = "patterns")]
mod arrow;
#[cfg(feature = "canvas")]
mod canvas;
#[cfg(any(
    feature = "charts-core",
    feature = "chords",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
mod chart;
#[cfg(feature = "chemistry")]
mod chemistry;
#[cfg(feature = "chess")]
mod chess;
#[cfg(feature = "special-inputs")]
mod codes;
mod design;
#[cfg(feature = "document-view")]
mod document;
#[cfg(feature = "editors")]
mod editor;
#[cfg(feature = "patterns")]
mod field;
#[cfg(feature = "diagrams")]
mod graph;
#[cfg(feature = "data-grid")]
mod grid;
#[cfg(feature = "data-grid")]
mod grid_formats;
#[cfg(feature = "patterns")]
mod legible;
#[cfg(feature = "maps")]
mod map;
#[cfg(feature = "marks")]
mod marks;
#[cfg(feature = "patterns")]
mod patterns;
#[cfg(feature = "patterns")]
mod people;
#[cfg(any(
    feature = "charts-core",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
mod planning;
#[cfg(feature = "patterns")]
mod readable;
#[cfg(feature = "viewers")]
mod viewers;

#[cfg(feature = "patterns")]
pub use arrow::ArrowTip;
#[cfg(feature = "canvas")]
pub use canvas::CanvasTokens;
#[cfg(feature = "canvas")]
pub(in crate::view) use canvas::exact;
#[cfg(any(
    feature = "charts-core",
    feature = "chords",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
pub use chart::ChartTokens;
#[cfg(feature = "chemistry")]
pub use chemistry::ChemistryTokens;
#[cfg(feature = "chess")]
pub use chess::ChessTokens;
#[cfg(feature = "special-inputs")]
pub use codes::CodeTokens;
#[cfg(any(
    feature = "canvas",
    feature = "charts-network",
    feature = "charts-special",
    feature = "maps",
    feature = "planning"
))]
pub(in crate::view) use design::overline;
#[cfg(any(
    feature = "canvas",
    feature = "charts-special",
    feature = "commands",
    feature = "operations",
    feature = "math",
    feature = "planning",
    feature = "scheduling",
    feature = "viewers"
))]
pub(in crate::view) use design::scrolling;
pub use design::{
    Breakpoint, Density, Design, Families, FontPurpose, IconRoles, Level, MotionRoles, Scrim,
    ShapeRoles, Size, Space, StateRoles, TextRoles, TypeStyle, WidthClass,
};
#[cfg(feature = "patterns")]
pub(in crate::view) use design::{Measures, caption, measures, segments, text_roles};
#[cfg(any(feature = "canvas", feature = "drawings"))]
pub(in crate::view) use design::{blend, contrast};
#[cfg(feature = "document-view")]
pub use document::DocumentTokens;
#[cfg(feature = "editors")]
pub use editor::EditorTokens;
#[cfg(feature = "patterns")]
pub(in crate::view) use field::Labelled;
#[cfg(feature = "diagrams")]
pub use graph::GraphTokens;
#[cfg(feature = "data-grid")]
pub use grid::GridTokens;
#[cfg(feature = "data-grid")]
pub use grid_formats::GridFormatTokens;
#[cfg(all(
    test,
    feature = "charts-statistical",
    any(feature = "themes", feature = "theme-projectious")
))]
pub(in crate::view) use legible::cells_hard_to_read;
#[cfg(feature = "charts-statistical")]
pub(in crate::view) use legible::under_words;
#[cfg(feature = "patterns")]
#[allow(unused_imports, reason = "not every feature uses all")]
pub(in crate::view) use legible::{edged, edged_as, ink_on, whole_copy};
#[cfg(feature = "maps")]
pub use map::MapTokens;
#[cfg(feature = "marks")]
pub use marks::MarkTokens;
#[cfg(feature = "patterns")]
pub use patterns::PatternTokens;
#[cfg(feature = "patterns")]
pub use people::PeopleTokens;
#[cfg(any(
    feature = "charts-core",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
pub use planning::PlanningTokens;
#[cfg(feature = "planning")]
pub(in crate::view) use planning::entry_ground;
#[cfg(feature = "patterns")]
#[allow(unused_imports, reason = "not every feature shows texts")]
pub(in crate::view) use readable::Readable;
#[cfg(feature = "viewers")]
pub use viewers::ViewerTokens;
