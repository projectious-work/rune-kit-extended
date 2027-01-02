//! Contract tests of formulas, algorithms, citations, references, source texts and the design layer, written from the
//! contracts and the public interface alone (`SDD-035`).
#![cfg(all(
    feature = "math",
    feature = "algorithms",
    feature = "bibliography",
    feature = "editors",
    feature = "document-view",
    feature = "export",
    feature = "biology",
    feature = "chemistry",
    feature = "chess",
    feature = "chords",
    feature = "drawings",
    feature = "diagrams",
    feature = "viewers",
    feature = "patterns",
    feature = "print",
    feature = "stories",
    feature = "themes",
    feature = "theme-projectious"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../contract_support/mod.rs"]
mod support;

mod algorithms;
mod bibliography;
mod bibliography_view;
mod common;
mod formula_editors;
mod formula_input;
mod math_typesetting;
mod notation_aids;
mod notation_texts;
mod reference_views;
mod references;
