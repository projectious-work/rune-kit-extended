//! The regions into which outlines divide the plane: their edges, their area and the place in each
//! that is farthest from all edges.

use std::f64::consts::{PI, TAU};

use super::Outline;

/// One region: inside some outlines and outside of the others.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Region {
    /// Closed lines; a hole is a line of its own, so that an area with an even number of lines
    /// around it is outside.
    pub(crate) edges: Vec<Vec<[f64; 2]>>,
    pub(crate) area: f64,
    /// The place for its text.
    pub(crate) middle: [f64; 2],
    /// How far that is from the nearest edge.
    pub(crate) room: f64,
}

/// The steps along an outline in which crossings are looked for.
const STEPS: u32 = 720;
/// The longest step of an edge that is drawn, in radians.
const BEND: f64 = PI / 90.0;
/// The steps across a region in which its middle is looked for.
const GRID: usize = 40;
/// Regions with less room than this are left out: rounding made them.
const LEAST_AREA: f64 = 0.5;

/// A piece of an outline between two crossings, with the combinations of sets on its two sides.
struct Piece {
    inner: usize,
    outer: usize,
    line: Vec<[f64; 2]>,
}

/// The region of each combination of sets, by its bits; none for what is outside of all sets and for
/// combinations without an area.
pub(super) fn find(outlines: &[Outline]) -> Vec<Option<Region>> {
    let mut pieces = Vec::new();
    for (at, outline) in outlines.iter().enumerate() {
        // Two sets with the same outline have one edge.
        if !outlines.iter().take(at).any(|o| o.is_same(outline)) {
            pieces.extend(cut(outlines, at));
        }
    }
    let region = |mask: usize| {
        if mask == 0 {
            None
        } else {
            trace(&pieces, mask)
        }
    };
    (0..1usize << outlines.len()).map(region).collect()
}

/// Cuts one outline where the others cross it.
fn cut(outlines: &[Outline], at: usize) -> Vec<Piece> {
    let outline = &outlines[at];
    let others = || outlines.iter().filter(|o| !o.is_same(outline));
    let mut cuts = Vec::new();
    for other in others() {
        let side = |angle: f64| other.outside(outline.at(angle));
        let angle = |n: u32| TAU * f64::from(n) / f64::from(STEPS);
        for n in 0..STEPS {
            let (mut a, mut b) = (angle(n), angle(n + 1));
            let inside = side(a) < 0.0;
            if inside == (side(b) < 0.0) {
                continue;
            }
            for _ in 0..50 {
                let middle = f64::midpoint(a, b);
                if (side(middle) < 0.0) == inside {
                    a = middle;
                } else {
                    b = middle;
                }
            }
            cuts.push(f64::midpoint(a, b));
        }
    }
    cuts.sort_by(f64::total_cmp);
    if cuts.is_empty() {
        cuts.push(0.0);
    }
    let ends = cuts.iter().skip(1).copied().chain([cuts[0] + TAU]);
    let piece = |(from, to): (f64, f64)| {
        let middle = outline.at(f64::midpoint(from, to));
        let mut inner = 0;
        for (n, other) in outlines.iter().enumerate() {
            if other.is_same(outline) || other.outside(middle) < 0.0 {
                inner |= 1 << n;
            }
        }
        let own = |n: usize| outlines[n].is_same(outline);
        let own = (0..outlines.len()).filter(|&n| own(n)).map(|n| 1 << n);
        let outer = inner & !own.sum::<usize>();
        let steps = ((to - from) / BEND).ceil().max(1.0) as u32;
        let step = |n: u32| from + (to - from) * f64::from(n) / f64::from(steps);
        let line = (0..=steps).map(|n| outline.at(step(n))).collect();
        Piece { inner, outer, line }
    };
    cuts.iter().copied().zip(ends).map(piece).collect()
}

/// Joins the pieces around a combination of sets. The region is always on the same side of them.
fn trace(pieces: &[Piece], mask: usize) -> Option<Region> {
    let mut open: Vec<Vec<[f64; 2]>> = Vec::new();
    for piece in pieces {
        if piece.inner == mask {
            open.push(piece.line.clone());
        } else if piece.outer == mask {
            open.push(piece.line.iter().rev().copied().collect());
        }
    }
    let mut edges = Vec::new();
    while let Some(mut edge) = open.pop() {
        while let (Some(&start), Some(&end)) = (edge.first(), edge.last()) {
            let far = |line: &Vec<[f64; 2]>| line.first().map_or(f64::MAX, |p| apart(*p, end));
            let next = (0..open.len()).min_by(|&a, &b| far(&open[a]).total_cmp(&far(&open[b])));
            match next {
                Some(next) if far(&open[next]) < apart(start, end) => {
                    edge.extend(open.swap_remove(next).into_iter().skip(1));
                }
                _ => break,
            }
        }
        // The last place is the first one again.
        edge.pop();
        edges.push(edge);
    }
    let area = edges.iter().map(|edge| signed_area(edge)).sum::<f64>();
    if area < LEAST_AREA {
        return None;
    }
    let (middle, room) = middle(&edges)?;
    Some(Region {
        edges,
        area,
        middle,
        room,
    })
}

fn apart(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn sides(edge: &[[f64; 2]]) -> impl Iterator<Item = ([f64; 2], [f64; 2])> + '_ {
    let next = edge.iter().cycle().skip(1);
    edge.iter().copied().zip(next.copied())
}

fn signed_area(edge: &[[f64; 2]]) -> f64 {
    sides(edge)
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum::<f64>()
        / 2.0
}

impl Region {
    /// Whether a place is in it.
    pub(crate) fn holds(&self, at: [f64; 2]) -> bool {
        holds(&self.edges, at)
    }

    /// Whether a text of this size fits around its middle.
    pub(crate) fn fits(&self, [w, h]: [f32; 2]) -> bool {
        let (w, h) = (f64::from(w) / 2.0, f64::from(h) / 2.0);
        let [x, y] = self.middle;
        // An edge that bends into the box would reach its middle lines before its corners do.
        let places = [-1.0, 0.0, 1.0].map(|a| [-1.0, 0.0, 1.0].map(|b| [x + a * w, y + b * h]));
        places.iter().flatten().all(|&at| self.holds(at))
    }
}

fn holds(edges: &[Vec<[f64; 2]>], at: [f64; 2]) -> bool {
    let crossed = |(a, b): &([f64; 2], [f64; 2])| {
        (a[1] > at[1]) != (b[1] > at[1])
            && at[0] < (b[0] - a[0]) * (at[1] - a[1]) / (b[1] - a[1]) + a[0]
    };
    let count = |edge: &Vec<[f64; 2]>| sides(edge).filter(crossed).count();
    edges.iter().map(count).sum::<usize>() % 2 == 1
}

/// The place that is farthest from all edges, and how far that is.
fn middle(edges: &[Vec<[f64; 2]>]) -> Option<([f64; 2], f64)> {
    let all = || edges.iter().flatten();
    let first = *all().next()?;
    let (mut low, mut high) = (first, first);
    for at in all() {
        low = [low[0].min(at[0]), low[1].min(at[1])];
        high = [high[0].max(at[0]), high[1].max(at[1])];
    }
    // Most places are nearer to an edge than the best one; the square says so at once.
    let near = |at: [f64; 2], most: f64| {
        let least = most * most * (1.0 - 1e-9);
        let square = |p: &[f64; 2]| (p[0] - at[0]).powi(2) + (p[1] - at[1]).powi(2);
        all().any(|p| square(p) < least)
    };
    let room = |at: [f64; 2]| all().map(|p| apart(*p, at)).fold(f64::MAX, f64::min);
    let mut best: Option<([f64; 2], f64)> = None;
    for _ in 0..3 {
        for n in 0..GRID * GRID {
            let part = |n: usize| (n as f64 + 0.5) / GRID as f64;
            let at = [
                low[0] + (high[0] - low[0]) * part(n % GRID),
                low[1] + (high[1] - low[1]) * part(n / GRID),
            ];
            if best.is_some_and(|(_, most)| near(at, most)) {
                continue;
            }
            if holds(edges, at) {
                let room = room(at);
                // The first of equal places, so that a symmetric region has one in its upper half.
                if best.is_none_or(|(_, most)| room > most + 1e-6) {
                    best = Some((at, room));
                }
            }
        }
        // Once more, closer around the best place so far.
        let (at, _) = best?;
        let close = [(high[0] - low[0]) / 16.0, (high[1] - low[1]) / 16.0];
        low = [at[0] - close[0], at[1] - close[1]];
        high = [at[0] + close[0], at[1] + close[1]];
    }
    best
}
