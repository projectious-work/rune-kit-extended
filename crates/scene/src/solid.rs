//! 3D scenes: objects with a mesh or a cloud of points, and the camera around them.
//!
//! x grows to the right, y grows up and z grows to the viewer, as in glTF. The unit is the host's.

mod camera;
mod flight;
mod history;
mod light;
mod material;
mod mesh;
mod motion;
mod pick;
mod rig;
mod shapes;
mod sprite;
mod tree;

use std::collections::HashMap;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use glam::{Affine3A, Quat, Vec3};
use rune_kit_extended::model::base::Id;

pub use camera::{Camera3, Direction, Lens, Ray};
pub use flight::{Chase, Flight};
pub(crate) use history::History;
pub use light::{Lamp, Lighting, MAX_LAMPS, MAX_SHADOW_FACES, Spot, Sun};
pub use material::Material;
pub use mesh::{MAX_TRIANGLES, MAX_VERTICES, Mesh, Points};
pub use motion::{Clip, Keys, MAX_KEYS, Player, Track, Way};
pub use pick::Hit3;
pub use rig::{Joint, MAX_JOINTS, MAX_POSED, MAX_RIG, Place3, Pose, Posture, Rig, Skin};
pub use sprite::{MAX_SPRITES, Sprite3, Sprites};
pub(crate) use tree::neighborhood;

use crate::error::{SceneError, check};
use crate::flat::MAX_OBJECTS;
use crate::land::{Landscape, Weather};
use crate::tone::Tone;

static REVISION: AtomicU64 = AtomicU64::new(1);

/// How many joints the postures of a scene have together with one more object.
fn with_posture(posed: usize, object: &Object3) -> Result<usize, SceneError> {
    let own = object.posture.as_ref().map_or(0, |own| own.joints.len());
    if posed + own > MAX_POSED {
        let (what, limit) = ("joints of figures", MAX_POSED);
        return Err(SceneError::TooMany { what, limit });
    }
    Ok(posed + own)
}

/// A number that no scene, mesh or picture had before.
pub(crate) fn next_revision() -> u64 {
    REVISION.fetch_add(1, Ordering::Relaxed)
}

/// The box around another one that `place` moves.
pub(crate) fn moved_box(place: &Affine3A, [low, high]: [[f32; 3]; 2]) -> [[f32; 3]; 2] {
    let (low, high) = (Vec3::from(low), Vec3::from(high));
    let middle = place.transform_point3((low + high) / 2.0);
    let half = (high - low) / 2.0;
    let axes = place.matrix3;
    let reach = Vec3::from(axes.x_axis).abs() * half.x
        + Vec3::from(axes.y_axis).abs() * half.y
        + Vec3::from(axes.z_axis).abs() * half.z;
    [(middle - reach).to_array(), (middle + reach).to_array()]
}

/// The box around two boxes.
pub(crate) fn around(a: [[f32; 3]; 2], b: [[f32; 3]; 2]) -> [[f32; 3]; 2] {
    [
        Vec3::from(a[0]).min(Vec3::from(b[0])).to_array(),
        Vec3::from(a[1]).max(Vec3::from(b[1])).to_array(),
    ]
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

impl Shape {
    /// Tells shapes apart without a look at their corners.
    fn number(&self) -> u64 {
        match self {
            Shape::Mesh(mesh) => mesh.number(),
            Shape::Points(points) => points.number(),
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
    /// What its surface is like, or nothing for a plain one. Clouds of points have none.
    pub material: Option<Arc<Material>>,
    /// What moves a mesh with a skin. Without it the mesh stands as it was made.
    pub posture: Option<Arc<Posture>>,
    /// From 0 (not there) to 1 (solid).
    pub opacity: f32,
    /// Whether people can choose it. The others are scenery and not in the list.
    pub choosable: bool,
    /// Whether people can move it.
    pub movable: bool,
    /// Whether its name stands in the scene.
    pub labelled: bool,
}

fn check_pose(at: [f32; 3], turn: [f32; 4]) -> Result<(), SceneError> {
    check(&at, "an object")?;
    check(&turn, "an object")?;
    if Quat::from_array(turn).length_squared() < 1e-6 {
        let reason = "a turn needs a length above zero";
        return Err(SceneError::BadShape { reason });
    }
    Ok(())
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
            material: None,
            posture: None,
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

    /// What its surface is like. The color of the object is multiplied by that of the material, so
    /// [`Object3::white`] shows a picture as it is.
    pub fn material(mut self, material: impl Into<Arc<Material>>) -> Object3 {
        self.material = Some(material.into());
        self
    }

    /// Makes it white, so that it shows the colors of its mesh and its material as they are.
    pub fn white(self) -> Object3 {
        self.tone(Tone::Fixed([1.0; 3]))
    }

    /// Moves a mesh with a skin.
    pub fn posture(mut self, posture: Arc<Posture>) -> Object3 {
        self.posture = Some(posture);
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
        check(&self.scale, "an object")?;
        check(&[self.opacity], "an object")?;
        if let Some(material) = &self.material {
            material.check()?;
        }
        if let (Some(posture), Shape::Mesh(mesh)) = (&self.posture, &self.shape)
            && (!mesh.has_skin() || posture.joints.len() < mesh.joint_count())
        {
            let reason = "a posture does not fit to the skin of its mesh";
            return Err(SceneError::BadShape { reason });
        }
        check_pose(self.at, self.turn)
    }

    /// Whether a view draws it in the same way as `other`: the same shape and surface, and both
    /// not at all, through each other or solid.
    fn draws_like(&self, other: &Object3) -> bool {
        let kind = |object: &Object3| {
            let material = object.material.as_ref().map(|own| own.number());
            let shows = (object.opacity > 0.0, object.opacity < 1.0);
            let posed = object.posture.is_some();
            let mirrored = object.is_mirrored();
            (object.shape.number(), material, posed, mirrored, shows)
        };
        kind(self) == kind(other)
    }

    /// Whether it shows its mesh as a mirror does, so that the corners of a front run with the clock.
    pub(crate) fn is_mirrored(&self) -> bool {
        let own = self.scale.iter().filter(|scale| **scale < 0.0).count() % 2 == 1;
        own != self.posture.as_ref().is_some_and(|own| own.is_mirrored())
    }

    /// From its own coordinates to those of the scene.
    pub(crate) fn placement(&self) -> Affine3A {
        Affine3A::from_scale_rotation_translation(
            Vec3::from(self.scale),
            Quat::from_array(self.turn).normalize(),
            Vec3::from(self.at),
        )
    }

    /// The smallest box around it in its own coordinates, in its posture.
    pub(crate) fn own_bounds(&self) -> [[f32; 3]; 2] {
        let posed = match (&self.shape, &self.posture) {
            (Shape::Mesh(mesh), Some(posture)) => posture.bounds(mesh),
            _ => None,
        };
        posed.unwrap_or_else(|| self.shape.bounds())
    }

    /// A box around it in the scene.
    pub fn bounds(&self) -> [[f32; 3]; 2] {
        moved_box(&self.placement(), self.own_bounds())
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

/// Where an object is and how it is turned, for [`Scene3::set_poses`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose3 {
    /// Where the origin of its shape is.
    pub at: [f32; 3],
    /// Its turn as a quaternion x, y, z, w.
    pub turn: [f32; 4],
}

/// What a scene works out once after a change, when somebody asks for it.
#[derive(Clone, Debug, Default)]
struct Known {
    bounds: OnceLock<Option<[[f32; 3]; 2]>>,
    labelled: OnceLock<Vec<u32>>,
}

/// The objects of a 3D scene. A change goes through a method, so that a view knows about it.
#[derive(Clone, Debug)]
pub struct Scene3 {
    objects: Vec<Object3>,
    places: HashMap<Id, usize>,
    lines: Vec<Line3>,
    notes: Vec<Note3>,
    grid: Option<f32>,
    lighting: Option<Arc<Lighting>>,
    landscape: Option<(Arc<Landscape>, Weather)>,
    sprites: Vec<Sprites>,
    /// The joints of all postures together.
    posed: usize,
    revision: u64,
    history: History,
    known: Known,
}

impl Default for Scene3 {
    fn default() -> Scene3 {
        let revision = next_revision();
        Scene3 {
            objects: Vec::new(),
            places: HashMap::new(),
            lines: Vec::new(),
            notes: Vec::new(),
            grid: None,
            lighting: None,
            landscape: None,
            sprites: Vec::new(),
            posed: 0,
            revision,
            history: History::new(revision),
            known: Known::default(),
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
        self.touch(0..0);
        Ok(self)
    }

    /// Gives the scene a new revision, in which only these objects changed, and only so that they
    /// are still drawn in the same way.
    fn touch(&mut self, objects: Range<usize>) {
        self.revision = next_revision();
        let objects = objects.start as u32..objects.end as u32;
        self.history.note(self.revision, objects);
        self.known.bounds = OnceLock::new();
    }

    /// Lights the scene instead of drawing it with even light; nothing takes that back. On an
    /// error the scene stays as it was.
    pub fn set_lighting(&mut self, lighting: Option<Lighting>) -> Result<(), SceneError> {
        if let Some(lighting) = &lighting {
            lighting.check()?;
        }
        self.lighting = lighting.map(Arc::new);
        self.touch(0..0);
        Ok(())
    }

    /// Lights the scene, as [`Scene3::set_lighting`].
    pub fn lit(mut self, lighting: Lighting) -> Result<Scene3, SceneError> {
        self.set_lighting(Some(lighting))?;
        Ok(self)
    }

    /// How the scene is lit, if it is.
    pub fn lighting(&self) -> Option<&Lighting> {
        self.lighting.as_deref()
    }

    /// Puts the scene into a landscape with this weather, or takes it out of it. Call it for every
    /// frame in which wind, water or clouds move. It shows only through [`Lens::Perspective`]. On
    /// an error the scene stays as it was.
    pub fn set_landscape(
        &mut self,
        landscape: Option<(Arc<Landscape>, Weather)>,
    ) -> Result<(), SceneError> {
        if let Some((_, weather)) = &landscape {
            weather.check()?;
        }
        self.landscape = landscape;
        self.touch(0..0);
        Ok(())
    }

    /// The landscape around the objects and its weather.
    pub fn landscape(&self) -> Option<(&Arc<Landscape>, &Weather)> {
        self.landscape
            .as_ref()
            .map(|(land, weather)| (land, weather))
    }

    /// Replaces all sprites. People cannot choose them. On an error the scene stays as it was.
    pub fn set_sprites(&mut self, sprites: Vec<Sprites>) -> Result<(), SceneError> {
        if sprites.iter().map(|own| own.all.len()).sum::<usize>() > MAX_SPRITES {
            let (what, limit) = ("sprites", MAX_SPRITES);
            return Err(SceneError::TooMany { what, limit });
        }
        self.sprites = sprites;
        self.touch(0..0);
        Ok(())
    }

    /// The sprites.
    pub fn sprites(&self) -> &[Sprites] {
        &self.sprites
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
        self.touch(0..0);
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
        let mut posed = 0;
        for object in &objects {
            object.check()?;
            posed = with_posture(posed, object)?;
        }
        self.known.labelled = OnceLock::new();
        let old = &self.objects;
        let same_ids =
            old.len() == objects.len() && old.iter().zip(&objects).all(|(a, b)| a.id == b.id);
        if same_ids {
            // The same objects moved on: a view changes what it has instead of starting afresh.
            let alike = old.iter().zip(&objects).all(|(a, b)| a.draws_like(b));
            self.objects = objects;
            self.posed = posed;
            self.touch(0..self.objects.len());
            if !alike {
                self.history.restart(self.revision);
            }
            return Ok(());
        }
        let mut places = HashMap::with_capacity(objects.len());
        for (at, object) in objects.iter().enumerate() {
            if places.insert(object.id.clone(), at).is_some() {
                return Err(SceneError::DuplicateId(object.id.clone()));
            }
        }
        self.objects = objects;
        self.places = places;
        self.posed = posed;
        self.touch(0..0);
        self.history.restart(self.revision);
        Ok(())
    }

    /// Moves and turns many objects at once, which is much faster than [`Scene3::change`] for each
    /// of them: the first of `poses` is for the object at `first` in [`Scene3::objects`], the next
    /// for the one after it. On an error the scene stays as it was.
    pub fn set_poses(&mut self, first: usize, poses: &[Pose3]) -> Result<(), SceneError> {
        let end = first.checked_add(poses.len());
        let objects = end.and_then(|end| self.objects.get_mut(first..end));
        let Some(objects) = objects else {
            let reason = "there are more poses than objects";
            return Err(SceneError::BadShape { reason });
        };
        for pose in poses {
            check_pose(pose.at, pose.turn)?;
        }
        for (object, pose) in objects.iter_mut().zip(poses) {
            (object.at, object.turn) = (pose.at, pose.turn);
        }
        if !poses.is_empty() {
            self.touch(first..first + poses.len());
        }
        Ok(())
    }

    /// Changes one object. On an error it stays as it was. The id cannot change.
    pub fn change(&mut self, id: &Id, with: impl FnOnce(&mut Object3)) -> Result<(), SceneError> {
        let unknown = || SceneError::UnknownObject(id.clone());
        let at = self.places.get(id).copied().ok_or_else(unknown)?;
        let object = self.objects.get_mut(at).ok_or_else(unknown)?;
        let mut changed = object.clone();
        with(&mut changed);
        changed.id = object.id.clone();
        changed.check()?;
        let others = self.posed - object.posture.as_ref().map_or(0, |own| own.joints.len());
        self.posed = with_posture(others, &changed)?;
        let alike = object.draws_like(&changed);
        if object.labelled != changed.labelled {
            self.known.labelled = OnceLock::new();
        }
        *object = changed;
        self.touch(at..at + 1);
        if !alike {
            self.history.restart(self.revision);
        }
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
        *self.known.bounds.get_or_init(|| self.box_around())
    }

    fn box_around(&self) -> Option<[[f32; 3]; 2]> {
        self.objects.iter().map(Object3::bounds).reduce(around)
    }

    /// The objects with a name in the scene.
    pub(crate) fn labelled(&self) -> impl Iterator<Item = &Object3> {
        let labelled = self.known.labelled.get_or_init(|| {
            let objects = (0_u32..).zip(&self.objects);
            objects
                .filter(|(_, o)| o.labelled)
                .map(|(at, _)| at)
                .collect()
        });
        labelled
            .iter()
            .filter_map(|at| self.objects.get(*at as usize))
    }

    /// The objects that changed since a revision, if only their places, colors or opacity did.
    pub(crate) fn changed(&self, since: u64) -> Option<impl Iterator<Item = Range<u32>> + '_> {
        self.history.since(since)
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
