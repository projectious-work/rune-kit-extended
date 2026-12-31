//! Places as if linked nodes attracted and all nodes repelled each other.
//!
//! What is far away counts as one, so a step costs about `n log n` for `n` nodes. The start is a
//! spiral in the order in which the links reach the nodes, not chance: the same graph always gets
//! the same places.

use std::collections::BTreeMap;

use super::arrange::Part;

/// How far away a square must be, in widths of it, to count as one point.
const FAR: f64 = 0.9;
/// How often a square of the plane is halved at most; nodes at one place end in one square.
const MOST_DEPTH: usize = 24;
/// The angle between two nodes of the spiral.
const GOLDEN: f64 = 2.399_963_229_728_653;
/// How often nodes that lie over each other are pushed apart.
const PUSHES: usize = 60;

/// A square of the plane with its nodes as one point.
#[derive(Clone, Copy, Debug, Default)]
struct Square {
    /// The sum of the places, then their middle.
    middle: [f64; 2],
    count: f64,
    /// The position of the first of its four quarters.
    quarters: Option<usize>,
}

#[cfg(test)]
thread_local! {
    /// How many pairs of nodes were looked at, so that a test can bound the work without a clock.
    pub(super) static LOOKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The cells of nodes of about one size, by the power of two above it for each axis.
type Cells = BTreeMap<(i64, i64), Vec<usize>>;

/// The work on one part.
#[derive(Clone, Debug)]
pub(super) struct Forces {
    /// The middles of the nodes.
    at: Vec<[f64; 2]>,
    /// The distance that a link likes to have.
    long: f64,
    gap: [f64; 2],
    round: usize,
    rounds: usize,
    /// How often nodes were pushed apart so far.
    pushes: usize,
    squares: Vec<Square>,
}

type Placed = (Vec<[f32; 2]>, Vec<Vec<[f32; 2]>>);

/// The nodes in the order in which the links reach them.
fn reached(part: &Part) -> Vec<usize> {
    let mut near = vec![Vec::new(); part.nodes.len()];
    for &[a, b] in &part.ends {
        near[a].push(b);
        near[b].push(a);
    }
    let first = (0..near.len())
        .max_by_key(|&n| (near[n].len(), std::cmp::Reverse(n)))
        .unwrap_or(0);
    let mut seen = vec![false; near.len()];
    seen[first] = true;
    let mut order = vec![first];
    let mut at = 0;
    while let Some(&node) = order.get(at) {
        at += 1;
        for &next in &near[node] {
            if !std::mem::replace(&mut seen[next], true) {
                order.push(next);
            }
        }
    }
    order
}

impl Forces {
    pub(super) fn new(part: &Part, gap: [f32; 2]) -> Forces {
        let count = part.nodes.len();
        let gap = gap.map(f64::from);
        let sides: f64 = part.sizes.iter().map(|[w, h]| f64::from(w.hypot(*h))).sum();
        let long = (sides / count.max(1) as f64 + gap[0].max(gap[1])).max(1.0);
        let mut at = vec![[0.0; 2]; count];
        for (n, node) in reached(part).into_iter().enumerate() {
            let n = n as f64;
            let (sin, cos) = (n * GOLDEN).sin_cos();
            let far = long * 0.7 * n.sqrt();
            at[node] = [far * cos, far * sin];
        }
        let rounds = (30_000 / count.max(1)).clamp(60, 300);
        Forces {
            at,
            long,
            gap,
            round: 0,
            rounds: if count < 2 { 0 } else { rounds },
            pushes: 0,
            squares: Vec::new(),
        }
    }

    /// One round, or one push apart; at the end the places without nodes over each other.
    pub(super) fn step(&mut self, part: &Part) -> Option<Placed> {
        if self.round < self.rounds {
            self.pull(part);
            self.round += 1;
            return None;
        }
        if !self.part_nodes(part) {
            return None;
        }
        let places = self
            .at
            .iter()
            .zip(&part.sizes)
            .map(|(at, size)| [0, 1].map(|i| (at[i] - f64::from(size[i]) / 2.0) as f32));
        Some((places.collect(), vec![Vec::new(); part.ends.len()]))
    }

    fn pull(&mut self, part: &Part) {
        let side = self.sort_in();
        let mut force = vec![[0.0_f64; 2]; self.at.len()];
        let mut stack = Vec::new();
        for (node, force) in force.iter_mut().enumerate() {
            *force = self.away(self.at[node], side, &mut stack);
        }
        for &[a, b] in &part.ends {
            if a == b {
                continue;
            }
            let (p, q) = (self.at[a], self.at[b]);
            let d = [q[0] - p[0], q[1] - p[1]];
            let by = d[0].hypot(d[1]) / self.long;
            for i in 0..2 {
                force[a][i] += d[i] * by;
                force[b][i] -= d[i] * by;
            }
        }
        // A step gets shorter from round to round, so that all come to rest.
        let left = 1.0 - self.round as f64 / self.rounds as f64;
        let most = self.long * (2.0 * left * left + 0.02);
        for (at, force) in self.at.iter_mut().zip(force) {
            let strong = force[0].hypot(force[1]);
            if strong > 0.0 {
                let by = strong.min(most) / strong;
                *at = [at[0] + force[0] * by, at[1] + force[1] * by];
            }
        }
    }

    /// Sorts the nodes into squares and gives the side of the largest one.
    fn sort_in(&mut self) -> f64 {
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];
        for at in &self.at {
            for i in 0..2 {
                low[i] = low[i].min(at[i]);
                high[i] = high[i].max(at[i]);
            }
        }
        let side = (high[0] - low[0]).max(high[1] - low[1]).max(1.0);
        self.squares.clear();
        self.squares.push(Square::default());
        for n in 0..self.at.len() {
            let at = self.at[n];
            let (mut square, mut corner, mut half) = (0, low, side / 2.0);
            for depth in 0..=MOST_DEPTH {
                let here = self.squares[square];
                let whole = &mut self.squares[square];
                whole.middle = [here.middle[0] + at[0], here.middle[1] + at[1]];
                whole.count += 1.0;
                if here.count == 0.0 || depth == MOST_DEPTH {
                    break;
                }
                let first = here.quarters.unwrap_or_else(|| {
                    let first = self.squares.len();
                    self.squares.extend([Square::default(); 4]);
                    self.squares[square].quarters = Some(first);
                    // The one that stood here alone moves into its quarter.
                    let quarter = first + quarter(here.middle, corner, half).0;
                    self.squares[quarter].middle = here.middle;
                    self.squares[quarter].count = 1.0;
                    first
                });
                let (next, inside) = quarter(at, corner, half);
                (square, corner, half) = (first + next, inside, half / 2.0);
            }
        }
        for square in &mut self.squares {
            if square.count > 0.0 {
                square.middle = square.middle.map(|v| v / square.count);
            }
        }
        side
    }

    /// The force that pushes a node away from all others.
    fn away(&self, at: [f64; 2], side: f64, stack: &mut Vec<(usize, f64)>) -> [f64; 2] {
        let mut force = [0.0; 2];
        let strong = self.long * self.long;
        stack.clear();
        stack.push((0, side));
        while let Some((n, side)) = stack.pop() {
            let square = &self.squares[n];
            if square.count == 0.0 {
                continue;
            }
            let d = [at[0] - square.middle[0], at[1] - square.middle[1]];
            let far = d[0].hypot(d[1]);
            if let Some(first) = square.quarters
                && side > FAR * far
            {
                stack.extend((first..first + 4).map(|q| (q, side / 2.0)));
                continue;
            }
            // Itself, or others at the same place, which the spiral avoids.
            if far > 1e-9 {
                let by = strong * square.count / (far * far);
                force = [force[0] + d[0] * by, force[1] + d[1] * by];
            }
        }
        // At the distance `long` it is as strong as the pull of one link.
        force
    }

    fn overlap(&self, part: &Part, a: usize, b: usize) -> Option<[f64; 2]> {
        #[cfg(test)]
        LOOKS.with(|looks| looks.set(looks.get() + 1));
        let mut over = [0.0; 2];
        for (i, over) in over.iter_mut().enumerate() {
            let room = f64::from(part.sizes[a][i] + part.sizes[b][i]) / 2.0 + self.gap[i] / 2.0;
            *over = room - (self.at[a][i] - self.at[b][i]).abs();
            if *over <= 1e-6 {
                return None;
            }
        }
        Some(over)
    }

    /// The pairs of nodes that lie over each other or closer than half the gap.
    ///
    /// Nodes of about one size share their cells, so that one large node does not make the cells of all
    /// small ones large.
    fn touching(&self, part: &Part) -> Vec<(usize, usize, [f64; 2])> {
        let class = |size: f32| (f64::from(size).max(1.0)).log2().ceil() as i32;
        let mut classes: BTreeMap<[i32; 2], Cells> = BTreeMap::new();
        let mut out = Vec::new();
        for (n, &at) in self.at.iter().enumerate() {
            let own = part.sizes[n];
            for (&kind, cells) in &classes {
                let side = kind.map(|k| f64::from(k).exp2());
                // The cells in which the middle of a node that touches this one can lie.
                let [x, y] = [0, 1].map(|i| {
                    let reach = (f64::from(own[i]) + side[i] + self.gap[i]) / 2.0;
                    [at[i] - reach, at[i] + reach].map(|v| (v / side[i]).floor() as i64)
                });
                let mut look = |others: &[usize]| {
                    let over = |&other: &usize| Some((other, n, self.overlap(part, other, n)?));
                    out.extend(others.iter().filter_map(over));
                };
                let count = x[1].abs_diff(x[0]).saturating_mul(y[1].abs_diff(y[0]));
                if count > cells.len() as u64 {
                    let here = |(cx, cy): &(i64, i64)| {
                        (x[0]..=x[1]).contains(cx) && (y[0]..=y[1]).contains(cy)
                    };
                    let within = cells.iter().filter(|(cell, _)| here(cell));
                    within.for_each(|(_, others)| look(others));
                } else {
                    for cell in (x[0]..=x[1]).flat_map(|x| (y[0]..=y[1]).map(move |y| (x, y))) {
                        look(cells.get(&cell).map_or(&[], Vec::as_slice));
                    }
                }
            }
            let kind = own.map(class);
            let side = kind.map(|k| f64::from(k).exp2());
            let cell = [0, 1].map(|i| (at[i] / side[i]).floor() as i64);
            let cells = classes.entry(kind).or_default();
            cells.entry((cell[0], cell[1])).or_default().push(n);
        }
        out
    }

    /// Moves nodes that lie over each other apart once, and says whether there were none.
    fn part_nodes(&mut self, part: &Part) -> bool {
        let touching = self.touching(part);
        if touching.is_empty() {
            return true;
        }
        self.pushes += 1;
        if self.pushes > PUSHES {
            // More room for all; places differ, so this comes to an end.
            for at in &mut self.at {
                *at = at.map(|v| v * 1.2);
            }
            if self.pushes <= 2 * PUSHES {
                return false;
            }
            self.in_rows(part);
            return true;
        }
        for (a, b, over) in touching {
            let i = usize::from(over[1] < over[0]);
            let by = over[i] / 2.0 + 1e-3;
            let by = if self.at[a][i] <= self.at[b][i] {
                by
            } else {
                -by
            };
            self.at[a][i] -= by;
            self.at[b][i] += by;
        }
        false
    }

    /// The last way out: a grid in the order of the nodes.
    fn in_rows(&mut self, part: &Part) {
        let columns = (part.sizes.len() as f64).sqrt().ceil().max(1.0) as usize;
        let side = [0, 1].map(|i| {
            let widest = part.sizes.iter().map(|s| s[i]).fold(0.0, f32::max);
            f64::from(widest) + self.gap[i]
        });
        for (n, at) in self.at.iter_mut().enumerate() {
            *at = [
                (n % columns) as f64 * side[0],
                (n / columns) as f64 * side[1],
            ];
        }
    }
}

/// The quarter of a square in which a point lies, and the corner of that quarter.
fn quarter(at: [f64; 2], corner: [f64; 2], half: f64) -> (usize, [f64; 2]) {
    let right = at[0] >= corner[0] + half;
    let below = at[1] >= corner[1] + half;
    let inside = [
        corner[0] + if right { half } else { 0.0 },
        corner[1] + if below { half } else { 0.0 },
    ];
    (usize::from(right) + 2 * usize::from(below), inside)
}
