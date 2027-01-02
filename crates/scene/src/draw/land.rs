//! What of a landscape a view shows, and how finely. The processor decides it for tiles of ground,
//! blocks of far trees, and each near plant.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use glam::{Mat4, Vec2, Vec3, Vec4};

use super::solid::Drawing3;
use crate::land::ground::{Map, WATER};
use crate::land::models::{GRADES, TREES, small};
use crate::land::woods::{BED, BLOCK, BLOCKS, Block, LAND, Plant, bed};
use crate::land::{Landscape, Weather};

/// Pictures of shadows, from the nearest to the widest.
pub(crate) const SHADES: usize = 3;
/// Half of the width of each in metres.
const SHADE_REACH: [f32; SHADES] = [20.0, 80.0, 330.0];
/// Grades of grass.
pub(crate) const BLADES: usize = 3;
/// Until where trees have each grade, in metres, and their pictures start.
const TREE_ENDS: [f32; GRADES] = [32.0, 75.0, 140.0];
/// The part of a distance over which one grade fades into the next.
const FADE: f32 = 0.16;
/// How high the closed tops of far trees stand, in parts of a usual tree.
const TOPS: f32 = 15.0;

/// One landscape in a scene, as the host wants to see it.
#[derive(Clone, Debug)]
pub(crate) struct Land3 {
    pub(crate) land: Arc<Landscape>,
    pub(crate) weather: Weather,
}

/// Plants of one model and grade that follow each other.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Group {
    pub(crate) model: u8,
    pub(crate) grade: u8,
    pub(crate) range: Range<u32>,
}

/// What one picture of shadows shows.
#[derive(Clone, Debug)]
pub(crate) struct Shade {
    pub(crate) matrix: Mat4,
    /// Whether it has to be drawn again.
    pub(crate) fresh: bool,
    pub(crate) groups: Vec<Group>,
    /// Near trees as pictures, among all plants of the frame.
    pub(crate) pictures: Range<u32>,
    /// Far trees of these blocks as pictures.
    pub(crate) blocks: Vec<Range<u32>>,
}

/// Everything that one frame draws.
#[derive(Clone, Debug, Default)]
pub(crate) struct Shown {
    /// Corner, length, and until where each tile of ground is the finest.
    pub(crate) tiles: Vec<[f32; 4]>,
    /// The same for tiles of grass, for each grade.
    pub(crate) grass: [Vec<[f32; 4]>; BLADES],
    pub(crate) plants: Vec<Plant>,
    pub(crate) groups: Vec<Group>,
    /// Near trees that show as pictures, among `plants`.
    pub(crate) pictures: Range<u32>,
    /// Far trees, among all of the landscape.
    pub(crate) blocks: Vec<Range<u32>>,
    pub(crate) shades: Vec<Shade>,
}

/// What a view remembers of the frames before.
#[derive(Default)]
pub(crate) struct Walk {
    beds: HashMap<(i32, i32), Vec<Plant>>,
    /// The landscape that they belong to.
    number: u64,
    frame: u32,
    shades: Vec<(Mat4, Vec3, Vec3)>,
    pub(crate) shown: Shown,
}

/// The eye, and the planes beside what it sees.
pub(crate) struct Eye {
    pub(crate) at: Vec3,
    planes: [Vec4; 5],
}

impl Eye {
    fn new(at: Vec3, matrix: Mat4) -> Eye {
        let rows = matrix.transpose();
        let (x, y, w) = (rows.x_axis, rows.y_axis, rows.w_axis);
        let planes = [w + x, w - x, w + y, w - y, w].map(|plane| {
            let long = plane.truncate().length().max(1e-9);
            plane / long
        });
        Eye { at, planes }
    }

    /// Whether a ball may show.
    fn sees(&self, middle: Vec3, radius: f32) -> bool {
        let at = middle.extend(1.0);
        self.planes.iter().all(|plane| plane.dot(at) > -radius)
    }

    /// Whether a box may show.
    fn sees_box(&self, low: Vec3, high: Vec3) -> bool {
        self.planes.iter().all(|plane| {
            let way = plane.truncate();
            let far = Vec3::select(way.cmpgt(Vec3::ZERO), high, low);
            way.dot(far) + plane.w > 0.0
        })
    }
}

/// The distance from a place to a box.
fn to_box(at: Vec3, low: Vec3, high: Vec3) -> f32 {
    at.distance(at.clamp(low, high))
}

/// Where a model of a smaller plant becomes coarse, and where it ends.
fn small_ends(model: u8) -> [f32; 2] {
    match model {
        small::FERN | small::FERN_WIDE => [13.0, 62.0],
        small::BUSH => [15.0, 70.0],
        small::HERB => [9.0, 28.0],
        small::FLOWER => [14.0, 52.0],
        small::SPRUCE | small::BEECH => [22.0, 120.0],
        small::BRANCH => [12.0, 38.0],
        _ => [26.0, 130.0],
    }
}

/// How many of the far trees stay at a distance, as the shader `stay` has it.
fn stay(full: f32, far: f32) -> f32 {
    (full / far.max(1.0)).powf(1.5).clamp(0.02, 1.0)
}

/// Where the grades of a model fade: from, full, end, gone.
pub(crate) fn fades(model: u8, grade: u8, [trees, small]: [f32; 2]) -> [f32; 4] {
    let tree = usize::from(model) < TREES;
    let ends: Vec<f32> = if tree {
        TREE_ENDS.map(|end| end * trees).into()
    } else {
        small_ends(model - TREES as u8)
            .map(|end| end * small)
            .into()
    };
    let grade = usize::from(grade);
    let band = |end: f32| [end * (1.0 - FADE), end];
    let start = grade.checked_sub(1).and_then(|at| ends.get(at));
    let [a, b] = start.map_or([-2.0, -1.0], |end| band(*end));
    let [c, d] = ends.get(grade).map_or([1e8, 2e8], |end| band(*end));
    [a, b, c, d]
}

/// Until where trees have forms, as a part of [`TREE_ENDS`]: trees that stand closer are smaller and
/// look the same from nearer, so about as many have forms in every wood.
pub(crate) fn tree_reach(land: &Land3) -> f32 {
    land.weather.detail.reach * (land.land.woods.apart / 3.3).clamp(0.4, 1.0)
}

/// Until where all far trees show. They are fewer if they stand closer.
fn full(land: &Landscape, reach: f32) -> f32 {
    700.0 * reach * (land.woods.apart / 3.3).clamp(0.4, 1.0)
}

/// Lists of plants for each model and grade.
struct Lists {
    each: Vec<Vec<Plant>>,
}

const MODELS: usize = TREES + small::COUNT;

impl Lists {
    fn new() -> Lists {
        Lists {
            each: vec![Vec::new(); MODELS * GRADES],
        }
    }

    fn add(&mut self, plant: Plant, grade: usize) {
        if let Some(list) = self.each.get_mut(usize::from(plant.model) * GRADES + grade) {
            list.push(plant);
        }
    }

    /// Moves everything to the list of all plants.
    fn pour(self, plants: &mut Vec<Plant>) -> Vec<Group> {
        let mut groups = Vec::new();
        for (at, list) in self.each.into_iter().enumerate() {
            if !list.is_empty() {
                let first = plants.len() as u32;
                plants.extend(list);
                groups.push(Group {
                    model: (at / GRADES) as u8,
                    grade: (at % GRADES) as u8,
                    range: first..plants.len() as u32,
                });
            }
        }
        groups
    }
}

/// A tile of the ground: its corner and its length.
#[derive(Clone, Copy)]
struct Tile {
    at: Vec2,
    side: f32,
}

impl Tile {
    fn bounds(&self, low: f32, high: f32) -> [Vec3; 2] {
        let end = self.at + self.side;
        [
            Vec3::new(self.at.x, low, self.at.y),
            Vec3::new(end.x, high, end.y),
        ]
    }

    fn quarters(&self) -> [Tile; 4] {
        let side = self.side / 2.0;
        [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].map(|by| Tile {
            at: self.at + Vec2::from(by) * side,
            side,
        })
    }
}

/// The smallest tile of ground in metres, and how many times its length it reaches.
const TILE: f32 = 32.0;
const TILE_REACH: f32 = 2.6;

impl Walk {
    /// Decides what shows of the landscape.
    pub(crate) fn look(&mut self, drawing: &Drawing3, land: &Land3, matrix: Mat4) -> Eye {
        let [x, y, z, _] = drawing.eye;
        let eye = Eye::new(Vec3::new(x, y, z), matrix);
        if self.number != land.land.number {
            (self.number, self.frame) = (land.land.number, 0);
            self.beds.clear();
            self.shades.clear();
        }
        let detail = land.weather.detail;
        let mut shown = std::mem::take(&mut self.shown);
        shown.tiles.clear();
        for z in -2..2_i8 {
            for x in -2..2_i8 {
                let at = Vec2::new(f32::from(x), f32::from(z)) * LAND;
                tiles(&mut shown.tiles, &eye, &land.land, Tile { at, side: LAND });
            }
        }
        // The nearest first, so that they hide the others early.
        let middle = Vec2::new(eye.at.x, eye.at.z);
        let far = |tile: &[f32; 4]| {
            (Vec2::new(tile[0], tile[1]) + tile[2] / 2.0).distance_squared(middle)
        };
        shown.tiles.sort_by(|a, b| far(a).total_cmp(&far(b)));
        for list in &mut shown.grass {
            list.clear();
        }
        let end = grass_end(detail.grass, detail.reach);
        if end > 0.0 {
            grass(&mut shown.grass, &eye, &land.land.country.fine, end);
        }
        shown.plants.clear();
        let mut lists = Lists::new();
        let pictures = trees(&mut shown, &mut lists, &eye, land);
        self.beds(&mut lists, &eye, land);
        shown.groups = lists.pour(&mut shown.plants);
        let first = shown.plants.len() as u32;
        shown.plants.extend(pictures);
        shown.pictures = first..shown.plants.len() as u32;
        self.shades(&mut shown, &eye, land, drawing);
        self.shown = shown;
        self.frame = self.frame.wrapping_add(1);
        eye
    }

    /// The smaller plants around the eye.
    fn beds(&mut self, lists: &mut Lists, eye: &Eye, land: &Land3) {
        let detail = land.weather.detail;
        let map = &land.land.country.fine;
        let most = 130.0 * detail.reach;
        if eye.at.y - map.height(eye.at.x, eye.at.z) > most || detail.grass <= 0.0 {
            return;
        }
        let seed = land.land.country.seed;
        let cells = (most / BED).ceil() as i32;
        let (cx, cz) = ((eye.at.x / BED) as i32, (eye.at.z / BED) as i32);
        for bz in cz - cells..=cz + cells {
            for bx in cx - cells..=cx + cells {
                let corner = Vec2::new(bx as f32, bz as f32) * BED;
                let ground = map.height(corner.x + BED / 2.0, corner.y + BED / 2.0);
                let middle = Vec3::new(corner.x + BED / 2.0, ground + 1.0, corner.y + BED / 2.0);
                let far = middle.distance(eye.at);
                if far > most + BED || !eye.sees(middle, BED * 0.95) {
                    continue;
                }
                let own = self.beds.entry((bx, bz));
                let own = own.or_insert_with(|| bed(map, bx, bz, seed));
                for plant in own {
                    let ends = small_ends(plant.model).map(|end| end * detail.reach);
                    let [x, z] = plant.place();
                    let far = Vec3::new(x, map.height(x, z), z).distance(eye.at);
                    let kept = f32::from(plant.rank) / 256.0 < 0.35 + detail.grass * 0.65;
                    if far > ends[1] || !kept {
                        continue;
                    }
                    let model = plant.model + TREES as u8;
                    let own = Plant { model, ..*plant };
                    if far < ends[0] {
                        lists.add(own, 0);
                    }
                    if far > ends[0] * (1.0 - FADE) {
                        lists.add(own, 1);
                    }
                }
            }
        }
        // Those far away are made again when somebody comes back.
        if self.beds.len() > 6000 {
            let near = |(x, z): &(i32, i32)| (x - cx).abs().max((z - cz).abs()) <= cells + 2;
            self.beds.retain(|at, _| near(at));
        }
    }

    /// The pictures of shadows: the nearest is drawn in every frame, the others less often.
    fn shades(&mut self, shown: &mut Shown, eye: &Eye, land: &Land3, drawing: &Drawing3) {
        let sun = land.weather.toward();
        let ahead =
            -Vec3::from_slice(&drawing.right[..3]).cross(Vec3::from_slice(&drawing.up[..3]));
        let detail = land.weather.detail;
        let map = &land.land.country.fine;
        let ground = map.height(eye.at.x, eye.at.z);
        shown.shades.clear();
        for (at, reach) in SHADE_REACH.into_iter().enumerate() {
            let reach = reach * detail.reach.clamp(0.7, 1.4);
            // High above the ground near shadows do not show.
            let level = Vec3::new(eye.at.x, eye.at.y.min(ground + reach), eye.at.z);
            let middle = level + Vec3::new(ahead.x, ahead.y * 0.3, ahead.z) * reach * 0.62;
            let old = self.shades.get(at).copied();
            let due = match old {
                None => true,
                Some((_, _, from)) if from.distance(sun) > 1e-4 && at == 0 => true,
                Some((_, _, from)) if from.distance(sun) > 2e-3 => true,
                Some((_, from, _)) => match at {
                    0 => true,
                    1 => self.frame % 2 == 1 || from.distance(middle) > reach * 0.1,
                    _ => self.frame % 16 == 4 || from.distance(middle) > reach * 0.12,
                },
            };
            let (matrix, from) = match old {
                Some((matrix, from, _)) if !due => (matrix, from),
                _ => (shade_matrix(sun, middle, reach, detail.shadows), middle),
            };
            if let Some(own) = self.shades.get_mut(at) {
                if due {
                    *own = (matrix, from, sun);
                }
            } else {
                self.shades.push((matrix, from, sun));
            }
            let mut shade = Shade {
                matrix,
                fresh: due,
                groups: Vec::new(),
                pictures: 0..0,
                blocks: Vec::new(),
            };
            if due {
                self.casters(shown, &mut shade, land, at, from, reach);
            }
            shown.shades.push(shade);
        }
    }

    /// What throws shadows into one picture.
    fn casters(
        &self,
        shown: &mut Shown,
        shade: &mut Shade,
        land: &Land3,
        at: usize,
        middle: Vec3,
        reach: f32,
    ) {
        let (country, woods) = (&land.land.country, &land.land.woods);
        let inside = |place: Vec3, radius: f32| {
            let clip = shade.matrix * place.extend(1.0);
            let most = 1.0 + radius / reach;
            clip.x.abs() < most && clip.y.abs() < most
        };
        let (mut lists, mut pictures) = (Lists::new(), Vec::new());
        for block in &woods.blocks {
            let Some((low, high)) = block_box(&woods.blocks, block) else {
                continue;
            };
            let center = (low + high) / 2.0;
            if !inside(center, low.distance(high) / 2.0) {
                continue;
            }
            if at == 2 {
                // A dense wood throws the same shadow with fewer trees.
                let some = land_part(land.land.woods.apart);
                let count = (block.count as f32 * some).ceil() as u32;
                shade
                    .blocks
                    .push(block.first..block.first + count.min(block.count));
                continue;
            }
            for tree in block_trees(&woods.trees, block) {
                let [x, z] = tree.place();
                if Vec2::new(x - middle.x, z - middle.z).length() > reach * 3.5 + 40.0 {
                    continue;
                }
                let Some(model) = country.trees.get(usize::from(tree.model)) else {
                    continue;
                };
                let high = model.high * tree.scale();
                let place = Vec3::new(x, country.fine.height(x, z) + high / 2.0, z);
                if inside(place, high * 0.55) {
                    // Only what stands close throws shadows that need all its branches.
                    if at == 0 && Vec2::new(x - middle.x, z - middle.z).length() < reach * 1.2 {
                        lists.add(*tree, 1);
                    } else {
                        pictures.push(*tree);
                    }
                }
            }
        }
        if at == 0 {
            for plant in self.beds.values().flatten() {
                let [x, z] = plant.place();
                let place = Vec3::new(x, country.fine.height(x, z), z);
                if inside(place, 1.2) && plant.model != small::HERB {
                    let model = plant.model + TREES as u8;
                    lists.add(Plant { model, ..*plant }, 1);
                }
            }
        }
        shade.groups = lists.pour(&mut shown.plants);
        let first = shown.plants.len() as u32;
        shown.plants.extend(pictures);
        shade.pictures = first..shown.plants.len() as u32;
    }
}

/// How many trees of a wood throw the shadows far away.
pub(crate) fn land_part(apart: f32) -> f32 {
    (apart / 3.0).powi(2).clamp(0.12, 1.0)
}

/// Until where grass stands.
pub(crate) fn grass_end(grass: f32, reach: f32) -> f32 {
    if grass > 0.0 { 130.0 * reach } else { 0.0 }
}

fn block_trees<'a>(trees: &'a [Plant], block: &Block) -> &'a [Plant] {
    let range = block.first as usize..(block.first + block.count) as usize;
    trees.get(range).unwrap_or_default()
}

/// The box around the trees of a block.
fn block_box(blocks: &[Block], block: &Block) -> Option<(Vec3, Vec3)> {
    if block.count == 0 {
        return None;
    }
    // The place of a block follows from its first tree, whose block starts with it.
    let at = blocks.partition_point(|own| own.first + own.count <= block.first);
    let corner = [at % BLOCKS, at / BLOCKS].map(|n| n as f32 * BLOCK - LAND / 2.0);
    Some((
        Vec3::new(corner[0] - 4.0, block.low, corner[1] - 4.0),
        Vec3::new(corner[0] + BLOCK + 4.0, block.high, corner[1] + BLOCK + 4.0),
    ))
}

/// Trees: near ones each in its grade, far ones in whole blocks. Gives the near pictures.
fn trees(shown: &mut Shown, lists: &mut Lists, eye: &Eye, land: &Land3) -> Vec<Plant> {
    let reach = land.weather.detail.reach;
    let near = tree_reach(land);
    let ends = TREE_ENDS.map(|end| end * near);
    let woods = &land.land.woods;
    let map = &land.land.country.fine;
    let full = full(&land.land, reach);
    let mut pictures = Vec::new();
    let mut far = Vec::new();
    for block in &woods.blocks {
        let Some((low, high)) = block_box(&woods.blocks, block) else {
            continue;
        };
        if !eye.sees_box(low, high) {
            continue;
        }
        let near = to_box(eye.at, low, Vec3::new(high.x, high.y, high.z));
        if near > ends[GRADES - 1] {
            let count = (stay(full, near) + 0.02) * block.count as f32;
            let count = (count.ceil() as u32).min(block.count);
            far.push((near, block.first..block.first + count));
            continue;
        }
        for tree in block_trees(&woods.trees, block) {
            let [x, z] = tree.place();
            let foot = Vec3::new(x, map.height(x, z), z);
            let far = foot.distance(eye.at);
            let Some(model) = land.land.country.trees.get(usize::from(tree.model)) else {
                continue;
            };
            let size = model.high * tree.scale();
            if !eye.sees(foot + Vec3::Y * size / 2.0, size * 0.58) {
                continue;
            }
            let mut from = 0.0;
            for (grade, end) in ends.into_iter().enumerate() {
                if far < end && far >= from {
                    lists.add(*tree, grade);
                }
                from = end * (1.0 - FADE);
            }
            if far >= from {
                pictures.push(*tree);
            }
        }
    }
    far.sort_by(|a, b| a.0.total_cmp(&b.0));
    shown.blocks.clear();
    shown.blocks.extend(far.into_iter().map(|(_, range)| range));
    pictures
}

/// The tiles of the ground, finer near the eye.
fn tiles(all: &mut Vec<[f32; 4]>, eye: &Eye, land: &Landscape, tile: Tile) {
    // Cheap bounds: peaks are high only far away.
    let middle = (tile.at + tile.side / 2.0).length();
    let top = if middle + tile.side < 2900.0 {
        330.0
    } else {
        1300.0
    };
    let [low, high] = if tile.side <= 256.0 {
        let map = if middle < LAND / 2.0 - 200.0 {
            &land.country.fine
        } else {
            &land.country.far
        };
        bounds(map, tile, top)
    } else {
        tile.bounds(WATER - 8.0, top)
    };
    if !eye.sees_box(low, high) {
        return;
    }
    let far = to_box(eye.at, low, high);
    let level_reach = tile.side * TILE_REACH;
    if tile.side > TILE && far < level_reach / 2.0 * 1.0 + tile.side * 0.3 {
        for quarter in tile.quarters() {
            tiles(all, eye, land, quarter);
        }
        return;
    }
    let reach = tile.side * (TILE_REACH / 2.0 + 0.3) * 2.0;
    all.push([tile.at.x, tile.at.y, tile.side, reach]);
}

/// A box around a small tile, from some points of the map.
fn bounds(map: &Map, tile: Tile, top: f32) -> [Vec3; 2] {
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for z in 0..=4_u8 {
        for x in 0..=4_u8 {
            let at = tile.at + Vec2::new(f32::from(x), f32::from(z)) * tile.side / 4.0;
            let own = map.height(at.x, at.y);
            (low, high) = (low.min(own), high.max(own));
        }
    }
    let room = tile.side * 0.2 + 2.0;
    tile.bounds(low - room, (high + room + 22.0).min(top + 40.0))
}

/// The lengths of tiles of grass, and until where each grade is the finest.
const GRASS: [(f32, f32); BLADES] = [(2.0, 9.0), (4.0, 24.0), (8.0, 1e6)];

/// Tiles of grass around the eye.
fn grass(all: &mut [Vec<[f32; 4]>; BLADES], eye: &Eye, map: &Map, end: f32) {
    if eye.at.y - map.height(eye.at.x, eye.at.z) > end {
        return;
    }
    let side = 16.0;
    let cells = (end / side).ceil();
    let first = (Vec2::new(eye.at.x, eye.at.z) / side).floor() - cells;
    let count = (cells * 2.0) as u32 + 1;
    for z in 0..count {
        for x in 0..count {
            let at = (first + Vec2::new(x as f32, z as f32)) * side;
            grass_tile(all, eye, map, Tile { at, side }, end);
        }
    }
    for list in all {
        list.sort_by(|a, b| {
            let far = |tile: &[f32; 4]| {
                (Vec2::new(tile[0], tile[1]) - Vec2::new(eye.at.x, eye.at.z)).length_squared()
            };
            far(a).total_cmp(&far(b))
        });
    }
}

fn grass_tile(all: &mut [Vec<[f32; 4]>; BLADES], eye: &Eye, map: &Map, tile: Tile, end: f32) {
    let middle = tile.at + tile.side / 2.0;
    let ground = map.height(middle.x, middle.y);
    let room = tile.side * 0.4 + 0.5;
    let [low, high] = tile.bounds(ground - room, ground + room + 1.2);
    let far = to_box(eye.at, low, high);
    if far > end || middle.abs().max_element() > LAND / 2.0 - 20.0 || !eye.sees_box(low, high) {
        return;
    }
    let grade = GRASS.iter().position(|(side, _)| *side >= tile.side);
    let finer = grade.and_then(|grade| grade.checked_sub(1)).or({
        // Tiles above the coarsest grade are always split.
        grade.is_none().then_some(BLADES - 1)
    });
    if let Some((_, reach)) = finer.and_then(|finer| GRASS.get(finer))
        && far < *reach
    {
        for quarter in tile.quarters() {
            grass_tile(all, eye, map, quarter, end);
        }
        return;
    }
    if let Some(grade) = grade
        && let (Some(list), Some((_, reach))) = (all.get_mut(grade), GRASS.get(grade))
        && map.cover(middle.x, middle.y).wet < 0.97
    {
        // Until the end of its farthest corner the grade has become like the coarser one.
        list.push([tile.at.x, tile.at.y, tile.side, *reach]);
    }
}

/// From the land to a picture of shadows. Its pixels stay in place while the eye moves.
fn shade_matrix(sun: Vec3, middle: Vec3, reach: f32, pixels: u32) -> Mat4 {
    let side = if sun.y.abs() > 0.99 { Vec3::X } else { Vec3::Y };
    let right = side.cross(sun).normalize();
    let up = sun.cross(right);
    let pixel = 2.0 * reach / pixels as f32;
    let at = |way: Vec3| (middle.dot(way) / pixel).round() * pixel;
    // Trees before and behind the picture still throw their shadows; 1 is the largest distance.
    let deep = reach * 3.0 + 260.0;
    let along = middle.dot(sun);
    Mat4::from_cols(
        Vec4::new(right.x / reach, up.x / reach, -sun.x / (2.0 * deep), 0.0),
        Vec4::new(right.y / reach, up.y / reach, -sun.y / (2.0 * deep), 0.0),
        Vec4::new(right.z / reach, up.z / reach, -sun.z / (2.0 * deep), 0.0),
        Vec4::new(
            -at(right) / reach,
            -at(up) / reach,
            along / (2.0 * deep) + 0.5,
            1.0,
        ),
    )
}

/// The places of a small shift within a pixel, which repeat after eight frames.
fn shift(frame: u32) -> [f32; 2] {
    let radical = |mut n: u32, base: u32| {
        let (mut sum, mut part) = (0.0, 1.0 / base as f32);
        while n > 0 {
            sum += (n % base) as f32 * part;
            n /= base;
            part /= base as f32;
        }
        sum - 0.5
    };
    let n = frame % 8 + 1;
    [radical(n, 2), radical(n, 3)]
}

/// The numbers that the shaders call `Frame`.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Numbers {
    clip: [[f32; 4]; 4],
    still: [[f32; 4]; 4],
    before: [[f32; 4]; 4],
    shade: [[[f32; 4]; 4]; SHADES],
    eye: [f32; 4],
    right: [f32; 4],
    up: [f32; 4],
    ahead: [f32; 4],
    sun: [f32; 4],
    sunlight: [f32; 4],
    above: [f32; 4],
    beside: [f32; 4],
    air: [f32; 4],
    size: [f32; 4],
    shift: [f32; 4],
    trees: [f32; 4],
    shades: [f32; 4],
}

/// What the numbers need besides the drawing.
pub(crate) struct Given<'a> {
    pub(crate) land: &'a Land3,
    pub(crate) sky: &'a crate::land::sky::Sky,
    pub(crate) before: Option<Mat4>,
    pub(crate) frame: u32,
    /// Pixels that are drawn, and that show.
    pub(crate) small: [u32; 2],
    pub(crate) large: [u32; 2],
}

/// The matrix that puts the land where the objects of the scene are.
pub(crate) fn matrix(drawing: &Drawing3) -> Mat4 {
    Mat4::from_cols_array_2d(&drawing.matrix)
}

impl Numbers {
    pub(crate) fn new(drawing: &Drawing3, shown: &Shown, given: &Given<'_>) -> Numbers {
        let still = matrix(drawing);
        let size = given.small.map(|n| n as f32);
        let [x, y] = shift(given.frame);
        let by = [x * 2.0 / size[0], y * 2.0 / size[1]];
        let clip = Mat4::from_translation(Vec3::new(by[0], by[1], 0.0)) * still;
        let weather = &given.land.weather;
        let reach = weather.detail.reach;
        let sun = weather.toward();
        let right = Vec3::from_slice(&drawing.right[..3]);
        let ahead = -right.cross(Vec3::from_slice(&drawing.up[..3]));
        let mut shade = [[[0.0; 4]; 4]; SHADES];
        let mut shades = [0.0; 4];
        for (at, own) in shown.shades.iter().enumerate() {
            shade[at] = own.matrix.to_cols_array_2d();
            shades[at] = SHADE_REACH[at] * reach.clamp(0.7, 1.4);
        }
        shades[3] = grass_end(weather.detail.grass, reach);
        let air = f32::from(u8::from(weather.detail.air));
        let crowd = (given.land.land.woods.apart / 3.3).clamp(0.45, 1.0).sqrt();
        Numbers {
            clip: clip.to_cols_array_2d(),
            still: still.to_cols_array_2d(),
            before: given.before.unwrap_or(still).to_cols_array_2d(),
            shade,
            eye: drawing.eye,
            right: drawing.right,
            up: drawing.up,
            ahead: ahead.extend(0.0).to_array(),
            sun: sun.extend((given.frame % 64) as f32).to_array(),
            sunlight: given.sky.sun.extend(weather.exposure).to_array(),
            above: given.sky.above.extend(0.0).to_array(),
            beside: given.sky.beside.extend(0.0).to_array(),
            air: [
                weather.seconds,
                weather.wind,
                weather.clouds.min(1.0),
                weather.haze,
            ],
            size: [
                size[0],
                size[1],
                given.large[0] as f32,
                given.large[1] as f32,
            ],
            shift: [
                by[0],
                by[1],
                f32::from(u8::from(given.before.is_none())),
                air,
            ],
            trees: [
                TREE_ENDS[GRADES - 1] * tree_reach(given.land),
                full(&given.land.land, reach),
                TOPS * crowd,
                weather.detail.grass.min(1.0),
            ],
            shades,
        }
    }
}
