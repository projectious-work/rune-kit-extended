//! The lines of a [`Pedigree`]: between partners, down to their children, and around everybody else.

use std::collections::HashMap;

use super::Pedigree;

/// The least distance of a line that passes a row from the persons in it.
const CLEAR: f32 = 0.45;
/// Lines closer than this look like one.
const SAME: f32 = 0.06;
/// The distance between lines that pass a row outside of it.
const OUTSIDE: f32 = 0.15;

/// How high something lies in the drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Level {
    /// At the middle of the signs of a generation.
    Person(usize),
    /// Just above the signs of a generation, from 0 upwards: lines between partners who do not stand side
    /// by side.
    Roof(usize, usize),
    /// Above those, from 0 upwards: lines that join brothers and sisters.
    Track(usize, usize),
}

/// A place on a line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Point {
    /// The distance from the left edge, as in [`super::FamilyPlaces::at`].
    pub(crate) x: f32,
    /// How far beside it, in sizes of a sign.
    pub(crate) lean: f32,
    pub(crate) level: Level,
}

impl Point {
    fn new(x: f32, level: Level) -> Point {
        let lean = 0.0;
        Point { x, lean, level }
    }
}

/// The lines of one couple.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CoupleWays {
    /// What joins the partners.
    pub(crate) bond: Vec<[Point; 2]>,
    /// From there down to the line of the children, and that line.
    pub(crate) trunk: Vec<[Point; 2]>,
    /// From that line to each child. A child in a later generation has more than two points.
    pub(crate) children: Vec<(usize, Vec<Point>)>,
}

/// The lines of all couples, and the room that they take.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Ways {
    pub(crate) couples: Vec<CoupleWays>,
    /// The most lines above each other of each kind.
    pub(crate) roofs: usize,
    pub(crate) tracks: usize,
    /// The place of the line farthest to the right.
    pub(crate) right: f32,
}

/// A horizontal line above a row, with the places where others reach it from above and leave it below.
struct Across {
    number: usize,
    ends: [f32; 2],
    above: Vec<f32>,
    below: Vec<f32>,
}

struct Planner<'a> {
    rows: &'a [Vec<usize>],
    generation: &'a [usize],
    across: &'a [f32],
    /// Whether a person and the next one in their row are joined by a straight line.
    joined: Vec<bool>,
    /// Lines that pass rows: the place, the first and the last row.
    passing: Vec<(f32, usize, usize)>,
    roofs: HashMap<usize, Vec<Across>>,
    tracks: HashMap<usize, Vec<Across>>,
    /// How many lines leave the sign of a person to the left and to the right.
    leaving: HashMap<(usize, bool), usize>,
}

impl Planner<'_> {
    /// Whether a line can pass a row at a place.
    fn free(&self, row: usize, x: f32) -> bool {
        let row = &self.rows[row];
        let next = row.partition_point(|p| self.across[*p] < x);
        let before = next.checked_sub(1).map(|at| row[at]);
        let near = |p: usize| (self.across[p] - x).abs() < CLEAR;
        !before.is_some_and(|p| near(p) || (next < row.len() && self.joined[p]))
            && !row.get(next).is_some_and(|p| near(*p))
    }

    /// The place closest to `wish` where a line can pass these rows without touching anybody. In the row
    /// below them it stands above nobody but `child`, because lines go down to each person there.
    fn pass(&mut self, [first, last]: [usize; 2], wish: f32, child: Option<usize>) -> f32 {
        let taken = |x: f32| {
            let mut others = self.passing.iter();
            others.any(|(o, from, to)| (o - x).abs() < SAME && *from <= last + 1 && first <= to + 1)
        };
        let above = |x: f32| {
            let below = self.rows.get(last + 1).into_iter().flatten();
            let mut others = below.filter(|p| Some(**p) != child);
            others.any(|p| (self.across[*p] - x).abs() < SAME)
        };
        let good = |x: f32| (first..=last).all(|r| self.free(r, x)) && !taken(x) && !above(x);
        let persons = self.rows[first..=last].iter().flatten();
        let mut places: Vec<f32> = persons
            .flat_map(|p| [self.across[*p] - 0.5, self.across[*p] + 0.5])
            .chain([wish])
            .collect();
        places.sort_by(|a, b| (a - wish).abs().total_cmp(&(b - wish).abs()));
        let edge = places.iter().copied().fold(wish, f32::max);
        let outside =
            (0..=2 * (self.passing.len() + self.across.len())).map(|n| edge + n as f32 * OUTSIDE);
        // Left of the first person there is room for one line only.
        let mut all = places.iter().copied().chain(outside);
        let found = all.find(|x| *x >= -0.5 && good(*x)).unwrap_or(edge);
        self.passing.push((found, first, last));
        found
    }

    /// The place on the edge of a sign from which a line leaves to a side.
    fn leave(&mut self, person: usize, to: f32) -> f32 {
        let right = to > self.across[person];
        let count = self.leaving.entry((person, right)).or_default();
        let lean = 0.3 - 0.1 * (*count).min(3) as f32;
        *count += 1;
        if right { lean } else { -lean }
    }

    fn at(&self, person: usize) -> Point {
        Point::new(self.across[person], Level::Person(self.generation[person]))
    }

    /// Joins partners who do not stand side by side, and gives the place from where the line to their
    /// children goes down.
    fn around(
        &mut self,
        partners: [usize; 2],
        children: bool,
        bond: &mut Vec<[Point; 2]>,
    ) -> Point {
        let [mut upper, mut lower] = partners;
        if self.generation[upper] > self.generation[lower] {
            std::mem::swap(&mut upper, &mut lower);
        }
        let (from, to) = (self.generation[upper], self.generation[lower]);
        let mut start = self.across[upper];
        if from < to {
            // Over the older one, down past the rows between them, then over the younger one.
            let pass = self.pass([from, to - 1], self.across[lower], None);
            let number = put(
                self.roofs.entry(from).or_default(),
                &[start, pass],
                &[],
                &[],
            );
            let roof = Level::Roof(from, number);
            let leg = self.leg(upper, pass, roof);
            bond.push(leg);
            bond.push([leg[1], Point::new(pass, roof)]);
            start = pass;
        }
        let end = self.across[lower];
        let mut ends = vec![start, end];
        let down = if children {
            self.pass([to, to], f32::midpoint(start, end), None)
        } else {
            start
        };
        ends.push(down);
        let number = put(self.roofs.entry(to).or_default(), &ends, &[], &[]);
        let roof = Level::Roof(to, number);
        let first = if from < to {
            // From the first line to this one.
            let above = bond.last().map_or(roof, |b| b[1].level);
            [Point::new(start, above), Point::new(start, roof)]
        } else {
            self.leg(upper, end, roof)
        };
        let second = self.leg(lower, start, roof);
        bond.extend([first, second]);
        // The line ends where the lines to the signs begin, or where the one to the children does.
        let down = Point::new(down, roof);
        let mut corners = vec![first[1], second[1]];
        corners.extend(children.then_some(down));
        corners.sort_by(|a, b| (a.x + a.lean / 4.0).total_cmp(&(b.x + b.lean / 4.0)));
        bond.push([corners[0], corners[corners.len() - 1]]);
        down
    }

    /// From a person up to a line above them.
    fn leg(&mut self, person: usize, to: f32, roof: Level) -> [Point; 2] {
        let lean = self.leave(person, to);
        let foot = self.at(person);
        [
            foot,
            Point {
                level: roof,
                ..foot
            },
        ]
        .map(|p| Point { lean, ..p })
    }

    /// The lines from a couple in the generation `row` to the children, each with the place where the
    /// line to them begins.
    fn down(&mut self, row: usize, from: Point, children: &[(usize, f32)], ways: &mut CoupleWays) {
        let first = row + 1;
        let hooks: Vec<f32> = children
            .iter()
            .map(|&(child, hook)| {
                let to = self.generation[child];
                if to > first {
                    self.pass([first, to - 1], self.across[child], Some(child))
                } else {
                    hook
                }
            })
            .collect();
        let mut ends = hooks.clone();
        ends.push(from.x);
        let number = put(
            self.tracks.entry(first).or_default(),
            &ends,
            &[from.x],
            &hooks,
        );
        let track = Level::Track(first, number);
        let [low, high] = span(&ends);
        ways.trunk = vec![
            [from, Point::new(from.x, track)],
            [Point::new(low, track), Point::new(high, track)],
        ];
        for (&(child, _), hook) in children.iter().zip(hooks) {
            let (to, x) = (self.generation[child], self.across[child]);
            let mut line = vec![Point::new(hook, track)];
            if to > first && (hook - x).abs() > f32::EPSILON {
                let tracks = self.tracks.entry(to).or_default();
                let beside = Level::Track(to, put(tracks, &[hook, x], &[hook], &[x]));
                line.extend([Point::new(hook, beside), Point::new(x, beside)]);
            }
            line.push(self.at(child));
            ways.children.push((child, line));
        }
    }
}

fn span(of: &[f32]) -> [f32; 2] {
    let of = of.iter().copied();
    [
        of.clone().fold(f32::INFINITY, f32::min),
        of.fold(f32::NEG_INFINITY, f32::max),
    ]
}

/// Finds a place for a line among the others above a row: the lowest where it lies on no other one, and
/// where what comes from above to one line does not run into what goes down from another.
fn put(others: &mut Vec<Across>, ends: &[f32], above: &[f32], below: &[f32]) -> usize {
    let ends = span(ends);
    let meet = |a: &[f32], b: &[f32]| a.iter().any(|x| b.iter().any(|y| (x - y).abs() < SAME));
    let mut used = vec![false; others.len() + 1];
    let (mut least, mut most) = (0, usize::MAX);
    for other in others.iter() {
        if other.ends[1] + 0.2 >= ends[0] && ends[1] + 0.2 >= other.ends[0] {
            used[other.number] = true;
            if meet(above, &other.below) {
                least = least.max(other.number + 1);
            }
            if meet(below, &other.above) {
                most = most.min(other.number);
            }
        }
    }
    let open = |n: &usize| !used[*n];
    let number = (least..used.len().min(most)).find(open);
    let number = number.or_else(|| (0..used.len()).find(open)).unwrap_or(0);
    others.push(Across {
        number,
        ends,
        above: above.to_vec(),
        below: below.to_vec(),
    });
    number
}

impl Pedigree {
    /// The lines of the family for persons in these rows and places.
    pub(super) fn ways(&self, rows: &[Vec<usize>], generation: &[usize], across: &[f32]) -> Ways {
        let mut number = vec![0; across.len()];
        for row in rows {
            for (at, person) in row.iter().enumerate() {
                number[*person] = at;
            }
        }
        let mut joined = vec![false; across.len()];
        let beside = |[a, b]: [usize; 2]| {
            generation[a] == generation[b] && number[a].abs_diff(number[b]) == 1
        };
        for [a, b] in self.couples.iter().map(|c| c.partners) {
            if beside([a, b]) {
                joined[if number[a] < number[b] { a } else { b }] = true;
            }
        }
        let mut plan = Planner {
            rows,
            generation,
            across,
            joined,
            passing: Vec::new(),
            roofs: HashMap::new(),
            tracks: HashMap::new(),
            leaving: HashMap::new(),
        };
        // Short lines first, so that they lie below the long ones.
        let wide = |at: usize| {
            let [a, b] = self.couples[at].partners;
            (across[a] - across[b]).abs()
        };
        let mut order: Vec<usize> = (0..self.couples.len()).collect();
        order.sort_by(|a, b| wide(*a).total_cmp(&wide(*b)));
        let mut couples = vec![CoupleWays::default(); self.couples.len()];
        let mut from = vec![None; self.couples.len()];
        for at in order {
            let couple = &self.couples[at];
            let [a, b] = couple.partners;
            from[at] = Some(if beside([a, b]) {
                couples[at].bond.push([plan.at(a), plan.at(b)]);
                Point::new(f32::midpoint(across[a], across[b]), plan.at(a).level)
            } else {
                let children = !couple.children.is_empty();
                plan.around([a, b], children, &mut couples[at].bond)
            });
        }
        // Twins hang from one place, if they stand in one generation.
        let mut hook = across.to_vec();
        for (twins, _) in self.twins() {
            if twins.iter().all(|t| generation[*t] == generation[twins[0]]) {
                let middle = twins.iter().map(|t| across[*t]).sum::<f32>() / twins.len() as f32;
                twins.iter().for_each(|t| hook[*t] = middle);
            }
        }
        for (at, couple) in self.couples.iter().enumerate() {
            let Some(from) = from[at].filter(|_| !couple.children.is_empty()) else {
                continue;
            };
            let row = couple.partners.map(|p| generation[p]);
            let children: Vec<(usize, f32)> =
                couple.children.iter().map(|c| (*c, hook[*c])).collect();
            plan.down(row[0].max(row[1]), from, &children, &mut couples[at]);
        }
        let most = |of: &HashMap<usize, Vec<Across>>| {
            let all = of.values().flatten().map(|a| a.number + 1);
            all.max().unwrap_or(0)
        };
        Ways {
            roofs: most(&plan.roofs),
            tracks: most(&plan.tracks),
            right: plan.passing.iter().map(|p| p.0).fold(0.0, f32::max),
            couples,
        }
    }
}
