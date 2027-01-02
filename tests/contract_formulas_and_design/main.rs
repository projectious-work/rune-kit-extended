//! Contract tests of formulas, algorithms, citations, references, source texts and the design layer, written from the
//! contracts and the public interface alone (`SDD-035`).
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
    feature = "special-inputs",
    feature = "stories",
    feature = "theme-projectious",
    feature = "themes",
    feature = "viewers",
    feature = "workbench"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../contract_support/mod.rs"]
mod support;

/// The gallery, as `gallery-application@v7` lets tests take it.
#[path = "../../examples/gallery/app.rs"]
mod app;

mod algorithms;
mod bibliography;
mod bibliography_view;
mod color_themes;
mod colors;
mod common;
mod design_layer;
mod design_use;
mod formula_editors;
mod formula_input;
mod math_typesetting;
mod notation_aids;
mod notation_pages;
mod notation_texts;
mod projectious;
mod reference_views;
mod references;
mod story_list;
mod theme_table;
mod tokens;
