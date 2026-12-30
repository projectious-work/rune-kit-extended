//! The places of the residues of a [`Membrane`]: every residue is a bead of one unit, each crossing a
//! helix that is cut open along its side, and what lies between them winds beside the membrane.

use std::f32::consts::PI;

use super::{Membrane, Side};

/// How much further a residue is around the helix, in degrees, and along it, in beads.
const TURN: usize = 100;
const RISE: f32 = 0.3;
/// The width of an open helix in beads: a whole turn.
const HELIX: f32 = 360.0 / TURN as f32;
/// Half of the thickness of the membrane.
const HALF: f32 = 3.2;
/// The least distance between the middles of two helices.
const APART: f32 = 6.0;
/// The distance between two legs of a chain that winds, and the most length of one.
const LEGS: f32 = 2.2;
const LEG: f32 = 11.0;
/// The room between a helix and the first bead outside of it.
const STEP: f32 = 1.1;
/// How finely an arc is cut, in pieces for half a circle.
const PIECES: usize = 24;

/// One residue at its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bead {
    /// Its number, from 1.
    pub number: usize,
    /// Its middle, from the upper left corner.
    pub at: [f32; 2],
}

/// Where everything is, in widths of a bead.
#[derive(Clone, Debug, PartialEq)]
pub struct SnakePlaces {
    beads: Vec<Bead>,
    size: [f32; 2],
    membrane: [f32; 2],
    helices: Vec<[f32; 4]>,
}

impl SnakePlaces {
    /// The residues in their order.
    pub fn beads(&self) -> &[Bead] {
        &self.beads
    }

    /// The width and height of all.
    pub fn size(&self) -> [f32; 2] {
        self.size
    }

    /// The upper and lower edge of the membrane.
    pub fn membrane(&self) -> [f32; 2] {
        self.membrane
    }

    /// The box `[left, top, width, height]` around each crossing.
    pub fn helices(&self) -> &[[f32; 4]] {
        &self.helices
    }
}

/// `count` places at even distances along a line, without its ends; with `end`, the last one is there.
fn along(line: &[[f32; 2]], count: usize, end: bool) -> Vec<[f32; 2]> {
    let length = |p: &[[f32; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
    let whole: f32 = line.windows(2).map(length).sum();
    let step = whole / (count + usize::from(!end)).max(1) as f32;
    let mut places = Vec::with_capacity(count);
    let (mut piece, mut passed) = (0, 0.0);
    for n in 1..=count {
        let wanted = step * n as f32;
        while piece + 2 < line.len() && passed + length(&line[piece..]) < wanted {
            passed += length(&line[piece..]);
            piece += 1;
        }
        let (from, to) = (line[piece], line[piece + 1]);
        let share = ((wanted - passed) / length(&line[piece..]).max(1e-6)).clamp(0.0, 1.0);
        places.push([0, 1].map(|i| from[i] + (to[i] - from[i]) * share));
    }
    places
}

/// Half an ellipse from `from` to the same height at `to`, `high` towards `up` (-1 or 1).
fn arc(line: &mut Vec<[f32; 2]>, from: [f32; 2], to: f32, high: f32, up: f32) {
    let (middle, half) = (f32::midpoint(from[0], to), (to - from[0]) / 2.0);
    line.extend((0..=PIECES).map(|n| {
        let angle = PI * n as f32 / PIECES as f32;
        [
            middle - half * angle.cos(),
            from[1] + up * high * angle.sin(),
        ]
    }));
}

fn length(line: &[[f32; 2]]) -> f32 {
    let pieces = line.windows(2);
    pieces
        .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
        .sum()
}

/// How many legs `count` beads need, in steps of `by` from `least`.
fn legs(count: usize, least: usize, by: usize) -> usize {
    let bend = PI * LEGS / 2.0;
    let room = |legs: usize| legs as f32 * LEG + (legs - 1) as f32 * bend;
    let mut legs = least;
    while room(legs) < count as f32 {
        legs += by;
    }
    legs
}

/// A chain that winds in `legs` legs from `from`, each `apart` from the one before (below zero to the
/// left), and is `long` in all.
fn winding(from: [f32; 2], apart: f32, legs: usize, long: f32, up: f32) -> Vec<[f32; 2]> {
    let radius = apart.abs() / 2.0;
    // Bends towards the membrane keep away from it.
    let away = if legs > 2 { radius } else { 0.0 };
    let bends = (legs - 1) as f32 * PI * radius;
    let ends = if legs.is_multiple_of(2) { 2.0 } else { 1.0 };
    let leg = ((long - bends - ends * away) / legs as f32).max(0.0);
    let (near, far) = (from[1] + up * away, from[1] + up * (away + leg));
    let mut line = vec![from];
    for n in 0..legs {
        let x = from[0] + apart * n as f32;
        // Every second leg comes back to the membrane.
        let (begin, end, bend) = if n % 2 == 0 {
            (near, far, up)
        } else {
            (far, near, -up)
        };
        line.push([x, begin]);
        if n + 1 < legs {
            arc(&mut line, [x, end], x + apart, radius, bend);
        } else {
            let last = if legs.is_multiple_of(2) { from[1] } else { end };
            line.push([x, last]);
        }
    }
    line
}

/// The chain of `count` beads between two crossings, whose ends are at the same height.
fn between(from: [f32; 2], to: f32, count: usize, up: f32) -> Vec<[f32; 2]> {
    let legs = legs(count, 2, 2);
    let long = (count + 1) as f32;
    let wide = to - from[0];
    if legs > 2 || PI * wide / 2.0 < long {
        let apart = wide / (legs - 1) as f32;
        return along(&winding(from, apart, legs, long, up), count, false);
    }
    // A flat bow, as high as the beads need to touch each other.
    let bow = |high: f32| {
        let mut line = Vec::with_capacity(PIECES + 1);
        arc(&mut line, from, to, high, up);
        line
    };
    let (mut low, mut high) = (0.6, wide / 2.0);
    for _ in 0..20 {
        let middle = f32::midpoint(low, high);
        if length(&bow(middle)) < long {
            low = middle;
        } else {
            high = middle;
        }
    }
    along(&bow(high), count, false)
}

/// The chain of `count` beads that ends free, to the left or right (`way` -1 or 1).
fn tail(from: [f32; 2], count: usize, way: f32, up: f32) -> Vec<[f32; 2]> {
    let legs = legs(count, 1, 1);
    let line = winding(
        from,
        way * LEGS,
        legs,
        count.saturating_sub(1).max(1) as f32,
        up,
    );
    match count {
        0 => Vec::new(),
        1 => vec![from],
        // The first bead stands at the start.
        _ => std::iter::once(from)
            .chain(along(&line, count - 1, true))
            .collect(),
    }
}

fn up(side: Side) -> f32 {
    match side {
        Side::Outside => -1.0,
        Side::Inside => 1.0,
    }
}

impl Membrane {
    /// The places of the residues as a chain that winds through the membrane from left to right. Inside
    /// of it each place follows from the angle of 100 degrees between two residues, so that neighbours on
    /// the helix stand beside each other.
    pub fn places(&self) -> SnakePlaces {
        let stretches: Vec<(usize, usize)> = self.stretches().collect();
        if stretches.is_empty() {
            return self.outside();
        }
        let half = |k: usize| (stretches[k].1 - stretches[k].0) as f32 * RISE / 2.0;
        // The height where a chain leaves crossing `k`.
        let edge = |k: usize| half(k).max(HALF) + STEP;
        let mut places: Vec<[f32; 2]> = Vec::with_capacity(self.len());
        let mut helices = Vec::with_capacity(stretches.len());
        let mut middle = 0.0;
        for (k, &(from, to)) in stretches.iter().enumerate() {
            let above = self.after(k);
            let side = up(above);
            if k == 0 {
                let mut before = tail([middle, side * edge(0)], from - 1, -1.0, side);
                before.reverse();
                places.extend(before);
            } else {
                let count = from - stretches[k - 1].1 - 1;
                let next = middle + APART.max((legs(count, 2, 2) - 1) as f32 * LEGS);
                let height = side * edge(k - 1).max(edge(k));
                places.extend(between([middle, height], next, count, side));
                middle = next;
            }
            helices.push([
                middle - HELIX / 2.0 - 0.5,
                -half(k) - 0.6,
                HELIX + 1.0,
                2.0 * half(k) + 1.2,
            ]);
            places.extend((0..=to - from).map(|n| {
                // The first residue stands near the middle, where the chain comes from.
                let around = (n * TURN + 130) % 360;
                let x = middle - HELIX / 2.0 + 0.4 + around as f32 / TURN as f32;
                [x, side * (half(k) - n as f32 * RISE)]
            }));
        }
        let last = stretches.len() - 1;
        let side = up(self.after(last + 1));
        let left = self.len() - stretches[last].1;
        places.extend(tail([middle, side * edge(last)], left, 1.0, side));
        moved(places, [-HALF, HALF], helices)
    }

    /// A chain that does not cross the membrane lies along it.
    fn outside(&self) -> SnakePlaces {
        let side = up(self.start());
        let places = tail([0.0, side * (HALF + STEP)], self.len(), 1.0, side);
        moved(places, [-HALF, HALF], Vec::new())
    }
}

/// Moves everything so that it starts at the upper left corner with room for a bead.
fn moved(places: Vec<[f32; 2]>, membrane: [f32; 2], mut helices: Vec<[f32; 4]>) -> SnakePlaces {
    let (mut low, mut high) = ([0.0, membrane[0]], [0.0, membrane[1]]);
    let boxes = helices
        .iter()
        .flat_map(|h| [[h[0], h[1]], [h[0] + h[2], h[1] + h[3]]]);
    for at in places.iter().copied().chain(boxes) {
        low = [0, 1].map(|i| f32::min(low[i], at[i]));
        high = [0, 1].map(|i| f32::max(high[i], at[i]));
    }
    let from = low.map(|v| 1.0 - v);
    for helix in &mut helices {
        helix[0] += from[0];
        helix[1] += from[1];
    }
    let beads = places.iter().enumerate();
    SnakePlaces {
        beads: beads
            .map(|(at, place)| Bead {
                number: at + 1,
                at: [place[0] + from[0], place[1] + from[1]],
            })
            .collect(),
        size: [0, 1].map(|i| high[i] + from[i] + 1.0),
        membrane: membrane.map(|y| y + from[1]),
        helices,
    }
}
