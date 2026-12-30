//! Ways through points: their corners, their length, and the areas that they go around.

/// The straight parts of a round corner.
const CORNER: usize = 6;
/// The cosine of the turn from which on a point is a corner and not part of a curve: 30 degrees.
const TURN: f32 = 0.866;
/// The most points of an edge whose crossings are looked for.
const EDGE: usize = 600;

fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn toward(a: [f32; 2], b: [f32; 2], share: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * share, a[1] + (b[1] - a[1]) * share]
}

pub(in super::super) fn length(points: &[[f32; 2]]) -> f32 {
    points.windows(2).map(|p| apart(p[0], p[1])).sum()
}

/// The point this far before the end of a way, or its start.
pub(in super::super) fn before_end(points: &[[f32; 2]], far: f32) -> [f32; 2] {
    let mut rest = far;
    for part in points.windows(2).rev() {
        let long = apart(part[0], part[1]);
        if long >= rest && long > 0.0 {
            return toward(part[1], part[0], rest / long);
        }
        rest -= long;
    }
    points.first().copied().unwrap_or_default()
}

pub(super) fn without_repeats(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut out = points.to_vec();
    out.dedup();
    if out.len() == 1 {
        out.push(out[0]);
    }
    out
}

/// The way without this much at its start and at its end.
pub(super) fn cut(points: &[[f32; 2]], cuts: [f32; 2]) -> Vec<[f32; 2]> {
    let mut way = points.to_vec();
    for far in [cuts[1], cuts[0]] {
        if far > 0.0 && way.len() > 1 {
            let end = before_end(&way, far);
            let mut rest = far;
            while let [.., a, b] = way.as_slice() {
                let long = apart(*a, *b);
                if long >= rest || way.len() == 2 {
                    break;
                }
                rest -= long;
                way.pop();
            }
            way.pop();
            way.push(end);
        }
        way.reverse();
    }
    way
}

/// The way with points added, so that none are farther apart than `step`.
pub(super) fn resampled(points: &[[f32; 2]], step: f32) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = points.first().copied().into_iter().collect();
    for part in points.windows(2) {
        let parts = (apart(part[0], part[1]) / step).ceil().max(1.0) as usize;
        out.extend((1..=parts).map(|at| toward(part[0], part[1], at as f32 / parts as f32)));
    }
    out
}

/// The way with round corners. The corners of a closed one are not repeated at its end.
pub(super) fn rounded(points: &[[f32; 2]], closed: bool, radius: f32) -> Vec<[f32; 2]> {
    let len = points.len();
    if radius <= 0.0 || len < 3 {
        return points.to_vec();
    }
    let mut out = Vec::with_capacity(len * (CORNER + 1));
    for (at, &corner) in points.iter().enumerate() {
        if !closed && (at == 0 || at == len - 1) {
            out.push(corner);
            continue;
        }
        let (before, after) = (points[(at + len - 1) % len], points[(at + 1) % len]);
        if !is_corner(before, corner, after) {
            out.push(corner);
            continue;
        }
        let from = |to: [f32; 2]| {
            let long = apart(corner, to).max(f32::MIN_POSITIVE);
            toward(corner, to, (radius / long).min(0.5))
        };
        let (from, to) = (from(before), from(after));
        out.extend((0..=CORNER).map(|step| {
            let t = step as f32 / CORNER as f32;
            let s = 1.0 - t;
            [0, 1].map(|i| s * s * from[i] + 2.0 * s * t * corner[i] + t * t * to[i])
        }));
    }
    out
}

fn is_corner(before: [f32; 2], at: [f32; 2], after: [f32; 2]) -> bool {
    let (a, b) = (apart(before, at), apart(at, after));
    if a == 0.0 || b == 0.0 {
        return false;
    }
    let [ax, ay] = [(at[0] - before[0]) / a, (at[1] - before[1]) / a];
    let [bx, by] = [(after[0] - at[0]) / b, (after[1] - at[1]) / b];
    ax * bx + ay * by < TURN
}

/// The parts of a way from corner to corner, or all of it if there are more than `most`.
pub(super) fn between_corners(points: &[[f32; 2]], most: usize) -> Vec<&[[f32; 2]]> {
    let mut out = Vec::new();
    let mut start = 0;
    for (at, three) in points.windows(3).enumerate() {
        if is_corner(three[0], three[1], three[2]) {
            out.push(&points[start..=at + 1]);
            start = at + 1;
            if out.len() >= most {
                return vec![points];
            }
        }
    }
    out.push(&points[start..]);
    out
}

/// At most `most` of these points, evenly chosen.
pub(super) fn thinned(points: &[[f32; 2]], most: usize) -> Vec<[f32; 2]> {
    let step = points.len().div_ceil(most).max(1);
    points.iter().step_by(step).copied().collect()
}

/// Where two lines cross, as a share of the first one; touching does not count.
fn crossing(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> Option<f64> {
    let side = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    let (from, to) = (side(c, d, a), side(c, d, b));
    (from * to < 0.0 && side(a, b, c) * side(a, b, d) < 0.0).then(|| from / (from - to))
}

/// The areas that a closed line goes around, none of which crosses itself: where the line crosses
/// itself, the loop between is an area of its own.
pub(super) fn loops(points: &[[f32; 2]]) -> Vec<Vec<[f32; 2]>> {
    let mut points = thinned(points, EDGE);
    points.dedup();
    if points.len() > 1 && points.first() == points.last() {
        points.pop();
    }
    let mut all: Vec<Vec<[f64; 2]>> = Vec::new();
    let Some(first) = points.first().copied() else {
        return Vec::new();
    };
    let mut open: Vec<[f64; 2]> = vec![first.map(f64::from)];
    for to in points[1..].iter().chain([&first]).map(|p| p.map(f64::from)) {
        while let Some(from) = open.last().copied() {
            let others = open.windows(2).enumerate();
            let hits = others.filter_map(|(at, p)| Some((at, crossing(from, to, p[0], p[1])?)));
            let Some((at, share)) = hits.min_by(|a, b| a.1.total_cmp(&b.1)) else {
                break;
            };
            let cross = [0, 1].map(|i| from[i] + (to[i] - from[i]) * share);
            let mut area = open.split_off(at + 1);
            area.push(cross);
            all.push(area);
            open.push(cross);
        }
        open.push(to);
    }
    open.pop();
    all.push(open);
    all.retain(|area| area.len() > 2 && size(area) > 0.25);
    all.into_iter()
        .map(|area| area.into_iter().map(|p| p.map(|v| v as f32)).collect())
        .collect()
}

fn size(area: &[[f64; 2]]) -> f64 {
    let next = area.iter().cycle().skip(1);
    let twice: f64 = area
        .iter()
        .zip(next)
        .map(|(a, b)| a[0] * b[1] - a[1] * b[0])
        .sum();
    twice.abs() / 2.0
}
