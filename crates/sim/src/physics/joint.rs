//! Joints: what holds two bodies together.

use std::f32::consts::PI;

use super::rapier::prelude::{
    GenericJoint, GenericJointBuilder, ImpulseJointHandle, JointAxesMask, JointAxis, MotorModel,
    Pose, Rotation,
};
use super::world::World;
use super::{Point, axis_frame, vector};
use crate::SimError;
use crate::physics::{MAX_JOINTS, MAX_NUMBER, size_of};

/// A joint in a [`World`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct JointId(u64);

/// What drives a hinge or a slider. Angles are radians, and the other way is metres.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Motor {
    /// Nothing: the joint moves freely.
    #[default]
    Off,
    /// It keeps a speed, as a fan or a wheel does.
    Speed {
        /// Radians or metres in a second.
        speed: f32,
        /// The most newton metres or newtons that it has.
        strength: f32,
    },
    /// It goes to a position and springs back to it, as a door closer or the joint of a robot does.
    Position {
        /// Radians or metres.
        target: f32,
        /// How strongly it pulls, for each unit of distance and mass.
        stiffness: f32,
        /// How strongly it brakes, for each unit of speed and mass.
        damping: f32,
    },
}

/// A joint to put between two bodies with [`World::join`]. Places and axes are those of the bodies, so
/// two bodies with equal turns stand at the angle 0.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Joint {
    held: JointAxesMask,
    /// The axis that a hinge turns about or a slider follows.
    axis: Option<Point>,
    /// The way that stays free and can have limits and a motor.
    free: Option<JointAxis>,
    /// Whether only the distance of the two places counts.
    distance: bool,
    spring: Option<[f32; 3]>,
    places: Option<[Point; 2]>,
    limits: Option<[f32; 2]>,
    motor: Motor,
    touching: bool,
    strength: Option<f32>,
}

impl Joint {
    fn new(held: JointAxesMask, axis: Option<Point>, free: Option<JointAxis>) -> Joint {
        Joint {
            held,
            axis,
            free,
            distance: false,
            spring: None,
            places: None,
            limits: None,
            motor: Motor::Off,
            touching: false,
            strength: None,
        }
    }

    pub(super) fn turning(axis: Option<Point>) -> Joint {
        let held = JointAxesMask::LOCKED_REVOLUTE_AXES;
        Joint::new(held, axis, Some(JointAxis::AngX))
    }

    #[allow(dead_code, reason = "only three dimensions have such joints")]
    pub(super) fn holding(held: JointAxesMask) -> Joint {
        Joint::new(held, None, None)
    }

    /// Holds two bodies as they stand to each other now, as glue does.
    pub fn fixed() -> Joint {
        Joint::new(JointAxesMask::LOCKED_FIXED_AXES, None, None)
    }

    /// Lets the second body slide along an axis of the first, as a drawer does.
    pub fn slider(axis: Point) -> Joint {
        let held = JointAxesMask::LOCKED_PRISMATIC_AXES;
        Joint::new(held, Some(axis), Some(JointAxis::LinX))
    }

    /// Keeps two places from being further apart than `longest`, as a rope does.
    pub fn rope(longest: f32) -> Joint {
        let mut joint = Joint::new(JointAxesMask::empty(), None, None);
        joint.distance = true;
        joint.limits = Some([0.0, longest]);
        joint
    }

    /// Pulls two places to a distance of `length`: with `stiffness` newtons for each metre, and braked by
    /// `damping` newtons for each metre in a second.
    pub fn spring(length: f32, stiffness: f32, damping: f32) -> Joint {
        let mut joint = Joint::new(JointAxesMask::empty(), None, None);
        joint.distance = true;
        joint.spring = Some([length, stiffness, damping]);
        joint
    }

    /// Where the joint is, seen from the first and from the second body; their centres if not set.
    pub fn at(mut self, first: Point, second: Point) -> Joint {
        self.places = Some([first, second]);
        self
    }

    /// How far a hinge or a slider can go, from the lowest to the highest angle or way. A hinge has limits
    /// within half a turn to each side, because it does not count its turns.
    pub fn limits(mut self, low: f32, high: f32) -> Joint {
        self.limits = Some([low, high]);
        self
    }

    /// Drives a hinge or a slider.
    pub fn motor(mut self, motor: Motor) -> Joint {
        self.motor = motor;
        self
    }

    /// Lets the two bodies push each other too. Otherwise they pass through each other.
    pub fn touching(mut self) -> Joint {
        self.touching = true;
        self
    }

    /// Breaks it when it has to hold more than this many newtons; see [`World::broken`].
    pub fn breaks_at(mut self, force: f32) -> Joint {
        self.strength = Some(force);
        self
    }

    fn build(&self, between: &Pose) -> Result<GenericJoint, SimError> {
        let [first, second] = self.places.unwrap_or_default();
        let (first, second) = (vector(first, "place")?, vector(second, "place")?);
        let frame = match self.axis {
            Some(axis) => {
                let wrong = SimError::InvalidNumber { what: "axis" };
                axis_frame(vector(axis, "axis")?.try_normalize().ok_or(wrong)?)
            }
            None => Rotation::IDENTITY,
        };
        let (mut a, b) = (
            Pose::from_parts(first, frame),
            Pose::from_parts(second, frame),
        );
        if self.held == JointAxesMask::LOCKED_FIXED_AXES {
            // As they stand now; given places win over the present distance.
            a.rotation = between.rotation;
            if self.places.is_none() {
                a.translation = between.translation;
            }
        }
        let mut joint = GenericJointBuilder::new(self.held)
            .local_frame1(a)
            .local_frame2(b)
            .contacts_enabled(self.touching);
        if self.distance {
            joint = joint.coupled_axes(JointAxesMask::LIN_AXES);
        }
        let mut joint = joint.build();
        if let Some([length, stiffness, damping]) = self.spring {
            let length = length_of(length)?;
            strength_of(stiffness)?;
            strength_of(damping)?;
            joint.set_motor_position(JointAxis::LinX, length, stiffness, damping);
            joint.set_motor_model(JointAxis::LinX, MotorModel::ForceBased);
        }
        if let Some(force) = self.strength {
            strength_of(force)?;
        }
        let way = self.free.or(self.distance.then_some(JointAxis::LinX));
        if let Some([low, high]) = self.limits {
            let way = way.ok_or(NOT_FREE)?;
            let fits = low <= high && low.abs() <= MAX_NUMBER && high.abs() <= MAX_NUMBER;
            let turns = way != JointAxis::LinX && low.abs().max(high.abs()) > PI;
            if !fits || turns || (self.distance && size_of(high, "limits").is_err()) {
                return Err(SimError::InvalidNumber { what: "limits" });
            }
            joint.set_limits(way, [low, high]);
        }
        self.drive(self.motor, &mut joint)?;
        Ok(joint)
    }

    fn drive(&self, motor: Motor, joint: &mut GenericJoint) -> Result<(), SimError> {
        let Some(way) = self.free else {
            return if motor == Motor::Off {
                Ok(())
            } else {
                Err(NOT_FREE)
            };
        };
        match motor {
            // A motor without stiffness and damping would hold the joint instead.
            Motor::Off => {
                joint.motor_axes.remove(way.into());
                joint
            }
            Motor::Speed { speed, strength } => {
                strength_of(strength)?;
                // Stiff enough to reach the speed in a step, if the strength allows it.
                joint.set_motor_velocity(way, number_of(speed)?, 1.0e4);
                joint.set_motor_max_force(way, strength)
            }
            Motor::Position {
                target,
                stiffness,
                damping,
            } => {
                strength_of(stiffness)?;
                strength_of(damping)?;
                joint.set_motor_max_force(way, f32::MAX);
                joint.set_motor(way, number_of(target)?, 0.0, stiffness, damping)
            }
        };
        Ok(())
    }
}

const NOT_FREE: SimError = SimError::WrongKind {
    needed: "held by a hinge or a slider",
};

fn number_of(number: f32) -> Result<f32, SimError> {
    let fits = number.abs() <= MAX_NUMBER;
    fits.then_some(number)
        .ok_or(SimError::InvalidNumber { what: "motor" })
}

fn length_of(number: f32) -> Result<f32, SimError> {
    let fits = (0.0..=MAX_NUMBER).contains(&number);
    fits.then_some(number)
        .ok_or(SimError::InvalidNumber { what: "length" })
}

/// Forces are larger numbers than places: a million kilograms weigh ten million newtons.
fn strength_of(number: f32) -> Result<f32, SimError> {
    let fits = (0.0..=1.0e12).contains(&number);
    fits.then_some(number)
        .ok_or(SimError::InvalidNumber { what: "strength" })
}

/// A joint as the world keeps it.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(super) struct Joined {
    handle: ImpulseJointHandle,
    joint: Joint,
}

impl<K: Clone + Ord> World<K> {
    /// Joins two bodies.
    pub fn join(&mut self, first: &K, second: &K, joint: Joint) -> Result<JointId, SimError> {
        let (a, _) = self.bodies.get(first).ok_or(SimError::UnknownId)?;
        let (b, _) = self.bodies.get(second).ok_or(SimError::UnknownId)?;
        if a == b {
            return Err(SimError::DuplicateId);
        }
        if self.joints.len() >= MAX_JOINTS {
            return Err(SimError::LimitExceeded {
                what: "joints",
                limit: MAX_JOINTS as u64,
            });
        }
        let place = |body| self.physics.bodies.get(body).map(|b| *b.position());
        let (at, to) = (place(*a), place(*b));
        let between = at.zip(to).ok_or(SimError::UnknownId)?;
        let mut data = joint.build(&between.0.inv_mul(&between.1))?;
        let id = self.next_joint;
        data.user_data = u128::from(id);
        let handle = self.physics.insert_impulse_joint(*a, *b, data);
        self.next_joint += 1;
        self.joints.insert(JointId(id), Joined { handle, joint });
        Ok(JointId(id))
    }

    /// Takes a joint away. Joints also go with their bodies.
    pub fn unjoin(&mut self, id: JointId) -> Result<(), SimError> {
        let joined = self.joints.remove(&id).ok_or(SimError::UnknownId)?;
        self.physics.remove_impulse_joint(joined.handle);
        Ok(())
    }

    /// Whether the joint is there and holds.
    pub fn holds(&self, id: JointId) -> bool {
        self.joints.contains_key(&id)
    }

    /// Drives a hinge or a slider in another way.
    pub fn set_motor(&mut self, id: JointId, motor: Motor) -> Result<(), SimError> {
        let joined = self.joints.get_mut(&id).ok_or(SimError::UnknownId)?;
        let joints = &mut self.physics.impulse_joints;
        // The present settings stay if the new ones are refused.
        let mut data = joints.get(joined.handle).ok_or(SimError::UnknownId)?.data;
        joined.joint.drive(motor, &mut data)?;
        joined.joint.motor = motor;
        joints
            .get_mut(joined.handle, true)
            .ok_or(SimError::UnknownId)?
            .data = data;
        Ok(())
    }

    /// The angle of a hinge, from half a turn back to half a turn forward, the way of a slider, or the
    /// distance that a rope or spring has now. Nothing for other joints.
    pub fn joint_position(&self, id: JointId) -> Option<f32> {
        let joined = self.joints.get(&id)?;
        let joint = self.physics.impulse_joints.get(joined.handle)?;
        let place = |body| self.physics.bodies.get(body).map(|b| *b.position());
        let (a, b) = (place(joint.body1())?, place(joint.body2())?);
        if let Some(hinge) = joint.data.as_revolute() {
            return Some(hinge.angle(&a.rotation, &b.rotation));
        }
        let (a, b) = (a * joint.data.local_frame1, b * joint.data.local_frame2);
        let between = a.inv_mul(&b).translation;
        match joined.joint.free {
            Some(_) => Some(between.x),
            None => joined.joint.distance.then(|| between.length()),
        }
    }

    /// How many newtons a joint had to hold in the last step.
    pub fn joint_force(&self, id: JointId) -> Option<f32> {
        let joined = self.joints.get(&id)?;
        let joint = self.physics.impulse_joints.get(joined.handle)?;
        let linear = joint.data.locked_axes.bits() & JointAxesMask::LIN_AXES.bits();
        let held = joint.impulses.as_ref().iter().enumerate();
        let held = held.filter(|(at, _)| linear & 1 << at != 0);
        let squares: f32 = held.map(|(_, impulse)| impulse * impulse).sum();
        // At the end of its way a limit holds, and on it a motor.
        let straight = joined.joint.distance || joined.joint.free == Some(JointAxis::LinX);
        let limit = joint.data.limits.first().map_or(0.0, |l| l.impulse);
        let motor = joint.data.motors.first().map_or(0.0, |m| m.impulse);
        let first = if straight { limit + motor } else { 0.0 };
        // The impulses are those of the last of several parts of a step.
        let settings = &self.physics.integration_parameters;
        let parts = settings.num_solver_iterations as f32;
        Some((squares + first * first).sqrt() * parts / settings.dt)
    }

    /// The joints that broke in the last step.
    pub fn broken(&self) -> &[JointId] {
        &self.broken
    }

    pub(super) fn break_joints(&mut self) {
        let too_much = |(id, joined): (&JointId, &Joined)| {
            let strength = joined.joint.strength?;
            (self.joint_force(*id)? > strength).then_some(*id)
        };
        self.broken = self.joints.iter().filter_map(too_much).collect();
        for at in 0..self.broken.len() {
            if let Some(id) = self.broken.get(at).copied() {
                // It was found just now.
                let _ = self.unjoin(id);
            }
        }
    }

    /// Forgets the joints of a body that goes.
    pub(super) fn forget_joints(&mut self, id: &K) {
        let Some((body, _)) = self.bodies.get(id) else {
            return;
        };
        for (_, _, _, joint) in self.physics.impulse_joints.attached_joints(*body) {
            let id = u64::try_from(joint.data.user_data).unwrap_or(u64::MAX);
            self.joints.remove(&JointId(id));
        }
    }
}

#[cfg(feature = "serde")]
impl JointId {
    /// The id that the next joint gets.
    pub(super) fn next(number: u64) -> JointId {
        JointId(number)
    }
}

#[cfg(feature = "serde")]
impl Joined {
    pub(super) fn is_in(&self, physics: &super::rapier::prelude::PhysicsWorld) -> bool {
        physics.impulse_joints.get(self.handle).is_some()
    }
}
