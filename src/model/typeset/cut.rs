//! The part that two areas have in common, for what a page cuts at the edge of another area.
//!
//! A line runs from the top to the bottom over the edges of both areas. Between two heights where
//! something changes, each common part is bounded by two straight edges. Such parts are joined
//! downwards, so that a plain area stays one area.

use std::cell::Cell;

/// A point of a page.
pub(super) type Point = [f64; 2];

/// An area with straight edges.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Region {
    pub parts: Vec<Vec<Point>>,
    /// Whether parts within parts are holes, whatever their direction.
    pub even_odd: bool,
}

/// More edges than this are not cut: the area stays whole.
const MOST_EDGES: usize = 20_000;
/// The most crossings that count between two heights.
const MOST_CROSSINGS: usize = 4_000;
/// Two places nearer than this are the same, in points.
const SAME: f64 = 1e-6;

/// How much work all cuts of a document may take together; after that, areas stay whole. A page can
/// ask for thousands of masks with thousands of parts each.
const MOST_WORK: u64 = 1_500_000_000;

thread_local! {
    static WORK: Cell<u64> = const { Cell::new(0) };
}

/// A new document has all of the work before it.
pub(super) fn begin() {
    WORK.set(0);
}

/// Counts work, and says whether more is allowed.
fn works(amount: usize) -> bool {
    let all = WORK.get().saturating_add(amount as u64);
    WORK.set(all);
    all < MOST_WORK
}

struct Edge {
    top: Point,
    bottom: Point,
    /// 1 if the area runs down here, -1 if up.
    turn: i32,
    /// Whether it belongs to the area that cuts.
    cuts: bool,
}

impl Edge {
    fn at(&self, y: f64) -> f64 {
        let high = self.bottom[1] - self.top[1];
        let share = ((y - self.top[1]) / high).clamp(0.0, 1.0);
        self.top[0] + share * (self.bottom[0] - self.top[0])
    }
}

/// A part that may still go on below: its left and its right edge from the top.
struct Open {
    left: Vec<Point>,
    right: Vec<Point>,
}

impl Open {
    fn closed(mut self) -> Vec<Point> {
        self.right.reverse();
        self.left.append(&mut self.right);
        self.left.dedup_by(|a, b| near(*a, *b));
        self.left
    }
}

fn near(a: Point, b: Point) -> bool {
    (a[0] - b[0]).abs() < SAME && (a[1] - b[1]).abs() < SAME
}

impl Region {
    /// An area that is a rectangle along the edges of the page: left, top, right and bottom.
    pub fn rect(&self) -> Option<[f64; 4]> {
        let [part] = self.parts.as_slice() else {
            return None;
        };
        let mut corners = part.clone();
        corners.dedup_by(|a, b| near(*a, *b));
        if corners.len() > 1 && near(corners[0], corners[corners.len() - 1]) {
            corners.pop();
        }
        let [a, b, c, d] = corners.as_slice() else {
            return None;
        };
        let flat = |p: &Point, q: &Point| (p[1] - q[1]).abs() < SAME;
        let steep = |p: &Point, q: &Point| (p[0] - q[0]).abs() < SAME;
        let is_rect = flat(a, b) && steep(b, c) && flat(c, d) && steep(d, a)
            || steep(a, b) && flat(b, c) && steep(c, d) && flat(d, a);
        is_rect.then(|| {
            [
                a[0].min(c[0]),
                a[1].min(c[1]),
                a[0].max(c[0]),
                a[1].max(c[1]),
            ]
        })
    }

    /// Left, top, right and bottom; nothing for an empty area.
    pub fn bounds(&self) -> Option<[f64; 4]> {
        bounds(self.parts.iter().flatten().copied())
    }

    /// How large it is, if its parts do not cover each other.
    pub fn size(&self) -> f64 {
        let twice = |part: &Vec<Point>| -> f64 {
            let next = part.iter().skip(1).chain(part.first());
            let parts = part.iter().zip(next);
            parts.map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum()
        };
        self.parts.iter().map(|part| twice(part).abs() / 2.0).sum()
    }

    fn edges(&self, cuts: bool, out: &mut Vec<Edge>) {
        for part in &self.parts {
            let next = part.iter().skip(1).chain(part.first());
            for (a, b) in part.iter().zip(next) {
                if a[1] < b[1] {
                    out.push(Edge {
                        top: *a,
                        bottom: *b,
                        turn: 1,
                        cuts,
                    });
                } else if b[1] < a[1] {
                    out.push(Edge {
                        top: *b,
                        bottom: *a,
                        turn: -1,
                        cuts,
                    });
                }
            }
        }
    }

    /// What lies in both areas.
    pub fn within(&self, cut: &Region) -> Region {
        self.combined(cut, false).unwrap_or_else(|| self.clone())
    }

    /// The part of this area that lies outside the other one; nothing if both have too many edges.
    pub fn without(&self, cut: &Region) -> Option<Region> {
        self.combined(cut, true)
    }

    fn combined(&self, cut: &Region, outside: bool) -> Option<Region> {
        let mut edges = Vec::new();
        self.edges(false, &mut edges);
        cut.edges(true, &mut edges);
        if edges.len() > MOST_EDGES || !works(edges.len() * 20 + 200) {
            return None;
        }
        edges.sort_by(|a, b| a.top[1].total_cmp(&b.top[1]));
        let mut heights: Vec<f64> = edges.iter().flat_map(|e| [e.top[1], e.bottom[1]]).collect();
        heights.sort_by(f64::total_cmp);
        heights.dedup();
        let mut run = Run {
            odd: [self.even_odd, cut.even_odd],
            outside,
            open: Vec::new(),
            done: Vec::new(),
        };
        let (mut next, mut live) = (0, Vec::<usize>::new());
        for pair in heights.windows(2) {
            let [from, to] = [pair[0], pair[1]];
            while edges.get(next).is_some_and(|e| e.top[1] <= from) {
                live.push(next);
                next += 1;
            }
            live.retain(|i| edges[*i].bottom[1] > from);
            if !works(live.len() * (live.len() + 20)) {
                return None;
            }
            let mut row: Vec<&Edge> = live.iter().map(|i| &edges[*i]).collect();
            for [from, to] in strips(&mut row, from, to) {
                works(row.len() * 20);
                run.strip(&mut row, from, to);
            }
        }
        run.done.extend(run.open.drain(..).map(Open::closed));
        run.done.retain(|part| part.len() > 2);
        Some(Region {
            parts: run.done,
            even_odd: false,
        })
    }
}

/// Left, top, right and bottom of some points.
pub(super) fn bounds(points: impl Iterator<Item = Point>) -> Option<[f64; 4]> {
    points.fold(None, |all, [x, y]| {
        let [l, t, r, b] = all.unwrap_or([x, y, x, y]);
        Some([l.min(x), t.min(y), r.max(x), b.max(y)])
    })
}

/// The heights between which no two edges cross.
fn strips(row: &mut [&Edge], from: f64, to: f64) -> Vec<[f64; 2]> {
    row.sort_by(|a, b| {
        let place = |e: &Edge| (e.at(from), e.at(to));
        let (a, b) = (place(a), place(b));
        a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
    });
    let mut cuts = vec![from, to];
    let bottom: Vec<f64> = row.iter().map(|e| e.at(to)).collect();
    // Two edges cross if their order at the bottom is not that at the top.
    for (i, a) in row.iter().enumerate() {
        for (j, b) in row.iter().enumerate().skip(i + 1) {
            if bottom[j] >= bottom[i] - SAME || cuts.len() > MOST_CROSSINGS {
                continue;
            }
            let before = b.at(from) - a.at(from);
            let after = bottom[i] - bottom[j];
            cuts.push(from + (to - from) * before / (before + after));
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < SAME / 10.0);
    cuts.windows(2).map(|w| [w[0], w[1]]).collect()
}

struct Run {
    odd: [bool; 2],
    /// What lies outside the second area counts.
    outside: bool,
    open: Vec<Open>,
    done: Vec<Vec<Point>>,
}

impl Run {
    fn strip(&mut self, row: &mut [&Edge], from: f64, to: f64) {
        let middle = f64::midpoint(from, to);
        row.sort_by(|a, b| a.at(middle).total_cmp(&b.at(middle)));
        let mut turns = [0, 0];
        let mut left: Option<&Edge> = None;
        let mut open = Vec::new();
        for edge in row.iter() {
            turns[usize::from(edge.cuts)] += edge.turn;
            let [inner, cut] = [0, 1].map(|i| {
                if self.odd[i] {
                    turns[i] % 2 != 0
                } else {
                    turns[i] != 0
                }
            });
            let inside = inner && cut != self.outside;
            match (left, inside) {
                (None, true) => left = Some(edge),
                (Some(start), false) => {
                    left = None;
                    self.part(start, edge, from, to, &mut open);
                }
                _ => {}
            }
        }
        self.done.extend(self.open.drain(..).map(Open::closed));
        self.open = open;
    }

    /// Adds the part between two edges to one that ends where it begins.
    fn part(&mut self, left: &Edge, right: &Edge, from: f64, to: f64, open: &mut Vec<Open>) {
        let top = [[left.at(from), from], [right.at(from), from]];
        let bottom = [[left.at(to), to], [right.at(to), to]];
        let goes_on = |o: &Open| {
            let ends = [o.left.last(), o.right.last()];
            ends.iter()
                .zip(top)
                .all(|(a, b)| a.is_some_and(|a| near(*a, b)))
        };
        let mut part = match self.open.iter().position(goes_on) {
            Some(i) => self.open.swap_remove(i),
            None => Open {
                left: vec![top[0]],
                right: vec![top[1]],
            },
        };
        for (side, point) in [(&mut part.left, bottom[0]), (&mut part.right, bottom[1])] {
            // A straight edge needs no point in its middle.
            if let [.., a, b] = side.as_slice() {
                let (u, v) = (
                    [b[0] - a[0], b[1] - a[1]],
                    [point[0] - b[0], point[1] - b[1]],
                );
                if (u[0] * v[1] - u[1] * v[0]).abs() < SAME * (v[1] + u[1]) {
                    side.pop();
                }
            }
            side.push(point);
        }
        open.push(part);
    }
}

#[cfg(test)]
mod tests {
    use super::{Point, Region};

    fn square(l: f64, t: f64, r: f64, b: f64) -> Vec<Point> {
        vec![[l, t], [r, t], [r, b], [l, b]]
    }

    fn region(parts: Vec<Vec<Point>>, even_odd: bool) -> Region {
        Region { parts, even_odd }
    }

    fn size(r: &Region) -> f64 {
        r.size()
    }

    fn circle(x: f64, y: f64, r: f64, n: u32) -> Vec<Point> {
        (0..n)
            .map(|i| {
                let (s, c) = (f64::from(i) * std::f64::consts::TAU / f64::from(n)).sin_cos();
                [x + r * c, y + r * s]
            })
            .collect()
    }

    #[test]
    fn plain_areas_stay_one_part() {
        let a = region(vec![square(0.0, 0.0, 10.0, 10.0)], false);
        let b = region(vec![square(5.0, 5.0, 20.0, 20.0)], false);
        let both = a.within(&b);
        assert_eq!(both.rect(), Some([5.0, 5.0, 10.0, 10.0]));
        let round = region(vec![circle(5.0, 5.0, 4.0, 60)], false);
        let both = round.within(&a);
        assert_eq!(both.parts.len(), 1);
        assert!((size(&both) - size(&round)).abs() < 1e-6);
    }

    #[test]
    fn holes_and_turns_count() {
        let inner = vec![[3.0, 3.0], [3.0, 7.0], [7.0, 7.0], [7.0, 3.0]];
        let ring = region(vec![square(0.0, 0.0, 10.0, 10.0), inner.clone()], false);
        let whole = region(vec![square(0.0, 0.0, 10.0, 10.0)], false);
        assert!((size(&whole.within(&ring)) - 84.0).abs() < 1e-6);
        let same_turn: Vec<Point> = inner.iter().rev().copied().collect();
        let filled = region(vec![square(0.0, 0.0, 10.0, 10.0), same_turn.clone()], false);
        assert!((size(&whole.within(&filled)) - 100.0).abs() < 1e-6);
        let odd = region(vec![square(0.0, 0.0, 10.0, 10.0), same_turn], true);
        assert!((size(&whole.within(&odd)) - 84.0).abs() < 1e-6);
    }

    #[test]
    fn crossing_edges_are_found() {
        // Two triangles that make a star with six points.
        let up = region(vec![vec![[0.0, 3.0], [6.0, 3.0], [3.0, 9.0]]], false);
        let down = region(vec![vec![[0.0, 7.0], [3.0, 1.0], [6.0, 7.0]]], false);
        let both = up.within(&down);
        assert_eq!(both.parts.len(), 1);
        assert!((size(&both) - size(&down.within(&up))).abs() < 1e-9);
        // A bow tie crosses itself.
        let tie = region(
            vec![vec![[0.0, 0.0], [4.0, 4.0], [4.0, 0.0], [0.0, 4.0]]],
            false,
        );
        let all = region(vec![square(-1.0, -1.0, 5.0, 5.0)], false);
        assert!((size(&tie.within(&all)) - 8.0).abs() < 1e-6);
    }
}
