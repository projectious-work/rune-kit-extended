//! Physics in two dimensions.

use rapier2d as rapier;

use rapier::prelude::{ColliderBuilder, Rotation, SoftBodyBuilder, Vector};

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

/// How many points a part of the outside of a soft body has.
pub(super) const FACE: usize = 2;

/// How many points stand along a side, so that they are at most `spacing` apart.
fn along(half: f32, spacing: f32) -> usize {
    (half * 2.0 / spacing).ceil() as usize + 1
}

pub(super) fn soft_block(half: Vector, spacing: f32) -> SoftBodyBuilder {
    let [x, y] = half.to_array().map(|side| along(side, spacing));
    SoftBodyBuilder::grid(Vector::ZERO, half, x, y)
}

pub(super) fn soft_ball(radius: f32, spacing: f32) -> SoftBodyBuilder {
    let around = (std::f32::consts::TAU * radius / spacing).ceil().max(8.0);
    SoftBodyBuilder::disk(Vector::ZERO, radius, around as usize)
}

/// Cloth seen from its edge is a rope.
pub(super) fn soft_cloth([half, _]: [f32; 2], spacing: f32) -> SoftBodyBuilder {
    let end = Vector::X * half;
    SoftBodyBuilder::rope(-end, end, along(half, spacing))
}

#[path = "world.rs"]
mod world;

pub use world::{Body, Contact, Placement, RayHit, Shape, SoftBody, SoftShape, World};
