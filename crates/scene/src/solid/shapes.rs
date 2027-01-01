//! Meshes of simple bodies, around the origin.

use std::f32::consts::{PI, TAU};

use glam::Vec3;

use super::Mesh;
use crate::error::SceneError;

/// Corners and triangles as they are collected.
#[derive(Default)]
struct Parts {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    /// Places in a picture.
    uvs: Vec<[f32; 2]>,
    triangles: Vec<[u32; 3]>,
}

impl Parts {
    /// Adds a corner and gives its number.
    fn corner(&mut self, position: [f32; 3], normal: [f32; 3], uv: [f32; 2]) -> u32 {
        self.positions.push(position);
        self.uvs.push(uv);
        self.normals.push(normal);
        self.positions.len() as u32 - 1
    }

    /// Adds a face with four corners against the clock, from the lower left on.
    fn quad(&mut self, corners: [[f32; 3]; 4], normal: [f32; 3]) {
        let [first, second, third, fourth] = corners;
        let a = self.corner(first, normal, [0.0, 1.0]);
        let b = self.corner(second, normal, [1.0, 1.0]);
        let c = self.corner(third, normal, [1.0, 0.0]);
        let d = self.corner(fourth, normal, [0.0, 0.0]);
        self.triangles.extend([[a, b, c], [a, c, d]]);
    }

    /// Adds the wall between two circles around y: `low` and `high` are radius and height.
    fn wall(&mut self, sides: u32, low: [f32; 2], high: [f32; 2]) {
        let slope = (low[0] - high[0]).atan2(high[1] - low[1]);
        let first = self.positions.len() as u32;
        for side in 0..=sides {
            let (sin, cos) = (TAU * side as f32 / sides as f32).sin_cos();
            let normal = [sin * slope.cos(), slope.sin(), cos * slope.cos()];
            let along = side as f32 / sides as f32;
            self.corner([sin * low[0], low[1], cos * low[0]], normal, [along, 1.0]);
            self.corner(
                [sin * high[0], high[1], cos * high[0]],
                normal,
                [along, 0.0],
            );
        }
        for side in 0..sides {
            let at = first + side * 2;
            // Where an end is a point, one of the two triangles has no area.
            if low[0] > 0.0 {
                self.triangles.push([at, at + 2, at + 3]);
            }
            if high[0] > 0.0 {
                self.triangles.push([at, at + 3, at + 1]);
            }
        }
    }

    /// Adds a disc around y at a height that looks up or down.
    fn disc(&mut self, sides: u32, radius: f32, height: f32, up: bool) {
        let normal = [0.0, if up { 1.0 } else { -1.0 }, 0.0];
        let middle = self.corner([0.0, height, 0.0], normal, [0.5; 2]);
        for side in 0..=sides {
            let (sin, cos) = (TAU * side as f32 / sides as f32).sin_cos();
            let down = if up { cos } else { -cos };
            let uv = [0.5 + sin / 2.0, 0.5 + down / 2.0];
            self.corner([sin * radius, height, cos * radius], normal, uv);
        }
        for side in 1..=sides {
            let (a, b) = (middle + side, middle + side + 1);
            self.triangles
                .push(if up { [middle, a, b] } else { [middle, b, a] });
        }
    }

    fn build(self) -> Result<Mesh, SceneError> {
        Mesh::new(self.positions, Some(self.normals), None, self.triangles)?.with_uvs(self.uvs)
    }
}

/// The number of sides of something round.
const SIDES: u32 = 40;
/// The sides of the coarser meshes of something round.
const FEWER: [u32; 3] = [20, 10, 6];

/// The mesh that `make` gives for a number of sides, with its coarser ones. `radius` is the largest
/// one of the body.
fn round(radius: f32, make: impl Fn(u32) -> Result<Mesh, SceneError>) -> Result<Mesh, SceneError> {
    let level = |sides: u32| {
        // The middle of a side is nearer to the axis than a corner.
        let off = radius.abs() * (1.0 - (PI / sides as f32).cos());
        Ok((off, make(sides)?))
    };
    let levels: Result<Vec<_>, SceneError> = FEWER.into_iter().map(level).collect();
    make(SIDES)?.with_levels(levels?)
}

impl Mesh {
    /// A box with these sizes along x, y and z.
    pub fn cuboid([x, y, z]: [f32; 3]) -> Result<Mesh, SceneError> {
        let (x, y, z) = (x / 2.0, y / 2.0, z / 2.0);
        let mut parts = Parts::default();
        parts.quad(
            [[-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z]],
            [0.0, 0.0, 1.0],
        );
        parts.quad(
            [[x, -y, -z], [-x, -y, -z], [-x, y, -z], [x, y, -z]],
            [0.0, 0.0, -1.0],
        );
        parts.quad(
            [[x, -y, z], [x, -y, -z], [x, y, -z], [x, y, z]],
            [1.0, 0.0, 0.0],
        );
        parts.quad(
            [[-x, -y, -z], [-x, -y, z], [-x, y, z], [-x, y, -z]],
            [-1.0, 0.0, 0.0],
        );
        parts.quad(
            [[-x, y, z], [x, y, z], [x, y, -z], [-x, y, -z]],
            [0.0, 1.0, 0.0],
        );
        parts.quad(
            [[-x, -y, -z], [x, -y, -z], [x, -y, z], [-x, -y, z]],
            [0.0, -1.0, 0.0],
        );
        parts.build()
    }

    /// A ball.
    pub fn ball(radius: f32) -> Result<Mesh, SceneError> {
        round(radius, |sides| Mesh::rough_ball(radius, sides, sides / 2))
    }

    /// A ball with fewer triangles: `sides` around and `rings` from pole to pole.
    pub(crate) fn rough_ball(radius: f32, sides: u32, rings: u32) -> Result<Mesh, SceneError> {
        let mut parts = Parts::default();
        for ring in 0..=rings {
            let (sin, cos) = (PI * ring as f32 / rings as f32).sin_cos();
            for side in 0..=sides {
                let (x, z) = (TAU * side as f32 / sides as f32).sin_cos();
                let normal = [x * sin, cos, z * sin];
                let uv = [side as f32 / sides as f32, ring as f32 / rings as f32];
                parts.corner(normal.map(|n| n * radius), normal, uv);
            }
        }
        let row = sides + 1;
        for ring in 0..rings {
            for side in 0..sides {
                let (a, b) = (ring * row + side, (ring + 1) * row + side);
                // At the poles one of the two triangles has no area.
                if ring > 0 {
                    parts.triangles.push([a, b, a + 1]);
                }
                if ring + 1 < rings {
                    parts.triangles.push([a + 1, b, b + 1]);
                }
            }
        }
        parts.build()
    }

    /// The half of a ball with the radius 1 over the floor of x and y, for a ball that is seen from
    /// z. Its outline has corners, but the area of a round one.
    pub(crate) fn dome(sides: u32, rings: u32) -> Result<Mesh, SceneError> {
        let turn = TAU / sides as f32;
        let grow = (PI / (sides as f32 / 2.0 * turn.sin())).sqrt();
        let mut parts = Parts::default();
        parts.corner([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0; 2]);
        for ring in 1..=rings {
            let (sin, cos) = (PI / 2.0 * ring as f32 / rings as f32).sin_cos();
            for side in 0..sides {
                let (y, x) = (turn * side as f32).sin_cos();
                let at = [x * sin * grow, y * sin * grow, cos];
                parts.corner(at, [x * sin, y * sin, cos], [0.0; 2]);
            }
        }
        for side in 0..sides {
            let next = (side + 1) % sides;
            parts.triangles.push([0, side + 1, next + 1]);
            for ring in 1..rings {
                let (inner, outer) = ((ring - 1) * sides + 1, ring * sides + 1);
                let [a, b] = [inner + side, inner + next];
                let [c, d] = [outer + side, outer + next];
                parts.triangles.extend([[a, c, b], [b, c, d]]);
            }
        }
        parts.build()
    }

    /// A cylinder that stands along y.
    pub fn cylinder(radius: f32, height: f32) -> Result<Mesh, SceneError> {
        Mesh::cone(radius, radius, height)
    }

    /// A body that stands along y with one radius below and another above; one of them can be 0.
    pub fn cone(below: f32, above: f32, height: f32) -> Result<Mesh, SceneError> {
        let (low, high) = (-height / 2.0, height / 2.0);
        round(below.max(above), |sides| {
            let mut parts = Parts::default();
            parts.wall(sides, [below, low], [above, high]);
            if above > 0.0 {
                parts.disc(sides, above, high, true);
            }
            if below > 0.0 {
                parts.disc(sides, below, low, false);
            }
            parts.build()
        })
    }

    /// An arrow from the origin along y.
    pub fn arrow(length: f32, radius: f32) -> Result<Mesh, SceneError> {
        let (head, neck) = (radius * 3.0, length * 0.75);
        round(head, |sides| {
            let mut parts = Parts::default();
            parts.disc(sides, radius, 0.0, false);
            parts.wall(sides, [radius, 0.0], [radius, neck]);
            parts.disc(sides, head, neck, false);
            parts.wall(sides, [head, neck], [0.0, length]);
            parts.build()
        })
    }

    /// A surface over the floor: `heights` in rows along z, each with one height for every place in
    /// `xs`, and a value from 0 to 1 for each. Both `xs` and `zs` grow. Both sides show. A height
    /// that is not finite leaves a hole.
    pub fn surface(
        xs: &[f32],
        zs: &[f32],
        heights: &[f32],
        values: &[f32],
    ) -> Result<Mesh, SceneError> {
        let (columns, rows) = (xs.len(), zs.len());
        if columns.min(rows) < 2 || columns.checked_mul(rows) != Some(heights.len()) {
            let reason = "a surface needs two rows of two values or more, all of one length";
            return Err(SceneError::BadShape { reason });
        }
        if values.len() != heights.len() {
            let reason = "a surface needs one value for each height";
            return Err(SceneError::BadShape { reason });
        }
        let height = |row: usize, column: usize| {
            heights
                .get(row * columns + column)
                .copied()
                .filter(|h| h.is_finite())
        };
        let mut parts = Parts::default();
        // Along one axis: from the place before to the place after, or from the end itself.
        let around = |places: &[f32], at: usize| {
            let (from, to) = (at.saturating_sub(1), (at + 1).min(places.len() - 1));
            (from, to, (places[to] - places[from]).max(f32::MIN_POSITIVE))
        };
        for (row, z) in zs.iter().enumerate() {
            let (before, after, deep) = around(zs, row);
            for (column, x) in xs.iter().enumerate() {
                let own = height(row, column).unwrap_or(0.0);
                let near = |row, column| height(row, column).unwrap_or(own);
                let (left, right, wide) = around(xs, column);
                let normal = [
                    (near(row, left) - near(row, right)) / wide,
                    1.0,
                    (near(before, column) - near(after, column)) / deep,
                ];
                let uv = [
                    column as f32 / (columns - 1) as f32,
                    row as f32 / (rows - 1) as f32,
                ];
                parts.corner([*x, own, *z], normal, uv);
            }
        }
        let at = |row: usize, column: usize| (row * columns + column) as u32;
        for row in 0..rows - 1 {
            for column in 0..columns - 1 {
                let (a, b) = ([row, column], [row, column + 1]);
                let (c, d) = ([row + 1, column], [row + 1, column + 1]);
                for triangle in [[a, c, b], [b, c, d]] {
                    if triangle.iter().all(|[r, c]| height(*r, *c).is_some()) {
                        parts.triangles.push(triangle.map(|[r, c]| at(r, c)));
                    }
                }
            }
        }
        let normals = parts
            .normals
            .iter()
            .map(|n| Vec3::from(*n).normalize_or(Vec3::Y).to_array())
            .collect();
        let values = values
            .iter()
            .map(|v| {
                if v.is_finite() {
                    v.clamp(0.0, 1.0)
                } else {
                    0.0
                }
            })
            .collect();
        let triangles = parts.triangles;
        let whole = triangles.len() == (columns - 1) * (rows - 1) * 2;
        let mesh = Mesh::new(parts.positions, Some(normals), Some(values), triangles)?;
        let mesh = mesh.with_uvs(parts.uvs)?;
        if !whole || columns * rows < LARGE {
            return Ok(mesh);
        }
        let grid = Grid {
            mesh: &mesh,
            columns,
            rows,
        };
        let levels = SKIPS.iter().filter(|skip| columns.min(rows) > *skip * 2);
        let levels: Result<Vec<_>, SceneError> = levels.map(|skip| grid.level(*skip)).collect();
        let mut levels = levels?;
        // Each is off by at least as much as the finer one.
        let mut last = 0.0_f32;
        for (off, _) in &mut levels {
            last = last.max(*off);
            *off = last;
        }
        mesh.with_levels(levels)
    }
}

/// From how many corners on a surface gets coarser meshes.
const LARGE: usize = 2_048;
/// Each of them uses only one of so many rows and columns.
const SKIPS: [usize; 5] = [2, 4, 8, 16, 32];

/// The mesh of a surface without holes.
struct Grid<'a> {
    mesh: &'a Mesh,
    columns: usize,
    rows: usize,
}

/// What a surface is at one place.
#[derive(Clone, Copy)]
struct Place {
    at: Vec3,
    normal: Vec3,
    value: f32,
}

impl Grid<'_> {
    fn place(&self, row: usize, column: usize) -> Place {
        let at = row * self.columns + column;
        let of = |all: &[[f32; 3]]| Vec3::from(all.get(at).copied().unwrap_or_default());
        Place {
            at: of(&self.mesh.positions),
            normal: of(&self.mesh.normals),
            value: self.mesh.values.get(at).copied().unwrap_or_default(),
        }
    }

    /// The mesh with every `skip`th row and column and the last ones, and how far it is off.
    fn level(&self, skip: usize) -> Result<(f32, Mesh), SceneError> {
        let kept = |count: usize| {
            let last = count - 1;
            let mut all: Vec<usize> = (0..last).step_by(skip).collect();
            all.push(last);
            all
        };
        let (rows, columns) = (kept(self.rows), kept(self.columns));
        let mut off = 0.0_f32;
        let pairs = |all: &[usize]| -> Vec<[usize; 2]> {
            let pairs = all.windows(2).filter_map(|own| own.try_into().ok());
            pairs.collect()
        };
        let across = pairs(&columns);
        for down in pairs(&rows) {
            for across in &across {
                off = off.max(self.off(down, *across));
            }
        }
        let corners = rows.iter().flat_map(|row| {
            let at = move |column: &usize| row * self.columns + column;
            columns.iter().map(at)
        });
        let corners: Vec<usize> = corners.collect();
        fn of<T: Copy>(all: &[T], corners: &[usize]) -> Vec<T> {
            corners
                .iter()
                .filter_map(|at| all.get(*at).copied())
                .collect()
        }
        let (wide, deep) = (columns.len() as u32, rows.len() as u32);
        let cells = (0..deep - 1).flat_map(|row| (0..wide - 1).map(move |own| row * wide + own));
        let two = |a: u32| [[a, a + wide, a + 1], [a + 1, a + wide, a + wide + 1]];
        let mesh = Mesh::new(
            of(&self.mesh.positions, &corners),
            Some(of(&self.mesh.normals, &corners)),
            Some(of(&self.mesh.values, &corners)),
            cells.flat_map(two).collect(),
        )?;
        Ok((off, mesh.with_uvs(of(&self.mesh.uvs, &corners))?))
    }

    /// How far the two triangles between two rows and two columns are from what lies between.
    fn off(&self, down: [usize; 2], across: [usize; 2]) -> f32 {
        let at = |row: usize, column: usize| self.place(down[row], across[column]);
        let [[a, b], [c, d]] = [[at(0, 0), at(0, 1)], [at(1, 0), at(1, 1)]];
        let size = (d.at - a.at) * Vec3::new(1.0, 0.0, 1.0);
        let long = size.length();
        let mut most = 0.0_f32;
        for row in down[0]..=down[1] {
            for column in across[0]..=across[1] {
                let own = self.place(row, column);
                let (u, v) = ((own.at.x - a.at.x) / size.x, (own.at.z - a.at.z) / size.z);
                let parts = if u + v <= 1.0 {
                    [(a, 1.0 - u - v), (b, u), (c, v)]
                } else {
                    [(d, u + v - 1.0), (b, 1.0 - v), (c, 1.0 - u)]
                };
                let (mut height, mut normal, mut value) = (0.0, Vec3::ZERO, 0.0);
                for (place, part) in parts {
                    height += place.at.y * part;
                    normal += place.normal * part;
                    value += place.value * part;
                }
                // Another color or light counts by how wide it smears.
                let look = (value - own.value)
                    .abs()
                    .max((normal - own.normal).length());
                most = most.max((height - own.at.y).abs()).max(look * long);
            }
        }
        most
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use glam::Vec3;

    use super::Mesh;

    /// Every triangle of a closed body looks away from the middle.
    #[test]
    fn scv020_the_faces_of_the_simple_bodies_look_outward() {
        let bodies = [
            Mesh::cuboid([1.0, 2.0, 3.0]),
            Mesh::ball(1.0),
            Mesh::cylinder(1.0, 2.0),
            Mesh::cone(1.0, 0.0, 2.0),
        ];
        for mesh in bodies.map(Result::unwrap) {
            for &triangle in &mesh.triangles {
                let [a, b, c] = triangle.map(|i| Vec3::from(mesh.positions[i as usize]));
                let direction = (b - a).cross(c - a);
                assert!(direction.dot(a + b + c) > 0.0, "{mesh:?} {triangle:?}");
                let normal = Vec3::from(mesh.normals[triangle[0] as usize]);
                assert!(direction.dot(normal) > 0.0, "{mesh:?} {triangle:?}");
            }
        }
    }

    #[test]
    fn scv020_a_surface_leaves_a_hole_where_a_height_is_missing() {
        let heights = [0.0, 1.0, 0.0, 0.0, f32::NAN, 0.0, 0.0, 0.0, 0.0];
        let at = [0.0, 1.0, 3.0];
        let whole = Mesh::surface(&at, &at, &[0.0; 9], &[0.0; 9]).unwrap();
        let mesh = Mesh::surface(&at, &at, &heights, &[0.5; 9]).unwrap();
        assert_eq!(whole.triangle_count(), 8);
        assert_eq!(mesh.triangle_count(), 2);
        assert!(Mesh::surface(&at, &at, &[0.0; 8], &[0.0; 8]).is_err());
    }

    #[test]
    fn spd010_a_surface_knows_how_far_its_coarser_meshes_are_off() {
        let places: Vec<f32> = (0..64_u8).map(|i| f32::from(i) * 0.1).collect();
        let made = |height: fn(f32, f32) -> f32| {
            let row = |z: &f32| places.iter().map(|x| height(*x, *z)).collect::<Vec<_>>();
            let heights: Vec<f32> = places.iter().flat_map(row).collect();
            Arc::new(Mesh::surface(&places, &places, &heights, &vec![0.5; 4_096]).unwrap())
        };
        // A flat slope loses nothing with the largest triangles.
        let slope = made(|x, z| x * 0.5 - z);
        assert!(slope.level_for(10.0).triangle_count() < 40);
        let hills = made(|x, z| x.sin() * z.cos());
        assert_eq!(hills.level_for(1_000.0).triangle_count(), 63 * 63 * 2);
        let few = hills.level_for(10.0).triangle_count();
        assert!(few < 63 * 63 * 2 && few > slope.level_for(10.0).triangle_count());
    }

    #[test]
    fn spd011_levels_go_from_the_finest_on() {
        let (cube, ball) = (Mesh::cuboid([1.0; 3]).unwrap(), Mesh::ball(1.0).unwrap());
        let levels = |offs: [f32; 2]| offs.map(|off| (off, cube.clone())).to_vec();
        assert!(ball.clone().with_levels(levels([0.2, 0.1])).is_err());
        assert!(ball.clone().with_levels(levels([-0.2, 0.1])).is_err());
        assert!(ball.clone().with_levels(levels([0.2, f32::NAN])).is_err());
        let ball = Arc::new(ball.with_levels(levels([0.1, 0.2])).unwrap());
        assert_eq!(ball.level_for(2.0).triangle_count(), 12);
        assert_eq!(ball.level_for(3.0).triangle_count(), ball.triangle_count());
    }

    #[test]
    fn spd011_a_level_follows_no_joint_that_the_mesh_does_not_need() {
        let follows = |joint: u16| {
            let places = vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
            let mesh = Mesh::new(places, None, None, vec![[0, 1, 2]]).unwrap();
            let weights = vec![[1.0, 0.0, 0.0, 0.0]; 3];
            mesh.with_skin(vec![[joint, 0, 0, 0]; 3], weights).unwrap()
        };
        assert!(follows(0).with_levels(vec![(0.1, follows(90))]).is_err());
        assert!(follows(90).with_levels(vec![(0.1, follows(0))]).is_ok());
        let bare = Mesh::cuboid([1.0; 3]).unwrap();
        assert!(follows(0).with_levels(vec![(0.1, bare)]).is_err());
    }
}
