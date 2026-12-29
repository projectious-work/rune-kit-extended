//! 3D scenes: objects with a mesh or a cloud of points, and the camera around them.
//!
//! x grows to the right, y grows up and z grows to the viewer, as in glTF. The unit is the host's.

mod camera;
mod mesh;
mod pick;
mod shapes;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use glam::{Affine3A, Quat, Vec3};
use rune_kit_extended::model::base::Id;

pub use camera::{Camera3, Direction, Lens, Ray};
pub use mesh::{MAX_TRIANGLES, MAX_VERTICES, Mesh, Points};
pub use pick::Hit3;

use crate::error::{SceneError, check};
use crate::flat::MAX_OBJECTS;
use crate::tone::Tone;

static REVISION: AtomicU64 = AtomicU64::new(1);

/// A number that no scene, mesh or picture had before.
pub(crate) fn next_revision() -> u64 {
    REVISION.fetch_add(1, Ordering::Relaxed)
}

/// What an object is made of.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// Triangles.
    Mesh(Arc<Mesh>),
    /// Small balls at many places.
    Points(Arc<Points>),
}

impl Shape {
    /// The smallest box around it: its lowest and its highest corner.
    pub fn bounds(&self) -> [[f32; 3]; 2] {
        match self {
            Shape::Mesh(mesh) => mesh.bounds(),
            Shape::Points(points) => points.bounds(),
        }
    }
}

impl From<Mesh> for Shape {
    fn from(mesh: Mesh) -> Shape {
        Shape::Mesh(Arc::new(mesh))
    }
}

impl From<Arc<Mesh>> for Shape {
    fn from(mesh: Arc<Mesh>) -> Shape {
        Shape::Mesh(mesh)
    }
}

impl From<Points> for Shape {
    fn from(points: Points) -> Shape {
        Shape::Points(Arc::new(points))
    }
}

/// One object of a [`Scene3`].
#[derive(Clone, Debug, PartialEq)]
pub struct Object3 {
    /// Its id, the same as in linked views.
    pub id: Id,
    /// Its name, for people.
    pub name: String,
    /// Its state in words, such as "running", or nothing.
    pub state: String,
    /// What it is made of.
    pub shape: Shape,
    /// Where the origin of its shape is.
    pub at: [f32; 3],
    /// Its turn as a quaternion x, y, z, w.
    pub turn: [f32; 4],
    /// How much larger it is along its own axes.
    pub scale: [f32; 3],
    /// What its color means.
    pub tone: Tone,
    /// From 0 (not there) to 1 (solid).
    pub opacity: f32,
    /// Whether people can choose it. The others are scenery and not in the list.
    pub choosable: bool,
    /// Whether people can move it.
    pub movable: bool,
    /// Whether its name stands in the scene.
    pub labelled: bool,
}

impl Object3 {
    /// An object at the origin that people can choose.
    pub fn new(id: Id, name: impl Into<String>, shape: impl Into<Shape>) -> Object3 {
        Object3 {
            id,
            name: name.into(),
            state: String::new(),
            shape: shape.into(),
            at: [0.0; 3],
            turn: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
            tone: Tone::Neutral,
            opacity: 1.0,
            choosable: true,
            movable: false,
            labelled: false,
        }
    }

    /// Where the origin of its shape is.
    pub fn at(mut self, at: [f32; 3]) -> Object3 {
        self.at = at;
        self
    }

    /// Its turn as a quaternion x, y, z, w, such as the physics gives it.
    pub fn turn(mut self, turn: [f32; 4]) -> Object3 {
        self.turn = turn;
        self
    }

    /// Turns it about an axis by an angle in radians.
    pub fn turn_about(mut self, axis: [f32; 3], angle: f32) -> Object3 {
        let axis = Vec3::from(axis).normalize_or_zero();
        if axis != Vec3::ZERO {
            self.turn = Quat::from_axis_angle(axis, angle).to_array();
        }
        self
    }

    /// How much larger it is along its own axes.
    pub fn scale(mut self, scale: [f32; 3]) -> Object3 {
        self.scale = scale;
        self
    }

    /// What its color means.
    pub fn tone(mut self, tone: Tone) -> Object3 {
        self.tone = tone;
        self
    }

    /// Its state in words.
    pub fn state(mut self, state: impl Into<String>) -> Object3 {
        self.state = state.into();
        self
    }

    /// From 0 (not there) to 1 (solid).
    pub fn opacity(mut self, opacity: f32) -> Object3 {
        self.opacity = opacity;
        self
    }

    /// Makes it scenery, which nobody can choose.
    pub fn scenery(mut self) -> Object3 {
        self.choosable = false;
        self
    }

    /// Lets people move it.
    pub fn movable(mut self) -> Object3 {
        self.movable = true;
        self
    }

    /// Shows its name in the scene.
    pub fn labelled(mut self) -> Object3 {
        self.labelled = true;
        self
    }

    fn check(&self) -> Result<(), SceneError> {
        check(&self.at, "an object")?;
        check(&self.turn, "an object")?;
        check(&self.scale, "an object")?;
        check(&[self.opacity], "an object")?;
        if Quat::from_array(self.turn).length_squared() < 1e-6 {
            let reason = "a turn needs a length above zero";
            return Err(SceneError::BadShape { reason });
        }
        Ok(())
    }

    /// From its own coordinates to those of the scene.
    pub(crate) fn placement(&self) -> Affine3A {
        Affine3A::from_scale_rotation_translation(
            Vec3::from(self.scale),
            Quat::from_array(self.turn).normalize(),
            Vec3::from(self.at),
        )
    }

    /// The smallest box around it in the scene.
    pub fn bounds(&self) -> [[f32; 3]; 2] {
        let placement = self.placement();
        let [low, high] = self.shape.bounds().map(Vec3::from);
        let corners = (0..8_u8).map(|i| {
            let pick = |bit: u8, low: f32, high: f32| if i & bit == 0 { low } else { high };
            placement.transform_point3(Vec3::new(
                pick(1, low.x, high.x),
                pick(2, low.y, high.y),
                pick(4, low.z, high.z),
            ))
        });
        let (low, high) = corners.fold(
            (Vec3::INFINITY, Vec3::NEG_INFINITY),
            |(low, high), corner| (low.min(corner), high.max(corner)),
        );
        [low.to_array(), high.to_array()]
    }
}

/// A straight line in a scene, such as an axis. Nobody can choose it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line3 {
    /// Where it starts.
    pub from: [f32; 3],
    /// Where it ends.
    pub to: [f32; 3],
    /// What its color means.
    pub tone: Tone,
    /// Its width in points of the view.
    pub width: f32,
}

/// A text at a place of a scene, such as a number at an axis.
#[derive(Clone, Debug, PartialEq)]
pub struct Note3 {
    /// The place.
    pub at: [f32; 3],
    /// The text.
    pub text: String,
}

/// The most lines and the most notes of one scene.
pub const MAX_LINES: usize = 10_000;

/// The objects of a 3D scene. A change goes through a method, so that a view knows about it.
#[derive(Clone, Debug)]
pub struct Scene3 {
    objects: Vec<Object3>,
    places: BTreeMap<Id, usize>,
    lines: Vec<Line3>,
    notes: Vec<Note3>,
    grid: Option<f32>,
    revision: u64,
}

impl Default for Scene3 {
    fn default() -> Scene3 {
        Scene3 {
            objects: Vec::new(),
            places: BTreeMap::new(),
            lines: Vec::new(),
            notes: Vec::new(),
            grid: None,
            revision: next_revision(),
        }
    }
}

impl Scene3 {
    /// A scene with these objects.
    pub fn new(objects: Vec<Object3>) -> Result<Scene3, SceneError> {
        let mut scene = Scene3::default();
        scene.set(objects)?;
        Ok(scene)
    }

    /// Shows a grid on the floor (y is 0) with this distance between its lines.
    pub fn grid(mut self, distance: f32) -> Result<Scene3, SceneError> {
        check(&[distance], "the grid")?;
        self.grid = (distance > 0.0).then_some(distance);
        self.revision = next_revision();
        Ok(self)
    }

    /// Replaces the lines and the notes. On an error the scene stays as it was.
    pub fn set_lines(&mut self, lines: Vec<Line3>, notes: Vec<Note3>) -> Result<(), SceneError> {
        if lines.len().max(notes.len()) > MAX_LINES {
            let (what, limit) = ("lines or notes", MAX_LINES);
            return Err(SceneError::TooMany { what, limit });
        }
        for line in &lines {
            let ends = [line.from, line.to].concat();
            check(&ends, "a line")?;
            check(&[line.width], "a line")?;
        }
        for note in &notes {
            check(&note.at, "a note")?;
        }
        (self.lines, self.notes) = (lines, notes);
        self.revision = next_revision();
        Ok(())
    }

    /// The lines.
    pub fn lines(&self) -> &[Line3] {
        &self.lines
    }

    /// The notes.
    pub fn notes(&self) -> &[Note3] {
        &self.notes
    }

    /// Replaces all objects. On an error the scene stays as it was.
    pub fn set(&mut self, objects: Vec<Object3>) -> Result<(), SceneError> {
        if objects.len() > MAX_OBJECTS {
            let (what, limit) = ("objects", MAX_OBJECTS);
            return Err(SceneError::TooMany { what, limit });
        }
        let mut places = BTreeMap::new();
        for (at, object) in objects.iter().enumerate() {
            object.check()?;
            if places.insert(object.id.clone(), at).is_some() {
                return Err(SceneError::DuplicateId(object.id.clone()));
            }
        }
        self.objects = objects;
        self.places = places;
        self.revision = next_revision();
        Ok(())
    }

    /// Changes one object. On an error it stays as it was. The id cannot change.
    pub fn change(&mut self, id: &Id, with: impl FnOnce(&mut Object3)) -> Result<(), SceneError> {
        let unknown = || SceneError::UnknownObject(id.clone());
        let object = self.places.get(id).and_then(|at| self.objects.get_mut(*at));
        let object = object.ok_or_else(unknown)?;
        let mut changed = object.clone();
        with(&mut changed);
        changed.id = object.id.clone();
        changed.check()?;
        *object = changed;
        self.revision = next_revision();
        Ok(())
    }

    /// The objects in the order in which they were given.
    pub fn objects(&self) -> &[Object3] {
        &self.objects
    }

    /// The object with this id.
    pub fn get(&self, id: &Id) -> Option<&Object3> {
        self.places.get(id).and_then(|at| self.objects.get(*at))
    }

    /// The place of an object in [`Scene3::objects`].
    pub(crate) fn place_of(&self, id: &Id) -> Option<usize> {
        self.places.get(id).copied()
    }

    /// The distance between the lines of the grid.
    pub fn grid_distance(&self) -> Option<f32> {
        self.grid
    }

    /// The smallest box around all objects: its lowest and its highest corner.
    pub fn bounds(&self) -> Option<[[f32; 3]; 2]> {
        self.objects.iter().fold(None, |bounds, object| {
            let own = object.bounds();
            Some(bounds.map_or(own, |[low, high]: [[f32; 3]; 2]| {
                [
                    Vec3::from(low).min(Vec3::from(own[0])).to_array(),
                    Vec3::from(high).max(Vec3::from(own[1])).to_array(),
                ]
            }))
        })
    }

    /// A number that changes with every change of the scene and is never used twice.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The nearest object that people can choose on a ray, and where the ray meets it. What the
    /// section plane cuts away is not there.
    pub fn pick(&self, ray: Ray, section: Option<crate::tools::Section>) -> Option<Hit3<'_>> {
        self.objects
            .iter()
            .filter(|object| object.choosable && object.opacity > 0.0)
            .filter_map(|object| pick::hit(object, ray, section))
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
    }
}
