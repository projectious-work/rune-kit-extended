//! Filled polygons, split into triangles once.

use crate::error::{SceneError, check};

/// The most corners of one polygon.
pub const MAX_CORNERS: usize = 512;

/// A polygon without crossing edges and holes.
#[derive(Clone, Debug, PartialEq)]
pub struct Polygon {
    corners: Vec<[f32; 2]>,
    triangles: Vec<[u32; 3]>,
}

/// Twice the area to the side of `c` from the way `a` to `b`.
fn side(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

impl Polygon {
    /// A polygon from its corners in order, in either direction.
    pub fn new(corners: Vec<[f32; 2]>) -> Result<Polygon, SceneError> {
        check(corners.as_flattened(), "a polygon")?;
        if corners.len() > MAX_CORNERS {
            let (what, limit) = ("corners of a polygon", MAX_CORNERS);
            return Err(SceneError::TooMany { what, limit });
        }
        let next = corners.iter().cycle().skip(1);
        let area: f32 = corners
            .iter()
            .zip(next)
            .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
            .sum();
        if corners.len() < 3 || area == 0.0 {
            let reason = "a polygon needs three corners and an area";
            return Err(SceneError::BadShape { reason });
        }
        let triangles = split(&corners, area.signum());
        Ok(Polygon { corners, triangles })
    }

    /// Its corners in order.
    pub fn corners(&self) -> &[[f32; 2]] {
        &self.corners
    }

    pub(crate) fn triangles(&self) -> &[[u32; 3]] {
        &self.triangles
    }
}

/// Cuts one ear after the other. Crossing edges leave no ear; then the rest is cut anyway.
fn split(corners: &[[f32; 2]], turn: f32) -> Vec<[u32; 3]> {
    let at = |i: usize| corners.get(i).copied().unwrap_or_default();
    let mut left: Vec<usize> = (0..corners.len()).collect();
    let mut triangles = Vec::with_capacity(corners.len());
    while left.len() > 3 {
        let count = left.len();
        let around = |i: usize| {
            let own = |i: usize| left.get(i % count).copied().unwrap_or_default();
            [own(i + count - 1), own(i), own(i + 1)]
        };
        let is_ear = |i: &usize| {
            let ear = around(*i);
            let [a, b, c] = ear.map(at);
            let inside = |p: [f32; 2]| {
                [side(a, b, p), side(b, c, p), side(c, a, p)]
                    .iter()
                    .all(|s| s * turn > 0.0)
            };
            side(a, b, c) * turn > 0.0 && !left.iter().any(|i| !ear.contains(i) && inside(at(*i)))
        };
        let ear = (0..count).find(is_ear).unwrap_or(0);
        triangles.push(around(ear).map(|i| i as u32));
        left.remove(ear);
    }
    if let [a, b, c] = left[..] {
        triangles.push([a, b, c].map(|i| i as u32));
    }
    triangles
}

#[cfg(test)]
mod tests {
    use super::{Polygon, side};

    #[test]
    fn scv002_the_triangles_of_a_polygon_fill_its_area() {
        // An L in both directions: its inner corner must not be cut across.
        let mut corners = vec![
            [0.0, 0.0],
            [4.0, 0.0],
            [4.0, 1.0],
            [1.0, 1.0],
            [1.0, 4.0],
            [0.0, 4.0],
        ];
        for _ in 0..2 {
            let polygon = Polygon::new(corners.clone()).unwrap();
            let at = |i: u32| polygon.corners[i as usize];
            let areas = polygon.triangles.iter().map(|t| {
                let [a, b, c] = t.map(at);
                side(a, b, c).abs() / 2.0
            });
            assert_eq!(areas.sum::<f32>(), 7.0);
            corners.reverse();
        }
        assert!(Polygon::new(vec![[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]]).is_err());
        assert!(Polygon::new(vec![[0.0, 0.0]; 600]).is_err());
    }
}
