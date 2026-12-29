//! Physics in three dimensions.

use rapier3d as rapier;

use rapier::prelude::{ColliderBuilder, Rotation, Vector};

use crate::Digest;

/// A place, a direction or a velocity.
pub type Point = [f32; 3];
/// A turn as a unit quaternion `[x, y, z, w]`.
pub type Turn = [f32; 4];
/// No turn.
pub const UPRIGHT: Turn = [0.0, 0.0, 0.0, 1.0];

pub(super) fn to_rotation(turn: Turn) -> Option<Rotation> {
    let rotation = Rotation::from_array(turn);
    let length = rotation.length_squared();
    (length.is_finite() && length > 1.0e-6).then(|| rotation.normalize())
}

pub(super) fn from_rotation(rotation: &Rotation) -> Turn {
    rotation.to_array()
}

pub(super) fn digest_turn(turn: Turn, digest: &mut Digest) {
    for part in turn {
        digest.f64(f64::from(part));
    }
}

pub(super) fn cuboid(half: Vector) -> ColliderBuilder {
    ColliderBuilder::cuboid(half.x, half.y, half.z)
}

#[path = "world.rs"]
mod world;

pub use world::{Body, Contact, Placement, RayHit, Shape, World};
