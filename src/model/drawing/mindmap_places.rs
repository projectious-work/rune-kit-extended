//! Where the concepts of a mind map stand: around the one above them, like the petals of a flower.
//!
//! Every branch is arranged for itself, from its leaves inwards, with the way outwards to the right.
//! Then each concept places its branches in wedges that do not touch, and draws them as close as
//! their real outlines allow. Because the wedges are free of each other, no order of sizes can end in
//! two concepts over each other. The branch that goes on for longest leads straight on, because deep maps
//! would roll up otherwise and get many times larger with every level.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::model::graph::Tree;

type Point = [f64; 2];

/// The room between two concepts that are not joined.
const GAP: f64 = 10.0;
/// The length of the bar between the edges of two joined concepts: from the middle, and further out.
const BARS: [f64; 2] = [44.0, 24.0];
/// What a concept keeps free around the bar that leads to it.
const OPENING: f64 = 80.0 * PI / 180.0;
/// What it has for its branches.
const FREE: f64 = TAU - OPENING;
/// From how many levels on a branch leads straight on if no other one has as many.
const LONG: usize = 5;
/// The most that two neighbours stand apart, unless their size asks for more.
const STEP: f64 = 55.0 * PI / 180.0;
/// How far the bar that leads to a concept goes on, seen from there.
const AWAY: f64 = 1.0e5;

/// The arranged concepts of one branch, seen from its first concept with the way outwards to the right.
struct Branch {
    concepts: Vec<(usize, Point)>,
    /// How many levels it has.
    levels: usize,
}

/// A disc or a bar with round ends.
#[derive(Clone, Copy)]
struct Capsule {
    ends: [Point; 2],
    half: f64,
}

/// The middle of every concept, from the middle of the first one. `radii` holds one radius for each
/// entry of the tree.
pub(super) fn places(tree: &Tree, radii: &[f64]) -> Vec<Point> {
    let count = tree.items().len();
    let mut branches: Vec<Option<Branch>> = Vec::new();
    branches.resize_with(count, || None);
    for at in inwards(tree) {
        let below = tree.children(at).iter();
        let below: Vec<Branch> = below.filter_map(|&c| branches[c].take()).collect();
        branches[at] = Some(joined(tree, radii, at, &below));
    }
    let mut middles = vec![[0.0; 2]; count];
    for branch in branches.into_iter().flatten() {
        for (at, place) in branch.concepts {
            middles[at] = place;
        }
    }
    middles
}

/// Every entry after those below it.
fn inwards(tree: &Tree) -> Vec<usize> {
    let mut order = tree.roots().to_vec();
    let mut next = 0;
    while let Some(&at) = order.get(next) {
        order.extend(tree.children(at));
        next += 1;
    }
    order.reverse();
    order
}

/// The concept at `at` with its branches around it.
fn joined(tree: &Tree, radii: &[f64], at: usize, below: &[Branch]) -> Branch {
    let mut whole = Branch {
        concepts: vec![(at, [0.0; 2])],
        levels: 1 + below.iter().map(|b| b.levels).max().unwrap_or(0),
    };
    if below.is_empty() {
        return whole;
    }
    let first = tree.parent(at).is_none();
    let room = if first {
        Room::Around
    } else {
        longest(below).map_or(Room::Fan, Room::Straight)
    };
    let bar = BARS[usize::from(!first)];
    let least: Vec<f64> = below
        .iter()
        .map(|branch| closest(branch, radii, radii[at], bar))
        .collect();
    let (ways, wedges) = wedges(below, radii, &least, |wedges| room.holds(wedges));
    let angles = match room {
        Room::Around => around(&wedges),
        Room::Fan => fanned(&wedges),
        Room::Straight(on) => straight(&wedges, on),
    };
    let part = tightened(tree, radii, at, below, &angles, [&least, &ways]);
    for (i, branch) in below.iter().enumerate() {
        let way = part.mul_add(ways[i] - least[i], least[i]);
        let turned = branch.concepts.iter();
        whole
            .concepts
            .extend(turned.map(|&(c, p)| (c, turn([p[0] + way, p[1]], angles[i]))));
    }
    whole
}

/// The one branch that has more levels than all others, unless all of them are short.
fn longest(below: &[Branch]) -> Option<usize> {
    let most = below.iter().map(|branch| branch.levels).max()?;
    let mut long = (0..below.len()).filter(|&i| below[i].levels == most);
    let on = long.next()?;
    (most >= LONG && long.next().is_none()).then_some(on)
}

/// How the branches of a concept share the room around it.
#[derive(Clone, Copy)]
enum Room {
    /// All the way around the first concept.
    Around,
    /// With the middle of all of them outwards.
    Fan,
    /// With the branch of this number outwards.
    Straight(usize),
}

impl Room {
    /// Whether branches between these angles fit beside each other.
    fn holds(self, wedges: &[[f64; 2]]) -> bool {
        let sum = |wedges: &[[f64; 2]]| wedges.iter().map(|[a, b]| b - a).sum::<f64>();
        match self {
            Room::Around => sum(wedges) <= TAU,
            Room::Fan => sum(wedges) <= FREE,
            Room::Straight(on) => {
                let (before, after) = (&wedges[..on], &wedges[on + 1..]);
                let [a, b] = wedges[on];
                sum(before) - a <= FREE / 2.0 && sum(after) + b <= FREE / 2.0
            }
        }
    }
}

/// The least distance from a concept with this radius at which a branch is clear of it.
fn closest(branch: &Branch, radii: &[f64], radius: f64, bar: f64) -> f64 {
    let own = branch.concepts.first().map_or(0.0, |&(c, _)| radii[c]);
    branch
        .concepts
        .iter()
        .fold(radius + own + bar, |way, &(c, [x, y])| {
            let clear = radius + radii[c] + GAP;
            way.max((clear * clear - y * y).max(0.0).sqrt() - x)
        })
}

/// How far out each branch stands so that all fit beside each other, and between which two angles from
/// its own way outwards it lies then.
fn wedges(
    below: &[Branch],
    radii: &[f64],
    least: &[f64],
    fit: impl Fn(&[[f64; 2]]) -> bool,
) -> (Vec<f64>, Vec<[f64; 2]>) {
    let at = |way: f64| {
        let ways: Vec<f64> = least.iter().map(|least| least.max(way)).collect();
        let each = below.iter().zip(&ways);
        let wedges: Vec<[f64; 2]> = each
            .map(|(branch, way)| wedge(branch, radii, *way))
            .collect();
        let fits = fit(&wedges);
        (ways, wedges, fits)
    };
    let (ways, found, fits) = at(0.0);
    if fits {
        return (ways, found);
    }
    let mut far = least.iter().copied().fold(1.0, f64::max);
    // Every doubling about halves the wedges, so this ends.
    while !at(far).2 {
        far *= 2.0;
    }
    let far = least_that(0.0, far, |way| at(way).2);
    let (ways, found, _) = at(far);
    (ways, found)
}

/// Between which angles a branch lies at this distance, with half of the gap at both sides.
fn wedge(branch: &Branch, radii: &[f64], way: f64) -> [f64; 2] {
    let mut wedge = [0.0_f64; 2];
    for &(c, [x, y]) in &branch.concepts {
        let (x, radius) = (x + way, radii[c] + GAP / 2.0);
        let half = (radius / x.hypot(y).max(radius)).asin();
        let middle = y.atan2(x);
        wedge = [wedge[0].min(middle - half), wedge[1].max(middle + half)];
    }
    wedge
}

/// The directions of the branches of the first concept: all the way around, clockwise from the top.
fn around(wedges: &[[f64; 2]]) -> Vec<f64> {
    let count = wedges.len();
    if count == 1 {
        return vec![0.0];
    }
    let steps: Vec<f64> = (0..count)
        .map(|i| wedges[i][1] - wedges[(i + 1) % count][0])
        .collect();
    let steps = widened(&steps, TAU, TAU);
    let mut angle = -FRAC_PI_2 + steps[count - 1] / 2.0;
    let mut angles = Vec::with_capacity(count);
    for step in steps {
        angles.push(angle);
        angle += step;
    }
    angles
}

/// The directions of the branches of any other concept: a fan with its middle outwards.
fn fanned(wedges: &[[f64; 2]]) -> Vec<f64> {
    let edges = wedges[wedges.len() - 1][1] - wedges[0][0];
    let steps: Vec<f64> = wedges.windows(2).map(|w| w[0][1] - w[1][0]).collect();
    let steps = widened(&steps, STEP, FREE - edges);
    let mut angle = -(steps.iter().sum::<f64>() + edges) / 2.0 - wedges[0][0];
    let mut angles = vec![angle];
    for step in steps {
        angle += step;
        angles.push(angle);
    }
    angles
}

/// The same with the branch of number `on` straight outwards and the others at its two sides.
fn straight(wedges: &[[f64; 2]], on: usize) -> Vec<f64> {
    let steps: Vec<f64> = wedges.windows(2).map(|w| w[0][1] - w[1][0]).collect();
    let (before, after) = steps.split_at(on);
    let before = widened(before, STEP, FREE / 2.0 + wedges[0][0]);
    let after = widened(after, STEP, FREE / 2.0 - wedges[wedges.len() - 1][1]);
    let mut angle = -before.iter().sum::<f64>();
    let mut angles = vec![angle];
    for step in before.into_iter().chain(after) {
        angle += step;
        angles.push(angle);
    }
    angles
}

/// The same steps with the small ones raised to one size, at most to `most` and all within `room`.
fn widened(steps: &[f64], most: f64, room: f64) -> Vec<f64> {
    let to = |least: f64| steps.iter().map(|step| step.max(least)).collect::<Vec<_>>();
    let narrower = least_that(0.0, most, |less| {
        to(most - less).iter().sum::<f64>() <= room + 1.0e-9
    });
    to(most - narrower)
}

/// How much of the way between the closest and the widest places the branches need, from 0 to 1.
fn tightened(
    tree: &Tree,
    radii: &[f64],
    at: usize,
    below: &[Branch],
    angles: &[f64],
    [least, ways]: [&[f64]; 2],
) -> f64 {
    least_that(0.0, 1.0, |part| {
        let mut shapes: Vec<Vec<Capsule>> = Vec::with_capacity(below.len() + 1);
        for (i, branch) in below.iter().enumerate() {
            let way = part.mul_add(ways[i] - least[i], least[i]);
            shapes.push(outlines(tree, radii, branch, way, angles[i]));
        }
        if tree.parent(at).is_some() {
            shapes.push(vec![Capsule {
                ends: [[0.0; 2], [-AWAY, 0.0]],
                half: thickness(radii[at], radii[at]) / 2.0,
            }]);
        }
        let balls: Vec<(Point, f64)> = shapes.iter().map(|shapes| ball(shapes)).collect();
        (0..shapes.len()).all(|i| {
            (0..i).all(|j| {
                let ((a, r), (b, s)) = (balls[i], balls[j]);
                apart(a, b) > r + s + GAP || clear(&shapes[i], &shapes[j])
            })
        })
    })
}

/// The discs of a branch and the bars that lead to them, but for the piece of the first bar at the
/// concept where all branches meet.
fn outlines(tree: &Tree, radii: &[f64], branch: &Branch, way: f64, angle: f64) -> Vec<Capsule> {
    let mut middles = std::collections::BTreeMap::new();
    let mut shapes = Vec::with_capacity(branch.concepts.len() * 2);
    for &(c, [x, y]) in &branch.concepts {
        let middle = turn([x + way, y], angle);
        middles.insert(c, middle);
        shapes.push(Capsule {
            ends: [middle; 2],
            half: radii[c],
        });
        let Some(parent) = tree.parent(c) else {
            continue;
        };
        let from = middles.get(&parent).copied().unwrap_or_else(|| {
            let start = radii[parent] / x.hypot(way).max(1.0);
            [middle[0] * start, middle[1] * start]
        });
        shapes.push(Capsule {
            ends: [from, middle],
            half: thickness(radii[parent], radii[c]) / 2.0,
        });
    }
    shapes
}

/// How thick the bar between two concepts is.
pub(super) fn thickness(a: f64, b: f64) -> f64 {
    0.175 * a.min(b)
}

/// A circle around the shapes, except for a bar without an end.
fn ball(shapes: &[Capsule]) -> (Point, f64) {
    let ends = || shapes.iter().flat_map(|shape| shape.ends);
    let sides = ends().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |s, [x, y]| {
        [s[0].min(x), s[1].min(y), s[2].max(x), s[3].max(y)]
    });
    let middle = [
        f64::midpoint(sides[0], sides[2]),
        f64::midpoint(sides[1], sides[3]),
    ];
    let far = shapes.iter().fold(0.0, |far: f64, shape| {
        let each = shape.ends.map(|end| apart(end, middle) + shape.half);
        far.max(each[0]).max(each[1])
    });
    (middle, far)
}

/// Whether two branches keep their distance. Two bars that leave the same concept come close there.
fn clear(a: &[Capsule], b: &[Capsule]) -> bool {
    a.iter().all(|a| {
        b.iter().all(|b| {
            let bars = a.ends[0] != a.ends[1] && b.ends[0] != b.ends[1];
            let gap = if bars { 0.0 } else { GAP - 0.01 };
            between(a.ends, b.ends) >= a.half + b.half + gap || bars && !crossing(a.ends, b.ends)
        })
    })
}

/// The distance of two lines from end to end.
fn between(a: [Point; 2], b: [Point; 2]) -> f64 {
    if crossing(a, b) {
        return 0.0;
    }
    to_line(a[0], b)
        .min(to_line(a[1], b))
        .min(to_line(b[0], a))
        .min(to_line(b[1], a))
}

fn to_line(p: Point, [a, b]: [Point; 2]) -> f64 {
    let along = [b[0] - a[0], b[1] - a[1]];
    let length = along[0].mul_add(along[0], along[1] * along[1]);
    let part = if length > 0.0 {
        ((p[0] - a[0]) * along[0] + (p[1] - a[1]) * along[1]) / length
    } else {
        0.0
    };
    let part = part.clamp(0.0, 1.0);
    apart(p, [a[0] + part * along[0], a[1] + part * along[1]])
}

/// Whether two lines cross at a point inside both.
fn crossing([a, b]: [Point; 2], [c, d]: [Point; 2]) -> bool {
    let side = |p: Point, q: Point, r: Point| {
        (q[0] - p[0]).mul_add(r[1] - p[1], -((q[1] - p[1]) * (r[0] - p[0])))
    };
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

fn apart(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn turn([x, y]: Point, angle: f64) -> Point {
    let (sin, cos) = angle.sin_cos();
    [x.mul_add(cos, -(y * sin)), x.mul_add(sin, y * cos)]
}

/// The least value from `low` to `high` that holds. `high` is taken as one that does.
fn least_that(low: f64, high: f64, holds: impl Fn(f64) -> bool) -> f64 {
    if holds(low) {
        return low;
    }
    let (mut low, mut high) = (low, high);
    for _ in 0..14 {
        let middle = f64::midpoint(low, high);
        if holds(middle) {
            high = middle;
        } else {
            low = middle;
        }
    }
    high
}
