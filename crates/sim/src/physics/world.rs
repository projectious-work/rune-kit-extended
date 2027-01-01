//! `World`: written once, compiled for two and for three dimensions.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use super::rapier::pipeline::EventHandler;
use super::rapier::prelude::{
    ActiveCollisionTypes, ActiveEvents, Collider, ColliderBuilder, ColliderHandle, ColliderSet,
    CollisionEvent, ContactPair, PhysicsWorld, Pose, QueryFilter, Ray, Real, RigidBody,
    RigidBodyBuilder, RigidBodyHandle, RigidBodySet, SoftBodyHandle, SoftBodySet,
    SoftBodyTearEvent, Vector,
};
use super::{Point, Turn, UPRIGHT, cuboid, digest_turn, from_rotation, to_rotation};
use crate::physics::{MAX_BODIES, MAX_NUMBER};
use crate::{Digest, SimError};

#[path = "soft.rs"]
mod soft;

use soft::Soft;
pub use soft::{SoftBody, SoftShape};

/// A simple solid shape around its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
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
}

impl Shape {
    fn builder(self) -> Result<ColliderBuilder, SimError> {
        let size = |n: f32| size_of(n, "size of a shape");
        Ok(match self {
            Shape::Ball { radius } => ColliderBuilder::ball(size(radius)?),
            Shape::Box { half } => {
                for side in half {
                    size(side)?;
                }
                cuboid(Vector::from_array(half))
            }
            Shape::Capsule {
                half_height,
                radius,
            } => ColliderBuilder::capsule_y(size(half_height)?, size(radius)?),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Fixed,
    Moved,
    Dynamic,
}

/// A body to put into a [`World`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    kind: Kind,
    shape: Shape,
    at: Point,
    turn: Turn,
    velocity: Point,
    density: f32,
    friction: f32,
    bounce: f32,
    zone: bool,
    upright: bool,
    fast: bool,
}

impl Body {
    fn new(kind: Kind, shape: Shape) -> Body {
        Body {
            kind,
            shape,
            at: Point::default(),
            turn: UPRIGHT,
            velocity: Point::default(),
            density: 1.0,
            friction: 0.5,
            bounce: 0.0,
            zone: false,
            upright: false,
            fast: false,
        }
    }

    /// A body that never moves, such as a floor.
    pub fn fixed(shape: Shape) -> Body {
        Body::new(Kind::Fixed, shape)
    }

    /// A body that goes where [`World::move_to`] says and pushes others aside, such as a lift.
    pub fn moved(shape: Shape) -> Body {
        Body::new(Kind::Moved, shape)
    }

    /// A body that falls, bounces and is pushed.
    pub fn dynamic(shape: Shape) -> Body {
        Body::new(Kind::Dynamic, shape)
    }

    /// Where its centre is.
    pub fn at(mut self, at: Point) -> Body {
        self.at = at;
        self
    }

    /// How it is turned.
    pub fn turned(mut self, turn: Turn) -> Body {
        self.turn = turn;
        self
    }

    /// Its speed at the start.
    pub fn velocity(mut self, velocity: Point) -> Body {
        self.velocity = velocity;
        self
    }

    /// Its mass for each cubic metre, or square metre in two dimensions; 1 if not set.
    pub fn density(mut self, density: f32) -> Body {
        self.density = density;
        self
    }

    /// How much it holds on others, from 0 as on ice; 0.5 if not set.
    pub fn friction(mut self, friction: f32) -> Body {
        self.friction = friction;
        self
    }

    /// How much it bounces, from 0 to 1; 0 if not set.
    pub fn bounce(mut self, bounce: f32) -> Body {
        self.bounce = bounce;
        self
    }

    /// Makes it a zone: it reports what enters and leaves, and stops nothing.
    pub fn zone(mut self) -> Body {
        self.zone = true;
        self
    }

    /// Keeps it from turning, as for a figure that walks.
    pub fn upright(mut self) -> Body {
        self.upright = true;
        self
    }

    /// Looks for collisions along its whole way in a step, so that it cannot pass through thin walls.
    pub fn fast(mut self) -> Body {
        self.fast = true;
        self
    }

    fn build(self) -> Result<(RigidBody, Collider), SimError> {
        let at = vector(self.at, "place")?;
        let velocity = vector(self.velocity, "velocity")?;
        let turn = to_rotation(self.turn).ok_or(SimError::InvalidNumber { what: "turn" })?;
        size_of(self.density, "density")?;
        let part = |n: f32, end: f32, what| {
            let fits = (0.0..=end).contains(&n);
            fits.then_some(n).ok_or(SimError::InvalidNumber { what })
        };
        let friction = part(self.friction, MAX_NUMBER, "friction")?;
        let bounce = part(self.bounce, 1.0, "bounce")?;
        let body = match self.kind {
            Kind::Fixed => RigidBodyBuilder::fixed(),
            Kind::Moved => RigidBodyBuilder::kinematic_position_based(),
            Kind::Dynamic => RigidBodyBuilder::dynamic().linvel(velocity),
        };
        let mut body = body.pose(Pose::from_parts(at, turn)).ccd_enabled(self.fast);
        if self.upright {
            body = body.lock_rotations();
        }
        let collider = self
            .shape
            .builder()?
            .density(self.density)
            .friction(friction)
            .restitution(bounce)
            .sensor(self.zone)
            // A lift reports walls and zones too.
            .active_collision_types(ActiveCollisionTypes::all())
            .active_events(ActiveEvents::COLLISION_EVENTS);
        Ok((body.build(), collider.build()))
    }
}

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

/// What a ray met first.
#[derive(Clone, Debug, PartialEq)]
pub struct RayHit<K> {
    /// The body.
    pub body: K,
    /// The place on its surface.
    pub at: Point,
    /// How far it is from the start of the ray.
    pub distance: f32,
    /// The direction that its surface faces there.
    pub normal: Point,
}

/// Bodies under gravity. `K` is the identity that the host gives each body.
pub struct World<K> {
    physics: PhysicsWorld,
    bodies: BTreeMap<K, (RigidBodyHandle, ColliderHandle)>,
    names: HashMap<ColliderHandle, K>,
    /// Bodies removed since the last step, whose contacts still have to end.
    gone: Vec<ColliderHandle>,
    soft: BTreeMap<K, Soft>,
    /// The soft bodies that tore in the last step.
    torn: Vec<K>,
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
            gone: Vec::new(),
            soft: BTreeMap::new(),
            torn: Vec::new(),
        })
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
        let (body, collider) = body.build()?;
        let handles = self.physics.insert(body, collider);
        self.names.insert(handles.1, id.clone());
        self.bodies.insert(id, handles);
        Ok(())
    }

    /// Takes a body out, rigid or soft. What touched it hears of that with the next step.
    pub fn remove(&mut self, id: &K) -> Result<(), SimError> {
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

    fn body(&mut self, id: &K) -> Result<&mut RigidBody, SimError> {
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

    /// Advances by one step and returns what began or ceased to touch, sorted.
    pub fn step(&mut self) -> Vec<Contact<K>> {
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

    /// The first body on a ray, zones left out. The length of `direction` does not matter. Bodies are
    /// found where they were after the last step.
    pub fn cast_ray(&self, from: Point, direction: Point, reach: f32) -> Option<RayHit<K>> {
        let from = vector(from, "place").ok()?;
        let direction = vector(direction, "direction").ok()?.try_normalize()?;
        let reach = size_of(reach, "reach").ok()?;
        let ray = Ray::new(from, direction);
        let filter = QueryFilter::default().exclude_sensors();
        let (collider, hit) = self
            .physics
            .cast_ray_and_get_normal(&ray, reach, true, filter)?;
        Some(RayHit {
            body: self.names.get(&collider)?.clone(),
            at: ray.point_at(hit.time_of_impact).to_array(),
            distance: hit.time_of_impact,
            normal: hit.normal.to_array(),
        })
    }

    /// The bodies and zones that a shape at a place would touch, sorted.
    pub fn touching(&self, shape: Shape, at: Point) -> Result<Vec<K>, SimError> {
        let at = Pose::from_translation(vector(at, "place")?);
        let shape = shape.builder()?.build();
        let found = self
            .physics
            .intersect_shape(at, shape.shape(), QueryFilter::default());
        let mut found: Vec<K> = found
            .filter_map(|(collider, _)| self.names.get(&collider).cloned())
            .collect();
        found.sort();
        Ok(found)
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
        // A world without them keeps the digest that recordings of earlier versions hold.
        if !self.soft.is_empty() {
            self.digest_soft(digest);
        }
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

fn vector(point: Point, what: &'static str) -> Result<Vector, SimError> {
    let fits = point.iter().all(|n| n.abs() <= MAX_NUMBER);
    fits.then(|| Vector::from_array(point))
        .ok_or(SimError::InvalidNumber { what })
}

fn size_of(number: f32, what: &'static str) -> Result<f32, SimError> {
    let fits = (1.0e-4..=MAX_NUMBER).contains(&number);
    fits.then_some(number)
        .ok_or(SimError::InvalidNumber { what })
}
