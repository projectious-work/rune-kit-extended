//! Triangles and clouds of points, checked once and then shared.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use glam::Vec3;

use super::next_revision;
use super::tree::{Box3, Tree};
use crate::error::{SceneError, check};

/// The most corners of one mesh and the most points of one cloud.
pub const MAX_VERTICES: usize = 2_000_000;
/// The most triangles of one mesh.
pub const MAX_TRIANGLES: usize = 4_000_000;

/// The triangles of an object. Share it with an `Arc` between objects that look alike: they are
/// drawn together.
#[derive(Clone)]
pub struct Mesh {
    pub(crate) positions: Vec<[f32; 3]>,
    /// The direction of the surface at each corner, for the light.
    pub(crate) normals: Vec<[f32; 3]>,
    /// The mean direction of all faces that meet at a place, for the outline.
    pub(crate) outward: Vec<[f32; 3]>,
    /// A value from 0 to 1 at each corner, for [`crate::Tone::Ramp`].
    pub(crate) values: Vec<f32>,
    pub(crate) triangles: Vec<[u32; 3]>,
    /// The place of each corner in a picture, or nothing.
    pub(crate) uvs: Vec<[f32; 2]>,
    /// A color at each corner in sRGB with its opacity, or nothing.
    pub(crate) colors: Vec<[u8; 4]>,
    pub(crate) skin: Option<Skinned>,
    /// From the corners to those that were given, where flat triangles got corners of their own.
    given: Option<Vec<u32>>,
    /// How many corners were given.
    count: usize,
    bounds: [[f32; 3]; 2],
    /// Coarser meshes of the same body, each with how far it is off at most, from the finest on.
    levels: Vec<(f32, Arc<Mesh>)>,
    /// Boxes around its triangles, once somebody looks for one on a ray.
    tree: OnceLock<Tree>,
    number: u64,
}

/// A mesh is the same as its copies. Every change gives it a new number.
impl PartialEq for Mesh {
    fn eq(&self, other: &Mesh) -> bool {
        self.number == other.number
    }
}

/// From how many triangles on a mesh gets boxes around them.
const MANY: usize = 128;
/// How many points of the view a coarser mesh may differ from the real one.
const OFF: f32 = 0.25;

/// What moves the corners of a mesh.
#[derive(Clone, PartialEq)]
pub(crate) struct Skinned {
    pub(crate) joints: Vec<[u16; 4]>,
    pub(crate) weights: Vec<[f32; 4]>,
    /// The box around the corners that follow each joint; `None` for a joint without corners.
    pub(crate) boxes: Vec<Option<[[f32; 3]; 2]>>,
}

impl std::fmt::Debug for Mesh {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Mesh({} triangles)", self.triangles.len())
    }
}

/// The smallest box around some places.
fn bounds(places: &[[f32; 3]]) -> [[f32; 3]; 2] {
    let (low, high) = places.iter().map(|p| Vec3::from(*p)).fold(
        (Vec3::INFINITY, Vec3::NEG_INFINITY),
        |(low, high), place| (low.min(place), high.max(place)),
    );
    [low.to_array(), high.to_array()]
}

/// The direction of a triangle, as long as twice its area.
fn face(positions: &[[f32; 3]], triangle: [u32; 3]) -> Vec3 {
    let at = |i: u32| Vec3::from(positions.get(i as usize).copied().unwrap_or_default());
    let [a, b, c] = triangle.map(at);
    (b - a).cross(c - a)
}

/// The sum of the directions of the faces at each place, whatever corner they use.
fn outward(positions: &[[f32; 3]], triangles: &[[u32; 3]]) -> Vec<[f32; 3]> {
    let key = |p: &[f32; 3]| p.map(|n| (n + 0.0).to_bits());
    let mut sums: HashMap<[u32; 3], Vec3> = HashMap::with_capacity(positions.len());
    for &triangle in triangles {
        // Each face counts the same, so that a cube split into triangles has even corners.
        let direction = face(positions, triangle).normalize_or_zero();
        for corner in triangle {
            if let Some(position) = positions.get(corner as usize) {
                *sums.entry(key(position)).or_default() += direction;
            }
        }
    }
    let direction = |p: &[f32; 3]| sums.get(&key(p)).copied().unwrap_or_default();
    positions
        .iter()
        .map(|p| direction(p).normalize_or(Vec3::Y).to_array())
        .collect()
}

impl Mesh {
    /// A mesh from its corners and its triangles, whose front is where they run against the clock.
    /// Without directions every triangle is flat. Values are for [`crate::Tone::Ramp`].
    pub fn new(
        positions: Vec<[f32; 3]>,
        normals: Option<Vec<[f32; 3]>>,
        values: Option<Vec<f32>>,
        triangles: Vec<[u32; 3]>,
    ) -> Result<Mesh, SceneError> {
        if positions.len() > MAX_VERTICES {
            let (what, limit) = ("corners of a mesh", MAX_VERTICES);
            return Err(SceneError::TooMany { what, limit });
        }
        if triangles.len() > MAX_TRIANGLES {
            let (what, limit) = ("triangles of a mesh", MAX_TRIANGLES);
            return Err(SceneError::TooMany { what, limit });
        }
        if triangles.is_empty() {
            let reason = "a mesh needs a triangle";
            return Err(SceneError::BadShape { reason });
        }
        check(positions.as_flattened(), "a mesh")?;
        let count = positions.len();
        if triangles
            .as_flattened()
            .iter()
            .any(|i| *i as usize >= count)
        {
            let reason = "a triangle names a corner that is not there";
            return Err(SceneError::BadShape { reason });
        }
        let fits = normals.as_ref().is_none_or(|n| n.len() == count)
            && values.as_ref().is_none_or(|v| v.len() == count);
        if !fits {
            let reason = "a mesh needs one direction and one value for each corner, or none";
            return Err(SceneError::BadShape { reason });
        }
        check(
            normals.as_deref().unwrap_or_default().as_flattened(),
            "a mesh",
        )?;
        check(values.as_deref().unwrap_or_default(), "a mesh")?;
        let mut mesh = Mesh {
            bounds: bounds(&positions),
            values: values.unwrap_or_else(|| vec![0.0; count]),
            positions,
            normals: Vec::new(),
            outward: Vec::new(),
            triangles,
            levels: Vec::new(),
            tree: OnceLock::new(),
            uvs: Vec::new(),
            colors: Vec::new(),
            skin: None,
            given: None,
            count,
            number: next_revision(),
        };
        match normals {
            Some(normals) => mesh.normals = normals,
            None => mesh.flatten(),
        }
        mesh.outward = outward(&mesh.positions, &mesh.triangles);
        Ok(mesh)
    }

    /// Gives every triangle corners of its own with the direction of its face.
    fn flatten(&mut self) {
        let corners = self.triangles.len() * 3;
        let mut positions = Vec::with_capacity(corners);
        let mut normals = Vec::with_capacity(corners);
        let mut values = Vec::with_capacity(corners);
        for &triangle in &self.triangles {
            let direction = face(&self.positions, triangle)
                .normalize_or(Vec3::Y)
                .to_array();
            for corner in triangle.map(|i| i as usize) {
                positions.push(self.positions.get(corner).copied().unwrap_or_default());
                values.push(self.values.get(corner).copied().unwrap_or_default());
                normals.push(direction);
            }
        }
        self.given = Some(self.triangles.as_flattened().to_vec());
        let count = self.triangles.len() as u32;
        self.triangles = (0..count).map(|i| [i * 3, i * 3 + 1, i * 3 + 2]).collect();
        (self.positions, self.normals, self.values) = (positions, normals, values);
    }

    /// One item for each corner that is drawn from one for each corner that was given.
    fn spread<T: Copy>(&self, items: Vec<T>) -> Result<Vec<T>, SceneError> {
        if items.len() != self.count {
            let reason = "a mesh needs one entry for each of its corners";
            return Err(SceneError::BadShape { reason });
        }
        let Some(given) = &self.given else {
            return Ok(items);
        };
        let all = given.iter().filter_map(|at| items.get(*at as usize));
        Ok(all.copied().collect())
    }

    /// Gives every corner its place in a picture, from 0 to 1: first to the right and then down.
    /// The list has the order of the positions that [`Mesh::new`] got.
    pub fn with_uvs(mut self, uvs: Vec<[f32; 2]>) -> Result<Mesh, SceneError> {
        check(uvs.as_flattened(), "a mesh")?;
        self.uvs = self.spread(uvs)?;
        self.levels.clear();
        self.number = next_revision();
        Ok(self)
    }

    /// Gives every corner a color in sRGB with its opacity. The color of the object is multiplied
    /// by it, so an object in white ([`super::Object3::white`]) shows it as it is. The opacity does
    /// not count yet.
    pub fn with_colors(mut self, colors: Vec<[u8; 4]>) -> Result<Mesh, SceneError> {
        self.colors = self.spread(colors)?;
        self.levels.clear();
        self.number = next_revision();
        Ok(self)
    }

    /// Lets every corner follow up to four joints of a [`super::Skin`] by their weights.
    pub fn with_skin(
        mut self,
        joints: Vec<[u16; 4]>,
        mut weights: Vec<[f32; 4]>,
    ) -> Result<Mesh, SceneError> {
        check(weights.as_flattened(), "a mesh")?;
        let most = joints.as_flattened().iter().max().copied().unwrap_or(0);
        if usize::from(most) >= super::MAX_JOINTS {
            let (what, limit) = ("joints", super::MAX_JOINTS);
            return Err(SceneError::TooMany { what, limit });
        }
        for weights in &mut weights {
            let sum: f32 = weights.iter().map(|weight| weight.max(0.0)).sum();
            *weights = if sum > 1e-6 {
                weights.map(|weight| weight.max(0.0) / sum)
            } else {
                [1.0, 0.0, 0.0, 0.0]
            };
        }
        let (joints, weights) = (self.spread(joints)?, self.spread(weights)?);
        let mut boxes: Vec<Option<[[f32; 3]; 2]>> = Vec::new();
        for ((joints, weights), position) in joints.iter().zip(&weights).zip(&self.positions) {
            for (joint, _) in joints.iter().zip(weights).filter(|(_, w)| **w > 0.0) {
                let joint = usize::from(*joint);
                if boxes.len() <= joint {
                    boxes.resize(joint + 1, None);
                }
                if let Some(own) = boxes.get_mut(joint) {
                    *own = Some(own.map_or([*position; 2], |[low, high]| {
                        let at = Vec3::from(*position);
                        let (low, high) = (Vec3::from(low), Vec3::from(high));
                        [low.min(at).to_array(), high.max(at).to_array()]
                    }));
                }
            }
        }
        self.skin = Some(Skinned {
            joints,
            weights,
            boxes,
        });
        self.levels.clear();
        self.number = next_revision();
        Ok(self)
    }

    /// Gives it coarser meshes of the same body for views in which it is small. Each comes with how
    /// far it is off at most, in units of the mesh, and they go from the finest to the coarsest. A
    /// view takes the coarsest one that is off by less than a quarter of a point there. The balls,
    /// cylinders, cones, arrows and large surfaces of this crate have some already.
    ///
    /// Call it last: a change of the mesh drops them.
    pub fn with_levels(mut self, levels: Vec<(f32, Mesh)>) -> Result<Mesh, SceneError> {
        let mut last = 0.0;
        for (off, mesh) in &levels {
            check(&[*off], "a mesh")?;
            let moves =
                mesh.has_skin() == self.has_skin() && mesh.joint_count() <= self.joint_count();
            if *off < last || !moves {
                let reason = "coarser meshes go from the finest on and follow no other joints";
                return Err(SceneError::BadShape { reason });
            }
            last = *off;
        }
        let shared = |(off, mesh)| (off, Arc::new(mesh));
        self.levels = levels.into_iter().map(shared).collect();
        self.number = next_revision();
        Ok(self)
    }

    /// The boxes around its triangles, if it has so many that they help.
    pub(crate) fn tree(&self) -> Option<&Tree> {
        if self.triangles.len() < MANY {
            return None;
        }
        let corner = |at: u32| {
            let at = self.positions.get(at as usize).copied();
            Vec3::from(at.unwrap_or_default())
        };
        Some(self.tree.get_or_init(|| {
            Tree::new(self.triangles.len(), |at| {
                let [a, b, c] = self
                    .triangles
                    .get(at)
                    .copied()
                    .unwrap_or_default()
                    .map(corner);
                [a.min(b).min(c), a.max(b).max(c)]
            })
        }))
    }

    /// The smallest box around it: its lowest and its highest corner.
    pub fn bounds(&self) -> [[f32; 3]; 2] {
        self.bounds
    }

    /// Whether its corners follow joints.
    pub fn has_skin(&self) -> bool {
        self.skin.is_some()
    }

    /// How many joints of a skin it needs.
    pub(crate) fn joint_count(&self) -> usize {
        self.skin.as_ref().map_or(0, |skin| skin.boxes.len())
    }

    /// How many triangles it has.
    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }

    pub(crate) fn number(&self) -> u64 {
        self.number
    }
}

impl Mesh {
    /// The coarsest mesh that looks like `mesh` where one unit takes this many points of a view.
    pub(crate) fn level_for(self: &Arc<Mesh>, points: f32) -> &Arc<Mesh> {
        let fits = |(off, _): &&(f32, Arc<Mesh>)| off * points <= OFF;
        let coarser = self.levels.iter().take_while(fits).last();
        coarser.map_or(self, |(_, mesh)| mesh)
    }
}

/// Many places with a value each, drawn as small balls of one size.
#[derive(Clone)]
pub struct Points {
    pub(crate) places: Vec<[f32; 3]>,
    pub(crate) values: Vec<f32>,
    pub(crate) radius: f32,
    bounds: [[f32; 3]; 2],
    /// Boxes around the balls, once somebody draws them or looks for one on a ray.
    tree: OnceLock<Tree>,
    number: u64,
}

/// Points are the same as their copies.
impl PartialEq for Points {
    fn eq(&self, other: &Points) -> bool {
        self.number == other.number
    }
}

impl std::fmt::Debug for Points {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Points({})", self.places.len())
    }
}

impl Points {
    /// Balls with this radius. `values` are from 0 to 1 for [`crate::Tone::Ramp`], one for each
    /// place, or none.
    pub fn new(
        places: Vec<[f32; 3]>,
        values: Option<Vec<f32>>,
        radius: f32,
    ) -> Result<Points, SceneError> {
        if places.len() > MAX_VERTICES {
            let (what, limit) = ("points", MAX_VERTICES);
            return Err(SceneError::TooMany { what, limit });
        }
        check(places.as_flattened(), "points")?;
        check(values.as_deref().unwrap_or_default(), "points")?;
        check(&[radius], "points")?;
        let fits = values.as_ref().is_none_or(|v| v.len() == places.len());
        if places.is_empty() || radius <= 0.0 || !fits {
            let reason = "points need a place, a radius above zero and one value each, or none";
            return Err(SceneError::BadShape { reason });
        }
        let [low, high] = bounds(&places);
        Ok(Points {
            bounds: [low.map(|n| n - radius), high.map(|n| n + radius)],
            values: values.unwrap_or_else(|| vec![0.0; places.len()]),
            places,
            radius,
            tree: OnceLock::new(),
            number: next_revision(),
        })
    }

    /// The smallest box around all balls.
    pub fn bounds(&self) -> [[f32; 3]; 2] {
        self.bounds
    }

    /// The boxes around the balls.
    pub(crate) fn tree(&self) -> &Tree {
        let ball = |at: usize| -> Box3 {
            let place = Vec3::from(self.places.get(at).copied().unwrap_or_default());
            [place - self.radius, place + self.radius]
        };
        self.tree.get_or_init(|| Tree::new(self.places.len(), ball))
    }

    /// The places in the order in which they were given.
    pub fn places(&self) -> &[[f32; 3]] {
        &self.places
    }

    pub(crate) fn number(&self) -> u64 {
        self.number
    }
}
