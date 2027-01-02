//! `Body`: what a host puts into a world.

use super::rapier::prelude::{
    ActiveCollisionTypes, ActiveEvents, Collider, ColliderBuilder, Group, InteractionGroups,
    InteractionTestMode, Pose, RigidBody, RigidBodyBuilder,
};
use super::shape::{Form, Shape};
use super::{NO_SPIN, Point, Spin, Turn, UPRIGHT, from_spin, to_rotation, vector};
use crate::SimError;
use crate::physics::{MAX_NUMBER, size_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Fixed,
    Moved,
    Dynamic,
}

/// A body to put into a [`World`](super::World).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    kind: Kind,
    pub(super) shape: Shape,
    at: Point,
    turn: Turn,
    velocity: Point,
    spin: Spin,
    density: f32,
    friction: f32,
    bounce: f32,
    gravity: f32,
    drag: [f32; 2],
    layers: [u32; 2],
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
            spin: NO_SPIN,
            density: 1.0,
            friction: 0.5,
            bounce: 0.0,
            gravity: 1.0,
            drag: [0.0; 2],
            layers: [1, u32::MAX],
            zone: false,
            upright: false,
            fast: false,
        }
    }

    /// A body that never moves, such as a floor.
    pub fn fixed(shape: Shape) -> Body {
        Body::new(Kind::Fixed, shape)
    }

    /// A body that goes where [`World::move_to`](super::World::move_to) says and pushes others aside, such
    /// as a lift, or a figure that [walks](super::World::walk).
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

    /// How fast it turns at the start.
    pub fn spin(mut self, spin: Spin) -> Body {
        self.spin = spin;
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

    /// How much of the gravity it feels: 1 if not set, 0 for what floats, less than 0 for what rises.
    pub fn gravity(mut self, share: f32) -> Body {
        self.gravity = share;
        self
    }

    /// How strongly the air slows its way and its turning, each from 0, which is the value if not set.
    pub fn drag(mut self, way: f32, turning: f32) -> Body {
        self.drag = [way, turning];
        self
    }

    /// The layers it is in and the layers it meets, one bit for each. Two bodies touch if each meets a
    /// layer of the other. If not set, a body is in the first layer and meets all.
    pub fn layers(mut self, is_in: u32, meets: u32) -> Body {
        self.layers = [is_in, meets];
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

    pub(super) fn build(self, form: &Form) -> Result<(RigidBody, Collider), SimError> {
        let at = vector(self.at, "place")?;
        let velocity = vector(self.velocity, "velocity")?;
        let spin = from_spin(self.spin).ok_or(SimError::InvalidNumber { what: "spin" })?;
        let turn = to_rotation(self.turn).ok_or(SimError::InvalidNumber { what: "turn" })?;
        size_of(self.density, "density")?;
        let part = |n: f32, start: f32, end: f32, what| {
            let fits = (start..=end).contains(&n);
            fits.then_some(n).ok_or(SimError::InvalidNumber { what })
        };
        let friction = part(self.friction, 0.0, MAX_NUMBER, "friction")?;
        let bounce = part(self.bounce, 0.0, 1.0, "bounce")?;
        let gravity = part(self.gravity, -MAX_NUMBER, MAX_NUMBER, "gravity")?;
        let [way, turning] = self.drag;
        let way = part(way, 0.0, MAX_NUMBER, "drag")?;
        let turning = part(turning, 0.0, MAX_NUMBER, "drag")?;
        if self.kind == Kind::Dynamic && !form.is_solid() {
            let reason = "a body that falls needs a shape with an inside";
            return Err(SimError::InvalidShape { reason });
        }
        let body = match self.kind {
            Kind::Fixed => RigidBodyBuilder::fixed(),
            Kind::Moved => RigidBodyBuilder::kinematic_position_based(),
            Kind::Dynamic => RigidBodyBuilder::dynamic().linvel(velocity).angvel(spin),
        };
        let mut body = body
            .pose(Pose::from_parts(at, turn))
            .ccd_enabled(self.fast)
            .gravity_scale(gravity)
            .linear_damping(way)
            .angular_damping(turning);
        if self.upright {
            body = body.lock_rotations();
        }
        let [is_in, meets] = self.layers.map(Group::from_bits_retain);
        let collider = ColliderBuilder::new(form.0.clone())
            .density(self.density)
            .friction(friction)
            .restitution(bounce)
            .sensor(self.zone)
            .collision_groups(InteractionGroups::new(
                is_in,
                meets,
                InteractionTestMode::And,
            ))
            // A lift reports walls and zones too.
            .active_collision_types(ActiveCollisionTypes::all())
            .active_events(ActiveEvents::COLLISION_EVENTS);
        Ok((body.build(), collider.build()))
    }
}
