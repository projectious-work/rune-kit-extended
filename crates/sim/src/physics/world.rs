//! `World`: written once, compiled for two and for three dimensions.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use super::body::Body;
use super::joint::{Joined, JointId};
use super::rapier::pipeline::EventHandler;
use super::rapier::prelude::{
    CCDSolver, ColliderHandle, ColliderSet, CollisionEvent, CollisionPipeline, ContactPair,
    PhysicsPipeline, PhysicsWorld, Real, RigidBody, RigidBodyHandle, RigidBodySet, SoftBodyHandle,
    SoftBodySet, SoftBodyTearEvent,
};
use super::shape::{Form, Forms, Shape};
use super::soft::Soft;
use super::vehicle::Vehicles;
use super::{
    Point, Spin, Turn, digest_spin, digest_turn, from_rotation, from_spin, to_rotation, to_spin,
    vector,
};
use crate::physics::MAX_BODIES;
use crate::{Digest, SimError};

/// Where a body is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// Its centre.
    pub at: Point,
    /// How it is turned.
    pub turn: Turn,
    /// Its velocity.
    pub velocity: Point,
    /// Whether it came to rest and is left out until something touches it.
    pub resting: bool,
}

/// Two bodies that began or ceased to touch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contact<K> {
    /// The two bodies; the smaller identity comes first.
    pub bodies: (K, K),
    /// Whether they touch now.
    pub touching: bool,
    /// Whether one of them is a zone.
    pub zone: bool,
}

/// Bodies under gravity. `K` is the identity that the host gives each body.
pub struct World<K> {
    pub(super) physics: PhysicsWorld,
    pub(super) bodies: BTreeMap<K, (RigidBodyHandle, ColliderHandle)>,
    pub(super) names: HashMap<ColliderHandle, K>,
    pub(super) forms: Forms,
    pub(super) joints: BTreeMap<JointId, Joined>,
    pub(super) next_joint: u64,
    pub(super) broken: Vec<JointId>,
    pub(super) vehicles: Vehicles<K>,
    /// Bodies removed since the last step, whose contacts still have to end.
    pub(super) gone: Vec<ColliderHandle>,
    pub(super) soft: BTreeMap<K, Soft>,
    /// The soft bodies that tore in the last step.
    pub(super) torn: Vec<K>,
}

/// A copy goes on like the original, to the bit. Shapes are shared, so it costs about as much as a step.
impl<K: Clone> Clone for World<K> {
    fn clone(&self) -> Self {
        let from = &self.physics;
        // The three that are made anew hold nothing between two steps.
        #[allow(unused_mut, reason = "the threads belong to an option")]
        let mut pipeline = PhysicsPipeline::new();
        #[cfg(feature = "physics-threads")]
        pipeline.set_thread_pool(from.physics_pipeline.thread_pool());
        World {
            physics: PhysicsWorld {
                gravity: from.gravity,
                integration_parameters: from.integration_parameters,
                physics_pipeline: pipeline,
                collision_pipeline: CollisionPipeline::new(),
                islands: from.islands.clone(),
                broad_phase: from.broad_phase.clone(),
                narrow_phase: from.narrow_phase.clone(),
                bodies: from.bodies.clone(),
                colliders: from.colliders.clone(),
                impulse_joints: from.impulse_joints.clone(),
                multibody_joints: from.multibody_joints.clone(),
                soft_bodies: from.soft_bodies.clone(),
                ccd_solver: CCDSolver::new(),
            },
            bodies: self.bodies.clone(),
            names: self.names.clone(),
            forms: self.forms.clone(),
            joints: self.joints.clone(),
            next_joint: self.next_joint,
            broken: self.broken.clone(),
            vehicles: self.vehicles.clone(),
            gone: self.gone.clone(),
            soft: self.soft.clone(),
            torn: self.torn.clone(),
        }
    }
}

impl<K> std::fmt::Debug for World<K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("World")
            .field("bodies", &self.bodies.len())
            .finish_non_exhaustive()
    }
}

impl<K: Clone + Ord> World<K> {
    /// An empty world. `gravity` is an acceleration, such as 9.81 downwards; `step` is the length of a
    /// step of the simulation, at most a tenth of a second, above which bodies pass through each other.
    pub fn new(gravity: Point, step: Duration) -> Result<World<K>, SimError> {
        let gravity = vector(gravity, "gravity")?;
        if step < Duration::from_micros(100) || step > Duration::from_millis(100) {
            return Err(SimError::InvalidStep);
        }
        let mut physics = PhysicsWorld::new();
        physics.gravity = gravity;
        physics.integration_parameters.dt = step.as_secs_f32();
        Ok(World {
            physics,
            bodies: BTreeMap::new(),
            names: HashMap::new(),
            forms: Forms::default(),
            joints: BTreeMap::new(),
            next_joint: 0,
            broken: Vec::new(),
            vehicles: Vehicles::default(),
            gone: Vec::new(),
            soft: BTreeMap::new(),
            torn: Vec::new(),
        })
    }

    /// Makes the steps with so many threads of its own, which all copies share. Without this call the
    /// threads of the whole program are used, one for each processor core. The result is the same to the
    /// bit. It pays from some thousand bodies on.
    #[cfg(feature = "physics-threads")]
    pub fn set_threads(&mut self, threads: std::num::NonZeroUsize) -> Result<(), SimError> {
        let limit = crate::physics::MAX_THREADS;
        let refused = SimError::LimitExceeded {
            what: "threads",
            limit: limit as u64,
        };
        if threads.get() > limit {
            return Err(refused);
        }
        self.physics
            .physics_pipeline
            .configure_thread_pool(threads.get())
            .map_err(|_| refused)
    }

    /// Takes in a form, so that any number of bodies can have this shape.
    pub fn shape(&mut self, form: Form) -> Result<Shape, SimError> {
        self.forms.add(form)
    }

    /// Forgets a form. Bodies that have it keep it.
    pub fn forget_shape(&mut self, shape: Shape) -> Result<(), SimError> {
        self.forms.remove(shape)
    }

    /// Puts a body into the world.
    pub fn insert(&mut self, id: K, body: Body) -> Result<(), SimError> {
        if self.bodies.contains_key(&id) || self.soft.contains_key(&id) {
            return Err(SimError::DuplicateId);
        }
        if self.bodies.len() >= MAX_BODIES {
            return Err(SimError::LimitExceeded {
                what: "bodies",
                limit: MAX_BODIES as u64,
            });
        }
        let (body, collider) = body.build(&self.forms.form(body.shape)?)?;
        let handles = self.physics.insert(body, collider);
        self.names.insert(handles.1, id.clone());
        self.bodies.insert(id, handles);
        Ok(())
    }

    /// Takes a body out with its joints, rigid or soft. What touched it hears of that with the next step.
    pub fn remove(&mut self, id: &K) -> Result<(), SimError> {
        self.forget_joints(id);
        self.vehicles.forget(id);
        let Some((body, collider)) = self.bodies.remove(id) else {
            return self.remove_soft(id);
        };
        self.physics.remove_body(body);
        self.gone.push(collider);
        Ok(())
    }

    /// How many rigid bodies there are.
    pub fn len(&self) -> usize {
        self.bodies.len()
    }

    /// Whether there is no rigid body.
    pub fn is_empty(&self) -> bool {
        self.bodies.is_empty()
    }

    /// Where a body is.
    pub fn placement(&self, id: &K) -> Option<Placement> {
        self.bodies.get(id).and_then(|(b, _)| self.placed(*b))
    }

    /// All bodies in the order of their identities.
    pub fn placements(&self) -> impl Iterator<Item = (&K, Placement)> {
        self.bodies
            .iter()
            .filter_map(|(id, (body, _))| Some((id, self.placed(*body)?)))
    }

    fn placed(&self, body: RigidBodyHandle) -> Option<Placement> {
        let body = self.physics.bodies.get(body)?;
        Some(Placement {
            at: body.translation().to_array(),
            turn: from_rotation(body.rotation()),
            velocity: body.linvel().to_array(),
            resting: body.is_sleeping(),
        })
    }

    pub(super) fn body(&mut self, id: &K) -> Result<&mut RigidBody, SimError> {
        let (body, _) = self.bodies.get(id).ok_or(SimError::UnknownId)?;
        self.physics
            .bodies
            .get_mut(*body)
            .ok_or(SimError::UnknownId)
    }

    /// Pushes a body at its centre once, by an impulse in newton seconds.
    pub fn push(&mut self, id: &K, impulse: Point) -> Result<(), SimError> {
        let impulse = vector(impulse, "impulse")?;
        self.body(id)?.apply_impulse(impulse, true);
        Ok(())
    }

    /// Pushes a body once at a place in the world, so that it may begin to turn.
    pub fn push_at(&mut self, id: &K, impulse: Point, at: Point) -> Result<(), SimError> {
        let (impulse, at) = (vector(impulse, "impulse")?, vector(at, "place")?);
        self.body(id)?.apply_impulse_at_point(impulse, at, true);
        Ok(())
    }

    /// How fast a body turns.
    pub fn spin(&self, id: &K) -> Option<Spin> {
        let (body, _) = self.bodies.get(id)?;
        Some(to_spin(self.physics.bodies.get(*body)?.angvel()))
    }

    /// Lets a body turn in another way.
    pub fn set_spin(&mut self, id: &K, spin: Spin) -> Result<(), SimError> {
        let spin = from_spin(spin).ok_or(SimError::InvalidNumber { what: "spin" })?;
        self.body(id)?.set_angvel(spin, true);
        Ok(())
    }

    /// The mass of a body in kilograms; 0 if it is fixed or moved.
    pub fn mass(&self, id: &K) -> Option<f32> {
        let (body, _) = self.bodies.get(id)?;
        let body = self.physics.bodies.get(*body)?;
        Some(if body.is_dynamic() { body.mass() } else { 0.0 })
    }

    /// Gives a body another velocity.
    pub fn set_velocity(&mut self, id: &K, velocity: Point) -> Result<(), SimError> {
        let velocity = vector(velocity, "velocity")?;
        self.body(id)?.set_linvel(velocity, true);
        Ok(())
    }

    /// Moves a body made with [`Body::moved`] to a place during the next step, so that it pushes what
    /// is in its way. Any other body is put there at once.
    pub fn move_to(&mut self, id: &K, at: Point) -> Result<(), SimError> {
        let at = vector(at, "place")?;
        let body = self.body(id)?;
        if body.is_kinematic() {
            body.set_next_kinematic_translation(at);
        } else {
            body.set_translation(at, true);
        }
        Ok(())
    }

    /// Turns a body made with [`Body::moved`] during the next step, and any other at once.
    pub fn turn_to(&mut self, id: &K, turn: Turn) -> Result<(), SimError> {
        let turn = to_rotation(turn).ok_or(SimError::InvalidNumber { what: "turn" })?;
        let body = self.body(id)?;
        if body.is_kinematic() {
            body.set_next_kinematic_rotation(turn);
        } else {
            body.set_rotation(turn, true);
        }
        Ok(())
    }

    /// Advances by one step and returns what began or ceased to touch, sorted.
    pub fn step(&mut self) -> Vec<Contact<K>> {
        self.vehicles.step(&mut self.physics);
        let events = Events::default();
        self.physics.step_with_events(&(), &events);
        let mut contacts: Vec<Contact<K>> = events
            .contacts
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner)
            .into_iter()
            .filter_map(|event| self.contact(event))
            .collect();
        let torn = events.torn.into_inner();
        self.sort_torn(torn.unwrap_or_else(PoisonError::into_inner));
        for collider in self.gone.drain(..) {
            self.names.remove(&collider);
        }
        self.break_joints();
        contacts.sort_by(|a, b| (&a.bodies, a.touching).cmp(&(&b.bodies, b.touching)));
        contacts
    }

    fn contact(&self, event: CollisionEvent) -> Option<Contact<K>> {
        let a = self.names.get(&event.collider1())?.clone();
        let b = self.names.get(&event.collider2())?.clone();
        // Pieces of one soft body touch each other.
        (a != b).then(|| Contact {
            bodies: if a <= b { (a, b) } else { (b, a) },
            touching: event.started(),
            zone: event.sensor(),
        })
    }

    /// Adds where all bodies are to the digest of a model.
    pub fn digest(&self, digest: &mut Digest) {
        digest.u64(self.len() as u64);
        for (_, placement) in self.placements() {
            for number in placement.at.into_iter().chain(placement.velocity) {
                digest.f64(f64::from(number));
            }
            digest_turn(placement.turn, digest);
        }
        for id in self.bodies.keys() {
            if let Some(spin) = self.spin(id) {
                digest_spin(spin, digest);
            }
        }
        digest.u64(self.joints.len() as u64);
        self.vehicles.digest(digest);
        self.digest_soft(digest);
    }
}

/// Collects the contacts and the tears of a step.
#[derive(Default)]
struct Events {
    contacts: Mutex<Vec<CollisionEvent>>,
    torn: Mutex<Vec<(SoftBodyHandle, Vec<SoftBodyHandle>)>>,
}

impl EventHandler for Events {
    fn handle_collision_event(
        &self,
        _: &RigidBodySet,
        _: &ColliderSet,
        event: CollisionEvent,
        _: Option<&ContactPair>,
    ) {
        self.contacts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(event);
    }

    fn handle_contact_force_event(
        &self,
        _: Real,
        _: &RigidBodySet,
        _: &ColliderSet,
        _: &ContactPair,
        _: Real,
    ) {
    }

    fn handle_soft_body_tear_event(&self, _: &SoftBodySet, event: &SoftBodyTearEvent) {
        self.torn
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((event.soft_body, event.bodies().collect()));
    }
}
