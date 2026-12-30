//! What makes a drawing readable: a frame for bridged rings, and parts that turn out of each
//! other's way.

use std::f32::consts::{PI, TAU};

use super::place::{Point, far, middle, minus, plus, toward};
use super::structure::{Bond, Order};

/// The most steps in which a frame is drawn out, and the most pairs of atoms in all of them.
const STEPS: usize = 700;
const PAIRS: usize = 2_000_000;
/// How many frames are tried.
const STARTS: usize = 12;
/// The most comparisons of two atoms or bonds while parts are turned.
const EFFORT: usize = 20_000_000;

/// Places for rings that bridge each other: the largest way around them as a polygon, the others
/// inside, then drawn out until bonds are alike long.
pub(super) fn relax(count: usize, links: &[[usize; 2]], rings: &[Vec<usize>]) -> Vec<Point> {
    let mut around = vec![Vec::new(); count];
    for &[a, b] in links {
        around[a].push(b);
        around[b].push(a);
    }
    let outer = outline(rings, links);
    let radius = 0.5 / (PI / outer.len().max(3) as f32).sin();
    let mut places = vec![[0.0; 2]; count];
    let mut fixed = vec![false; count];
    for (i, &atom) in outer.iter().enumerate() {
        let angle = PI / 2.0 + PI / outer.len() as f32 + TAU * i as f32 / outer.len() as f32;
        places[atom] = toward(angle).map(|v| v * radius);
        fixed[atom] = true;
    }
    // Each inner atom in the middle of its neighbors gives a frame without crossings.
    for _ in 0..200 {
        for at in 0..count {
            if !fixed[at] && !around[at].is_empty() {
                places[at] = middle(around[at].iter().map(|n| places[*n]));
            }
        }
    }
    // Frames get stuck in different ways, so several are drawn out and the clearest one stays.
    let wishes = wishes(count, &around, rings);
    let mut best: Option<(f32, Vec<Point>)> = None;
    for start in 0..STARTS {
        let mut tried = places.clone();
        for at in (0..count).filter(|at| !fixed[*at]) {
            // Inner atoms leave the middle, each start in another direction.
            let angle = 2.4 * start as f32
                + if start < STARTS / 2 {
                    0.0
                } else {
                    1.9 * at as f32
                };
            tried[at] = plus(tried[at], toward(angle).map(|v| v * 0.45));
        }
        draw_out(&mut tried, &around, &wishes, start % 2 == 0);
        for at in (0..count).filter(|at| !fixed[*at]) {
            if let [a, b] = around[at][..] {
                bend(&mut tried, at, a, b);
            }
        }
        let cost = blemishes(&tried, links, &wishes);
        if best.as_ref().is_none_or(|b| cost < b.0 - 0.01) {
            best = Some((cost, tried));
        }
    }
    best.map_or(places, |b| b.1)
}

/// How hard a frame is to read: crossings, atoms that are too close, crooked rings.
fn blemishes(places: &[Point], links: &[[usize; 2]], wishes: &[Vec<(f32, f32)>]) -> f32 {
    let mut out = 0.0;
    for a in 0..places.len() {
        for b in a + 1..places.len() {
            let gap = far(places[a], places[b]);
            let (goal, weight) = wishes[a][b];
            out += weight * (gap - goal).abs();
            if weight == 0.0 || goal > 1.1 {
                out += 4.0 * (0.75 - gap).max(0.0);
            }
        }
    }
    for (i, [a, b]) in links.iter().enumerate() {
        for [c, d] in &links[i + 1..] {
            let apart = ![a, b].contains(&c) && ![a, b].contains(&d);
            if apart && crosses(places[*a], places[*b], places[*c], places[*d]) {
                out += 1.5;
            }
        }
    }
    out
}

/// Moves an atom off the straight line between its two neighbors, so that its corner shows.
fn bend(places: &mut [Point], at: usize, a: usize, b: usize) {
    let [dx, dy] = minus(places[b], places[a]);
    let long = dx.hypot(dy).max(1e-3);
    let mid = middle([places[a], places[b]].into_iter());
    let [x, y] = minus(places[at], mid);
    let off = (x * dy - y * dx) / long;
    if off.abs() < 0.3 {
        let off = if off < 0.0 { -0.3 } else { 0.3 };
        // A little toward one end as well: it is a corner, not a crossing.
        places[at] = plus(mid, [off * dy / long, -off * dx / long]);
    }
}

/// The longest ring that can be made of neighboring small ones.
fn outline(rings: &[Vec<usize>], links: &[[usize; 2]]) -> Vec<usize> {
    let has = |ring: &[usize], [a, b]: [usize; 2]| {
        let next = |i: usize| ring[(i + 1) % ring.len()];
        (0..ring.len()).any(|i| [ring[i], next(i)] == [a, b] || [ring[i], next(i)] == [b, a])
    };
    let edges = |ring: &[usize]| links.iter().map(|l| has(ring, *l)).collect::<Vec<bool>>();
    let mut best = rings
        .iter()
        .max_by_key(|r| r.len())
        .cloned()
        .unwrap_or_default();
    let all: Vec<Vec<bool>> = rings.iter().map(|r| edges(r)).collect();
    loop {
        let own = edges(&best);
        let joined = all.iter().filter_map(|other| {
            let both = own.iter().zip(other).map(|(a, b)| a != b);
            cycle(&both.collect::<Vec<bool>>(), links)
        });
        match joined.max_by_key(Vec::len) {
            Some(ring) if ring.len() > best.len() => best = ring,
            _ => return best,
        }
    }
}

/// The atoms of a set of bonds in order, if it is one ring.
fn cycle(chosen: &[bool], links: &[[usize; 2]]) -> Option<Vec<usize>> {
    let mut left: Vec<[usize; 2]> = Vec::new();
    left.extend(
        links
            .iter()
            .zip(chosen)
            .filter(|(_, c)| **c)
            .map(|(l, _)| *l),
    );
    let [first, mut at] = left.pop()?;
    let mut out = vec![first];
    while at != first {
        if out.contains(&at) {
            return None;
        }
        out.push(at);
        let next = left.iter().position(|l| l.contains(&at))?;
        let [a, b] = left.swap_remove(next);
        at = if a == at { b } else { a };
    }
    left.is_empty().then_some(out)
}

/// How far two atoms of the frame should stand from each other, and how strongly.
fn wishes(count: usize, around: &[Vec<usize>], rings: &[Vec<usize>]) -> Vec<Vec<(f32, f32)>> {
    let mut out = vec![vec![(0.0, 0.0); count]; count];
    // Small rings want to be regular; where two of them disagree, they meet in the middle.
    for ring in rings.iter().filter(|r| r.len() <= 8) {
        let size = ring.len() as f32;
        let share = if ring.len() > 6 { 0.3 } else { 0.6 };
        for (i, &a) in ring.iter().enumerate() {
            for (k, &b) in ring.iter().enumerate().skip(i + 1) {
                let chord = (PI * (k - i) as f32 / size).sin() / (PI / size).sin();
                let (sum, weight) = out[a][b];
                let new = (sum + chord * share, weight + share);
                out[a][b] = new;
                out[b][a] = new;
            }
        }
    }
    for (a, row) in out.iter_mut().enumerate() {
        for (b, (goal, weight)) in row.iter_mut().enumerate() {
            if around[a].contains(&b) {
                (*goal, *weight) = (1.0, 1.0);
            } else if *weight > 0.0 {
                *goal /= *weight;
                *weight = weight.min(1.0);
            }
        }
    }
    out
}

/// Moves the atoms of a frame until their distances are near what they should be.
/// `firm` keeps atoms that share a neighbor apart, at the cost of regular rings.
fn draw_out(places: &mut [Point], around: &[Vec<usize>], wishes: &[Vec<(f32, f32)>], firm: bool) {
    let count = places.len();
    let (own, push) = if firm { (0.6, 0.4) } else { (1.0, 0.12) };
    let steps = STEPS.min(2 * PAIRS / (count * count).max(1));
    for step in 0..steps {
        let heat = 0.15 * (1.0 - step as f32 / steps as f32) + 0.01;
        let mut moves = vec![[0.0_f32; 2]; count];
        for a in 0..count {
            for b in a + 1..count {
                let gap = far(places[a], places[b]).max(1e-3);
                let (goal, weight) = wishes[a][b];
                let next = || around[a].iter().any(|n| around[b].contains(n));
                let force = if weight > 0.0 {
                    (gap - goal) * if goal == 1.0 { 1.0 } else { weight * own }
                } else if gap < 1.73 && next() {
                    (gap - 1.73) * push
                } else if gap < 1.4 {
                    (gap - 1.4) * 0.4
                } else {
                    continue;
                };
                let way = minus(places[b], places[a]).map(|v| v / gap * force);
                moves[a] = plus(moves[a], way);
                moves[b] = minus(moves[b], way);
            }
        }
        for (at, way) in places.iter_mut().zip(moves) {
            let long = way[0].hypot(way[1]);
            let share = if long > heat { heat / long } else { 1.0 };
            *at = plus(*at, way.map(|v| v * share * 0.4));
        }
    }
}

fn crosses(a: Point, b: Point, c: Point, d: Point) -> bool {
    let side = |p: Point, q: Point, r: Point| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

/// How much atoms and bonds lie on each other, counted between the atoms of `part` and the rest,
/// or among all. The room that an atom takes is in `room`.
fn crowd(places: &[Point], bonds: &[Bond], part: Option<&[bool]>, effort: &mut usize) -> f32 {
    let split = |a: usize, b: usize| part.is_none_or(|p| p[a] != p[b]);
    let mut out = 0.0;
    *effort += (places.len() * places.len() + bonds.len() * bonds.len()) / 2;
    for a in 0..places.len() {
        for b in a + 1..places.len() {
            let gap = far(places[a], places[b]);
            if gap < 0.8 && split(a, b) {
                out += 1.0 + 3.0 * (0.8 - gap);
            }
        }
    }
    for (i, one) in bonds.iter().enumerate() {
        for other in &bonds[i + 1..] {
            let [a, b] = one.ends;
            let [c, d] = other.ends;
            let apart = ![c, d].contains(&a) && ![c, d].contains(&b);
            let across = split(a, c) || split(a, d) || split(b, c) || split(b, d);
            if apart && across && crosses(places[a], places[b], places[c], places[d]) {
                out += 3.0;
            }
        }
    }
    out
}

/// The atoms on the side of `to` when the bond between `from` and `to` is cut.
pub(super) fn beyond(from: usize, to: usize, bonds: &[Bond], around: &[Vec<usize>]) -> Vec<bool> {
    let mut inside = vec![false; around.len()];
    inside[to] = true;
    let mut open = vec![to];
    while let Some(at) = open.pop() {
        for &bond in &around[at] {
            let next = bonds[bond].other(at);
            if !inside[next] && !(at == to && next == from) {
                inside[next] = true;
                open.push(next);
            }
        }
    }
    inside
}

/// Mirrors a part at the line of a bond.
pub(super) fn mirror(places: &mut [Point], part: &[bool], from: usize, to: usize) {
    let origin = places[from];
    let [dx, dy] = minus(places[to], origin);
    let long = (dx * dx + dy * dy).max(1e-6);
    for (at, _) in places.iter_mut().zip(part).filter(|(_, p)| **p) {
        let [x, y] = minus(*at, origin);
        let along = (x * dx + y * dy) / long;
        *at = plus(origin, [2.0 * along * dx - x, 2.0 * along * dy - y]);
    }
}

fn turned(places: &mut [Point], part: &[bool], around: Point, angle: f32) {
    let (sin, cos) = angle.sin_cos();
    for (at, _) in places.iter_mut().zip(part).filter(|(_, p)| **p) {
        let [x, y] = minus(*at, around);
        *at = plus(around, [x * cos - y * sin, x * sin + y * cos]);
    }
}

/// Turns and mirrors parts around single bonds until nothing lies on each other, or nothing helps.
pub(super) fn untangle(
    places: &mut Vec<Point>,
    bonds: &[Bond],
    around: &[Vec<usize>],
    in_ring: &[bool],
) {
    let mut effort = 0;
    let mut now = crowd(places, bonds, None, &mut effort);
    let loose: Vec<usize> = (0..bonds.len())
        .filter(|b| !in_ring[*b] && bonds[*b].order == Order::Single)
        .collect();
    let ends = |b: usize| bonds[b].ends;
    for bend in [0.0, PI / 6.0, PI / 3.0] {
        let mut better = true;
        while better && now > 0.01 {
            better = false;
            for &bond in &loose {
                let [mut from, mut to] = ends(bond);
                let mut part = beyond(from, to, bonds, around);
                if part.iter().filter(|p| **p).count() * 2 > places.len() {
                    (from, to) = (to, from);
                    part = part.iter().map(|p| !p).collect();
                }
                let before = crowd(places, bonds, Some(&part), &mut effort);
                if effort > EFFORT {
                    return;
                }
                if before < 0.01 {
                    continue;
                }
                let turns: &[f32] = if bend == 0.0 { &[0.0] } else { &[bend, -bend] };
                for &turn in turns {
                    let mut tried = places.clone();
                    if turn == 0.0 {
                        mirror(&mut tried, &part, from, to);
                    } else {
                        turned(&mut tried, &part, places[from], turn);
                    }
                    let after = crowd(&tried, bonds, Some(&part), &mut effort);
                    if after < before - 0.01 {
                        *places = tried;
                        now -= before - after;
                        better = true;
                        break;
                    }
                }
            }
        }
    }
}
