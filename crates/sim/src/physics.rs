//! Rigid bodies and questions about collisions, in two and in three dimensions (features
//! `physics-2d` and `physics-3d`), on *Rapier*.
//!
//! Both modules have the same names. Lengths are metres, masses kilograms, times seconds; +Y is up.
//! The figures are good enough to look right. They are no engineering calculation.
//!
//! The solver runs with `enhanced-determinism`: the same calls in the same order give the same
//! bits on every platform whose floating point follows IEEE 754.

// `world.rs` is compiled for each number of dimensions.
#![cfg_attr(
    all(feature = "physics-2d", feature = "physics-3d"),
    allow(
        clippy::duplicate_mod,
        reason = "one source for two and three dimensions"
    )
)]

#[cfg(feature = "physics-2d")]
pub mod d2;
#[cfg(feature = "physics-3d")]
pub mod d3;

/// The most bodies in a world.
pub const MAX_BODIES: usize = 20_000;
/// The most points that all soft bodies of a world have together.
pub const MAX_SOFT_POINTS: usize = 10_000;
/// The largest distance, speed or size that a world takes, far below where `f32` loses its use.
pub const MAX_NUMBER: f32 = 1.0e6;
