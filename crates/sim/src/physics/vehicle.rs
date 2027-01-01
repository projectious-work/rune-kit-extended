//! Vehicles: a body on wheels that are rays with springs. That is cheaper and calmer than wheels that roll
//! as bodies, and good enough for what drives on ground.

use std::collections::BTreeMap;

use super::Point;
use super::rapier::control::{DynamicRayCastVehicleController, WheelTuning};
use super::rapier::prelude::{
    PhysicsWorld, QueryFilter, RigidBodyActivation, RigidBodyHandle, Rotation, Vector,
};
use super::world::World;
use crate::physics::{MAX_NUMBER, MAX_WHEELS, size_of};
use crate::{Digest, SimError};

/// A wheel of a vehicle. Vehicles look along +z of their body, and +y is up.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Wheel {
    /// Where its spring begins, seen from the body.
    pub at: Point,
    /// Its radius.
    pub radius: f32,
    /// How far below `at` its middle hangs without load.
    pub travel: f32,
    /// How strongly the spring pushes, for each metre and kilogram of the body. With four wheels a body
    /// sinks by 2.45 divided by this number.
    pub stiffness: f32,
    /// How strongly the spring is braked. The square root of the stiffness is a good start.
    pub damping: f32,
    /// How well it holds on the ground: about 1 on ice, 10 on a road.
    pub grip: f32,
    /// Whether it turns with the steering.
    pub steers: bool,
    /// Whether the engine drives it.
    pub driven: bool,
}

impl Wheel {
    /// A wheel for a road that neither steers nor is driven.
    pub fn new(at: Point, radius: f32) -> Wheel {
        Wheel {
            at,
            radius,
            travel: 0.3,
            stiffness: 40.0,
            damping: 6.0,
            grip: 10.0,
            steers: false,
            driven: false,
        }
    }

    /// Turns it with the steering.
    pub fn steers(mut self) -> Wheel {
        self.steers = true;
        self
    }

    /// Drives it by the engine.
    pub fn driven(mut self) -> Wheel {
        self.driven = true;
        self
    }

    fn check(&self) -> Result<(), SimError> {
        super::vector(self.at, "place")?;
        for (number, what) in [
            (self.radius, "radius"),
            (self.travel, "travel"),
            (self.stiffness, "stiffness"),
            (self.damping, "damping"),
            (self.grip, "grip"),
        ] {
            size_of(number, what)?;
        }
        Ok(())
    }
}

/// What a driver does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Driving {
    /// The force of the engine in newtons, shared by the driven wheels; less than 0 backwards.
    pub engine: f32,
    /// The force of the brakes in newtons, shared by all wheels. Who brakes does not drive.
    pub brake: f32,
    /// The angle of the steered wheels in radians, more than 0 to the left.
    pub steering: f32,
}

/// Where a wheel is, for drawing it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelPlace {
    /// Its middle.
    pub at: Point,
    /// Its turn, with steering and rolling. Its axle is its x axis.
    pub turn: super::Turn,
    /// Whether it touches the ground.
    pub grounded: bool,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct Vehicle {
    wheels: Vec<Wheel>,
    driving: Driving,
    controller: DynamicRayCastVehicleController,
}

impl Vehicle {
    fn new(body: RigidBodyHandle, wheels: &[Wheel]) -> Vehicle {
        let mut controller = DynamicRayCastVehicleController::new(body);
        controller.index_up_axis = 1;
        controller.index_forward_axis = 2;
        for wheel in wheels {
            let tuning = WheelTuning {
                suspension_stiffness: wheel.stiffness,
                suspension_compression: wheel.damping,
                suspension_damping: wheel.damping,
                max_suspension_travel: wheel.travel,
                side_friction_stiffness: 1.0,
                friction_slip: wheel.grip,
                max_suspension_force: f32::MAX,
            };
            let at = Vector::from_array(wheel.at);
            let (down, axle) = (Vector::NEG_Y, Vector::NEG_X);
            controller.add_wheel(at, down, axle, wheel.travel, wheel.radius, &tuning);
        }
        Vehicle {
            wheels: wheels.to_vec(),
            driving: Driving::default(),
            controller,
        }
    }

    fn step(&mut self, body: RigidBodyHandle, physics: &mut PhysicsWorld) {
        let seconds = physics.integration_parameters.dt;
        let Driving {
            engine,
            brake,
            steering,
        } = self.driving;
        let driven = self.wheels.iter().filter(|w| w.driven).count().max(1) as f32;
        let all = self.wheels.len().max(1) as f32;
        for (wheel, now) in self.wheels.iter().zip(self.controller.wheels_mut()) {
            now.steering = if wheel.steers { steering } else { 0.0 };
            let drives = wheel.driven && brake == 0.0;
            now.engine_force = if drives { engine / driven } else { 0.0 };
            // The controller counts brakes as an impulse for each step.
            now.brake = brake * seconds / all;
        }
        let groups = physics.bodies.get(body).and_then(|body| {
            let collider = physics.colliders.get(*body.colliders().first()?)?;
            Some(collider.collision_groups())
        });
        let mut filter = QueryFilter::default()
            .exclude_rigid_body(body)
            .exclude_sensors();
        filter.groups = groups;
        let queries = physics.broad_phase.as_query_pipeline_mut(
            physics.narrow_phase.query_dispatcher(),
            &mut physics.bodies,
            &mut physics.colliders,
            filter,
        );
        self.controller.update_vehicle(seconds, queries);
    }
}

/// The vehicles of a world.
#[derive(Clone, Debug)]
pub(super) struct Vehicles<K>(BTreeMap<K, Vehicle>);

impl<K> Default for Vehicles<K> {
    fn default() -> Self {
        Vehicles(BTreeMap::new())
    }
}

impl<K: Ord> Vehicles<K> {
    pub fn forget(&mut self, id: &K) {
        self.0.remove(id);
    }

    pub fn step(&mut self, physics: &mut PhysicsWorld) {
        for vehicle in self.0.values_mut() {
            vehicle.step(vehicle.controller.chassis, physics);
        }
    }

    pub fn digest(&self, digest: &mut Digest) {
        for wheel in self.0.values().flat_map(|v| v.controller.wheels()) {
            digest.f64(f64::from(wheel.rotation));
            digest.f64(f64::from(wheel.raycast_info().suspension_length));
        }
    }
}

impl<K: Clone + Ord> World<K> {
    /// Puts a falling body on wheels. It then never comes to rest, and its wheels hold on everything that
    /// its own layers meet.
    pub fn add_wheels(&mut self, id: &K, wheels: &[Wheel]) -> Result<(), SimError> {
        if wheels.is_empty() || wheels.len() > MAX_WHEELS {
            return Err(SimError::LimitExceeded {
                what: "wheels",
                limit: MAX_WHEELS as u64,
            });
        }
        wheels.iter().try_for_each(Wheel::check)?;
        let (handle, _) = *self.bodies.get(id).ok_or(SimError::UnknownId)?;
        let body = self.body(id)?;
        if !body.is_dynamic() {
            return Err(SimError::WrongKind { needed: "dynamic" });
        }
        *body.activation_mut() = RigidBodyActivation::cannot_sleep();
        body.wake_up(true);
        self.vehicles
            .0
            .insert(id.clone(), Vehicle::new(handle, wheels));
        Ok(())
    }

    /// Drives a vehicle in this way until something else is said.
    pub fn drive(&mut self, id: &K, driving: Driving) -> Result<(), SimError> {
        let Driving {
            engine,
            brake,
            steering,
        } = driving;
        let fits = engine.abs() <= 1.0e12 && (0.0..=1.0e12).contains(&brake);
        if !fits || steering.is_nan() || steering.abs() > MAX_NUMBER {
            return Err(SimError::InvalidNumber { what: "driving" });
        }
        let vehicle = self.vehicles.0.get_mut(id).ok_or(SimError::UnknownId)?;
        vehicle.driving = driving;
        Ok(())
    }

    /// The speed of a vehicle in metres for each second; less than 0 backwards.
    pub fn vehicle_speed(&self, id: &K) -> Option<f32> {
        let vehicle = self.vehicles.0.get(id)?;
        let body = self.physics.bodies.get(vehicle.controller.chassis)?;
        Some(body.linvel().dot(*body.rotation() * Vector::Z))
    }

    /// Where the wheels of a vehicle are, in the order in which they were given.
    pub fn wheels(&self, id: &K) -> Option<Vec<WheelPlace>> {
        let vehicle = self.vehicles.0.get(id)?;
        let body = self.physics.bodies.get(vehicle.controller.chassis)?;
        let wheels = vehicle.controller.wheels().iter().map(|wheel| {
            // From the present place of the body: the wheels were last seen at the start of the step.
            let length = wheel.raycast_info().suspension_length;
            let hangs = wheel.chassis_connection_point_cs
                + wheel.direction_cs
                    * if length == 0.0 {
                        wheel.suspension_rest_length
                    } else {
                        length
                    };
            let steering = Rotation::from_rotation_y(wheel.steering);
            let rolling = Rotation::from_rotation_x(wheel.rotation % std::f32::consts::TAU);
            WheelPlace {
                at: (body.position() * hangs).to_array(),
                turn: (body.rotation() * steering * rolling)
                    .normalize()
                    .to_array(),
                grounded: wheel.raycast_info().is_in_contact,
            }
        });
        Some(wheels.collect())
    }
}

#[cfg(feature = "serde")]
impl<K: serde::Serialize> serde::Serialize for Vehicles<K> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.iter())
    }
}

#[cfg(feature = "serde")]
impl<'de, K: Ord + serde::Deserialize<'de>> serde::Deserialize<'de> for Vehicles<K> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let all = Vec::<(K, Vehicle)>::deserialize(deserializer)?;
        Ok(Vehicles(all.into_iter().collect()))
    }
}

#[cfg(feature = "serde")]
impl<K: Ord> Vehicles<K> {
    /// The wheels of the vehicle that has the most.
    pub fn most_wheels(&self) -> usize {
        let wheels = self.0.values().map(|vehicle| vehicle.wheels.len());
        wheels.max().unwrap_or(0)
    }

    /// Whether each vehicle belongs to a body of the world.
    pub fn fit(&self, body: impl Fn(&K) -> Option<RigidBodyHandle>) -> bool {
        self.0
            .iter()
            .all(|(id, vehicle)| body(id) == Some(vehicle.controller.chassis))
    }
}
