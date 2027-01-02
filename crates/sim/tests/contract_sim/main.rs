//! Contract tests of the simulation package, written from the contracts and the public interface
//! alone (`SDD-035`).
#![cfg(all(
    feature = "game",
    feature = "physics-2d",
    feature = "physics-3d",
    feature = "serde"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod game_blocks;
mod headless_simulation;
mod physics;
