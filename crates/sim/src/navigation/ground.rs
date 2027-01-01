//! From triangles of ground to a navigation mesh, by the crate `rerecast`.

use glam::{UVec3, Vec3A};
use rerecast::{
    Aabb3d, AreaType, BuildContoursFlags, CompactHeightfield, HeightfieldBuilder, PolygonNavmesh,
    TriMesh,
};

use super::mesh::{NavMesh, Polygon};
use crate::SimError;

/// The most triangles of a [`Ground`].
pub const MAX_TRIANGLES: usize = 1_000_000;
/// The most cells into which the ground is divided.
const MAX_CELLS: u64 = 4_194_304;
/// The most cells that all triangles cover together, with those that they only come near.
const MAX_WORK: f64 = 2.0e8;
/// The most cells from the lowest to the highest place.
const MAX_HIGH: f32 = 30_000.0;
/// The largest coordinate.
pub(super) const MAX_NUMBER: f32 = 1.0e6;

/// Ground and everything that stands on it, as triangles. y grows upwards. The corners of a
/// triangle run counter-clockwise when seen from the side that can be walked on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ground {
    /// The corners.
    pub corners: Vec<[f32; 3]>,
    /// Three corners for each triangle.
    pub triangles: Vec<[u32; 3]>,
    /// The kind of ground of each triangle from 0 to 62, such as 1 for water, or empty if all are
    /// of kind 0. Where two kinds meet, the higher one wins. [`Query`](super::Query) gives them costs.
    pub kinds: Vec<u8>,
}

/// The kinds of ground that there can be.
pub(super) const KINDS: u8 = 63;

/// Who walks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walker {
    /// Half of the width. Paths keep about this distance from walls.
    pub radius: f32,
    /// The height that must be free above the ground.
    pub height: f32,
    /// How high a step may be.
    pub step: f32,
    /// How steep the ground may be, in radians from 0 to less than a quarter turn.
    pub slope: f32,
    /// The side of the cells into which the ground is divided. Smaller ones follow walls closer and
    /// take longer. A third of the radius is a good start.
    pub cell: f32,
}

impl Walker {
    /// A walker of this radius and height who climbs steps up to a quarter of the height and slopes
    /// up to 45 degrees.
    pub fn new(radius: f32, height: f32) -> Walker {
        Walker {
            radius,
            height,
            step: height / 4.0,
            slope: std::f32::consts::FRAC_PI_4,
            cell: radius / 3.0,
        }
    }

    fn check(&self) -> Result<(), SimError> {
        let all = [self.radius, self.height, self.step, self.slope, self.cell];
        let finite = all.iter().all(|n| n.is_finite() && *n <= MAX_NUMBER);
        let fits = self.radius >= 0.0
            && self.height > 0.0
            && self.step >= 0.0
            && self.cell >= 1.0e-4
            && (0.0..1.57).contains(&self.slope)
            // The library counts these in cells with few digits.
            && self.radius <= self.cell * 200.0
            && self.height.max(self.step) <= self.cell * 1_000.0;
        if finite && fits {
            return Ok(());
        }
        let what = "size of the walker";
        Err(SimError::InvalidNumber { what })
    }
}

fn too_much(what: &'static str, limit: u64) -> SimError {
    SimError::LimitExceeded { what, limit }
}

impl Ground {
    fn check(&self) -> Result<(), SimError> {
        if self.triangles.len() > MAX_TRIANGLES || self.corners.len() > MAX_TRIANGLES * 3 {
            return Err(too_much("triangles", MAX_TRIANGLES as u64));
        }
        let fits = |n: &f32| n.is_finite() && n.abs() <= MAX_NUMBER;
        if !self.corners.as_flattened().iter().all(fits) {
            let what = "corner of the ground";
            return Err(SimError::InvalidNumber { what });
        }
        let count = self.corners.len();
        let known = |corner: &u32| (*corner as usize) < count;
        let indices = self.triangles.as_flattened().iter().all(known);
        let kinds = self.kinds.is_empty() || self.kinds.len() == self.triangles.len();
        if !indices || !kinds || self.kinds.iter().any(|kind| *kind >= KINDS) {
            let what = "number of a corner or kind of ground";
            return Err(SimError::InvalidNumber { what });
        }
        Ok(())
    }

    /// The box around all corners: the lowest and the highest place.
    fn bounds(&self) -> Option<[[f32; 3]; 2]> {
        let first = *self.corners.first()?;
        let wider = |[low, high]: [[f32; 3]; 2], corner: &[f32; 3]| {
            let mut ends = [low, high];
            let [low, high] = &mut ends;
            for ((low, high), own) in low.iter_mut().zip(high).zip(corner) {
                (*low, *high) = (low.min(*own), high.max(*own));
            }
            ends
        };
        Some(self.corners.iter().fold([first, first], wider))
    }

    /// How many cells the triangles cover together at most.
    fn work(&self, cell: f32, tall: f32) -> f64 {
        let corner = |i: u32| self.corners.get(i as usize).copied().unwrap_or_default();
        let cover = |triangle: &[u32; 3]| {
            let own = triangle.map(corner);
            let along = |axis: usize, side: f32| {
                let all = own.map(|c| c.get(axis).copied().unwrap_or(0.0));
                let low = all.into_iter().fold(f32::INFINITY, f32::min);
                let high = all.into_iter().fold(f32::NEG_INFINITY, f32::max);
                f64::from((high - low) / side) + 2.0
            };
            along(0, cell) * along(2, cell) + along(1, tall)
        };
        self.triangles.iter().map(cover).sum()
    }

    fn mesh(&self, slope: f32) -> TriMesh {
        let mut mesh = TriMesh {
            vertices: self.corners.iter().map(|c| Vec3A::from(*c)).collect(),
            indices: self.triangles.iter().map(|t| UVec3::from(*t)).collect(),
            area_types: vec![AreaType::NOT_WALKABLE; self.triangles.len()],
        };
        mesh.mark_walkable_triangles(slope);
        for (area, kind) in mesh.area_types.iter_mut().zip(
            self.kinds
                .iter()
                .copied()
                .chain(std::iter::repeat_n(0, self.triangles.len())),
        ) {
            if area.is_walkable() {
                *area = AreaType::from(kind + 1);
            }
        }
        mesh
    }
}

/// `block` may take cells of a plane away. Divides the ground into cells and joins those on which the walker can stand.
fn field(
    ground: &Ground,
    walker: &Walker,
    block: Option<impl FnOnce(&mut CompactHeightfield)>,
) -> Result<Option<CompactHeightfield>, SimError> {
    walker.check()?;
    ground.check()?;
    let Some([low, mut high]) = ground.bounds().filter(|_| !ground.triangles.is_empty()) else {
        return Ok(None);
    };
    let tall = walker.cell / 2.0;
    let wide = (high[0] - low[0]) / walker.cell + 1.0;
    let deep = (high[2] - low[2]) / walker.cell + 1.0;
    if f64::from(wide) * f64::from(deep) > MAX_CELLS as f64
        || wide.max(deep) > 60_000.0
        || (high[1] - low[1]) / tall > MAX_HIGH
        || ground.work(walker.cell, tall) > MAX_WORK
    {
        return Err(too_much("cells of the ground", MAX_CELLS));
    }
    // Ground that is flat or narrower than a cell still needs room.
    high[0] = high[0].max(low[0] + walker.cell);
    high[1] = high[1].max(low[1] + tall);
    high[2] = high[2].max(low[2] + walker.cell);
    let internal = || too_much("parts of the ground above each other", 255);
    let mut heights = HeightfieldBuilder {
        aabb: Aabb3d {
            min: low.into(),
            max: high.into(),
        },
        cell_size: walker.cell,
        cell_height: tall,
    }
    .build()
    .map_err(|_| internal())?;
    let height = ((walker.height / tall).ceil() as u16).max(3);
    let climb = (walker.step / tall).floor() as u16;
    let radius = (walker.radius / walker.cell).ceil() as u16;
    heights
        .rasterize_triangles(&ground.mesh(walker.slope), climb)
        .map_err(|_| internal())?;
    heights.filter_low_hanging_walkable_obstacles(climb);
    // A plane has no edge from which one could fall.
    if block.is_none() {
        heights.filter_ledge_spans(height, climb);
    }
    heights.filter_walkable_low_height_spans(height);
    let mut field = heights
        .into_compact(height, climb)
        .map_err(|_| internal())?;
    if let Some(block) = block {
        block(&mut field);
    }
    field.erode_walkable_area(radius);
    field.build_distance_field();
    // Patches smaller than the walker are left out.
    let least = (radius * radius).clamp(4, 2_000);
    field
        .build_regions(0, least, 400)
        .map_err(|_| too_much("regions of the ground", 32_767))?;
    Ok(Some(field))
}

pub(super) fn build(
    ground: &Ground,
    walker: &Walker,
    block: Option<impl FnOnce(&mut CompactHeightfield)>,
) -> Result<NavMesh, SimError> {
    let Some(field) = field(ground, walker, block)? else {
        return Ok(NavMesh::default());
    };
    let radius = (walker.radius / walker.cell).ceil() as u16;
    let flags = BuildContoursFlags::default();
    // Long edges would make thin triangles, whose middles say little about the way.
    let contours = field.build_contours(1.1, (radius * 8).max(24), flags);
    let mesh = contours
        .into_polygon_mesh(6)
        .map_err(|_| too_much("polygons of the ground", 65_534))?;
    let (corners, polygons) = polygons(&mesh);
    Ok(NavMesh::assemble(corners, polygons, ground, walker))
}

fn polygons(mesh: &PolygonNavmesh) -> (Vec<[f32; 3]>, Vec<Polygon>) {
    let low = mesh.aabb.min;
    let corners = mesh.vertices.iter().map(|v| {
        [
            low.x + f32::from(v.x) * mesh.cell_size,
            low.y + f32::from(v.y) * mesh.cell_height,
            low.z + f32::from(v.z) * mesh.cell_size,
        ]
    });
    let most = usize::from(mesh.max_vertices_per_polygon).max(1);
    let own = mesh
        .polygons
        .chunks(most)
        .zip(mesh.polygon_neighbors.chunks(most));
    let count = mesh.polygon_count();
    let polygons = own.zip(&mesh.areas).map(|((corners, next), area)| {
        let corners = corners
            .iter()
            .filter(|c| **c != PolygonNavmesh::NO_CONNECTION);
        let next = next
            .iter()
            .map(|n| Some(u32::from(*n)).filter(|n| (*n as usize) < count));
        Polygon {
            corners: corners.map(|c| u32::from(*c)).collect(),
            next: next.collect(),
            kind: area.0.saturating_sub(1),
        }
    });
    (corners.collect(), polygons.collect())
}
