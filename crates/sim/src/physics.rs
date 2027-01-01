//! Rigid bodies, joints, figures that walk, vehicles and questions about collisions, in two and in three dimensions (features
//! `physics-2d` and `physics-3d`), on *Rapier*.
//!
//! Both modules have the same names. Lengths are metres, masses kilograms, times seconds; +Y is up.
//! The figures are good enough to look right. They are no engineering calculation.
//!
//! The solver runs with `enhanced-determinism`: the same calls in the same order give the same
//! bits on every platform whose floating point follows IEEE 754.

// `world.rs` and its neighbours are compiled for each number of dimensions.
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
/// The most points that the soft bodies of a world may have together for another one to come in. Tearing
/// makes more: each part that comes apart gets its own.
pub const MAX_SOFT_POINTS: usize = 10_000;
/// How many parts can meet in a point, so how many it can become: the 24 tetrahedra of a solid.
#[cfg(feature = "serde")]
const MAX_SPLIT: usize = 24;
/// The most joints in a world.
pub const MAX_JOINTS: usize = 20_000;
/// The most forms that a world takes in.
pub const MAX_FORMS: usize = 10_000;
/// The most points and the most faces of a mesh. A hull takes a hundredth of it.
pub const MAX_CORNERS: usize = 1_000_000;
/// The most parts of a group.
pub const MAX_PARTS: usize = 1_000;
/// The most wheels of a vehicle.
pub const MAX_WHEELS: usize = 64;
/// The most threads that a world starts.
#[cfg(feature = "physics-threads")]
pub const MAX_THREADS: usize = 256;
/// The largest distance, speed or size that a world takes, far below where `f32` loses its use.
pub const MAX_NUMBER: f32 = 1.0e6;

/// A size that is neither too small nor too large to compute with.
fn size_of(number: f32, what: &'static str) -> Result<f32, crate::SimError> {
    let fits = (1.0e-4..=MAX_NUMBER).contains(&number);
    fits.then_some(number)
        .ok_or(crate::SimError::InvalidNumber { what })
}
