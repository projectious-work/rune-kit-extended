//! Contract tests of drawings written as text and of the notations of chemistry, biology, chess and chords, written from the contracts and the public interface alone (`SDD-035`).
#![cfg(all(
    feature = "algorithms",
    feature = "assistant",
    feature = "bibliography",
    feature = "biology",
    feature = "canvas",
    feature = "charts-core",
    feature = "charts-financial",
    feature = "charts-network",
    feature = "charts-special",
    feature = "charts-statistical",
    feature = "chemistry",
    feature = "chess",
    feature = "chords",
    feature = "data-grid",
    feature = "diagrams",
    feature = "document-view",
    feature = "drawings",
    feature = "editors",
    feature = "embeds",
    feature = "exchange",
    feature = "export",
    feature = "maps",
    feature = "math",
    feature = "mobile",
    feature = "node-editor",
    feature = "notices",
    feature = "operations",
    feature = "patterns",
    feature = "planning",
    feature = "print",
    feature = "scheduling",
    feature = "serde",
    feature = "special-inputs",
    feature = "stories",
    feature = "theme-projectious",
    feature = "themes",
    feature = "viewers",
    feature = "workbench"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../examples/gallery/app.rs"]
mod app;
#[path = "../contract_support/mod.rs"]
mod support;

mod chess;
mod chess_view;
mod chords;
mod chords_view;
mod common;
mod window;

mod biology;
mod biology_view;
mod chemistry;
mod diagram_texts;
mod drag_parts;
mod drag_view;
mod figure_texts;
mod gallery;
mod tikz_reader;
