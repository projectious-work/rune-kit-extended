//! Models and algorithms. This layer uses no item of Rune (`RKA-003`), so its tests need no GPU,
//! window or theme.

#[cfg(feature = "algorithms")]
pub mod algorithm;
pub mod base;
#[cfg(feature = "bibliography")]
pub mod bibliography;
#[cfg(feature = "biology")]
pub mod biology;
#[cfg(feature = "canvas")]
pub mod canvas;
#[cfg(feature = "charts-core")]
pub mod chart;
#[cfg(feature = "chemistry")]
pub mod chemistry;
#[cfg(feature = "chess")]
pub mod chess;
#[cfg(feature = "chords")]
pub mod chords;
#[cfg(feature = "commands")]
pub mod command;
#[cfg(feature = "drawings")]
pub mod drawing;
#[cfg(feature = "editors")]
pub mod editor;
#[cfg(feature = "embeds")]
pub mod embed;
#[cfg(feature = "exchange")]
pub mod exchange;
#[cfg(any(feature = "data-grid", feature = "export"))]
pub mod export;
#[cfg(feature = "patterns")]
pub mod form;
#[cfg(feature = "node-editor")]
pub mod graph;
#[cfg(feature = "data-grid")]
pub mod grid;
#[cfg(feature = "latex")]
pub mod latex;
#[cfg(feature = "operations")]
pub mod log;
#[cfg(feature = "mailbox")]
pub mod mailbox;
#[cfg(feature = "maps")]
pub mod map;
#[cfg(feature = "marks")]
pub mod marks;
#[cfg(feature = "math")]
pub mod math;
#[cfg(feature = "planning")]
pub mod plan;
#[cfg(any(
    feature = "charts-core",
    feature = "export",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
pub mod plot;
#[cfg(any(feature = "document-view", feature = "print"))]
pub mod references;
#[cfg(feature = "rule-editor")]
pub mod rule;
#[cfg(feature = "scheduling")]
pub mod schedule;
#[cfg(feature = "talks")]
pub mod talk;
#[cfg(any(
    feature = "canvas",
    feature = "charts-core",
    feature = "data-grid",
    feature = "export",
    feature = "marks",
    feature = "mailbox",
    feature = "node-editor",
    feature = "notices",
    feature = "planning",
    feature = "print",
    feature = "special-inputs",
    feature = "talks",
    feature = "viewers"
))]
pub mod time;
#[cfg(feature = "viewers")]
pub mod viewers;
