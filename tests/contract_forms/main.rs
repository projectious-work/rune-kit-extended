//! Contract tests of the forms, the inputs and the small states around them, written from the
//! contracts and the public interface alone (`SDD-035`).
#![cfg(all(
    feature = "patterns",
    feature = "special-inputs",
    feature = "data-grid",
    feature = "drawings",
    feature = "charts-core",
    feature = "stories"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../contract_support/mod.rs"]
mod support;

mod advanced_lists;
mod advanced_models;
mod advanced_view;
mod barcodes;
mod code_reader;
mod command_palette;
mod common;
mod connection_states;
mod edit_beside_drag;
mod edit_beside_lines;
#[cfg(feature = "editors")]
mod edit_beside_markdown;
mod edit_beside_notations;
mod edit_beside_text;
mod edit_beside_values;
mod form_groups;
mod form_view;
mod forms_and_validation;
mod navigation_and_states;
mod property_inspector;
mod property_models;
mod record_picker;
mod special_models;
mod special_view;
// The comparison of all texts needs all of them.
#[cfg(all(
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
mod german_texts;
