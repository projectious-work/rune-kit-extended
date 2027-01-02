//! Navigation meshes for worlds seen from above.

use rerecast::{AreaType, CompactHeightfield};

use super::ground::MAX_NUMBER;
use super::{Ground, Link, NavMesh, NoPath, Query, Walker};
use crate::SimError;

/// The most corners of all obstacles of a [`PlaneMesh`].
pub const MAX_CORNERS: usize = 100_000;
/// The most rows of cells that all their edges pass together.
const MAX_ROWS: f32 = 2.0e7;

/// A flat navigation mesh: a rectangle with obstacles. Which way y grows does not matter.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaneMesh(NavMesh);

fn lift([x, y]: [f32; 2]) -> [f32; 3] {
    [x, 0.0, y]
}

fn flat([x, _, y]: [f32; 3]) -> [f32; 2] {
    [x, y]
}

impl PlaneMesh {
    /// The mesh of the rectangle from `low` to `high` without the obstacles, each given by the
    /// corners of its outline. Ways keep about `radius` away from obstacles and from the edge.
    pub fn new(
        low: [f32; 2],
        high: [f32; 2],
        obstacles: &[Vec<[f32; 2]>],
        radius: f32,
    ) -> Result<PlaneMesh, SimError> {
        PlaneMesh::with_cells(low, high, obstacles, radius, radius / 3.0)
    }

    /// As [`PlaneMesh::new`], with cells of this side instead of a third of the radius.
    /// The time grows with the number of cells: with the most, 4,194,304, it takes several seconds, so
    /// make such a mesh beside the picture.
    pub fn with_cells(
        low: [f32; 2],
        high: [f32; 2],
        obstacles: &[Vec<[f32; 2]>],
        radius: f32,
        cell: f32,
    ) -> Result<PlaneMesh, SimError> {
        let corners: usize = obstacles.iter().map(Vec::len).sum();
        if corners > MAX_CORNERS {
            let (what, limit) = ("corners of obstacles", MAX_CORNERS as u64);
            return Err(SimError::LimitExceeded { what, limit });
        }
        let all = obstacles.iter().flatten().flatten();
        if !all.chain(&low).chain(&high).all(|n| n.abs() <= MAX_NUMBER)
            || low[0] >= high[0]
            || low[1] >= high[1]
        {
            let what = "corner of the plane";
            return Err(SimError::InvalidNumber { what });
        }
        let ground = Ground {
            corners: vec![
                lift(low),
                lift([low[0], high[1]]),
                lift(high),
                lift([high[0], low[1]]),
            ],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            kinds: Vec::new(),
        };
        let edges = obstacles.iter().flat_map(|outline| edges(outline));
        let inside = |y: f32| y.clamp(low[1], high[1]);
        let rows = edges.map(|[a, b]| (inside(a[1]) - inside(b[1])).abs() / cell + 2.0);
        // A side that makes no sense is refused below, with the walker.
        if cell > 0.0 && rows.sum::<f32>() > MAX_ROWS {
            let (what, limit) = ("rows of cells that obstacles pass", MAX_ROWS as u64);
            return Err(SimError::LimitExceeded { what, limit });
        }
        let walker = Walker {
            cell,
            ..Walker::new(radius, cell * 4.0)
        };
        let mesh = super::ground::build(
            &ground,
            &walker,
            Some(|field: &mut CompactHeightfield| {
                block(field, low, obstacles);
            }),
        )?;
        Ok(PlaneMesh(mesh))
    }

    /// The outlines of its parts, such as for drawing them.
    pub fn parts(&self) -> impl Iterator<Item = Vec<[f32; 2]>> + '_ {
        let parts = self.0.parts();
        parts.map(|(outline, _)| outline.into_iter().map(flat).collect())
    }

    /// Adds a way that the plane does not show. See [`NavMesh::link`].
    pub fn link(
        &mut self,
        from: [f32; 2],
        to: [f32; 2],
        cost: f32,
        both_ways: bool,
        reach: f32,
    ) -> Result<usize, SimError> {
        let link = Link {
            from: lift(from),
            to: lift(to),
            cost,
            both_ways,
        };
        self.0.link(link, reach)
    }

    /// The place of the mesh that is nearest to `at`, within `reach`.
    pub fn nearest(&self, at: [f32; 2], reach: f32) -> Option<[f32; 2]> {
        self.0.nearest(lift(at), reach).map(flat)
    }

    /// The corners of a short way from `from` to `to`, both included. See [`NavMesh::find`].
    pub fn find(
        &self,
        from: [f32; 2],
        to: [f32; 2],
        query: &Query,
    ) -> Result<Vec<[f32; 2]>, NoPath> {
        let route = self.0.find(lift(from), lift(to), query)?;
        Ok(route.points().iter().map(|point| flat(point.at)).collect())
    }

    /// The same mesh with the height 0 everywhere and the second number as z.
    pub fn as_mesh(&self) -> &NavMesh {
        &self.0
    }
}

fn edges(outline: &[[f32; 2]]) -> impl Iterator<Item = [[f32; 2]; 2]> {
    let next = outline.iter().cycle().skip(1);
    outline.iter().zip(next).map(|(a, b)| [*a, *b])
}

/// An edge from top to bottom, in cells.
#[derive(Clone, Copy)]
struct Falling {
    top: [f32; 2],
    bottom: [f32; 2],
}

impl Falling {
    /// How far right it is in this row.
    fn at(&self, y: f32) -> f32 {
        let part = (y - self.top[1]) / (self.bottom[1] - self.top[1]);
        self.top[0] + (self.bottom[0] - self.top[0]) * part.clamp(0.0, 1.0)
    }

    /// Its left and its right end between two heights.
    fn within(&self, top: f32, bottom: f32) -> [f32; 2] {
        let ends = if self.top[1] == self.bottom[1] {
            [self.top[0], self.bottom[0]]
        } else {
            [
                self.at(top.max(self.top[1])),
                self.at(bottom.min(self.bottom[1])),
            ]
        };
        [ends[0].min(ends[1]), ends[0].max(ends[1])]
    }
}

/// Blocks the cells inside of outlines and those that their edges touch. The cells are counted from `low`.
fn block(field: &mut CompactHeightfield, low: [f32; 2], outlines: &[Vec<[f32; 2]>]) {
    let (width, height) = (usize::from(field.width), usize::from(field.height));
    // For each row, how many blocked stretches begin at a column, less those that ended before it. All
    // outlines share them, so that each costs only the rows that it passes.
    let mut stretches = vec![0_i32; (width + 1) * height];
    for outline in outlines {
        stretch(&mut stretches, [width, height], outline, |p| {
            [0, 1].map(|i| (p[i] - low[i]) / field.cell_size)
        });
    }
    let rows = stretches.chunks_exact(width + 1);
    for (cells, row) in field.cells.chunks_exact(width).zip(rows) {
        let mut covered = 0;
        for (own, count) in cells.iter().zip(row) {
            covered += count;
            if covered > 0 {
                let areas = field.areas.get_mut(own.index_range());
                areas.unwrap_or_default().fill(AreaType::NOT_WALKABLE);
            }
        }
    }
}

/// Adds the stretches of cells that an outline blocks, row by row. `place` gives a corner in cells.
fn stretch(
    stretches: &mut [i32],
    [width, height]: [usize; 2],
    outline: &[[f32; 2]],
    place: impl Fn([f32; 2]) -> [f32; 2],
) {
    let last = [width, height].map(|n| n as f32 - 1.0);
    let mut all: Vec<Falling> = edges(outline)
        .map(|edge| {
            let [a, b] = edge.map(&place);
            let (top, bottom) = if a[1] <= b[1] { (a, b) } else { (b, a) };
            Falling { top, bottom }
        })
        .filter(|edge| edge.bottom[1] >= 0.0 && edge.top[1] <= last[1] + 1.0)
        .collect();
    // The next one to come is at the end.
    all.sort_by(|a, b| b.top[1].total_cmp(&a.top[1]));
    let mut open: Vec<Falling> = Vec::new();
    let first = all.last().map_or(0.0, |edge| edge.top[1].floor() - 1.0);
    for row in first as usize..height {
        let (top, bottom) = (row as f32, row as f32 + 1.0);
        while let Some(next) = all.pop_if(|next| next.top[1] <= bottom) {
            open.push(next);
        }
        open.retain(|edge| edge.bottom[1] >= top);
        if open.is_empty() {
            if all.is_empty() {
                return;
            }
            continue;
        }
        let mut add = |[from, to]: [f32; 2]| {
            if to < 0.0 || from > last[0] + 1.0 {
                return;
            }
            let (from, to) = (from.max(0.0) as usize, to.min(last[0]) as usize);
            for (at, more) in [(from, 1), (to.max(from) + 1, -1)] {
                if let Some(count) = stretches.get_mut(row * (width + 1) + at.min(width)) {
                    *count += more;
                }
            }
        };
        open.iter().for_each(|edge| add(edge.within(top, bottom)));
        let middle = top + 0.5;
        let crossed = open.iter();
        let crossed = crossed.filter(|edge| edge.top[1] <= middle && edge.bottom[1] > middle);
        let mut crossed: Vec<f32> = crossed.map(|edge| edge.at(middle)).collect();
        crossed.sort_by(f32::total_cmp);
        crossed.as_chunks::<2>().0.iter().copied().for_each(add);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn way025_an_outline_with_many_corners_is_taken_or_refused() {
        let zigzag = |count: u16, high: f32| {
            let corner = |i| [f32::from(i) * 0.01, if i % 2 == 0 { 0.0 } else { high }];
            vec![(0..count).map(corner).collect::<Vec<_>>()]
        };
        let plane = |high, obstacles: &[_]| {
            PlaneMesh::with_cells([0.0; 2], [400.0, high], obstacles, 1.0, 1.0)
        };
        let mesh = plane(400.0, &zigzag(20_000, 400.0)).unwrap();
        let left = mesh.parts().flatten().map(|at| at[0]);
        assert!(left.fold(f32::INFINITY, f32::min) >= 200.0);
        let refused = plane(1_000.0, &zigzag(50_000, 1_000.0)).unwrap_err();
        assert_eq!(refused.code(), "limit_exceeded");
    }

    #[test]
    fn way025_many_outlines_cost_only_the_rows_that_they_pass() {
        // Small ones at the end of many rows: a look at each row for each of them takes minutes.
        let (wide, high) = (60_usize, 59_000_usize);
        let mut all = vec![0; (wide + 1) * high];
        for i in 0..33_000_u16 {
            let (x, y) = (f32::from(i % 50) + 0.25, high as f32 - 2.75);
            let outline = [[x, y], [x + 0.5, y], [x, y + 0.5]];
            stretch(&mut all, [wide, high], &outline, |p| p);
        }
        let (before, rows) = all.split_at((wide + 1) * (high - 3));
        assert!(before.iter().all(|count| *count == 0));
        let (row, after) = rows.split_at(wide + 1);
        assert!(after.iter().all(|count| *count == 0));
        // Each of the first 50 columns is covered by 660 outlines, each by its edges and its inside.
        let mut covered = 0;
        for (column, count) in row.iter().enumerate() {
            covered += count;
            assert_eq!(covered >= 660, column < 50, "{column}: {covered}");
        }
        assert_eq!(covered, 0);
    }
}
