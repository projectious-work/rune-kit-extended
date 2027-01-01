//! Joints that move a mesh.

use std::sync::Arc;

use glam::{Affine3A, Mat4, Quat, Vec3, Vec4};

use super::{Mesh, next_revision};
use crate::error::{SceneError, check};

/// The most joints that one mesh follows.
pub const MAX_JOINTS: usize = 4096;
/// The most joints of one [`Rig`].
pub const MAX_RIG: usize = 65_536;
/// The most joints of all figures of one scene together.
pub const MAX_POSED: usize = 1_000_000;

/// Where a joint is, relative to its parent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place3 {
    /// The place of its origin.
    pub at: [f32; 3],
    /// Its turn as a quaternion x, y, z, w of any length; all zeros turn nothing.
    pub turn: [f32; 4],
    /// How much larger it is along its own axes.
    pub scale: [f32; 3],
}

/// A turn with the length 1. One without a length turns nothing.
fn unit(turn: [f32; 4]) -> Quat {
    Quat::from_vec4(Vec4::from(turn).normalize_or(Vec4::W))
}

impl Default for Place3 {
    fn default() -> Place3 {
        Place3 {
            at: [0.0; 3],
            turn: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
        }
    }
}

impl Place3 {
    /// At a place, without a turn.
    pub fn at(at: [f32; 3]) -> Place3 {
        Place3 {
            at,
            ..Place3::default()
        }
    }

    pub(crate) fn matrix(&self) -> Affine3A {
        Affine3A::from_scale_rotation_translation(
            Vec3::from(self.scale),
            unit(self.turn),
            Vec3::from(self.at),
        )
    }

    /// Between this place and another; `part` 0 is this one.
    pub fn mix(&self, other: &Place3, part: f32) -> Place3 {
        let between = |a: [f32; 3], b: [f32; 3]| Vec3::from(a).lerp(Vec3::from(b), part).to_array();
        let (from, to) = (unit(self.turn), unit(other.turn));
        Place3 {
            at: between(self.at, other.at),
            turn: from.slerp(to, part).to_array(),
            scale: between(self.scale, other.scale),
        }
    }

    pub(crate) fn check(&self) -> Result<(), SceneError> {
        check(&self.at, "a joint")?;
        check(&self.turn, "a joint")?;
        check(&self.scale, "a joint")?;
        if Quat::from_array(self.turn).length_squared() < 1e-6 {
            let reason = "a turn needs a length above zero";
            return Err(SceneError::BadShape { reason });
        }
        Ok(())
    }
}

/// One joint of a [`Rig`].
#[derive(Clone, Debug, PartialEq)]
pub struct Joint {
    /// Its name.
    pub name: String,
    /// The number of its parent, which stands before it, or nothing.
    pub parent: Option<usize>,
    /// Where it is while nothing moves it.
    pub rest: Place3,
}

/// Joints as a tree, each after its parent. It can also hold parts that only carry others.
#[derive(Clone, Debug, PartialEq)]
pub struct Rig {
    joints: Vec<Joint>,
}

impl Rig {
    /// A rig from its joints.
    pub fn new(joints: Vec<Joint>) -> Result<Rig, SceneError> {
        if joints.len() > MAX_RIG {
            let (what, limit) = ("joints", MAX_RIG);
            return Err(SceneError::TooMany { what, limit });
        }
        for (at, joint) in joints.iter().enumerate() {
            joint.rest.check()?;
            if joint.parent.is_some_and(|parent| parent >= at) {
                let reason = "a joint needs its parent before it";
                return Err(SceneError::BadShape { reason });
            }
        }
        Ok(Rig { joints })
    }

    /// The joints.
    pub fn joints(&self) -> &[Joint] {
        &self.joints
    }

    /// The number of the first joint with this name.
    pub fn find(&self, name: &str) -> Option<usize> {
        self.joints.iter().position(|joint| joint.name == name)
    }

    /// The pose while nothing moves it.
    pub fn rest(&self) -> Pose {
        Pose(self.joints.iter().map(|joint| joint.rest).collect())
    }

    /// For each joint, whether it is `joint` or hangs on it, such as the whole arm.
    pub fn branch(&self, joint: usize) -> Vec<bool> {
        let mut own = vec![false; self.joints.len()];
        for (at, next) in self.joints.iter().enumerate() {
            let above = next.parent.and_then(|parent| own.get(parent).copied());
            if let Some(own) = own.get_mut(at) {
                *own = at == joint || above == Some(true);
            }
        }
        own
    }

    pub(crate) fn matrices(&self, pose: &Pose) -> Vec<Affine3A> {
        let mut all: Vec<Affine3A> = Vec::with_capacity(self.joints.len());
        for (at, joint) in self.joints.iter().enumerate() {
            let own = pose.0.get(at).unwrap_or(&joint.rest).matrix();
            let above = joint.parent.and_then(|parent| all.get(parent));
            all.push(above.map_or(own, |above| *above * own));
        }
        all
    }

    /// Where the joints are in a pose, as the columns x axis, y axis, z axis and origin.
    pub fn places(&self, pose: &Pose) -> Vec<[[f32; 3]; 4]> {
        let columns = |place: Affine3A| place.to_cols_array_2d();
        self.matrices(pose).into_iter().map(columns).collect()
    }
}

/// Where every joint of a [`Rig`] is, relative to its parent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pose(pub Vec<Place3>);

impl Pose {
    /// Between this pose and another; `part` 0 is this one.
    pub fn mix(&self, other: &Pose, part: f32) -> Pose {
        let pairs = self.0.iter().zip(&other.0);
        Pose(pairs.map(|(own, other)| own.mix(other, part)).collect())
    }

    /// As [`Pose::mix`], but only for the joints that `which` names, such as [`Rig::branch`].
    pub fn mix_some(&self, other: &Pose, part: f32, which: &[bool]) -> Pose {
        let pairs = self.0.iter().zip(&other.0).enumerate();
        let mixed = pairs.map(|(at, (own, other))| match which.get(at) {
            Some(true) => own.mix(other, part),
            _ => *own,
        });
        Pose(mixed.collect())
    }
}

/// How a mesh hangs on joints of a [`Rig`].
#[derive(Clone, Debug, PartialEq)]
pub struct Skin {
    /// For each joint that the mesh names, its number in the rig.
    joints: Vec<usize>,
    /// From the mesh to each joint, as it was when the mesh was made.
    back: Vec<Affine3A>,
}

impl Skin {
    /// A skin whose mesh was made for a pose: `joints` are numbers of the rig in the order that the
    /// mesh uses.
    pub fn new(rig: &Rig, joints: Vec<usize>, made: &Pose) -> Result<Skin, SceneError> {
        let places = rig.matrices(made);
        let back: Option<Vec<Affine3A>> = joints
            .iter()
            .map(|joint| Some(places.get(*joint)?.inverse()))
            .collect();
        let Some(back) = back else {
            let reason = "a skin names a joint that is not there";
            return Err(SceneError::BadShape { reason });
        };
        Skin::from_parts(joints, back)
    }

    pub(crate) fn from_parts(joints: Vec<usize>, back: Vec<Affine3A>) -> Result<Skin, SceneError> {
        if joints.len() > MAX_JOINTS {
            let (what, limit) = ("joints", MAX_JOINTS);
            return Err(SceneError::TooMany { what, limit });
        }
        for back in &back {
            check(back.to_cols_array_2d().as_flattened(), "a skin")?;
        }
        Ok(Skin { joints, back })
    }

    /// What moves the mesh in a pose of `rig`.
    pub fn posture(&self, rig: &Rig, pose: &Pose) -> Result<Arc<Posture>, SceneError> {
        self.follow(&rig.matrices(pose), |place| *place)
    }

    /// What moves the mesh for joints that stand at these places, such as those of a tree of a
    /// simulation: the columns x axis, y axis, z axis and origin for each joint of the rig.
    pub fn posture_at(&self, places: &[[[f32; 3]; 4]]) -> Result<Arc<Posture>, SceneError> {
        self.follow(places, Affine3A::from_cols_array_2d)
    }

    /// How many joints it has.
    pub(crate) fn joint_count(&self) -> usize {
        self.joints.len()
    }

    pub(crate) fn follow<T>(
        &self,
        places: &[T],
        read: impl Fn(&T) -> Affine3A,
    ) -> Result<Arc<Posture>, SceneError> {
        let mut joints = Vec::with_capacity(self.joints.len());
        for (joint, back) in self.joints.iter().zip(&self.back) {
            let Some(place) = places.get(*joint) else {
                let reason = "a skin names a joint that is not there";
                return Err(SceneError::BadShape { reason });
            };
            let own = read(place) * *back;
            check(own.to_cols_array_2d().as_flattened(), "a posture")?;
            joints.push(own);
        }
        let turned = |joint: &&Affine3A| joint.matrix3.determinant() < 0.0;
        let mirrored = joints.iter().filter(turned).count() * 2 > joints.len();
        Ok(Arc::new(Posture {
            joints,
            mirrored,
            number: next_revision(),
        }))
    }
}

/// What moves a mesh with a skin. Give it to an [`super::Object3`]. If only a few of its joints
/// mirror the mesh, the parts on them show their inside.
#[derive(Clone, PartialEq)]
pub struct Posture {
    pub(crate) joints: Vec<Affine3A>,
    /// Whether most joints show the mesh as in a mirror.
    mirrored: bool,
    number: u64,
}

impl std::fmt::Debug for Posture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Posture({} joints)", self.joints.len())
    }
}

impl Posture {
    pub(crate) fn number(&self) -> u64 {
        self.number
    }

    pub(crate) fn is_mirrored(&self) -> bool {
        self.mirrored
    }

    /// The three rows of each joint, as the shaders read them.
    pub(crate) fn rows(&self) -> impl Iterator<Item = [[f32; 4]; 3]> + '_ {
        self.joints.iter().map(|joint| {
            let rows = Mat4::from(*joint).transpose().to_cols_array_2d();
            [rows[0], rows[1], rows[2]]
        })
    }

    /// The box around the corners of a mesh in this posture. Every corner lies between the places
    /// to which its joints bring it, so the boxes of the joints hold all of them.
    pub(crate) fn bounds(&self, mesh: &Mesh) -> Option<[[f32; 3]; 2]> {
        let boxes = &mesh.skin.as_ref()?.boxes;
        let all = self.joints.iter().zip(boxes);
        all.filter_map(|(joint, own)| own.map(|own| super::moved_box(joint, own)))
            .reduce(super::around)
    }

    /// The corners of a mesh where this posture brings them.
    pub(crate) fn positions(&self, mesh: &Mesh) -> Option<Vec<[f32; 3]>> {
        let skin = mesh.skin.as_ref()?;
        let corners = mesh.positions.iter().zip(&skin.joints).zip(&skin.weights);
        let moved = corners.map(|((position, joints), weights)| {
            let parts = joints.iter().zip(weights).filter_map(|(joint, weight)| {
                let joint = self.joints.get(usize::from(*joint))?;
                Some(joint.transform_point3(Vec3::from(*position)) * *weight)
            });
            parts.sum::<Vec3>().to_array()
        });
        Some(moved.collect())
    }
}
