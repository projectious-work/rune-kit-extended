//! Physics in three dimensions.

use rapier3d as rapier;

use rapier::prelude::{ColliderBuilder, Rotation, SoftBodyBuilder, Vector};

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

/// How many points a part of the outside of a soft body has.
pub(super) const FACE: usize = 3;

/// How many points stand along a side, so that they are at most `spacing` apart.
fn along(half: f32, spacing: f32) -> usize {
    (half * 2.0 / spacing).ceil() as usize + 1
}

pub(super) fn soft_block(half: Vector, spacing: f32) -> SoftBodyBuilder {
    let [x, y, z] = half.to_array().map(|side| along(side, spacing));
    SoftBodyBuilder::cuboid(Vector::ZERO, half, x, y, z)
}

pub(super) fn soft_ball(radius: f32, spacing: f32) -> SoftBodyBuilder {
    // The edges of an icosahedron are 1.05 times its radius; each refinement halves them.
    let refinements = (1.05 * radius / spacing).log2().ceil().clamp(1.0, 5.0);
    SoftBodyBuilder::sphere(Vector::ZERO, radius, refinements as usize)
}

pub(super) fn soft_cloth([x, z]: [f32; 2], spacing: f32) -> SoftBodyBuilder {
    let (nx, nz) = (along(x, spacing), along(z, spacing));
    let step = |half: f32, count: usize| 2.0 * half / (count - 1).max(1) as f32;
    let corner = Vector::new(-x, 0.0, -z);
    let (across, deep) = (Vector::X * step(x, nx), Vector::Z * step(z, nz));
    SoftBodyBuilder::cloth(corner, across, deep, nx, nz)
}

#[path = "world.rs"]
mod world;

pub use world::{Body, Contact, Placement, RayHit, Shape, SoftBody, SoftShape, World};
