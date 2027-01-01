//! Shapes: simple ones by their sizes, and forms made once and used by many bodies.

use std::collections::BTreeMap;

use super::rapier::parry::shape::{HalfSpace, ShapeType, SharedShape};
use super::rapier::prelude::{Pose, Vector};
use super::{Face, Point, Turn, cuboid, heights_form, hull_form, mesh_form, to_rotation, vector};
use crate::SimError;
use crate::physics::{MAX_CORNERS, MAX_FORMS, MAX_PARTS, size_of};

/// The solid shape of a body around its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Shape {
    /// A ball, or a disc in two dimensions.
    Ball {
        /// Its radius.
        radius: f32,
    },
    /// A box.
    Box {
        /// Half of its size along each axis.
        half: Point,
    },
    /// A rod along Y with round ends.
    Capsule {
        /// Half of the length between the centres of the ends.
        half_height: f32,
        /// The radius.
        radius: f32,
    },
    /// A form that [`World::shape`](super::World::shape) took in.
    Made(ShapeId),
}

/// A form in a [`World`](super::World).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ShapeId(u32);

/// A shape that takes work to prepare. It can be made on another thread and given to a world with
/// [`World::shape`](super::World::shape); all bodies that use it share it.
#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Form(pub(super) SharedShape);

impl std::fmt::Debug for Form {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Form").field(&self.0.shape_type()).finish()
    }
}

fn invalid(reason: &'static str) -> SimError {
    SimError::InvalidShape { reason }
}

fn corners(points: &[Point], limit: usize) -> Result<Vec<Vector>, SimError> {
    within("corners", points.len(), limit)?;
    points.iter().map(|at| vector(*at, "corner")).collect()
}

fn within(what: &'static str, count: usize, limit: usize) -> Result<(), SimError> {
    let limit_exceeded = SimError::LimitExceeded {
        what,
        limit: limit as u64,
    };
    (count <= limit).then_some(()).ok_or(limit_exceeded)
}

impl Form {
    /// One of the simple shapes, for [`group`](Self::group).
    pub fn simple(shape: Shape) -> Result<Form, SimError> {
        let size = |n: f32| size_of(n, "size of a shape");
        Ok(Form(match shape {
            Shape::Ball { radius } => SharedShape::ball(size(radius)?),
            Shape::Box { half } => {
                for side in half {
                    size(side)?;
                }
                cuboid(Vector::from_array(half))
            }
            Shape::Capsule {
                half_height,
                radius,
            } => SharedShape::capsule_y(size(half_height)?, size(radius)?),
            Shape::Made(_) => return Err(SimError::UnknownId),
        }))
    }

    /// The smallest body without dents around some points, such as a stone.
    pub fn hull(points: &[Point]) -> Result<Form, SimError> {
        let points = corners(points, MAX_CORNERS / 100)?;
        hull_form(&points)
            .map(Form)
            .ok_or(invalid("the points of a hull need to enclose something"))
    }

    /// A surface of triangles, or a line of several parts in two dimensions, such as a building. It has no
    /// inside, so only bodies that are fixed or moved can use it.
    pub fn mesh(points: &[Point], faces: &[Face]) -> Result<Form, SimError> {
        let points = corners(points, MAX_CORNERS)?;
        within("faces", faces.len(), MAX_CORNERS)?;
        let inside = |corner: &u32| (*corner as usize) < points.len();
        if faces.is_empty() || !faces.iter().flatten().all(inside) {
            return Err(invalid(
                "each corner of a face needs to be one of the points",
            ));
        }
        mesh_form(points, faces)
            .map(Form)
            .ok_or(invalid("the faces have no area"))
    }

    /// Ground by its heights at the points of an even grid, such as hills. `size` is the whole width, the
    /// factor for the heights, and the whole depth; the middle is the centre. `heights` holds `rows` rows
    /// from back to front, each from left to right; in two dimensions there is one. It has no inside.
    pub fn heights(rows: usize, heights: &[f32], size: Point) -> Result<Form, SimError> {
        within("corners", heights.len(), MAX_CORNERS)?;
        for side in size {
            size_of(side, "size of a shape")?;
        }
        if !heights
            .iter()
            .all(|h| (h * size[1]).abs() <= crate::physics::MAX_NUMBER)
        {
            return Err(SimError::InvalidNumber { what: "height" });
        }
        heights_form(rows, heights, Vector::from_array(size))
            .map(Form)
            .ok_or(invalid("heights need full rows of at least two points"))
    }

    /// Endless ground that faces along `normal`. It has no inside.
    pub fn plane(normal: Point) -> Result<Form, SimError> {
        let normal = vector(normal, "normal")?
            .try_normalize()
            .ok_or(SimError::InvalidNumber { what: "normal" })?;
        Ok(Form(SharedShape::new(HalfSpace::new(normal))))
    }

    /// Several solid forms as one, each at its place, such as a table.
    pub fn group(parts: &[(Form, Point, Turn)]) -> Result<Form, SimError> {
        within("parts", parts.len(), MAX_PARTS)?;
        if parts.is_empty() {
            return Err(invalid("a group needs a part"));
        }
        let parts = parts.iter().map(|(form, at, turn)| {
            if !form.is_solid() || form.0.as_composite_shape().is_some() {
                return Err(invalid("the parts of a group need to be simple and solid"));
            }
            let at = vector(*at, "place")?;
            let turn = to_rotation(*turn).ok_or(SimError::InvalidNumber { what: "turn" })?;
            Ok((Pose::from_parts(at, turn), form.0.clone()))
        });
        Ok(Form(SharedShape::compound(
            parts.collect::<Result<_, _>>()?,
        )))
    }

    /// Whether it has an inside, so that a body of it can have a mass.
    pub fn is_solid(&self) -> bool {
        !matches!(
            self.0.shape_type(),
            ShapeType::TriMesh
                | ShapeType::Polyline
                | ShapeType::HeightField
                | ShapeType::HalfSpace
        )
    }
}

/// The forms of a world.
#[derive(Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(super) struct Forms {
    made: BTreeMap<u32, Form>,
    next: u32,
}

impl Forms {
    #[cfg(feature = "serde")]
    pub fn len(&self) -> usize {
        self.made.len()
    }

    pub fn add(&mut self, form: Form) -> Result<Shape, SimError> {
        within("forms", self.made.len() + 1, MAX_FORMS)?;
        let id = self.next;
        self.next = self.next.checked_add(1).ok_or(SimError::DuplicateId)?;
        self.made.insert(id, form);
        Ok(Shape::Made(ShapeId(id)))
    }

    pub fn remove(&mut self, shape: Shape) -> Result<(), SimError> {
        let removed = match shape {
            Shape::Made(ShapeId(id)) => self.made.remove(&id),
            _ => None,
        };
        removed.map(|_| ()).ok_or(SimError::UnknownId)
    }

    pub fn form(&self, shape: Shape) -> Result<Form, SimError> {
        match shape {
            Shape::Made(ShapeId(id)) => self.made.get(&id).cloned().ok_or(SimError::UnknownId),
            simple => Form::simple(simple),
        }
    }
}
