//! Curves as points: what kinds of drawings need to lead their lines.

/// The most points of one curve.
const MOST: usize = 160;

/// How many pieces a curve about as long as this gets, so that no corner shows.
fn pieces(long: f32) -> usize {
    ((long / 4.0).ceil() as usize).clamp(8, MOST)
}

fn length(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// The points of a cubic curve from `from` to `to`, which `lead` and `trail` pull towards them.
pub fn bezier(from: [f32; 2], lead: [f32; 2], trail: [f32; 2], to: [f32; 2]) -> Vec<[f32; 2]> {
    let count = pieces(length(from, lead) + length(lead, trail) + length(trail, to));
    let at = |step: usize| {
        let t = step as f32 / count as f32;
        let u = 1.0 - t;
        let [a, b, c, d] = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        [0, 1].map(|i| a * from[i] + b * lead[i] + c * trail[i] + d * to[i])
    };
    (0..=count).map(at).collect()
}

/// A curve that leaves the straight way from `from` to `to` by `degrees` and arrives by as many:
/// to the left of the way as one walks it for a positive number, to the right for a negative one.
pub fn bow(from: [f32; 2], to: [f32; 2], degrees: f32) -> Vec<[f32; 2]> {
    let long = length(from, to);
    if degrees == 0.0 || long <= f32::EPSILON {
        return vec![from, to];
    }
    let way = (to[1] - from[1]).atan2(to[0] - from[0]);
    let turn = degrees.clamp(-90.0, 90.0).to_radians();
    // With this pull the curve is close to the arc of a circle.
    let pull = long * 4.0 / 3.0 * (turn.abs() / 2.0).tan() / (2.0 * turn.abs().sin());
    let toward =
        |at: [f32; 2], angle: f32| [at[0] + pull * angle.cos(), at[1] + pull * angle.sin()];
    let lead = toward(from, way - turn);
    let trail = toward(to, way + std::f32::consts::PI + turn);
    bezier(from, lead, trail, to)
}

/// Part of an ellipse around `at`. Angles in degrees: 0 points to the right, 90 up, as in
/// mathematics.
pub fn arc(at: [f32; 2], radii: [f32; 2], start: f32, end: f32) -> Vec<[f32; 2]> {
    let turn = (end - start).to_radians();
    let count = pieces(turn.abs() * radii[0].max(radii[1]));
    let point = |step: usize| {
        let angle = start.to_radians() + turn * step as f32 / count as f32;
        [
            at[0] + radii[0] * angle.cos(),
            at[1] - radii[1] * angle.sin(),
        ]
    };
    (0..=count).map(point).collect()
}

/// A line with its corners rounded by `radius`, less where a part is short.
pub fn corners(points: &[[f32; 2]], radius: f32) -> Vec<[f32; 2]> {
    let toward = |a: [f32; 2], b: [f32; 2], by: f32| {
        let share = by / length(a, b).max(f32::EPSILON);
        [0, 1].map(|i| a[i] + (b[i] - a[i]) * share)
    };
    let mut out: Vec<[f32; 2]> = points.first().copied().into_iter().collect();
    for part in points.windows(3) {
        let [a, corner, b] = [part[0], part[1], part[2]];
        let by = radius
            .min(length(a, corner) / 2.0)
            .min(length(corner, b) / 2.0);
        let (start, end) = (toward(corner, a, by), toward(corner, b, by));
        // The pull with which a cubic curve comes closest to a quarter of a circle.
        let near = by * 0.552;
        let (lead, trail) = (toward(start, corner, near), toward(end, corner, near));
        out.extend(bezier(start, lead, trail, end));
    }
    if points.len() > 1 {
        out.extend(points.last());
    }
    out
}

/// The point halfway along a line, and the direction there as a vector of length one.
pub fn middle(points: &[[f32; 2]]) -> ([f32; 2], [f32; 2]) {
    part_way(points, 0.5)
}

/// Whether the straight way between two points comes into a box.
pub(super) fn runs_into(from: [f32; 2], to: [f32; 2], rect: [f32; 4]) -> bool {
    // The part of the way that is within both strips whose common part is the box.
    let (mut first, mut last) = (0.0_f32, 1.0_f32);
    for i in [0, 1] {
        let (low, high) = (rect[i] - from[i], rect[i] + rect[i + 2] - from[i]);
        let way = to[i] - from[i];
        if way.abs() < 1e-6 {
            if low > 0.0 || high < 0.0 {
                return false;
            }
        } else {
            let (a, b) = (low / way, high / way);
            first = first.max(a.min(b));
            last = last.min(a.max(b));
        }
    }
    first <= last
}

/// Whether a line comes into a box.
pub(super) fn crosses_box(line: &[[f32; 2]], rect: [f32; 4]) -> bool {
    line.windows(2).any(|p| runs_into(p[0], p[1], rect))
}

/// Like [`middle`], after a share of its length from 0 to 1.
pub(super) fn part_way(points: &[[f32; 2]], share: f32) -> ([f32; 2], [f32; 2]) {
    let whole: f32 = points.windows(2).map(|p| length(p[0], p[1])).sum();
    let mut left = whole * share;
    for part in points.windows(2) {
        let long = length(part[0], part[1]);
        if long >= left && long > f32::EPSILON {
            let share = left / long;
            let at = [0, 1].map(|i| part[0][i] + (part[1][i] - part[0][i]) * share);
            return (at, [0, 1].map(|i| (part[1][i] - part[0][i]) / long));
        }
        left -= long;
    }
    (points.first().copied().unwrap_or_default(), [1.0, 0.0])
}

/// How many digits a number needs after its point, at most two.
pub(super) fn decimals(value: f64) -> usize {
    let exact = |power: f64| {
        let near = (value * power).round() / power;
        (near - value).abs() < 1e-9 * value.abs().max(1.0)
    };
    match (exact(1.0), exact(10.0)) {
        (true, _) => 0,
        (_, true) => 1,
        _ => 2,
    }
}
