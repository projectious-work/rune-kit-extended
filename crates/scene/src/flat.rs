//! 2D scenes: objects with a figure, a place and a turn, and the camera over them.
//!
//! x grows to the right and y grows down, as on the screen. The unit is the host's.

mod camera;
mod light;
pub(crate) mod pick;
mod polygon;
mod sparks;
mod tiles;

use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, OnceLock};

use rune_kit_extended::model::base::Id;

pub use camera::Camera2;
pub use light::{Light2, Lighting, MAX_LIGHTS};
pub use polygon::{MAX_CORNERS, Polygon};
pub use sparks::{MAX_SPARKS, Spark, Sparks};
pub use tiles::{MAX_TILES, Tiles};

use crate::error::{SceneError, check};
use crate::solid::{History, next_revision};
use crate::tone::Tone;

/// The most objects of one scene.
pub const MAX_OBJECTS: usize = 100_000;
/// The most points of one line.
pub const MAX_POINTS: usize = 10_000;
/// The longest side of a picture in pixels.
pub const MAX_PICTURE: u32 = 8192;

/// The pixels of a picture for [`Figure::Sprite`], such as a sheet with frames.
#[derive(Clone, PartialEq)]
pub struct Picture {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    number: u64,
}

impl std::fmt::Debug for Picture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Picture({} x {})", self.width, self.height)
    }
}

impl Picture {
    /// A picture from its pixels: red, green, blue and opacity as sRGB bytes, row by row from the
    /// top. The host decodes files.
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Result<Picture, SceneError> {
        if width == 0 || height == 0 || width > MAX_PICTURE || height > MAX_PICTURE {
            let reason = "a picture has 1 to 8192 pixels on each side";
            return Err(SceneError::BadShape { reason });
        }
        if pixels.len() != width as usize * height as usize * 4 {
            let reason = "a picture needs four bytes for each pixel";
            return Err(SceneError::BadShape { reason });
        }
        Ok(Picture {
            width,
            height,
            pixels,
            number: next_revision(),
        })
    }

    /// Its width and height in pixels.
    pub fn size(&self) -> [u32; 2] {
        [self.width, self.height]
    }

    pub(crate) fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub(crate) fn number(&self) -> u64 {
        self.number
    }

    /// Refuses a part, as left, top, width and height, that is empty or lies outside.
    fn holds(&self, [x, y, wide, high]: [u32; 4]) -> Result<(), SceneError> {
        let inside = |from: u32, size: u32, all: u32| {
            size > 0 && from.checked_add(size).is_some_and(|end| end <= all)
        };
        if inside(x, wide, self.width) && inside(y, high, self.height) {
            return Ok(());
        }
        let reason = "the part lies outside its picture";
        Err(SceneError::BadShape { reason })
    }

    /// The color at a pixel, not multiplied by its opacity.
    pub(crate) fn at(&self, x: u32, y: u32) -> [f32; 4] {
        let (x, y) = (x.min(self.width - 1), y.min(self.height - 1));
        let at = (y as usize * self.width as usize + x as usize) * 4;
        let part = |i: usize| f32::from(self.pixels.get(at + i).copied().unwrap_or(0)) / 255.0;
        [part(0), part(1), part(2), part(3)]
    }
}

/// What an object looks like, around its own middle.
#[derive(Clone, Debug, PartialEq)]
pub enum Figure {
    /// A disc.
    Circle {
        /// From the middle to the edge.
        radius: f32,
    },
    /// A rectangle.
    Box {
        /// Its width.
        width: f32,
        /// Its height.
        height: f32,
        /// The radius of its corners.
        corner: f32,
    },
    /// A filled polygon.
    Polygon(Arc<Polygon>),
    /// An open line through points.
    Line {
        /// The points in order.
        points: Vec<[f32; 2]>,
        /// How wide it is.
        width: f32,
    },
    /// A part of a picture, such as one frame of an animation. It keeps its hard pixels when it
    /// grows and does not take the color of the object.
    Sprite {
        /// The picture.
        picture: Arc<Picture>,
        /// The part in pixels: left, top, width and height.
        part: [u32; 4],
        /// The width in the scene.
        width: f32,
        /// The height in the scene.
        height: f32,
        /// Whether left and right change places, such as for a figure that walks the other way.
        mirrored: bool,
    },
    /// A map of tiles. Its left top corner, not its middle, is at the place of the object.
    Tiles(Arc<Tiles>),
    /// Many small things, such as particles. People cannot choose them.
    Sparks(Arc<Sparks>),
}

impl Figure {
    fn check(&self) -> Result<(), SceneError> {
        let positive = |numbers: &[f32]| {
            check(numbers, "a figure")?;
            if numbers.iter().all(|n| *n > 0.0) {
                return Ok(());
            }
            let reason = "a figure needs a size above zero";
            Err(SceneError::BadShape { reason })
        };
        match self {
            Figure::Circle { radius } => positive(&[*radius]),
            Figure::Box {
                width,
                height,
                corner,
            } => {
                check(&[*corner], "a figure")?;
                positive(&[*width, *height])
            }
            // They were checked when they were made.
            Figure::Polygon(_) | Figure::Tiles(_) | Figure::Sparks(_) => Ok(()),
            Figure::Line { points, width } => {
                positive(&[*width])?;
                check(points.as_flattened(), "a figure")?;
                if points.len() > MAX_POINTS {
                    let (what, limit) = ("points of a line", MAX_POINTS);
                    return Err(SceneError::TooMany { what, limit });
                }
                if points.len() < 2 {
                    let reason = "a line needs two points";
                    return Err(SceneError::BadShape { reason });
                }
                Ok(())
            }
            Figure::Sprite {
                picture,
                part,
                width,
                height,
                ..
            } => {
                positive(&[*width, *height])?;
                picture.holds(*part)
            }
        }
    }

    /// How far the figure reaches from its middle at most.
    pub(crate) fn reach(&self) -> f32 {
        let far = |points: &[[f32; 2]]| {
            points
                .iter()
                .map(|[x, y]| x.hypot(*y))
                .fold(0.0_f32, f32::max)
        };
        match self {
            Figure::Circle { radius } => *radius,
            Figure::Box { width, height, .. } | Figure::Sprite { width, height, .. } => {
                (width / 2.0).hypot(height / 2.0)
            }
            Figure::Polygon(polygon) => far(polygon.corners()),
            Figure::Line { points, width } => far(points) + width / 2.0,
            Figure::Tiles(tiles) => far(&[tiles.end()]),
            Figure::Sparks(sparks) => far(&corners(sparks.bounds)),
        }
    }
}

/// The corners of a box of left, top, right and bottom, in order around it.
pub(crate) fn corners([left, top, right, bottom]: [f32; 4]) -> [[f32; 2]; 4] {
    [[left, top], [right, top], [right, bottom], [left, bottom]]
}

/// One object of a [`Scene2`].
#[derive(Clone, Debug, PartialEq)]
pub struct Object2 {
    /// Its id, the same as in linked views.
    pub id: Id,
    /// Its name, for people.
    pub name: String,
    /// Its state in words, such as "running", or nothing.
    pub state: String,
    /// What it looks like.
    pub figure: Figure,
    /// Where its middle is.
    pub at: [f32; 2],
    /// Its turn in radians, clockwise.
    pub turn: f32,
    /// What its color means.
    pub tone: Tone,
    /// Objects of a higher layer lie above; within a layer the later one does.
    pub layer: i32,
    /// Whether people can choose it. The others are scenery and not in the list.
    pub choosable: bool,
    /// Whether people can move it.
    pub movable: bool,
    /// Whether its name stands in the scene.
    pub labelled: bool,
    /// Whether it shows its own color where the scene is dark.
    pub glows: bool,
    /// Whether it stops the light of lamps.
    pub casts: bool,
}

impl Object2 {
    /// An object at the origin that people can choose.
    pub fn new(id: Id, name: impl Into<String>, figure: Figure) -> Object2 {
        Object2 {
            id,
            name: name.into(),
            state: String::new(),
            figure,
            at: [0.0; 2],
            turn: 0.0,
            tone: Tone::Neutral,
            layer: 0,
            choosable: true,
            movable: false,
            labelled: false,
            glows: false,
            casts: false,
        }
    }

    /// Where its middle is.
    pub fn at(mut self, at: [f32; 2]) -> Object2 {
        self.at = at;
        self
    }

    /// Its turn in radians, clockwise.
    pub fn turn(mut self, turn: f32) -> Object2 {
        self.turn = turn;
        self
    }

    /// What its color means.
    pub fn tone(mut self, tone: Tone) -> Object2 {
        self.tone = tone;
        self
    }

    /// Its state in words.
    pub fn state(mut self, state: impl Into<String>) -> Object2 {
        self.state = state.into();
        self
    }

    /// The layer; higher ones lie above.
    pub fn layer(mut self, layer: i32) -> Object2 {
        self.layer = layer;
        self
    }

    /// Makes it scenery, which nobody can choose.
    pub fn scenery(mut self) -> Object2 {
        self.choosable = false;
        self
    }

    /// Lets people move it.
    pub fn movable(mut self) -> Object2 {
        self.movable = true;
        self
    }

    /// Shows its name in the scene.
    pub fn labelled(mut self) -> Object2 {
        self.labelled = true;
        self
    }

    /// Shows it in its own color where the scene is dark, such as a lamp or a sign.
    pub fn glowing(mut self) -> Object2 {
        self.glows = true;
        self
    }

    /// Lets it stop the light of lamps. It is lit itself, and its shadow begins behind it. A lamp
    /// within it shines out of it.
    pub fn casting(mut self) -> Object2 {
        self.casts = true;
        self
    }

    /// The box around it: left, top, right and bottom.
    pub fn bounds(&self) -> [f32; 4] {
        let ([x, y], (sin, cos)) = (self.at, self.turn.sin_cos());
        let around = |half: [f32; 2]| [x - half[0], y - half[1], x + half[0], y + half[1]];
        let of_points = |points: &[[f32; 2]], wide: f32| {
            let turned = points
                .iter()
                .map(|[px, py]| [px * cos - py * sin, px * sin + py * cos]);
            let first = [
                f32::INFINITY,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::NEG_INFINITY,
            ];
            let [left, top, right, bottom] = turned.fold(first, |b, [px, py]| {
                [b[0].min(px), b[1].min(py), b[2].max(px), b[3].max(py)]
            });
            [
                x + left - wide,
                y + top - wide,
                x + right + wide,
                y + bottom + wide,
            ]
        };
        match &self.figure {
            Figure::Circle { radius } => around([*radius; 2]),
            Figure::Box { width, height, .. } | Figure::Sprite { width, height, .. } => around([
                (width * cos.abs() + height * sin.abs()) / 2.0,
                (width * sin.abs() + height * cos.abs()) / 2.0,
            ]),
            Figure::Polygon(polygon) => of_points(polygon.corners(), 0.0),
            Figure::Line { points, width } => of_points(points, width / 2.0),
            Figure::Tiles(tiles) => {
                let [right, bottom] = tiles.end();
                of_points(&corners([0.0, 0.0, right, bottom]), 0.0)
            }
            Figure::Sparks(sparks) => of_points(&corners(sparks.bounds), 0.0),
        }
    }

    fn check(&self) -> Result<(), SceneError> {
        check(&[self.at[0], self.at[1], self.turn], "an object")?;
        self.figure.check()
    }
}

/// What a scene works out once after a change, when somebody asks for it.
#[derive(Clone, Debug, Default)]
struct Known {
    bounds: OnceLock<Option<[f32; 4]>>,
    labelled: OnceLock<Vec<u32>>,
}

/// A place and a turn for [`Scene2::set_poses`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose2 {
    /// Where the middle of the object is.
    pub at: [f32; 2],
    /// Its turn in radians, clockwise.
    pub turn: f32,
}

/// The objects of a 2D scene. A change goes through a method, so that a view knows about it.
#[derive(Clone, Debug)]
pub struct Scene2 {
    objects: Vec<Object2>,
    places: HashMap<Id, usize>,
    /// The places of the objects from below, and the rank of each object in there.
    order: Vec<u32>,
    ranks: Vec<u32>,
    grid: Option<f32>,
    lighting: Option<Lighting>,
    revision: u64,
    history: History,
    known: Known,
}

impl Default for Scene2 {
    fn default() -> Scene2 {
        let revision = next_revision();
        Scene2 {
            objects: Vec::new(),
            places: HashMap::new(),
            order: Vec::new(),
            ranks: Vec::new(),
            grid: None,
            lighting: None,
            revision,
            history: History::new(revision),
            known: Known::default(),
        }
    }
}

impl Scene2 {
    /// A scene with these objects.
    pub fn new(objects: Vec<Object2>) -> Result<Scene2, SceneError> {
        let mut scene = Scene2::default();
        scene.set(objects)?;
        Ok(scene)
    }

    /// Shows a grid with this distance between its lines.
    pub fn grid(mut self, distance: f32) -> Result<Scene2, SceneError> {
        check(&[distance], "the grid")?;
        self.grid = (distance > 0.0).then_some(distance);
        self.touch(0..0);
        Ok(self)
    }

    /// Lights the scene, or shows it again without light and shadow.
    pub fn set_lighting(&mut self, lighting: Option<Lighting>) {
        self.lighting = lighting;
        self.touch(0..0);
    }

    /// The light of the scene.
    pub fn lighting(&self) -> Option<&Lighting> {
        self.lighting.as_ref()
    }

    /// Replaces all objects. On an error the scene stays as it was.
    pub fn set(&mut self, objects: Vec<Object2>) -> Result<(), SceneError> {
        if objects.len() > MAX_OBJECTS {
            let (what, limit) = ("objects", MAX_OBJECTS);
            return Err(SceneError::TooMany { what, limit });
        }
        for object in &objects {
            object.check()?;
        }
        self.known.labelled = OnceLock::new();
        let old = &self.objects;
        let same = |(a, b): (&Object2, &Object2)| a.id == b.id && a.layer == b.layer;
        if old.len() == objects.len() && old.iter().zip(&objects).all(same) {
            // The same objects moved on: a view changes what it has instead of starting afresh.
            self.objects = objects;
            self.touch(0..self.objects.len());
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
        self.sort();
        Ok(())
    }

    fn sort(&mut self) {
        let count = self.objects.len() as u32;
        self.order = (0..count).collect();
        let layer = |at: &u32| self.objects.get(*at as usize).map_or(0, |o| o.layer);
        self.order.sort_by_key(layer);
        self.ranks = vec![0; self.objects.len()];
        for (rank, at) in (0..).zip(&self.order) {
            if let Some(own) = self.ranks.get_mut(*at as usize) {
                *own = rank;
            }
        }
        self.touch(0..0);
        self.history.restart(self.revision);
    }

    /// Notes that these objects changed, but not their order.
    fn touch(&mut self, objects: Range<usize>) {
        self.revision = next_revision();
        let objects = objects.start as u32..objects.end as u32;
        self.history.note(self.revision, objects);
        self.known.bounds = OnceLock::new();
    }

    /// Moves and turns many objects at once, which is much faster than [`Scene2::change`] for each
    /// of them: the first of `poses` is for the object at `first` in [`Scene2::objects`], the next
    /// for the one after it. On an error the scene stays as it was.
    pub fn set_poses(&mut self, first: usize, poses: &[Pose2]) -> Result<(), SceneError> {
        let end = first.checked_add(poses.len());
        let objects = end.and_then(|end| self.objects.get_mut(first..end));
        let Some(objects) = objects else {
            let reason = "there are more poses than objects";
            return Err(SceneError::BadShape { reason });
        };
        for pose in poses {
            check(&[pose.at[0], pose.at[1], pose.turn], "an object")?;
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
    pub fn change(&mut self, id: &Id, with: impl FnOnce(&mut Object2)) -> Result<(), SceneError> {
        let unknown = || SceneError::UnknownObject(id.clone());
        let at = self.places.get(id).copied().ok_or_else(unknown)?;
        let object = self.objects.get_mut(at).ok_or_else(unknown)?;
        let mut changed = object.clone();
        with(&mut changed);
        changed.id = object.id.clone();
        changed.check()?;
        let sorted = changed.layer == object.layer;
        if object.labelled != changed.labelled {
            self.known.labelled = OnceLock::new();
        }
        *object = changed;
        if sorted {
            self.touch(at..at + 1);
        } else {
            self.sort();
        }
        Ok(())
    }

    /// The objects in the order in which they were given.
    pub fn objects(&self) -> &[Object2] {
        &self.objects
    }

    /// The object with this id.
    pub fn get(&self, id: &Id) -> Option<&Object2> {
        self.places.get(id).and_then(|at| self.objects.get(*at))
    }

    /// The place of an object in [`Scene2::objects`].
    pub(crate) fn place_of(&self, id: &Id) -> Option<usize> {
        self.places.get(id).copied()
    }

    /// The objects from the bottom to the top.
    pub fn from_below(&self) -> impl DoubleEndedIterator<Item = &Object2> {
        self.order
            .iter()
            .filter_map(|at| self.objects.get(*at as usize))
    }

    /// The object at a rank from below.
    pub(crate) fn ranked(&self, rank: u32) -> Option<&Object2> {
        let at = self.order.get(rank as usize)?;
        self.objects.get(*at as usize)
    }

    /// The rank from below of the object at a place in [`Scene2::objects`].
    pub(crate) fn rank(&self, at: u32) -> u32 {
        self.ranks.get(at as usize).copied().unwrap_or(u32::MAX)
    }

    /// The objects with a name in the scene, from below.
    pub(crate) fn labelled(&self) -> impl Iterator<Item = &Object2> {
        let labelled = self.known.labelled.get_or_init(|| {
            let labelled = |at: &&u32| {
                let object = self.objects.get(**at as usize);
                object.is_some_and(|object| object.labelled)
            };
            self.order.iter().filter(labelled).copied().collect()
        });
        labelled
            .iter()
            .filter_map(|at| self.objects.get(*at as usize))
    }

    /// The objects that changed since a revision, if their order did not.
    pub(crate) fn changed(&self, since: u64) -> Option<impl Iterator<Item = Range<u32>> + '_> {
        self.history.since(since)
    }

    /// The distance between the lines of the grid.
    pub fn grid_distance(&self) -> Option<f32> {
        self.grid
    }

    /// The smallest box around all objects: left, top, right and bottom.
    pub fn bounds(&self) -> Option<[f32; 4]> {
        *self.known.bounds.get_or_init(|| {
            let around = |a: [f32; 4], b: [f32; 4]| {
                [
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[2].max(b[2]),
                    a[3].max(b[3]),
                ]
            };
            self.objects.iter().map(Object2::bounds).reduce(around)
        })
    }

    /// A number that changes with every change of the scene and is never used twice.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The uppermost object that people can choose at a place of the scene, within `slack`.
    pub fn pick(&self, at: [f32; 2], slack: f32) -> Option<&Object2> {
        let hit = |object: &&Object2, slack| {
            object.choosable && pick::distance(object, at).is_some_and(|d| d <= slack)
        };
        // What lies exactly there wins over what is only close.
        self.from_below()
            .rev()
            .find(|object| hit(object, 0.0))
            .or_else(|| self.from_below().rev().find(|object| hit(object, slack)))
    }
}
