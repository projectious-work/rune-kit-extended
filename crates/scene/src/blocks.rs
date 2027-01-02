//! Distant things as coarse blocks: many objects become a few plain meshes.
//!
//! Far away nobody sees the edges of a house, only its size and its colors. [`Blocks`] puts objects into a
//! grid of cubes and gives the outside of the filled cubes, merged into large rectangles. A whole part of a
//! world then costs as much as some objects. The cubes should be no larger than one to three points of the
//! view.
//!
//! ```
//! use rune_kit_extended::model::base::Id;
//! use rune_kit_extended_scene::blocks::Blocks;
//! use rune_kit_extended_scene::solid::{Mesh, Object3};
//! use rune_kit_extended_scene::Tone;
//!
//! let house = Mesh::cuboid([8.0, 6.0, 8.0])?;
//! let house = Object3::new(Id::new("house"), "House", house).tone(Tone::Series(1));
//! let mut blocks = Blocks::new(2.0)?;
//! blocks.add(&house)?;
//! let meshes = blocks.meshes()?;
//! assert_eq!(meshes.len(), 1, "one for each color");
//! # Ok::<(), rune_kit_extended_scene::SceneError>(())
//! ```

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

use glam::{Affine3A, IVec3, Vec3};

use crate::error::{SceneError, check};
use crate::solid::{Mesh, Object3, Shape};
use crate::tone::Tone;

/// The most filled cubes.
pub const MAX_BLOCKS: usize = 1_000_000;
/// The most cubes of the box around everything, filled or not.
pub const MAX_BOX: usize = 32_000_000;
/// The most different colors.
pub const MAX_TONES: usize = 256;
/// The most places at which the sides of one object are looked at.
const MAX_WORK: usize = 16_000_000;

/// How far inside its object a side is looked at, in cubes.
const SHIFT: f32 = 2.0e-3;

/// Finds a cube by its place. Ten times as fast as the usual way, which guards against chosen keys; here
/// the limits bound what those could cost.
type Quick = BuildHasherDefault<Mixed>;

#[derive(Clone, Default)]
struct Mixed(u64);

impl Hasher for Mixed {
    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.write_i32(i32::from(*byte));
        }
    }

    fn write_i32(&mut self, number: i32) {
        let sum = self.0.rotate_left(21) ^ u64::from(number as u32);
        self.0 = sum.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }

    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 32)
    }
}

/// The color that covers the most of a cube, and by how much it leads.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Filled {
    tone: u16,
    lead: f32,
}

/// Objects as filled cubes.
#[derive(Clone, Debug)]
pub struct Blocks {
    size: f32,
    cells: HashMap<IVec3, Filled, Quick>,
    tones: Vec<Tone>,
}

impl Blocks {
    /// An empty grid of cubes with sides of `size`.
    pub fn new(size: f32) -> Result<Blocks, SceneError> {
        check(&[size], "a block")?;
        if size < 1.0e-3 {
            let reason = "a block needs a size above zero";
            return Err(SceneError::BadShape { reason });
        }
        Ok(Blocks {
            size,
            cells: HashMap::default(),
            tones: Vec::new(),
        })
    }

    /// The length of the sides of a cube.
    pub fn size(&self) -> f32 {
        self.size
    }

    /// How many cubes are filled.
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// Whether there is none.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Fills every cube that the surface of an object touches. What is mostly transparent is left out. On
    /// an error the grid stays as it was.
    pub fn add(&mut self, object: &Object3) -> Result<(), SceneError> {
        if object.opacity < 0.5 {
            return Ok(());
        }
        let placement = object.placement();
        let scale = 1.0 / self.size;
        let placement = Affine3A::from_scale(Vec3::splat(scale)) * placement;
        let mut found: Vec<(IVec3, f32, f32)> = Vec::new();
        match &object.shape {
            Shape::Mesh(mesh) => surface(mesh, &placement, object.tone, &mut found)?,
            Shape::Points(points) => {
                for (place, value) in points.places.iter().zip(&points.values) {
                    let at = placement.transform_point3(Vec3::from(*place));
                    room(at, at)?;
                    found.push((at.floor().as_ivec3(), 1.0, *value));
                }
            }
        }
        let (mut cells, mut tones) = (Vec::with_capacity(found.len()), self.tones.clone());
        let mut last: Option<(Tone, u16)> = None;
        for (cell, area, value) in found {
            let tone = rounded(object.tone, value);
            let number = match last {
                Some((same, number)) if same == tone => number,
                _ => number_of(tone, &mut tones)?,
            };
            last = Some((tone, number));
            cells.push((cell, number, area));
        }
        // Counted only where it can matter, as it takes time.
        let new = if self.cells.len() + cells.len() > MAX_BLOCKS {
            let all: HashSet<&IVec3, Quick> = cells.iter().map(|(cell, ..)| cell).collect();
            all.iter()
                .filter(|cell| !self.cells.contains_key(**cell))
                .count()
        } else {
            0
        };
        if self.cells.len() + new > MAX_BLOCKS {
            return Err(too_many());
        }
        self.tones = tones;
        for (cell, tone, area) in cells {
            self.fill(cell, tone, area);
        }
        Ok(())
    }

    fn fill(&mut self, cell: IVec3, tone: u16, area: f32) {
        let filled = self.cells.entry(cell).or_insert(Filled { tone, lead: 0.0 });
        vote(&mut filled.tone, &mut filled.lead, tone, area);
    }

    /// The same with cubes of twice the size, for farther away. It costs less than to start again from
    /// the objects.
    pub fn coarser(&self) -> Blocks {
        let mut coarse = Blocks {
            size: self.size * 2.0,
            cells: HashMap::with_capacity_and_hasher(self.cells.len() / 3, Quick::default()),
            tones: self.tones.clone(),
        };
        // In a fixed order, so that equal shares give the same color each time.
        for (cell, filled) in self.sorted() {
            coarse.fill(cell.div_euclid(IVec3::splat(2)), filled.tone, filled.lead);
        }
        coarse
    }

    fn sorted(&self) -> Vec<(IVec3, Filled)> {
        let mut cells: Vec<_> = self.cells.iter().map(|(c, f)| (*c, *f)).collect();
        cells.sort_unstable_by_key(|(c, _)| (c.x, c.y, c.z));
        cells
    }

    /// The outside of the cubes, one mesh for each color, in the coordinates of the scene. What is
    /// enclosed on all sides is left out. Nothing is given for an empty grid.
    pub fn meshes(&self) -> Result<Vec<(Tone, Mesh)>, SceneError> {
        let Some(space) = Space::new(self)? else {
            return Ok(Vec::new());
        };
        let mut parts: Vec<Part> = self.tones.iter().map(|_| Part::default()).collect();
        for axis in 0..3 {
            for up in [false, true] {
                space.side(axis, up, self.size, &mut parts);
            }
        }
        self.tones
            .iter()
            .zip(parts)
            .filter(|(_, part)| !part.triangles.is_empty())
            .map(|(tone, part)| {
                let normals = Some(part.normals);
                let mesh = Mesh::new(part.positions, normals, None, part.triangles)?;
                Ok((*tone, mesh))
            })
            .collect()
    }
}

/// Few colors make few meshes: nobody sees small differences from far away.
fn rounded(tone: Tone, value: f32) -> Tone {
    let steps = |n: f32, steps: f32| (n.clamp(0.0, 1.0) * steps).round() / steps;
    match tone {
        Tone::Ramp => Tone::Value(steps(value, 12.0)),
        Tone::Value(value) => Tone::Value(steps(value, 12.0)),
        Tone::Fixed(color) => Tone::Fixed(color.map(|n| steps(n, 8.0))),
        Tone::Series(number) => Tone::Series(number % 5),
        tone => tone,
    }
}

fn number_of(tone: Tone, tones: &mut Vec<Tone>) -> Result<u16, SceneError> {
    let at = tones.iter().position(|t| *t == tone).unwrap_or_else(|| {
        tones.push(tone);
        tones.len() - 1
    });
    if tones.len() > MAX_TONES {
        let (what, limit) = ("colors of blocks", MAX_TONES);
        return Err(SceneError::TooMany { what, limit });
    }
    Ok(at as u16)
}

/// Checks that a place is inside the numbers that a grid can have.
fn room(low: Vec3, high: Vec3) -> Result<(), SceneError> {
    let most = Vec3::splat(4.0e6);
    let fits = low.cmpgt(-most).all() && high.cmplt(most).all();
    let (what, limit) = ("blocks along a side", 4_000_000);
    fits.then_some(())
        .ok_or(SceneError::TooMany { what, limit })
}

/// From this many entries on, those of the same cube are added up, so that triangles on top of each other
/// take no more memory.
const MANY: usize = MAX_BLOCKS;

fn too_many() -> SceneError {
    let (what, limit) = ("blocks", MAX_BLOCKS);
    SceneError::TooMany { what, limit }
}

/// What many triangles came to: for each cube the value that leads, and by how much.
type Sums = HashMap<IVec3, (f32, f32), Quick>;

fn add_up(found: &mut Vec<(IVec3, f32, f32)>, sums: &mut Sums) -> Result<(), SceneError> {
    for (cell, area, value) in found.drain(..) {
        let (leads, lead) = sums.entry(cell).or_insert((value, 0.0));
        vote(leads, lead, value, area);
        if sums.len() > MAX_BLOCKS {
            return Err(too_many());
        }
    }
    Ok(())
}

/// What leads loses what another covers, and gives way when nothing is left.
fn vote<T: PartialEq>(leads: &mut T, lead: &mut f32, other: T, area: f32) {
    if *leads == other {
        *lead += area;
    } else if *lead >= area {
        *lead -= area;
    } else {
        (*leads, *lead) = (other, area - *lead);
    }
}

/// The cubes that the triangles of a mesh touch, each with the area in it and the value there.
fn surface(
    mesh: &Mesh,
    placement: &Affine3A,
    tone: Tone,
    found: &mut Vec<(IVec3, f32, f32)>,
) -> Result<(), SceneError> {
    let places: Vec<Vec3> = mesh
        .positions
        .iter()
        .map(|p| placement.transform_point3(Vec3::from(*p)))
        .collect();
    let mut work = 0_usize;
    let mut sums = Sums::default();
    for triangle in &mesh.triangles {
        let corner = |i: usize| {
            places
                .get(triangle[i] as usize)
                .copied()
                .unwrap_or_default()
        };
        let corners = [corner(0), corner(1), corner(2)];
        let across = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
        let area = across.length() / 2.0;
        let Some(normal) = across.try_normalize() else {
            continue;
        };
        // Small numbers keep their precision far from zero too.
        let base = corners[0].min(corners[1]).min(corners[2]).floor();
        room(base, base)?;
        // A side that lies on the border of two cubes belongs to the one inside.
        let corners = corners.map(|c| c - base - normal * SHIFT);
        let base = base.as_ivec3();
        let (low, high) = corners
            .iter()
            .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), c| {
                (low.min(*c), high.max(*c))
            });
        room(low, high)?;
        let (from, to) = (low.floor().as_ivec3(), high.floor().as_ivec3());
        let first = found.len();
        let values = triangle.map(|i| mesh.values.get(i as usize).copied().unwrap_or_default());
        // As the cube will have it, so that equal ones count together.
        let value = match rounded(tone, values.iter().sum::<f32>() / 3.0) {
            Tone::Value(value) => value,
            _ => 0.0,
        };
        // Looked at along the axis that it faces the most, it has one depth at each place.
        let w = normal.abs().max_position();
        let (u, v) = ((w + 1) % 3, (w + 2) % 3);
        let lines = ((to[u] - from[u]) as usize + 1).saturating_mul((to[v] - from[v]) as usize + 1);
        work = work.saturating_add(lines);
        if work > MAX_WORK {
            let (what, limit) = ("places of an object in blocks", MAX_WORK);
            return Err(SceneError::TooMany { what, limit });
        }
        let edges = [(u, v), (v, w), (w, u)].map(|plane| Edges::new(&corners, normal, plane));
        let level = normal.dot(corners[0]);
        for a in from[u]..=to[u] {
            if found.len() - first > MAX_BLOCKS {
                return Err(too_many());
            }
            for b in from[v]..=to[v] {
                let mut cell = IVec3::ZERO;
                (cell[u], cell[v]) = (a, b);
                if !edges[0].touch(cell) {
                    continue;
                }
                let depths = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(x, y)| {
                    let (x, y) = ((a + x) as f32, (b + y) as f32);
                    (level - normal[u] * x - normal[v] * y) / normal[w]
                });
                let near = depths.iter().copied().fold(f32::INFINITY, f32::min);
                let far = depths.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                let near = (near.floor() as i32).max(from[w]);
                let far = (far.floor() as i32).min(to[w]);
                for depth in near..=far {
                    cell[w] = depth;
                    if edges[1].touch(cell) && edges[2].touch(cell) {
                        found.push((base + cell, 0.0, value));
                    }
                }
            }
        }
        let count = found.len() - first;
        if count > MAX_BLOCKS {
            return Err(too_many());
        }
        for cell in found.iter_mut().skip(first) {
            cell.1 = area / count as f32;
        }
        if found.len() > MANY {
            add_up(found, &mut sums)?;
        }
    }
    if !sums.is_empty() {
        add_up(found, &mut sums)?;
        let all = sums
            .into_iter()
            .map(|(cell, (value, lead))| (cell, lead, value));
        found.extend(all);
        // In the same order on every computer.
        found.sort_unstable_by_key(|(c, ..)| (c.x, c.y, c.z));
    }
    Ok(())
}

/// The edges of a triangle seen along an axis, to find the cubes that it touches (the test of Schwarz and
/// Seidel).
struct Edges {
    plane: (usize, usize),
    edges: [(f32, f32, f32); 3],
}

impl Edges {
    fn new(corners: &[Vec3; 3], normal: Vec3, plane: (usize, usize)) -> Edges {
        let (u, v) = plane;
        let w = 3 - u - v;
        let turn = if normal[w] >= 0.0 { 1.0 } else { -1.0 };
        let edges = [0, 1, 2].map(|i| {
            let (from, to) = (corners[i], corners[(i + 1) % 3]);
            let (a, b) = (-(to[v] - from[v]) * turn, (to[u] - from[u]) * turn);
            let most = a.max(0.0) + b.max(0.0);
            (a, b, most - a * from[u] - b * from[v])
        });
        Edges { plane, edges }
    }

    fn touch(&self, cell: IVec3) -> bool {
        let (x, y) = (cell[self.plane.0] as f32, cell[self.plane.1] as f32);
        // Touching only the border of a cube does not count.
        self.edges
            .iter()
            .all(|(a, b, c)| a * x + b * y + c >= (a.abs() + b.abs()) * SHIFT * 0.1)
    }
}

/// Empty, and reached from outside.
const OUTSIDE: u16 = u16::MAX;
/// Empty, and not reached.
const EMPTY: u16 = u16::MAX - 1;

/// The box around all cubes with a border of one, as a dense grid.
struct Space {
    low: IVec3,
    sides: [usize; 3],
    cells: Vec<u16>,
}

impl Space {
    fn new(blocks: &Blocks) -> Result<Option<Space>, SceneError> {
        if blocks.cells.is_empty() {
            return Ok(None);
        }
        let (low, high) = blocks
            .cells
            .keys()
            .fold((IVec3::MAX, IVec3::MIN), |(low, high), c| {
                (low.min(*c), high.max(*c))
            });
        let low = low - IVec3::ONE;
        let sides = (high + IVec3::splat(2) - low)
            .to_array()
            .map(|n| n as usize);
        let count = sides
            .iter()
            .fold(1_usize, |n, side| n.saturating_mul(*side));
        if count > MAX_BOX {
            let (what, limit) = ("blocks of the box around everything", MAX_BOX);
            return Err(SceneError::TooMany { what, limit });
        }
        let mut space = Space {
            low,
            sides,
            cells: vec![EMPTY; count],
        };
        for (cell, filled) in &blocks.cells {
            let at = space.at((*cell - low).to_array().map(|n| n as usize));
            if let Some(cell) = space.cells.get_mut(at) {
                *cell = filled.tone;
            }
        }
        space.flood();
        Ok(Some(space))
    }

    fn at(&self, [x, y, z]: [usize; 3]) -> usize {
        (x * self.sides[1] + y) * self.sides[2] + z
    }

    /// Finds what can be reached from the corner, which the border keeps free.
    fn flood(&mut self) {
        let steps = [self.sides[1] * self.sides[2], self.sides[2], 1];
        let mut open = vec![0_usize];
        if let Some(corner) = self.cells.first_mut() {
            *corner = OUTSIDE;
        }
        while let Some(at) = open.pop() {
            let place = [
                at / steps[0],
                at / steps[1] % self.sides[1],
                at % self.sides[2],
            ];
            for axis in 0..3 {
                let down = (place[axis] > 0).then(|| at - steps[axis]);
                let up = (place[axis] + 1 < self.sides[axis]).then(|| at + steps[axis]);
                for next in down.into_iter().chain(up) {
                    if let Some(cell) = self.cells.get_mut(next).filter(|c| **c == EMPTY) {
                        *cell = OUTSIDE;
                        open.push(next);
                    }
                }
            }
        }
    }

    /// Adds all faces that look along an axis, up or down, as few rectangles.
    fn side(&self, axis: usize, up: bool, size: f32, parts: &mut [Part]) {
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        let (wide, high) = (self.sides[u], self.sides[v]);
        let mut face = vec![EMPTY; wide * high];
        // The border is free, so each filled cube has neighbours.
        for layer in 1..self.sides[axis] - 1 {
            let beside = if up { layer + 1 } else { layer - 1 };
            let mut any = false;
            for a in 0..wide {
                for b in 0..high {
                    let cell = |layer| {
                        let mut place = [0; 3];
                        (place[axis], place[u], place[v]) = (layer, a, b);
                        self.cells.get(self.at(place)).copied().unwrap_or(EMPTY)
                    };
                    let (own, next) = (cell(layer), cell(beside));
                    let shows = own < EMPTY && next == OUTSIDE;
                    any |= shows;
                    if let Some(face) = face.get_mut(a * high + b) {
                        *face = if shows { own } else { EMPTY };
                    }
                }
            }
            if any {
                rectangles(&mut face, high, |tone, [a, b], [c, d]| {
                    let level = layer + usize::from(up);
                    let corner = |a: usize, b: usize| {
                        let mut place = [0; 3];
                        (place[axis], place[u], place[v]) = (level, a, b);
                        let place = IVec3::from(place.map(|n| n as i32)) + self.low;
                        (place.as_vec3() * size).to_array()
                    };
                    let mut corners = [corner(a, b), corner(c, b), corner(c, d), corner(a, d)];
                    let mut normal = [0.0; 3];
                    normal[axis] = if up { 1.0 } else { -1.0 };
                    if !up {
                        corners.reverse();
                    }
                    if let Some(part) = parts.get_mut(usize::from(tone)) {
                        part.add(corners, normal);
                    }
                });
            }
        }
    }
}

/// Divides what is marked in a face into rectangles of one color, and clears it. `high` is the length of a
/// line.
fn rectangles(face: &mut [u16], high: usize, mut add: impl FnMut(u16, [usize; 2], [usize; 2])) {
    let wide = face.len() / high.max(1);
    for a in 0..wide {
        let mut b = 0;
        while b < high {
            let line = |a: usize| a * high;
            let tone = face.get(line(a) + b).copied().unwrap_or(EMPTY);
            if tone >= EMPTY {
                b += 1;
                continue;
            }
            let same = |cells: Option<&[u16]>| cells.is_some_and(|c| c.iter().all(|c| *c == tone));
            let mut d = b + 1;
            while d < high && face.get(line(a) + d) == Some(&tone) {
                d += 1;
            }
            let mut c = a + 1;
            while c < wide && same(face.get(line(c) + b..line(c) + d)) {
                c += 1;
            }
            for a in a..c {
                if let Some(cells) = face.get_mut(line(a) + b..line(a) + d) {
                    cells.fill(EMPTY);
                }
            }
            add(tone, [a, b], [c, d]);
            b = d;
        }
    }
}

/// The mesh of one color.
#[derive(Default)]
struct Part {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
}

impl Part {
    fn add(&mut self, corners: [[f32; 3]; 4], normal: [f32; 3]) {
        let first = self.positions.len() as u32;
        self.positions.extend(corners);
        self.normals.extend([normal; 4]);
        self.triangles
            .extend([[0, 1, 2], [0, 2, 3]].map(|t: [u32; 3]| t.map(|i| i + first)));
    }
}

#[cfg(test)]
mod tests {
    use rune_kit_extended::model::base::Id;

    use super::*;

    fn object(mesh: Mesh) -> Object3 {
        Object3::new(Id::new("a"), "A", mesh)
    }

    fn cube(side: f32) -> Object3 {
        object(Mesh::cuboid([side; 3]).unwrap())
    }

    fn blocks(size: f32, objects: &[Object3]) -> Blocks {
        let mut blocks = Blocks::new(size).unwrap();
        for object in objects {
            blocks.add(object).unwrap();
        }
        blocks
    }

    /// What closed meshes enclose together, by the theorem of Gauss. It is wrong if a side is missing or
    /// looks the wrong way.
    fn volume(meshes: &[(Tone, Mesh)]) -> f32 {
        let at = |mesh: &Mesh, i: u32| Vec3::from(mesh.positions[i as usize]);
        meshes
            .iter()
            .flat_map(|(_, mesh)| mesh.triangles.iter().map(move |t| (mesh, *t)))
            .map(|(m, [a, b, c])| at(m, a).dot(at(m, b).cross(at(m, c))) / 6.0)
            .sum()
    }

    #[test]
    fn vxl001_a_box_on_the_grid_stays_as_it_is() {
        let blocks = blocks(1.0, &[cube(4.0)]);
        // The shell of a cube of 4 x 4 x 4.
        assert_eq!(blocks.len(), 64 - 8);
        let meshes = blocks.meshes().unwrap();
        assert_eq!(meshes.len(), 1);
        let mesh = &meshes[0].1;
        assert_eq!(mesh.triangle_count(), 12, "six sides of two triangles");
        assert_eq!(mesh.bounds(), [[-2.0; 3], [2.0; 3]]);
        assert!((volume(&meshes) - 64.0).abs() < 1e-3);
    }

    #[test]
    fn vxl002_everything_on_a_surface_is_in_a_filled_cube() {
        let mut turned = object(Mesh::cone(3.0, 1.0, 7.0).unwrap())
            .at([5.0, -3.0, 2.0])
            .turn_about([1.0, 2.0, 0.5], 0.8);
        turned.scale = [1.0, 2.0, 1.5];
        let size = 0.7;
        let blocks = blocks(size, std::slice::from_ref(&turned));
        let Shape::Mesh(mesh) = &turned.shape else {
            unreachable!()
        };
        let placement = turned.placement();
        for triangle in &mesh.triangles {
            let [a, b, c] = triangle.map(|i| {
                let place = Vec3::from(mesh.positions[i as usize]);
                placement.transform_point3(place) / size
            });
            let Some(normal) = (b - a).cross(c - a).try_normalize() else {
                continue;
            };
            for i in 0..=12 {
                for j in 0..=12 - i {
                    let (i, j) = (i as f32 / 12.0, j as f32 / 12.0);
                    let place = a + (b - a) * i + (c - a) * j;
                    // Not on the very edge, where touching does not count.
                    let place = place.lerp((a + b + c) / 3.0, 0.02) - normal * SHIFT;
                    assert!(blocks.cells.contains_key(&place.floor().as_ivec3()));
                }
            }
        }
        // And not many more: a cube that is filled lies near.
        let meshes = blocks.meshes().unwrap();
        let [low, high] = turned.bounds();
        let [from, to] = meshes[0].1.bounds();
        for axis in 0..3 {
            assert!(from[axis] >= low[axis] - size * 1.01);
            assert!(to[axis] <= high[axis] + size * 1.01);
        }
        assert!(volume(&meshes) > 0.0);
    }

    #[test]
    fn vxl003_what_is_enclosed_costs_nothing() {
        let inside = cube(2.0).tone(Tone::Critical);
        let meshes = blocks(0.5, &[cube(6.0), inside]).meshes().unwrap();
        assert_eq!(meshes.len(), 1);
        assert_eq!(meshes[0].1.triangle_count(), 12);
    }

    #[test]
    fn vxl004_each_cube_has_the_color_that_covers_the_most() {
        let wall = object(Mesh::cuboid([8.0, 8.0, 1.0]).unwrap()).tone(Tone::Good);
        let sign = object(Mesh::cuboid([0.5, 0.5, 0.1]).unwrap())
            .tone(Tone::Critical)
            .at([0.3, 0.3, 0.52]);
        let far = blocks(4.0, &[wall.clone(), sign.clone()]).meshes().unwrap();
        assert_eq!(far.len(), 1);
        assert_eq!(far[0].0, Tone::Good);
        let near = blocks(0.25, &[wall, sign]).meshes().unwrap();
        assert_eq!(near.len(), 2);
    }

    #[test]
    fn vxl005_coarser_keeps_size_and_colors() {
        let objects = [
            cube(4.0).at([-4.0, 2.0, 0.0]).tone(Tone::Good),
            cube(4.0).at([4.0, 2.0, 0.0]).tone(Tone::Accent),
        ];
        let fine = blocks(0.5, &objects);
        let coarse = fine.coarser().coarser();
        assert!((coarse.size() - 2.0).abs() < 1e-6);
        let meshes = coarse.meshes().unwrap();
        assert_eq!(meshes.len(), 2);
        assert!((volume(&meshes) - 128.0).abs() < 1e-2);
        assert!(coarse.len() * 10 < fine.len());
    }

    #[test]
    fn vxl006_points_and_what_is_transparent() {
        let points = crate::solid::Points::new(vec![[0.1; 3], [0.2; 3], [5.0; 3]], None, 0.1);
        let cloud = Object3::new(Id::new("p"), "P", points.unwrap()).tone(Tone::Ramp);
        assert_eq!(blocks(1.0, &[cloud]).len(), 2);
        assert!(blocks(1.0, &[cube(3.0).opacity(0.3)]).is_empty());
        assert_eq!(Blocks::new(1.0).unwrap().meshes().unwrap().len(), 0);
    }

    #[test]
    fn vxl010_limits_keep_the_grid_as_it_was() {
        let code = |r: Result<(), SceneError>| r.unwrap_err().code();
        assert_eq!(Blocks::new(0.0).unwrap_err().code(), "bad_shape");
        assert_eq!(Blocks::new(f32::NAN).unwrap_err().code(), "bad_number");
        let mut grid = blocks(0.01, &[cube(0.1)]);
        let before = grid.len();
        assert_eq!(code(grid.add(&cube(1.0e5))), "limit_exceeded");
        assert_eq!(code(grid.add(&cube(20.0))), "limit_exceeded");
        assert!(before > 0);
        assert_eq!(grid.len(), before);
        grid.add(&cube(0.1).at([900.0, 900.0, 900.0])).unwrap();
        assert_eq!(grid.meshes().unwrap_err().code(), "limit_exceeded");
        // Many colors of a model become few.
        let mut grid = Blocks::new(1.0).unwrap();
        for n in 0..1000 {
            let color = [n as f32 / 1000.0, 0.5, 0.5];
            grid.add(&cube(1.0).tone(Tone::Fixed(color))).unwrap();
        }
        assert!(grid.tones.len() <= 9);
    }

    #[test]
    fn vxl011_triangles_on_top_of_each_other_take_no_more_room() {
        let side = 250.0;
        let points = vec![[0.0; 3], [side, side * 0.9, 0.0], [0.0, side * 0.9, side]];
        let mesh = |count| Mesh::new(points.clone(), None, None, vec![[0, 1, 2]; count]).unwrap();
        let placement = Affine3A::IDENTITY;
        let found = |mesh: &Mesh| {
            let mut found = Vec::new();
            surface(mesh, &placement, Tone::Ramp, &mut found).unwrap();
            (found.len(), found.capacity())
        };
        let one = found(&mesh(1)).0;
        let (many, room) = found(&mesh(40));
        assert!(one * 40 > MANY && one < MAX_BLOCKS);
        assert_eq!(many, one);
        assert!(room <= MANY * 5 / 2, "{room}");
        // One triangle of more cubes than a grid has.
        let mesh = object(mesh(1)).scale([8.0; 3]);
        let mut grid = Blocks::new(1.0).unwrap();
        assert_eq!(grid.add(&mesh).unwrap_err().code(), "limit_exceeded");
        assert!(grid.is_empty());
    }

    #[test]
    fn vxl011_a_surface_with_a_value_at_each_corner_counts_by_its_cubes() {
        let side = 600_u32;
        let line = side + 1;
        let place = |i: u32| {
            let (x, z) = ((i % line) as f32, (i / line) as f32);
            [x, ((x * 0.05).sin() + (z * 0.07).cos()) * 6.0, z]
        };
        let values = (0..line * line).map(|i| (i as f32 * 0.618).fract());
        let faces = (0..side * side).flat_map(|i| {
            let a = i / side * line + i % side;
            [[a, a + 1, a + line], [a + 1, a + line + 1, a + line]]
        });
        let mesh = Mesh::new(
            (0..line * line).map(place).collect(),
            None,
            Some(values.collect()),
            faces.collect(),
        );
        let hills = object(mesh.unwrap()).tone(Tone::Ramp);
        // More entries than are kept one by one.
        let all = blocks(1.0, std::slice::from_ref(&hills));
        assert!((400_000..MAX_BLOCKS).contains(&all.len()), "{}", all.len());
        assert!(all.tones.len() > 2 && all.tones.len() <= 13);
    }
}
