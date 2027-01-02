//! Contract tests of the free canvas, requirements `CNV-220` to `CNV-389`, written from the contracts and the public
//! interface alone (`SDD-035`).
#![cfg(all(feature = "canvas", feature = "export"))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../contract_support/mod.rs"]
mod support;

mod boards;
mod create;
mod journeys;
mod landing;
mod list_view;
mod lists;
mod mind_view;
mod minds;
mod poker;
mod poker_view;
mod presence;
mod remarks;
mod rig;
mod session_view;
mod sessions;
mod shapes;
mod slide_view;
mod slides;
mod table_view;
mod tables;
mod together;
