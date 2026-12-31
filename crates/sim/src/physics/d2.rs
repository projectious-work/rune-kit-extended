//! Physics in two dimensions.

use rapier2d as rapier;

use rapier::prelude::{ColliderBuilder, Rotation, Vector};

use crate::Digest;

/// A place, a direction or a velocity.
pub type Point = [f32; 2];
/// An angle in radians, counterclockwise.
pub type Turn = f32;
/// No turn.
pub const UPRIGHT: Turn = 0.0;

pub(super) fn to_rotation(turn: Turn) -> Option<Rotation> {
    turn.is_finite().then(|| Rotation::from_angle(turn))
}

pub(super) fn from_rotation(rotation: &Rotation) -> Turn {
    rotation.angle()
}

pub(super) fn digest_turn(turn: Turn, digest: &mut Digest) {
    digest.f64(f64::from(turn));
}

pub(super) fn cuboid(half: Vector) -> ColliderBuilder {
    ColliderBuilder::cuboid(half.x, half.y)
}

#[path = "world.rs"]
mod world;

pub use world::{Body, Contact, Placement, RayHit, Shape, World};
