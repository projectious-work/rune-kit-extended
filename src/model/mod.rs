//! Models and algorithms. This layer uses no item of Rune (`RKA-003`), so its tests need no GPU,
//! window or theme.

#[cfg(feature = "pseudocode")]
pub mod algorithm;
pub mod base;
#[cfg(feature = "citations")]
pub mod bibliography;
#[cfg(feature = "biology-base")]
pub mod biology;
#[cfg(feature = "free-canvas")]
pub mod canvas;
#[cfg(feature = "charts-base")]
pub mod chart;
#[cfg(feature = "chemical-formulas")]
pub mod chemistry;
#[cfg(feature = "chess-board")]
pub mod chess;
#[cfg(feature = "chord-sheets")]
pub mod chords;
#[cfg(feature = "drawings-base")]
pub mod drawing;
#[cfg(feature = "editors-base")]
pub mod editor;
#[cfg(feature = "document-embeds")]
pub mod embed;
#[cfg(feature = "project-files")]
pub mod exchange;
#[cfg(any(feature = "data-grid-base", feature = "file-export"))]
pub mod export;
#[cfg(feature = "patterns-base")]
pub mod form;
#[cfg(feature = "node-editor-base")]
pub mod graph;
#[cfg(feature = "data-grid-base")]
pub mod grid;
#[cfg(feature = "operations-base")]
pub mod log;
#[cfg(feature = "map-view")]
pub mod map;
#[cfg(feature = "formulas")]
pub mod math;
#[cfg(feature = "planning-base")]
pub mod plan;
#[cfg(any(
    feature = "charts-base",
    feature = "file-export",
    feature = "node-editor-base",
    feature = "planning-base",
    feature = "special-inputs-base",
    feature = "viewers-base"
))]
pub mod plot;
#[cfg(any(feature = "document-reader", feature = "print-view"))]
pub mod references;
#[cfg(feature = "scheduling-base")]
pub mod schedule;
#[cfg(any(
    feature = "charts-base",
    feature = "data-grid-base",
    feature = "file-export",
    feature = "free-canvas",
    feature = "node-editor-base",
    feature = "notices-base",
    feature = "planning-base",
    feature = "print-view",
    feature = "special-inputs-base",
    feature = "viewers-base"
))]
pub mod time;
#[cfg(feature = "viewers-base")]
pub mod viewers;
