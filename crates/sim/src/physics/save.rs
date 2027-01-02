//! Keeping a world as bytes, and going on with it later or on another computer (feature `serde`).

use std::collections::BTreeMap;
use std::hash::Hash;

use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::joint::{Joined, JointId};
use super::rapier::prelude::{ColliderHandle, PhysicsWorld, RigidBodyHandle};
use super::shape::Forms;
use super::vehicle::Vehicles;
use super::world::World;
use crate::SimError;
use crate::physics::{MAX_BODIES, MAX_FORMS, MAX_JOINTS, MAX_WHEELS};

/// The version of the stored form. It changes with the version of Rapier, whose state is inside.
const VERSION: u32 = 1;

type Handles = (RigidBodyHandle, ColliderHandle);

/// A world as it is stored. Lists instead of maps, because not every format takes each kind of key.
#[derive(Serialize, Deserialize)]
#[serde(rename = "World")]
struct Saved<P, F, K, V> {
    version: u32,
    bodies: Vec<(K, Handles)>,
    gone: Vec<(K, ColliderHandle)>,
    joints: Vec<(JointId, Joined)>,
    next_joint: u64,
    broken: Vec<JointId>,
    forms: F,
    vehicles: V,
    physics: P,
}

/// The stored form goes on like the original, to the bit.
impl<K: Clone + Ord + Serialize> Serialize for World<K> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let gone = self.gone.iter();
        let gone = gone.filter_map(|at| Some((self.names.get(at)?.clone(), *at)));
        Saved {
            version: VERSION,
            bodies: self.bodies.iter().map(|(k, h)| (k.clone(), *h)).collect(),
            gone: gone.collect(),
            joints: self.joints.iter().map(|(id, j)| (*id, *j)).collect(),
            next_joint: self.next_joint,
            broken: self.broken.clone(),
            forms: &self.forms,
            vehicles: &self.vehicles,
            physics: &self.physics,
        }
        .serialize(serializer)
    }
}

/// Reads only what this version of the crate wrote. The state of the solver is inside, and not every
/// contradiction in it can be found, so read worlds only from who may stop the program: an own file or
/// the own server, not another player. The count of its parts is limited, but only after reading, so limit
/// the size of what you read. Who gets a world from strangers repeats a recording instead.
impl<'de, K: Clone + Ord + Hash + Deserialize<'de>> Deserialize<'de> for World<K> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let saved = Saved::<PhysicsWorld, Forms, K, Vehicles<K>>::deserialize(deserializer)?;
        if saved.version != VERSION {
            let found = saved.version;
            return Err(D::Error::custom(SimError::UnsupportedVersion { found }));
        }
        check(&saved).map_err(D::Error::custom)?;
        let all = saved.bodies.iter().map(|(id, (_, at))| (*at, id.clone()));
        let gone = saved.gone.iter().map(|(id, at)| (*at, id.clone()));
        Ok(World {
            names: all.chain(gone).collect(),
            bodies: saved.bodies.into_iter().collect(),
            gone: saved.gone.into_iter().map(|(_, at)| at).collect(),
            joints: saved.joints.into_iter().collect(),
            next_joint: saved.next_joint,
            broken: saved.broken,
            forms: saved.forms,
            vehicles: saved.vehicles,
            physics: saved.physics,
        })
    }
}

/// Whether the lists fit to the bodies and joints of the solver.
fn check<K: Ord>(saved: &Saved<PhysicsWorld, Forms, K, Vehicles<K>>) -> Result<(), SimError> {
    let physics = &saved.physics;
    let all = (physics.bodies.len(), physics.colliders.len());
    let bodies: BTreeMap<&K, &Handles> = saved.bodies.iter().map(|(k, h)| (k, h)).collect();
    for (what, count, limit) in [
        ("bodies", saved.bodies.len(), MAX_BODIES),
        ("joints", saved.joints.len(), MAX_JOINTS),
        ("forms", saved.forms.len(), MAX_FORMS),
        ("wheels", saved.vehicles.most_wheels(), MAX_WHEELS),
    ] {
        if count > limit {
            let limit = limit as u64;
            return Err(SimError::LimitExceeded { what, limit });
        }
    }
    let fits = all == (bodies.len(), bodies.len())
        && saved.bodies.len() == bodies.len()
        && physics.impulse_joints.len() == saved.joints.len()
        && bodies.values().all(|(body, collider)| {
            let body = physics.bodies.get(*body);
            body.is_some_and(|body| body.colliders() == [*collider])
                && physics.colliders.get(*collider).is_some()
        })
        && saved
            .joints
            .iter()
            .all(|(id, joined)| *id < JointId::next(saved.next_joint) && joined.is_in(physics))
        && saved
            .vehicles
            .fit(|id| bodies.get(id).map(|(body, _)| *body));
    fits.then_some(()).ok_or(SimError::InvalidRecording {
        reason: "the parts of the world do not fit together",
    })
}
