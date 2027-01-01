//! Navigation meshes for worlds seen from above.

use rerecast::{AreaType, CompactHeightfield};

use super::{Ground, Link, NavMesh, NoPath, Query, Walker};
use crate::SimError;

/// The most corners of all obstacles of a [`PlaneMesh`].
const MAX_CORNERS: usize = 100_000;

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
        if !all.chain(&low).chain(&high).all(|n| n.is_finite())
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
        let walker = Walker {
            cell,
            ..Walker::new(radius, cell * 4.0)
        };
        let mesh = super::ground::build(
            &ground,
            &walker,
            Some(|field: &mut CompactHeightfield| {
                for outline in obstacles {
                    block(field, outline);
                }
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

/// Blocks the cells inside an outline and those that its edges touch.
fn block(field: &mut CompactHeightfield, outline: &[[f32; 2]]) {
    let (width, cell) = (usize::from(field.width), field.cell_size);
    let origin = [field.aabb.min.x, field.aabb.min.z];
    let last = [field.width, field.height].map(|n| f32::from(n) - 1.0);
    let edges: Vec<_> = outline
        .iter()
        .zip(outline.iter().cycle().skip(1))
        .map(|(a, b)| [a, b].map(|p| [(p[0] - origin[0]) / cell, (p[1] - origin[1]) / cell]))
        .collect();
    let (first, end) = edges
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |r, [a, _]| {
            (r.0.min(a[1]), r.1.max(a[1]))
        });
    if edges.is_empty() || end < 0.0 || first > last[1] + 1.0 {
        return;
    }
    let mut spans = Vec::new();
    for row in first.max(0.0) as usize..=end.min(last[1]) as usize {
        let (top, bottom) = (row as f32, row as f32 + 1.0);
        let middle = top + 0.5;
        let mut crossed = Vec::new();
        for [a, b] in &edges {
            // The part of the edge within this row.
            let part = |y: f32| a[0] + (b[0] - a[0]) * ((y - a[1]) / (b[1] - a[1]));
            let (up, down) = if a[1] <= b[1] { (a, b) } else { (b, a) };
            if up[1] > bottom || down[1] < top {
                continue;
            }
            let ends = if up[1] == down[1] {
                [a[0], b[0]]
            } else {
                [part(up[1].max(top)), part(down[1].min(bottom))]
            };
            spans.push((row, ends[0].min(ends[1]), ends[0].max(ends[1])));
            if (up[1] > middle) != (down[1] > middle) {
                crossed.push(part(middle));
            }
        }
        crossed.sort_by(f32::total_cmp);
        let (pairs, _) = crossed.as_chunks::<2>();
        spans.extend(pairs.iter().map(|[a, b]| (row, *a, *b)));
    }
    for (row, from, to) in spans {
        if to < 0.0 || from > last[0] + 1.0 {
            continue;
        }
        for column in from.max(0.0) as usize..=to.min(last[0]) as usize {
            let Some(own) = field.cells.get(row * width + column) else {
                continue;
            };
            let first = own.index() as usize;
            let own = first..first + usize::from(own.count());
            for area in field.areas.get_mut(own).into_iter().flatten() {
                *area = AreaType::NOT_WALKABLE;
            }
        }
    }
}
