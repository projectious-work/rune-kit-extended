//! Contract tests of the documents, their editors, comments and working together, written from the
//! contracts and the public interface alone (`SDD-035`).
#![cfg(all(feature = "document-view", feature = "editors", feature = "patterns"))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../contract_support/mod.rs"]
mod support;

mod block_document;
mod block_editor;
#[cfg(feature = "math")]
mod block_formulas;
mod block_host;
mod block_parts;
mod comments;
mod common;
#[cfg(feature = "embeds")]
mod document_blocks;
#[cfg(feature = "math")]
mod document_formulas;
mod document_viewer;
mod joint_texts;
mod joint_types;
mod markdown_actions;
mod markdown_editor;
mod people;
mod people_views;
mod places;
mod shared_changes;
mod text_copying;
mod text_data;
#[cfg(feature = "math")]
mod text_formulas;
#[cfg(feature = "algorithms")]
mod text_lines;
mod together;
mod version_history;
mod writing_together;
