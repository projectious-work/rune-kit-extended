//! Places for the atoms of rings that hang together: regular polygons side by side, or a frame
//! that is drawn out where rings bridge each other.

use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};

use super::settle::relax;

pub(super) type Point = [f32; 2];

pub(super) fn minus(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

pub(super) fn plus(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}

pub(super) fn far(a: Point, b: Point) -> f32 {
    let [x, y] = minus(a, b);
    x.hypot(y)
}

pub(super) fn toward(angle: f32) -> Point {
    [angle.cos(), angle.sin()]
}

/// The direction from `a` to `b`.
pub(super) fn heading(a: Point, b: Point) -> f32 {
    let [x, y] = minus(b, a);
    y.atan2(x)
}

pub(super) fn middle(points: impl Iterator<Item = Point>) -> Point {
    let (sum, count) = points.fold(([0.0; 2], 0.0_f32), |(s, n), p| (plus(s, p), n + 1.0));
    [sum[0] / count.max(1.0), sum[1] / count.max(1.0)]
}

/// The places of the atoms of one system of rings, around the origin.
pub(super) fn system(rings: &[&Vec<usize>], links: &[[usize; 2]]) -> BTreeMap<usize, Point> {
    let flat = polygons(rings);
    if let Some(flat) = flat.filter(|places| fits(places, links, rings)) {
        return flat;
    }
    let atoms: Vec<usize> = {
        let mut all: Vec<usize> = rings.iter().flat_map(|r| r.iter().copied()).collect();
        all.sort_unstable();
        all.dedup();
        all
    };
    let number = |atom: &usize| atoms.binary_search(atom).unwrap_or(0);
    let links: Vec<[usize; 2]> = links
        .iter()
        .map(|l| [number(&l[0]), number(&l[1])])
        .collect();
    let local: Vec<Vec<usize>> = rings
        .iter()
        .map(|r| r.iter().map(number).collect())
        .collect();
    let places = relax(atoms.len(), &links, &local);
    atoms.into_iter().zip(places).collect()
}

/// Regular polygons, each beside those that are placed already.
fn polygons(rings: &[&Vec<usize>]) -> Option<BTreeMap<usize, Point>> {
    let shared = |ring: &Vec<usize>| {
        let others = rings.iter().filter(|r| !std::ptr::eq(**r, ring));
        others
            .filter(|r| r.iter().any(|a| ring.contains(a)))
            .count()
    };
    let first = (0..rings.len()).max_by_key(|r| (shared(rings[*r]), rings[*r].len()))?;
    let mut places = BTreeMap::new();
    let count = rings[first].len() as f32;
    let radius = 0.5 / (PI / count).sin();
    for (i, atom) in rings[first].iter().enumerate() {
        // A corner at the top.
        let at = toward(PI / 2.0 + TAU * i as f32 / count);
        places.insert(*atom, at.map(|v| v * radius));
    }
    let mut open: Vec<usize> = (0..rings.len()).filter(|r| *r != first).collect();
    while !open.is_empty() {
        let known = |r: usize| rings[r].iter().filter(|a| places.contains_key(a)).count();
        let best = (0..open.len()).max_by_key(|i| (known(open[*i]), rings.len() - open[*i]))?;
        let ring = rings[open.swap_remove(best)];
        beside(ring, rings, &mut places)?;
    }
    Some(places)
}

/// Places the rest of a ring of which some atoms are placed.
fn beside(
    ring: &[usize],
    rings: &[&Vec<usize>],
    places: &mut BTreeMap<usize, Point>,
) -> Option<()> {
    let count = ring.len();
    let placed: Vec<bool> = ring.iter().map(|a| places.contains_key(a)).collect();
    let known = placed.iter().filter(|p| **p).count();
    if known == count {
        return Some(());
    }
    // The placed atoms have to follow each other.
    let starts = (0..count).filter(|i| placed[*i] && !placed[(i + count - 1) % count]);
    let starts: Vec<usize> = starts.collect();
    let &[start] = starts.as_slice() else {
        return None;
    };
    let atom = |i: usize| ring[(start + i) % count];
    let neighbors = rings
        .iter()
        .filter(|r| r.iter().all(|a| places.contains_key(a)) && r.iter().any(|a| ring.contains(a)));
    let core = middle(neighbors.flat_map(|r| r.iter()).map(|a| places[a]));
    if known == 1 {
        // Rings that share one atom stand opposite each other.
        let corner = places[&atom(0)];
        let radius = 0.5 / (PI / count as f32).sin();
        let out = heading(core, corner);
        let centre = plus(corner, toward(out).map(|v| v * radius));
        for i in 1..count {
            let at = toward(out + PI + TAU * i as f32 / count as f32);
            places.insert(atom(i), plus(centre, at.map(|v| v * radius)));
        }
        return Some(());
    }
    let (from, to) = (places[&atom(known - 1)], places[&atom(0)]);
    let missing = count - known;
    let arc = arc(from, to, missing, core)?;
    for (i, at) in arc.into_iter().enumerate() {
        places.insert(atom(known + i), at);
    }
    Some(())
}

/// `count` points on an arc from one point to another, with steps of length 1, on the side away
/// from `core`.
fn arc(from: Point, to: Point, count: usize, core: Point) -> Option<Vec<Point>> {
    let steps = (count + 1) as f32;
    let chord = far(from, to);
    if chord >= steps - 0.01 || chord < 1e-3 {
        return None;
    }
    // The angle of one step, so that all of them together span the chord.
    let span = |step: f32| (steps * step / 2.0).sin() / (step / 2.0).sin();
    let (mut low, mut high) = (1e-4, TAU / steps - 1e-4);
    for _ in 0..40 {
        let half = (low + high) / 2.0;
        if span(half) > chord {
            low = half;
        } else {
            high = half;
        }
    }
    let step = (low + high) / 2.0;
    let radius = 0.5 / (step / 2.0).sin();
    let whole = steps * step;
    let mid = middle([from, to].into_iter());
    let along = heading(from, to);
    let mut out = along + PI / 2.0;
    let [ox, oy] = minus(mid, core);
    let [nx, ny] = toward(out);
    if ox * nx + oy * ny < 0.0 {
        out += PI;
    }
    // The middle of the circle lies inside or outside of the chord.
    let centre = plus(mid, toward(out).map(|v| -v * radius * (whole / 2.0).cos()));
    let start = heading(centre, from);
    // Turn from the first point over the outer side to the other one.
    let turn = {
        let [ax, ay] = minus(from, mid);
        let [bx, by] = toward(out);
        if ax * by - ay * bx > 0.0 { step } else { -step }
    };
    let at = |i: usize| plus(centre, toward(start + turn * i as f32).map(|v| v * radius));
    Some((1..=count).map(at).collect())
}

/// Whether every bond is as long as it should be, small rings are regular, and no atoms lie on each
/// other.
fn fits(places: &BTreeMap<usize, Point>, links: &[[usize; 2]], rings: &[&Vec<usize>]) -> bool {
    let long = |l: &[usize; 2]| (far(places[&l[0]], places[&l[1]]) - 1.0).abs();
    if links.iter().any(|l| long(l) > 0.08) {
        return false;
    }
    let squashed = |ring: &&&Vec<usize>| {
        let count = ring.len();
        let chord = 2.0 * (PI / count as f32).cos();
        let across = |i: usize| far(places[&ring[i]], places[&ring[(i + 2) % count]]);
        (0..count).any(|i| (across(i) - chord).abs() > 0.12)
    };
    if rings.iter().filter(|r| r.len() <= 6).any(|r| squashed(&r)) {
        return false;
    }
    let all: Vec<Point> = places.values().copied().collect();
    let apart = |(i, a): (usize, &Point)| all[i + 1..].iter().all(|b| far(*a, *b) > 0.7);
    all.iter().enumerate().all(apart)
}
