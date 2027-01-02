//! Physics in two dimensions.

use rapier2d as rapier;

use rapier::parry::shape::{ConvexPolygon, HeightField, Polyline, SharedShape};
use rapier::prelude::{Rotation, Vector};

use super::MAX_NUMBER;
use crate::{Digest, SimError};

/// A place, a direction or a velocity.
pub type Point = [f32; 2];
/// An angle in radians, counterclockwise.
pub type Turn = f32;
/// How fast something turns, in radians for each second, counterclockwise.
pub type Spin = f32;
/// The numbers of the two ends of a line in the points of a [`Form::mesh`].
pub type Face = [u32; 2];
const NO_SPIN: Spin = 0.0;
/// No turn.
pub const UPRIGHT: Turn = 0.0;

fn to_rotation(turn: Turn) -> Option<Rotation> {
    turn.is_finite().then(|| Rotation::from_angle(turn))
}

fn from_rotation(rotation: &Rotation) -> Turn {
    rotation.angle()
}

fn digest_turn(turn: Turn, digest: &mut Digest) {
    digest.f64(f64::from(turn));
}

fn cuboid(half: Vector) -> SharedShape {
    SharedShape::cuboid(half.x, half.y)
}

fn from_spin(spin: Spin) -> Option<f32> {
    (spin.abs() <= MAX_NUMBER).then_some(spin)
}

fn to_spin(spin: f32) -> Spin {
    spin
}

fn digest_spin(spin: Spin, digest: &mut Digest) {
    digest.f64(f64::from(spin));
}

/// The turn from the x axis to another one.
fn axis_frame(axis: Vector) -> Rotation {
    Rotation::from_rotation_arc(Vector::X, axis)
}

fn hull_form(points: &[Vector]) -> Option<SharedShape> {
    let first = *points.first()?;
    let far = farthest(points, |at| (at - first).length());
    let line = (far - first).try_normalize()?;
    let width = farthest(points, |at| (at - first).perp_dot(line).abs());
    let width = (width - first).perp_dot(line).abs();
    encloses((far - first).length(), width).then_some(())?;
    ConvexPolygon::from_convex_hull(points).map(SharedShape::new)
}

fn mesh_form(points: Vec<Vector>, faces: &[Face]) -> Option<SharedShape> {
    Some(SharedShape::new(Polyline::new(
        points,
        Some(faces.to_vec()),
    )))
}

fn heights_form(rows: usize, heights: &[f32], size: Vector) -> Option<SharedShape> {
    let whole = rows == 1 && heights.len() >= 2;
    whole.then(|| SharedShape::new(HeightField::new(heights.to_vec(), size)))
}

impl Joint {
    /// Lets the second body turn about a place of the first, as a wheel does.
    pub fn hinge() -> Joint {
        Joint::turning(None)
    }
}

/// The point with the largest measure.
fn farthest(points: &[Vector], measure: impl Fn(Vector) -> f32) -> Vector {
    let larger = |a: Vector, b: &Vector| if measure(*b) > measure(a) { *b } else { a };
    points
        .iter()
        .fold(points.first().copied().unwrap_or_default(), larger)
}

/// Whether something of this length and width is no mere line or sheet.
fn encloses(length: f32, width: f32) -> bool {
    width > 1.0e-4 && width > length * 1.0e-3
}

fn vector(point: Point, what: &'static str) -> Result<Vector, SimError> {
    let fits = point.iter().all(|n| n.abs() <= MAX_NUMBER);
    fits.then(|| Vector::from_array(point))
        .ok_or(SimError::InvalidNumber { what })
}

#[path = "body.rs"]
mod body;
#[path = "joint.rs"]
mod joint;
#[cfg(feature = "serde")]
#[path = "save.rs"]
mod save;
#[path = "search.rs"]
mod search;
#[path = "shape.rs"]
mod shape;
mod vehicle {
    //! Only three dimensions have vehicles.

    use super::rapier::prelude::PhysicsWorld;
    use crate::Digest;

    #[derive(Clone, Debug)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(feature = "serde", serde(bound = ""))]
    pub struct Vehicles<K>(std::marker::PhantomData<K>);

    impl<K> Default for Vehicles<K> {
        fn default() -> Self {
            Vehicles(std::marker::PhantomData)
        }
    }

    impl<K> Vehicles<K> {
        pub fn forget(&mut self, _: &K) {}
        pub fn step(&mut self, _: &mut PhysicsWorld) {}
        pub fn digest(&self, _: &mut Digest) {}
        #[cfg(feature = "serde")]
        pub fn most_wheels(&self) -> usize {
            0
        }
        #[cfg(feature = "serde")]
        pub fn fit(
            &self,
            _: impl Fn(&K) -> Option<super::rapier::prelude::RigidBodyHandle>,
        ) -> bool {
            true
        }
    }
}
#[path = "walk.rs"]
mod walk;
#[path = "world.rs"]
mod world;

pub use body::Body;
pub use joint::{Joint, JointId, Motor};
pub use search::{RayHit, Search};
pub use shape::{Form, Shape, ShapeId};
pub use walk::{Walked, Walker};
pub use world::{Contact, Placement, World};
