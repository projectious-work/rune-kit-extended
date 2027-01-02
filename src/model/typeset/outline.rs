//! Outlines as areas with straight edges, and lines as the areas that their pen covers.

use rune_kit_extended_tex::drawing::{Path, Pen, Segment, Transform};

use super::cut::{Point, Region};

/// How far a straight edge may lie beside the curve it stands for, in points. A page shows at up
/// to eight times its size.
const NEAR: f64 = 0.01;
/// The most points of one outline.
const MOST_POINTS: usize = 100_000;
/// The most dashes of one line.
const MOST_DASHES: usize = 20_000;

/// The straight pieces of an outline: each with whether it comes back to its beginning.
pub(super) fn flattened(path: &[Segment], at: &Transform) -> Vec<(Vec<Point>, bool)> {
    let mut out: Vec<(Vec<Point>, bool)> = Vec::new();
    let mut count = 0;
    let mut begin = [0.0; 2];
    for segment in path {
        let fresh =
            !matches!(segment, Segment::Move(_)) && out.last().is_none_or(|(_, closed)| *closed);
        if fresh {
            out.push((vec![begin], false));
        }
        match segment {
            Segment::Move(p) => {
                begin = at.apply(*p);
                out.push((vec![begin], false));
            }
            Segment::Line(p) => {
                if let Some((points, _)) = out.last_mut() {
                    points.push(at.apply(*p));
                }
            }
            Segment::Curve(a, b, c) => {
                let Some((points, _)) = out.last_mut() else {
                    continue;
                };
                let from = points.last().copied().unwrap_or(begin);
                let before = points.len();
                curve([from, at.apply(*a), at.apply(*b), at.apply(*c)], points);
                count += points.len() - before;
            }
            Segment::Close => {
                if let Some((points, closed)) = out.last_mut() {
                    begin = points[0];
                    *closed = true;
                }
            }
        }
        count += 1;
        if count > MOST_POINTS {
            break;
        }
    }
    out.retain(|(points, closed)| points.len() > 1 || *closed);
    out
}

fn curve([a, b, c, d]: [Point; 4], out: &mut Vec<Point>) {
    let bend =
        |p: Point, q: Point, r: Point| (p[0] - 2.0 * q[0] + r[0]).hypot(p[1] - 2.0 * q[1] + r[1]);
    let most = bend(a, b, c).max(bend(b, c, d));
    let steps = (0.75 * most / NEAR).sqrt().ceil().clamp(1.0, 200.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "1 to 200"
    )]
    let steps = steps as u32;
    for i in 1..=steps {
        let t = f64::from(i) / f64::from(steps);
        let u = 1.0 - t;
        let mix = |k: usize| {
            u * u * u * a[k] + 3.0 * u * u * t * b[k] + 3.0 * u * t * t * c[k] + t * t * t * d[k]
        };
        out.push([mix(0), mix(1)]);
    }
}

/// A filled outline as an area.
pub(super) fn area(path: &[Segment], at: &Transform, even_odd: bool) -> Region {
    let parts = flattened(path, at);
    Region {
        parts: parts.into_iter().map(|(points, _)| points).collect(),
        even_odd,
    }
}

/// The way back from straight pieces to an outline.
pub(super) fn path_of(region: &Region) -> Path {
    let mut out = Path::new();
    for part in &region.parts {
        for (i, p) in part.iter().enumerate() {
            out.push(if i == 0 {
                Segment::Move(*p)
            } else {
                Segment::Line(*p)
            });
        }
        out.push(Segment::Close);
    }
    out
}

/// The area that a pen covers along a line. All its parts turn the same way, so that they add up.
pub(super) fn covered(path: &[Segment], pen: &Pen) -> Region {
    let mut region = Region::default();
    let half = pen.width.max(0.0) / 2.0;
    for (points, closed) in flattened(path, &Transform::SAME) {
        for (points, closed) in dashed(points, closed, pen) {
            line(&points, closed, half, pen, &mut region.parts);
        }
        if region.parts.len() > MOST_POINTS {
            break;
        }
    }
    region
}

fn dashed(mut points: Vec<Point>, closed: bool, pen: &Pen) -> Vec<(Vec<Point>, bool)> {
    let round: f64 = pen.dashes.iter().sum();
    let valid = pen.dashes.iter().all(|d| *d >= 0.0 && d.is_finite());
    if !valid || round <= 1e-4 {
        return vec![(points, closed)];
    }
    if closed {
        points.push(points[0]);
    }
    let mut left = pen.offset.rem_euclid(2.0 * round);
    let mut turn = 0;
    let length = |turn: usize| pen.dashes[turn % pen.dashes.len()];
    while left >= length(turn) {
        left -= length(turn);
        turn += 1;
    }
    let mut rest = length(turn) - left;
    let mut out = Vec::new();
    let mut now = if turn.is_multiple_of(2) {
        vec![points[0]]
    } else {
        Vec::new()
    };
    for pair in points.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        let mut done = 0.0;
        while long - done > rest && out.len() < MOST_DASHES {
            done += rest;
            let share = done / long;
            let p = [a[0] + share * (b[0] - a[0]), a[1] + share * (b[1] - a[1])];
            if turn.is_multiple_of(2) {
                now.push(p);
                out.push((std::mem::take(&mut now), false));
            } else {
                now = vec![p];
            }
            turn += 1;
            rest = length(turn);
        }
        rest -= long - done;
        if turn.is_multiple_of(2) {
            now.push(b);
        }
    }
    if now.len() > 1 {
        out.push((now, false));
    }
    out
}

fn line(points: &[Point], closed: bool, half: f64, pen: &Pen, out: &mut Vec<Vec<Point>>) {
    let mut points = points.to_vec();
    points.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9);
    if closed && points.len() > 1 && points.first() != points.last() {
        points.push(points[0]);
    }
    if points.len() < 2 {
        if pen.cap == 1 {
            out.push(disc(points[0], half));
        }
        return;
    }
    let ways: Vec<Point> = points
        .windows(2)
        .map(|w| {
            let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            let long = d[0].hypot(d[1]).max(1e-12);
            [d[0] / long * half, d[1] / long * half]
        })
        .collect();
    let last = ways.len() - 1;
    for (i, (w, [x, y])) in points.windows(2).zip(&ways).enumerate() {
        let (mut a, mut b) = (w[0], w[1]);
        if pen.cap == 2 && !closed {
            if i == 0 {
                a = [a[0] - x, a[1] - y];
            }
            if i == last {
                b = [b[0] + x, b[1] + y];
            }
        }
        out.push(vec![
            [a[0] + y, a[1] - x],
            [b[0] + y, b[1] - x],
            [b[0] - y, b[1] + x],
            [a[0] - y, a[1] + x],
        ]);
    }
    for i in 1..points.len() - 1 {
        corner(points[i], ways[i - 1], ways[i], half, pen, out);
    }
    if closed {
        corner(points[0], ways[last], ways[0], half, pen, out);
    } else if pen.cap == 1 {
        out.extend([points[0], points[last + 1]].map(|p| disc(p, half)));
    }
}

/// Fills the gap on the outer side of a corner.
fn corner(p: Point, a: Point, b: Point, half: f64, pen: &Pen, out: &mut Vec<Vec<Point>>) {
    let turn = a[0] * b[1] - a[1] * b[0];
    let along = a[0] * b[0] + a[1] * b[1];
    let square = half * half;
    if turn.abs() < 1e-9 * square && along > 0.0 {
        return;
    }
    if pen.join == 1 {
        out.push(disc(p, half));
        return;
    }
    let side = if turn > 0.0 { 1.0 } else { -1.0 };
    let from = [p[0] + side * a[1], p[1] - side * a[0]];
    let to = [p[0] + side * b[1], p[1] - side * b[0]];
    let mut part = vec![p, from];
    // The length of a sharp corner in widths is 1 / sin of half the angle between the lines.
    let sine = ((1.0 + along / square) / 2.0).max(0.0).sqrt();
    if pen.join == 0 && sine > 1e-6 && 1.0 / sine <= pen.miter.max(1.0) {
        let middle = [from[0] + to[0] - 2.0 * p[0], from[1] + to[1] - 2.0 * p[1]];
        let long = middle[0].hypot(middle[1]).max(1e-12);
        let reach = half / sine / long;
        part.push([p[0] + middle[0] * reach, p[1] + middle[1] * reach]);
    }
    part.push(to);
    if side < 0.0 {
        part.reverse();
    }
    out.push(part);
}

/// A circle as straight edges, which turns as the parts of a line do.
pub(super) fn disc(middle: Point, size: f64) -> Vec<Point> {
    let n = (std::f64::consts::PI * (size / (2.0 * NEAR)).sqrt()).clamp(8.0, 200.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "8 to 200"
    )]
    let n = n.ceil() as u32;
    (0..n)
        .map(|i| {
            let (s, c) = (f64::from(i) * std::f64::consts::TAU / f64::from(n)).sin_cos();
            [middle[0] + size * c, middle[1] + size * s]
        })
        .collect()
}
