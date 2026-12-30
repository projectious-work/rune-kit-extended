//! Pen lines whose width follows the pressure of the pen or the speed of the hand.
//!
//! A pen line becomes areas that lie over each other a little. Each goes on in one direction only,
//! so that its edge cannot cross itself: where the line turns back, the next area begins.

use std::f32::consts::{FRAC_PI_2, PI};

use super::element::PenLine;

/// The width without any pressure, as a multiple of the width of the element.
const THIN: f32 = 0.9;
/// What full pressure adds to it.
const PRESSED: f32 = 2.4;
/// How much of the way to the next point the line follows at once; the rest takes the tremor out.
const FOLLOW: f32 = 0.65;
/// The room between two points from which on none of them is tremor, in points.
const WIDE: f32 = 16.0;
/// How fast the width follows the pressure, as a share for each point.
const YIELD: f32 = 0.35;
/// How fast what counts as usual speed changes, as a share for each point.
const USUAL: f32 = 0.05;
/// The most points of the middle of a line.
const MOST: usize = 4_000;
/// The room between two points of a curve, in points.
const STEP: f32 = 4.0;
/// The most points that are added between two.
const BETWEEN: usize = 8;
/// The cosine of the largest turn within one area: 60 degrees.
const TURN: f32 = 0.5;
/// The straight parts of a round end.
const END: usize = 7;

/// A point of the middle of the line with half of the width there.
#[derive(Clone, Copy, Debug)]
struct Dot {
    at: [f32; 2],
    half: f32,
}

/// The areas of a pen line for an element with lines of this width.
pub(super) fn areas(line: &PenLine, width: f32) -> Vec<Vec<[f32; 2]>> {
    let width = width.max(0.1);
    let dots = curved(&followed(line, width));
    let mut out = Vec::new();
    match dots.as_slice() {
        [] => {}
        [only] => out.push(joined(*only, *only, [1.0, 0.0])),
        _ => {
            let mut start = 0;
            while start + 1 < dots.len() {
                let end = reach(&dots, start);
                ribbon(&dots[start..=end], &mut out);
                start = end;
            }
        }
    }
    out
}

fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// The points of the pen without its tremor, with half of the width at each. What comes later does not
/// change what was drawn before, so that the line stays still under the pen.
fn followed(line: &PenLine, width: f32) -> Vec<Dot> {
    let mut near = width * 0.4;
    // Points that are too many are too close to each other.
    let long = super::rough::path::length(&line.points);
    if line.points.len() > MOST {
        near = near.max(long / MOST as f32);
    }
    let half = |pressure: f32| (THIN + PRESSED * pressure) * width / 2.0;
    let mut out: Vec<Dot> = Vec::with_capacity(line.points.len().min(MOST));
    // The pressure now, and the usual way from point to point so far.
    let (mut pressure, mut usual) = (0.5, 0.0);
    let last = line.points.len().saturating_sub(1);
    let mut before = line.points.first().copied().unwrap_or_default();
    for (at, &point) in line.points.iter().enumerate() {
        let own = line.pressures.get(at).filter(|p| p.is_finite());
        let way = apart(before, point);
        before = point;
        if let Some(own) = own {
            let own = own.clamp(0.0, 1.0);
            let share = if at == 0 { 1.0 } else { YIELD };
            pressure += (own - pressure) * share;
        } else if way > 0.0 {
            usual += (way - usual) * if usual == 0.0 { 1.0 } else { USUAL };
            // A hand that is as fast as usual presses with half of its strength.
            let slow = usual * usual / (usual * usual + way * way);
            pressure += (slow - pressure) * YIELD * 0.5;
        }
        let Some(from) = out.last().copied() else {
            out.push(Dot {
                at: point,
                half: half(pressure),
            });
            continue;
        };
        // A tremor is small; where the points are far apart, the hand meant each of them.
        let share = if at == last {
            1.0
        } else {
            FOLLOW + (1.0 - FOLLOW) * (way / WIDE).min(1.0)
        };
        let to = [0, 1].map(|i| from.at[i] + (point[i] - from.at[i]) * share);
        let next = Dot {
            at: to,
            half: half(pressure),
        };
        if apart(from.at, to) >= near {
            out.push(next);
        } else if at == last && out.len() > 1 {
            out.pop();
            out.push(next);
        }
    }
    out.dedup_by(|a, b| a.at == b.at);
    out
}

/// The same line with points between those that are far apart, on a smooth curve through all.
fn curved(dots: &[Dot]) -> Vec<Dot> {
    if dots.len() < 3 || dots.len() > MOST / 2 {
        return dots.to_vec();
    }
    let at = |i: usize| dots[i.min(dots.len() - 1)];
    let mut out = vec![dots[0]];
    for i in 0..dots.len() - 1 {
        let (a, b, c, d) = (at(i.saturating_sub(1)), at(i), at(i + 1), at(i + 2));
        let parts = ((apart(b.at, c.at) / STEP).ceil() as usize).clamp(1, BETWEEN);
        for part in 1..=parts {
            let t = part as f32 / parts as f32;
            let (t2, t3) = (t * t, t * t * t);
            // Catmull and Rom's curve, as for lines.
            let place = [0, 1].map(|i| {
                let (a, b, c, d) = (a.at[i], b.at[i], c.at[i], d.at[i]);
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                    + (3.0 * b - a - 3.0 * c + d) * t3)
            });
            out.push(Dot {
                at: place,
                half: b.half + (c.half - b.half) * t,
            });
        }
    }
    out.dedup_by(|a, b| a.at == b.at);
    out
}

/// The way from one point to another, one point long.
fn ahead(from: Dot, to: Dot) -> [f32; 2] {
    let far = apart(from.at, to.at).max(f32::MIN_POSITIVE);
    [(to.at[0] - from.at[0]) / far, (to.at[1] - from.at[1]) / far]
}

fn along(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/// The last point up to which the line keeps its direction from `start` on.
fn reach(dots: &[Dot], start: usize) -> usize {
    let first = ahead(dots[start], dots[start + 1]);
    let mut end = start + 1;
    while end + 1 < dots.len() && along(first, ahead(dots[end], dots[end + 1])) > TURN {
        end += 1;
    }
    end
}

/// The area around a part of the line that keeps its direction, or around each of its pieces where
/// the line is too bent for its width.
fn ribbon(dots: &[Dot], out: &mut Vec<Vec<[f32; 2]>>) {
    let last = dots.len() - 1;
    if last == 1 {
        out.push(joined(dots[0], dots[1], ahead(dots[0], dots[1])));
        return;
    }
    let way = ahead(dots[0], dots[1]);
    let (mut left, mut right) = (Vec::with_capacity(last + 9), Vec::with_capacity(last + 9));
    for (at, dot) in dots.iter().enumerate() {
        let to = ahead(dots[at.saturating_sub(1)], dots[(at + 1).min(last)]);
        let beside = |by: f32| [dot.at[0] - to[1] * by, dot.at[1] + to[0] * by];
        if at == 0 {
            // From the back of the round start to both sides.
            for step in 0..END {
                let angle = PI - FRAC_PI_2 * step as f32 / END as f32;
                left.push(around(*dot, to, angle));
                right.push(around(*dot, to, -angle));
            }
        }
        left.push(beside(dot.half));
        right.push(beside(-dot.half));
        if at == last {
            for step in 1..=END {
                let angle = FRAC_PI_2 * (1.0 - step as f32 / END as f32);
                left.push(around(*dot, to, angle));
                right.push(around(*dot, to, -angle));
            }
        }
    }
    if apart_all_along(&left, &right, way) {
        // The two tips belong to both sides.
        right.pop();
        left.extend(right.into_iter().skip(1).rev());
        out.push(left);
    } else {
        for two in dots.windows(2) {
            out.push(joined(two[0], two[1], ahead(two[0], two[1])));
        }
    }
}

fn around(dot: Dot, to: [f32; 2], angle: f32) -> [f32; 2] {
    let (sin, cos) = angle.sin_cos();
    [
        dot.at[0] + dot.half * (to[0] * cos - to[1] * sin),
        dot.at[1] + dot.half * (to[1] * cos + to[0] * sin),
    ]
}

/// Whether both sides only go ahead in the direction `way` and never meet between their ends. Then the
/// edge that they make does not cross itself.
fn apart_all_along(left: &[[f32; 2]], right: &[[f32; 2]], way: [f32; 2]) -> bool {
    let turned = |side: &[[f32; 2]]| -> Vec<[f32; 2]> {
        side.iter()
            .map(|p| [along(*p, way), p[1] * way[0] - p[0] * way[1]])
            .collect()
    };
    let (left, right) = (turned(left), turned(right));
    let goes = |side: &[[f32; 2]]| side.windows(2).all(|p| p[0][0] < p[1][0]);
    // Each corner of one side against the height of the other one there.
    let beyond = |one: &[[f32; 2]], other: &[[f32; 2]], sign: f32| {
        let mut at = 0;
        one[1..one.len() - 1].iter().all(|p| {
            while at + 2 < other.len() && other[at + 1][0] < p[0] {
                at += 1;
            }
            let (a, b) = (other[at], other[at + 1]);
            let share = ((p[0] - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
            (p[1] - a[1] - (b[1] - a[1]) * share) * sign > 0.0
        })
    };
    goes(&left) && goes(&right) && beyond(&left, &right, 1.0) && beyond(&right, &left, -1.0)
}

/// The area around two circles and all between them.
fn joined(a: Dot, b: Dot, way: [f32; 2]) -> Vec<[f32; 2]> {
    let far = apart(a.at, b.at);
    let (small, large) = (a.half.min(b.half), a.half.max(b.half));
    if far + small <= large {
        // One lies in the other.
        let dot = if a.half > b.half { a } else { b };
        let whole = 4 * END;
        let part = |i: usize| around(dot, way, i as f32 / whole as f32 * 2.0 * PI);
        return (0..whole).map(part).collect();
    }
    // Where the lines that touch both circles leave them.
    let touch = ((a.half - b.half) / far).clamp(-1.0, 1.0).acos();
    let arc = |dot: Dot, from: f32, to: f32| {
        (0..=2 * END).map(move |step| {
            let share = step as f32 / (2 * END) as f32;
            around(dot, way, from + (to - from) * share)
        })
    };
    let ahead = arc(b, -touch, touch);
    ahead.chain(arc(a, touch, 2.0 * PI - touch)).collect()
}
