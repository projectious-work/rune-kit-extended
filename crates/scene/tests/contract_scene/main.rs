//! Contract tests of the scene package, written from the contracts and the public interface alone
//! (`SDD-035`).
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../../../tests/contract_support/mod.rs"]
mod support;

#[path = "../../examples/scene-gallery/app.rs"]
mod app;

mod charts_3d;
mod digital_twin;
mod host;
mod scene_cameras;
mod scene_models;
mod scene_pictures;
mod scene_tools;
mod scene_views;
