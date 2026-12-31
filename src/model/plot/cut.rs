//! Cuts a line close to the plot, in 64-bit arithmetic.
//!
//! Zoomed far into sparse data, a sample beside the window is millions of points away. Moving such
//! a point to a bound without moving it along the line would change the line's slope, and Rune
//! drops a dashed stroke that is too long. So a line is cut where it leaves a margin around the
//! plot, at the point it really passes there.

/// How far outside the plot a line may reach. Far enough that a sample just beyond an edge keeps
/// its own position, near enough that any stroke stays well within what Rune draws.
pub(super) const MARGIN: f64 = 1_000.0;

/// The point at `t` of the way from `a` to `b`.
fn between(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// The part of a line with increasing x between `left` and `right`.
fn cut_x(points: &[[f64; 2]], left: f64, right: f64) -> Vec<[f64; 2]> {
    let inside = |p: [f64; 2]| p[0] >= left && p[0] <= right;
    let mut out: Vec<[f64; 2]> = points
        .iter()
        .take(1)
        .copied()
        .filter(|&p| inside(p))
        .collect();
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        for edge in [left, right] {
            if a[0] < edge && edge < b[0] {
                let [_, y] = between(a, b, (edge - a[0]) / (b[0] - a[0]));
                out.push([edge, y]);
            }
        }
        if inside(b) {
            out.push(b);
        }
    }
    out
}

/// The line with every y kept between `top` and `bottom`: where it leaves that band it gets a
/// corner and runs along the bound, out of sight, until it comes back. It stays one line.
fn clamp_y(points: &[[f64; 2]], top: f64, bottom: f64) -> Vec<[f64; 2]> {
    let held = |[x, y]: [f64; 2]| [x, y.clamp(top, bottom)];
    let mut out: Vec<[f64; 2]> = points.iter().take(1).map(|&p| held(p)).collect();
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let mut crossings = [top, bottom].map(|edge| {
            let crosses = (a[1] - edge) * (b[1] - edge) < 0.0;
            crosses.then(|| ((edge - a[1]) / (b[1] - a[1]), edge))
        });
        // A line going up meets the bottom bound first.
        if a[1] > b[1] {
            crossings.reverse();
        }
        for (t, edge) in crossings.into_iter().flatten() {
            let [x, _] = between(a, b, t);
            out.push([x, edge]);
        }
        out.push(held(b));
    }
    out
}

/// The corners to draw for a line through `points`, whose x does not decrease, on a plot of this
/// size.
pub(super) fn cut(points: &[[f64; 2]], width: f32, height: f32) -> Vec<[f32; 2]> {
    let along = cut_x(points, -MARGIN, f64::from(width) + MARGIN);
    clamp_y(&along, -MARGIN, f64::from(height) + MARGIN)
        .into_iter()
        .map(|[x, y]| [x as f32, y as f32])
        .collect()
}
