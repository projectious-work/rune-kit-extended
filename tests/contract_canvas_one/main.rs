//! Contract tests of the first half of the free canvas, written from the contracts and the public interface alone (`SDD-035`).

#![cfg(all(feature = "canvas", feature = "export"))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../contract_support/mod.rs"]
mod support;

mod access;
mod arrange;
mod board;
mod connectors;
mod drawing;
mod files;
mod gestures;
mod library;
mod look;
mod notes;
mod objects;
mod strokes;
mod turn;
