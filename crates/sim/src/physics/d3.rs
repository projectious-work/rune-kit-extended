//! Physics in three dimensions.

use rapier3d as rapier;

use rapier::parry::shape::{
    ConvexPolyhedron, HeightField, HeightFieldFlags, SharedShape, TriMesh, TriMeshFlags,
};
use rapier::parry::utils::Array2;
use rapier::prelude::{JointAxesMask, Rotation, SoftBodyBuilder, Vector};

use super::{MAX_NUMBER, size_of};
use crate::{Digest, SimError};

/// A place, a direction or a velocity.
pub type Point = [f32; 3];
/// A turn as a unit quaternion `[x, y, z, w]`.
pub type Turn = [f32; 4];
/// How fast something turns about each axis, in radians for each second.
pub type Spin = [f32; 3];
/// The numbers of the three corners of a triangle in the points of a [`Form::mesh`]. Seen from outside
/// they go counterclockwise.
pub type Face = [u32; 3];
const NO_SPIN: Spin = [0.0; 3];
/// No turn.
pub const UPRIGHT: Turn = [0.0, 0.0, 0.0, 1.0];

fn to_rotation(turn: Turn) -> Option<Rotation> {
    let rotation = Rotation::from_array(turn);
    let length = rotation.length_squared();
    (length.is_finite() && length > 1.0e-6).then(|| rotation.normalize())
}

fn from_rotation(rotation: &Rotation) -> Turn {
    rotation.to_array()
}

fn digest_turn(turn: Turn, digest: &mut Digest) {
    for part in turn {
        digest.f64(f64::from(part));
    }
}

fn cuboid(half: Vector) -> SharedShape {
    SharedShape::cuboid(half.x, half.y, half.z)
}

/// How many points a part of the outside of a soft body has.
const FACE: usize = 3;

/// How many points stand along a side, so that they are at most `spacing` apart.
fn along(half: f32, spacing: f32) -> usize {
    (half * 2.0 / spacing).ceil() as usize + 1
}

fn soft_block(half: Vector, spacing: f32) -> SoftBodyBuilder {
    let [x, y, z] = half.to_array().map(|side| along(side, spacing));
    SoftBodyBuilder::cuboid(Vector::ZERO, half, x, y, z)
}

fn soft_ball(radius: f32, spacing: f32) -> SoftBodyBuilder {
    // The edges of an icosahedron are 1.05 times its radius; each refinement halves them.
    let refinements = (1.05 * radius / spacing).log2().ceil().clamp(1.0, 5.0);
    SoftBodyBuilder::sphere(Vector::ZERO, radius, refinements as usize)
}

fn soft_cloth([x, z]: [f32; 2], spacing: f32) -> SoftBodyBuilder {
    let (nx, nz) = (along(x, spacing), along(z, spacing));
    let step = |half: f32, count: usize| 2.0 * half / (count - 1).max(1) as f32;
    let corner = Vector::new(-x, 0.0, -z);
    let (across, deep) = (Vector::X * step(x, nx), Vector::Z * step(z, nz));
    SoftBodyBuilder::cloth(corner, across, deep, nx, nz)
}

fn from_spin(spin: Spin) -> Option<Vector> {
    vector(spin, "spin").ok()
}

fn to_spin(spin: Vector) -> Spin {
    spin.to_array()
}

fn digest_spin(spin: Spin, digest: &mut Digest) {
    for part in spin {
        digest.f64(f64::from(part));
    }
}

/// The turn from the x axis to another one.
fn axis_frame(axis: Vector) -> Rotation {
    Rotation::from_rotation_arc(Vector::X, axis)
}

fn hull_form(points: &[Vector]) -> Option<SharedShape> {
    let first = *points.first()?;
    let far = farthest(points, |at| (at - first).length());
    let line = (far - first).try_normalize()?;
    let side = farthest(points, |at| {
        (at - first).reject_from_normalized(line).length()
    });
    let side = (side - first).reject_from_normalized(line);
    encloses((far - first).length(), side.length()).then_some(())?;
    let plane = line.cross(side).try_normalize()?;
    let top = farthest(points, |at| (at - first).dot(plane).abs());
    encloses((far - first).length(), (top - first).dot(plane).abs()).then_some(())?;
    ConvexPolyhedron::from_convex_hull(points).map(SharedShape::new)
}

fn mesh_form(points: Vec<Vector>, faces: &[Face]) -> Option<SharedShape> {
    // Without this a ball that rolls over the edge between two triangles hops.
    let flags = TriMeshFlags::FIX_INTERNAL_EDGES | TriMeshFlags::DELETE_DEGENERATE_TRIANGLES;
    let mesh = TriMesh::with_flags(points, faces.to_vec(), flags).ok()?;
    // Triangles without an area were left out.
    (!mesh.indices().is_empty()).then(|| SharedShape::new(mesh))
}

fn heights_form(rows: usize, heights: &[f32], size: Vector) -> Option<SharedShape> {
    let columns = heights.len().checked_div(rows)?;
    let whole = rows >= 2 && columns >= 2 && rows * columns == heights.len();
    whole.then(|| {
        let heights = Array2::from_fn(rows, columns, |row, column| {
            heights.get(row * columns + column).copied().unwrap_or(0.0)
        });
        let flags = HeightFieldFlags::FIX_INTERNAL_EDGES;
        SharedShape::new(HeightField::with_flags(heights, size, flags))
    })
}

impl Form {
    /// A cylinder along Y.
    pub fn cylinder(half_height: f32, radius: f32) -> Result<Form, SimError> {
        let (half, radius) = (size_of(half_height, "height")?, size_of(radius, "radius")?);
        Ok(Form(SharedShape::cylinder(half, radius)))
    }

    /// A cone along Y with its tip up. Its centre is at half of its height.
    pub fn cone(half_height: f32, radius: f32) -> Result<Form, SimError> {
        let (half, radius) = (size_of(half_height, "height")?, size_of(radius, "radius")?);
        Ok(Form(SharedShape::cone(half, radius)))
    }
}

impl Joint {
    /// Lets the second body turn about an axis of the first, as a door does.
    pub fn hinge(axis: Point) -> Joint {
        Joint::turning(Some(axis))
    }

    /// Lets the second body turn in all ways about a place of the first, as a shoulder does.
    pub fn ball() -> Joint {
        Joint::holding(JointAxesMask::LOCKED_SPHERICAL_AXES)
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
#[path = "soft.rs"]
mod soft;
#[path = "vehicle.rs"]
mod vehicle;
#[path = "walk.rs"]
mod walk;
#[path = "world.rs"]
mod world;

pub use body::Body;
pub use joint::{Joint, JointId, Motor};
pub use search::{RayHit, Search};
pub use shape::{Form, Shape, ShapeId};
pub use soft::{SoftBody, SoftShape};
pub use vehicle::{Driving, Wheel, WheelPlace};
pub use walk::{Walked, Walker};
pub use world::{Contact, Placement, World};
