//! How far a place is from an object.

use super::{Figure, Object2};

/// The place in the object's own coordinates.
fn own(object: &Object2, at: [f32; 2]) -> [f32; 2] {
    let [x, y] = [at[0] - object.at[0], at[1] - object.at[1]];
    let (sin, cos) = object.turn.sin_cos();
    [x * cos + y * sin, y * cos - x * sin]
}

/// The distance of a point from the line between `a` and `b`.
fn to_line([x, y]: [f32; 2], [ax, ay]: [f32; 2], [bx, by]: [f32; 2]) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let long = dx * dx + dy * dy;
    let t = if long > 0.0 {
        (((x - ax) * dx + (y - ay) * dy) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (x - ax - t * dx).hypot(y - ay - t * dy)
}

/// Whether a polygon contains a point, by the number of edges to its right.
pub(crate) fn contains(corners: &[[f32; 2]], [x, y]: [f32; 2]) -> bool {
    let mut inside = false;
    let mut last = corners.last().copied().unwrap_or_default();
    for &corner in corners {
        let ([ax, ay], [bx, by]) = (last, corner);
        if (ay > y) != (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax {
            inside = !inside;
        }
        last = corner;
    }
    inside
}

/// How far `at` is from the object, 0 within it. `None` if it is not finite.
pub(super) fn distance(object: &Object2, at: [f32; 2]) -> Option<f32> {
    let at = own(object, at);
    let of_box = |width: f32, height: f32| {
        let (x, y) = (at[0].abs() - width / 2.0, at[1].abs() - height / 2.0);
        x.max(0.0).hypot(y.max(0.0))
    };
    let distance = match &object.figure {
        Figure::Circle { radius } => (at[0].hypot(at[1]) - radius).max(0.0),
        Figure::Box { width, height, .. } | Figure::Sprite { width, height, .. } => {
            of_box(*width, *height)
        }
        Figure::Polygon(polygon) if contains(polygon.corners(), at) => 0.0,
        Figure::Polygon(polygon) => {
            let corners = polygon.corners();
            let next = corners.iter().cycle().skip(1);
            corners
                .iter()
                .zip(next)
                .map(|(a, b)| to_line(at, *a, *b))
                .fold(f32::INFINITY, f32::min)
        }
        Figure::Line { points, width } => {
            let nearest = points
                .windows(2)
                .filter_map(|pair| Some(to_line(at, *pair.first()?, *pair.last()?)))
                .fold(f32::INFINITY, f32::min);
            (nearest - width / 2.0).max(0.0)
        }
        Figure::Tiles(tiles) => {
            let [wide, high] = tiles.cell();
            let cell = [(at[0] / wide).floor() as i64, (at[1] / high).floor() as i64];
            tiles.lies(cell).map(|_| 0.0)?
        }
        Figure::Sparks(_) => return None,
    };
    distance.is_finite().then_some(distance)
}
