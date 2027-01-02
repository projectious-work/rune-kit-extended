//! Ropes, cloth and bodies that give way: points held together by springs, in the same world as the
//! rigid bodies.

#[cfg(feature = "serde")]
use std::collections::BTreeSet;
use std::ops::RangeInclusive;

use super::rapier::prelude::{
    ActiveCollisionTypes, ActiveEvents, ColliderBuilder, SoftBodyBuilder, SoftBodyCellModel,
    SoftBodyEdgeKind, SoftBodyHandle, SoftBodyMaterial, SpringCoefficients, Vector,
};
#[cfg(feature = "serde")]
use super::rapier::prelude::{ColliderHandle, PhysicsWorld};
use super::world::World;
use super::{FACE, Point, Turn, UPRIGHT, soft_ball, soft_block, soft_cloth, to_rotation, vector};
use crate::physics::{MAX_SOFT_POINTS, size_of};
use crate::{Digest, SimError};

/// How many oscillations a second a soft body may spring back with.
const STIFFNESS: RangeInclusive<f32> = 0.1..=1000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Form {
    Rope { from: Point, to: Point },
    Cloth { half: [f32; 2] },
    Block { half: Point },
    Ball { radius: f32 },
}

/// A soft body to put into a [`World`] with [`World::insert_soft`].
#[derive(Clone, Debug, PartialEq)]
pub struct SoftBody {
    form: Form,
    spacing: f32,
    at: Point,
    turn: Turn,
    mass: f32,
    stiffness: f32,
    friction: f32,
    thickness: Option<f32>,
    tears_at: Option<f32>,
    held: Vec<(Point, f32)>,
}

impl SoftBody {
    fn new(form: Form, spacing: f32) -> SoftBody {
        SoftBody {
            form,
            spacing,
            at: Point::default(),
            turn: UPRIGHT,
            mass: 1.0,
            stiffness: 30.0,
            friction: 0.5,
            thickness: None,
            tears_at: None,
            held: Vec::new(),
        }
    }

    /// A rope between two places. `spacing` is the distance between its points, and how thick it is.
    pub fn rope(from: Point, to: Point, spacing: f32) -> SoftBody {
        SoftBody::new(Form::Rope { from, to }, spacing)
    }

    /// A solid that gives way and springs back, such as a cushion. `half` is half of its size.
    pub fn block(half: Point, spacing: f32) -> SoftBody {
        SoftBody::new(Form::Block { half }, spacing)
    }

    /// A flat piece of cloth, such as a flag. `half` is half of its width along X and of its depth along
    /// Z; [`turned`](Self::turned) lets it hang. In two dimensions one sees its edge, and the depth
    /// does not count.
    pub fn cloth(half: [f32; 2], spacing: f32) -> SoftBody {
        SoftBody::new(Form::Cloth { half }, spacing)
    }

    /// A hollow ball that keeps what is inside it, such as a balloon.
    pub fn ball(radius: f32, spacing: f32) -> SoftBody {
        SoftBody::new(Form::Ball { radius }, spacing)
    }

    /// Moves its centre, or the whole rope, by this much.
    pub fn at(mut self, at: Point) -> SoftBody {
        self.at = at;
        self
    }

    /// Turns it about its centre before it is moved.
    pub fn turned(mut self, turn: Turn) -> SoftBody {
        self.turn = turn;
        self
    }

    /// The mass of the whole body in kilograms; 1 if not set.
    pub fn mass(mut self, mass: f32) -> SoftBody {
        self.mass = mass;
        self
    }

    /// How fast it springs back, in oscillations a second, from 0.1 as jelly to 1,000; 30 if not set.
    pub fn stiffness(mut self, stiffness: f32) -> SoftBody {
        self.stiffness = stiffness;
        self
    }

    /// How much it holds on others, from 0 as on ice; 0.5 if not set.
    pub fn friction(mut self, friction: f32) -> SoftBody {
        self.friction = friction;
        self
    }

    /// How far others stay away from its points: half of the thickness of a rope or of cloth. If not set,
    /// half of the spacing for a rope, a quarter for cloth and a twentieth for the others.
    pub fn thickness(mut self, half: f32) -> SoftBody {
        self.thickness = Some(half);
        self
    }

    /// Lets it tear where it is stretched by more than this part of its length, such as 0.5.
    pub fn tears_at(mut self, stretch: f32) -> SoftBody {
        self.tears_at = Some(stretch);
        self
    }

    /// Holds all its points within `radius` of a place in the world where they are, such as a flag at
    /// its pole.
    pub fn held_near(mut self, at: Point, radius: f32) -> SoftBody {
        self.held.push((at, radius));
        self
    }

    /// How many points it will have, without making them.
    fn count(&self) -> Result<f64, SimError> {
        let spacing = f64::from(size_of(self.spacing, "spacing")?);
        let along = |half: f32| -> Result<f64, SimError> {
            Ok((f64::from(size_of(half, "size of a shape")?) * 2.0 / spacing).ceil() + 1.0)
        };
        Ok(match self.form {
            Form::Rope { from, to } => {
                let way = vector(to, "place")? - vector(from, "place")?;
                along(way.length() / 2.0)?
            }
            Form::Cloth { half: [a, b] } => along(a)? * along(b)?,
            Form::Block { half } => {
                let mut count = 1.0;
                for side in half {
                    count *= along(side)?;
                }
                count
            }
            // At most what its box would take.
            Form::Ball { radius } => {
                let around = along(radius)? * 3.2;
                around.powi(FACE as i32 - 1)
            }
        })
    }

    fn build(&self) -> Result<SoftBodyBuilder, SimError> {
        let at = vector(self.at, "place")?;
        let turn = to_rotation(self.turn).ok_or(SimError::InvalidNumber { what: "turn" })?;
        let mass = size_of(self.mass, "mass")?;
        let within = |fits: bool, what| fits.then_some(()).ok_or(SimError::InvalidNumber { what });
        within(STIFFNESS.contains(&self.stiffness), "stiffness")?;
        within((0.0..=100.0).contains(&self.friction), "friction")?;
        let tears_at = self.tears_at;
        within(
            tears_at.is_none_or(|t| (0.01..=100.0).contains(&t)),
            "stretch",
        )?;
        let thickness = match (self.thickness, self.form) {
            (Some(half), _) => size_of(half, "thickness")?,
            (None, Form::Rope { .. }) => self.spacing / 2.0,
            (None, Form::Cloth { .. }) => self.spacing / 4.0,
            (None, _) => self.spacing / 20.0,
        };
        let builder = match self.form {
            Form::Rope { from, to } => {
                let (from, to) = (Vector::from_array(from), Vector::from_array(to));
                let parts = ((to - from).length() / self.spacing).ceil() as usize + 1;
                SoftBodyBuilder::rope(from, to, parts)
            }
            Form::Cloth { half } => soft_cloth(half, self.spacing),
            Form::Block { half } => soft_block(Vector::from_array(half), self.spacing)
                .cell_model(SoftBodyCellModel::Volume),
            Form::Ball { radius } => soft_ball(radius, self.spacing),
        };
        let centre = match self.form {
            Form::Rope { from, to } => (Vector::from_array(from) + Vector::from_array(to)) * 0.5,
            _ => Vector::ZERO,
        };
        let places: Vec<Vector> = builder
            .particle_positions()
            .iter()
            .map(|p| at + centre + turn * (*p - centre))
            .collect();
        let mut held = Vec::new();
        for (near, radius) in &self.held {
            let near = vector(*near, "place")?;
            let radius = size_of(*radius, "radius")?;
            held.extend(
                (0_u32..)
                    .zip(&places)
                    .filter(|(_, p)| p.distance(near) <= radius)
                    .map(|(i, _)| i),
            );
        }
        let collider = ColliderBuilder::ball(0.05)
            .density(0.0)
            .friction(self.friction)
            .active_collision_types(ActiveCollisionTypes::all())
            .active_events(ActiveEvents::COLLISION_EVENTS);
        let mut material = SoftBodyMaterial::uniform(SpringCoefficients::new(self.stiffness, 1.0));
        if matches!(self.form, Form::Rope { .. } | Form::Cloth { .. }) {
            // They fold far more easily than they stretch.
            material.bend_softness = SpringCoefficients::new(self.stiffness / 30.0, 1.0);
        }
        material.tear_strain = tears_at;
        Ok(builder
            .positions(places)
            .mass(mass)
            .pinned_particles(held)
            .material(material)
            .particle_radius(thickness)
            .surface_collider(collider))
    }
}

/// How a soft body looks now, for drawing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoftShape {
    /// Its points in the world. Their order stays, until it tears.
    pub points: Vec<Point>,
    /// Its outside: triangles in three dimensions, sections of its outline in two. A rope in three
    /// dimensions has none.
    pub faces: Vec<[u32; FACE]>,
    /// The sections of a rope.
    pub sections: Vec<[u32; 2]>,
    /// How many parts it has: 1, and more once it tore apart.
    pub parts: usize,
    /// Whether it came to rest.
    pub resting: bool,
}

/// What the world keeps of a soft body.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(super) struct Soft {
    /// The body, and the pieces that came off.
    pieces: Vec<SoftBodyHandle>,
    rope: bool,
}

#[cfg(feature = "serde")]
impl Soft {
    pub(super) fn count(&self) -> usize {
        self.pieces.len()
    }

    /// Whether all pieces are there, each once.
    pub(super) fn is_in(&self, physics: &PhysicsWorld) -> bool {
        let all: BTreeSet<_> = self.pieces.iter().map(|p| p.into_raw_parts()).collect();
        let there = |piece: &SoftBodyHandle| physics.soft_bodies.get(*piece).is_some();
        all.len() == self.pieces.len() && self.pieces.iter().all(there)
    }

    pub(super) fn surfaces(&self, physics: &PhysicsWorld) -> Vec<ColliderHandle> {
        let pieces = self.pieces.iter();
        let bodies = pieces.filter_map(|piece| physics.soft_bodies.get(*piece));
        bodies
            .flat_map(|b| b.meshes().map(|m| m.collider()))
            .collect()
    }
}

impl<K: Clone + Ord> World<K> {
    /// Puts a soft body into the world. Its identity is one with those of the rigid bodies, and
    /// [`World::step`] names it in contacts in the same way.
    pub fn insert_soft(&mut self, id: K, body: SoftBody) -> Result<(), SimError> {
        if self.bodies.contains_key(&id) || self.soft.contains_key(&id) {
            return Err(SimError::DuplicateId);
        }
        let limit = SimError::LimitExceeded {
            what: "points of soft bodies",
            limit: MAX_SOFT_POINTS as u64,
        };
        // First by what it would need, so that an impossible body costs nothing.
        if body.count()? > MAX_SOFT_POINTS as f64 {
            return Err(limit);
        }
        let builder = body.build()?;
        if self.soft_points() + builder.particle_positions().len() > MAX_SOFT_POINTS {
            return Err(limit);
        }
        let handle = self.physics.insert_soft_body(builder);
        let soft = Soft {
            pieces: vec![handle],
            rope: matches!(body.form, Form::Rope { .. }),
        };
        self.name_soft(&id, &soft);
        self.soft.insert(id, soft);
        Ok(())
    }

    /// How many points all soft bodies have together.
    pub fn soft_points(&self) -> usize {
        self.physics
            .soft_bodies()
            .map(|(_, b)| b.num_particles())
            .sum()
    }

    /// The soft bodies in the order of their identities.
    pub fn soft_ids(&self) -> impl Iterator<Item = &K> {
        self.soft.keys()
    }

    /// How a soft body looks now.
    pub fn soft(&self, id: &K) -> Option<SoftShape> {
        let soft = self.soft.get(id)?;
        let mut shape = SoftShape {
            resting: true,
            ..SoftShape::default()
        };
        for piece in &soft.pieces {
            let Some(body) = self.physics.soft_bodies.get(*piece) else {
                continue;
            };
            let first = shape.points.len() as u32;
            shape
                .points
                .extend(body.particle_positions().map(|p| p.to_array()));
            shape
                .faces
                .extend(body.boundary().iter().map(|f| f.map(|i| i + first)));
            if soft.rope {
                // Every second edge only keeps the rope from folding.
                let sections = body
                    .edges()
                    .iter()
                    .filter(|e| e.kind == SoftBodyEdgeKind::Structural);
                shape
                    .sections
                    .extend(sections.map(|e| e.vertices.map(|i| i + first)));
            }
            shape.parts += 1;
            shape.resting &= body.is_sleeping();
        }
        Some(shape)
    }

    /// Pushes a soft body once, by an impulse in newton seconds spread over all its points.
    pub fn push_soft(&mut self, id: &K, impulse: Point) -> Result<(), SimError> {
        let impulse = vector(impulse, "impulse")?;
        let pieces = self.soft.get(id).ok_or(SimError::UnknownId)?.pieces.clone();
        let whole: f32 = self.pieces(&pieces).map(|b| b.mass()).sum();
        for piece in pieces {
            if let Some(body) = self.physics.soft_bodies.get_mut(piece) {
                let part = body.mass() / whole.max(f32::MIN_POSITIVE);
                body.apply_impulse(impulse * part, true);
            }
        }
        Ok(())
    }

    /// Ties all points of a soft body within `radius` of a place to a rigid body, such as the end of a
    /// rope to a load. Returns how many; none means that nothing was near.
    pub fn tie(&mut self, soft: &K, at: Point, radius: f32, to: &K) -> Result<usize, SimError> {
        let (at, radius) = (vector(at, "place")?, size_of(radius, "radius")?);
        let body = self.bodies.get(to).ok_or(SimError::UnknownId)?.0;
        let pieces = self.soft.get(soft).ok_or(SimError::UnknownId)?;
        let mut tied = 0;
        for piece in &pieces.pieces {
            let Some(soft) = self.physics.soft_bodies.get_mut(*piece) else {
                continue;
            };
            let near: Vec<usize> = soft
                .particle_positions()
                .enumerate()
                .filter(|(_, p)| p.distance(at) <= radius)
                .map(|(i, _)| i)
                .collect();
            for point in &near {
                soft.attach_particle(*point, body, &self.physics.bodies);
            }
            if !near.is_empty() {
                soft.wake_up();
            }
            tied += near.len();
        }
        Ok(tied)
    }

    /// Lets go of everything that [`SoftBody::held_near`] holds and [`World::tie`] tied.
    pub fn release(&mut self, soft: &K) -> Result<(), SimError> {
        let pieces = self.soft.get(soft).ok_or(SimError::UnknownId)?;
        for piece in &pieces.pieces {
            let Some(body) = self.physics.soft_bodies.get_mut(*piece) else {
                continue;
            };
            for point in 0..body.num_particles() {
                if body.particles().get(point).is_some_and(|p| p.is_pinned()) {
                    body.set_particle_pinned(point, false);
                }
                body.detach_particle(point);
            }
            body.wake_up();
        }
        Ok(())
    }

    fn pieces<'a>(
        &'a self,
        pieces: &'a [SoftBodyHandle],
    ) -> impl Iterator<Item = &'a super::rapier::prelude::SoftBody> {
        pieces
            .iter()
            .filter_map(|piece| self.physics.soft_bodies.get(*piece))
    }

    /// Remembers whose surfaces these are, for contacts and rays.
    fn name_soft(&mut self, id: &K, soft: &Soft) {
        let colliders: Vec<_> = self
            .pieces(&soft.pieces)
            .flat_map(|b| b.meshes().map(|m| m.collider()))
            .collect();
        for collider in colliders {
            self.names.insert(collider, id.clone());
        }
    }

    /// Takes a soft body out; what touched it hears of that with the next step.
    pub(super) fn remove_soft(&mut self, id: &K) -> Result<(), SimError> {
        let soft = self.soft.remove(id).ok_or(SimError::UnknownId)?;
        let colliders: Vec<_> = self
            .pieces(&soft.pieces)
            .flat_map(|b| b.meshes().map(|m| m.collider()))
            .collect();
        self.gone.extend(colliders);
        for piece in soft.pieces {
            self.physics.remove_soft_body(piece);
        }
        Ok(())
    }

    /// Takes over the pieces that came off in a step, and keeps whose they are.
    pub(super) fn sort_torn(&mut self, torn: Vec<(SoftBodyHandle, Vec<SoftBodyHandle>)>) {
        self.torn.clear();
        for (from, into) in torn {
            let owner = self.soft.iter_mut().find(|(_, s)| s.pieces.contains(&from));
            let Some((id, soft)) = owner else { continue };
            let new: Vec<_> = into
                .into_iter()
                .filter(|piece| !soft.pieces.contains(piece))
                .collect();
            soft.pieces.extend(new);
            let (id, soft) = (id.clone(), soft.clone());
            self.name_soft(&id, &soft);
            if !self.torn.contains(&id) {
                self.torn.push(id);
            }
        }
        self.torn.sort();
    }

    /// The soft bodies that tore in the last step, sorted.
    pub fn torn(&self) -> &[K] {
        &self.torn
    }

    pub(super) fn digest_soft(&self, digest: &mut Digest) {
        digest.u64(self.soft.len() as u64);
        for soft in self.soft.values() {
            digest.u64(soft.pieces.len() as u64);
            for body in self.pieces(&soft.pieces) {
                digest.u64(body.num_particles() as u64);
                for place in body.particle_positions().chain(body.particle_velocities()) {
                    for number in place.to_array() {
                        digest.f64(f64::from(number));
                    }
                }
            }
        }
    }
}
