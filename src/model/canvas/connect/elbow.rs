//! The way of an elbow arrow: level and upright parts around the two elements at its ends, with as few
//! corners as possible.
//!
//! The way runs on a grid of the few lines that matter: through the ends, around the elements, halfway
//! between them, and through the parts that the user has set. The cheapest way on it is searched, where
//! a corner costs more than any detour, and what the user has set must be passed in its order.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::super::geometry::{inside, middle};
use super::edge::{Held, parts};

/// The room between an element and a way around it, in points.
const AROUND: f32 = 36.0;
/// The least room between an element and a way along its side, in points.
const NEAR: f32 = 16.0;
/// The least room for the arrow between two elements that stand close to each other, in points.
const SHORT: f32 = 4.0;
/// How far the middles of two elements may differ for an arrow to go straight, in points.
const LEVEL: f32 = 8.0;
/// Lines of the grid that are closer to each other than this are one, in points.
const SAME: f32 = 0.05;
/// The most parts that the user can set.
const PINS: usize = 16;

/// What a corner costs. A point of length costs 8.
const CORNER: u64 = 40_000;
/// What it costs to go along right beside an element.
const BESIDE: u64 = CORNER / 2 * 5;
/// What it costs to pass a part of the user without following it, which takes that part away.
const PASS: u64 = CORNER / 2 * 7;
/// What it costs to go through an element.
const THROUGH: u64 = CORNER * 100;

/// Right, left, down, up. The opposite of a direction is `d ^ 1`, its axis `d / 2`.
const WAYS: [[f32; 2]; 4] = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]];

/// A part that the user has set: on which axis it runs, and where it lies on the other one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pin {
    pub(super) axis: usize,
    pub(super) at: f32,
}

impl Pin {
    /// The line of a part between two points, if it is level or upright.
    pub(super) fn of(a: [f32; 2], b: [f32; 2]) -> Option<Pin> {
        let [dx, dy] = [(b[0] - a[0]).abs(), (b[1] - a[1]).abs()];
        let (axis, long, off) = if dx >= dy { (0, dx, dy) } else { (1, dy, dx) };
        (long > 0.0 && off <= 0.01 * long + SAME).then(|| Pin {
            axis,
            at: a[1 - axis],
        })
    }
}

/// The points of a line, and which of its parts the user has set.
#[derive(Clone, Debug, Default)]
pub(super) struct Route {
    pub(super) points: Vec<[f32; 2]>,
    pub(super) pinned: Vec<usize>,
}

/// An end of an elbow arrow: a free point, or an element.
pub(super) struct End {
    at: [f32; 2],
    held: Option<Held>,
}

/// Where a way can begin: the end of the arrow, where the way is out of the element, and its direction.
#[derive(Clone, Copy, Debug)]
struct Port {
    end: [f32; 2],
    out: [f32; 2],
    way: usize,
}

/// The two sides of a box on an axis.
fn span(area: [f32; 4], axis: usize) -> [f32; 2] {
    [area[axis], area[axis] + area[axis + 2]]
}

fn holds(held: &Held, other: &End) -> bool {
    match &other.held {
        Some(other) => {
            (0..2).all(|axis| {
                let (a, b) = (span(held.bounds, axis), span(other.bounds, axis));
                a[0] <= b[0] && b[1] <= a[1]
            }) && inside(other.aim, &held.edge)
        }
        None => inside(other.at, &held.edge),
    }
}

impl End {
    pub(super) fn new(at: [f32; 2], held: Option<Held>) -> End {
        let at = held.as_ref().map_or(at, |held| held.aim);
        End { at, held }
    }

    fn central(&self) -> bool {
        self.held.as_ref().is_some_and(|held| held.central)
    }

    /// The box to go around. A free end is a point.
    fn area(&self) -> [f32; 4] {
        let point = [self.at[0], self.at[1], 0.0, 0.0];
        self.held.as_ref().map_or(point, |held| held.bounds)
    }

    /// How far it is from the aim to the edge in each direction.
    fn ways_out(held: &Held) -> [Option<f32>; 4] {
        let mut far: [Option<f32>; 4] = [None; 4];
        for (a, b) in parts(&held.edge) {
            for axis in 0..2 {
                let (across, aim) = (1 - axis, held.aim);
                if (a[across] > aim[across]) == (b[across] > aim[across]) {
                    continue;
                }
                let t = (aim[across] - a[across]) / (b[across] - a[across]);
                let on = a[axis] + t * (b[axis] - a[axis]) - aim[axis];
                for (way, on) in [(axis * 2, on), (axis * 2 + 1, -on)] {
                    // An aim on the edge is not always quite on it.
                    if on > -1.0 {
                        far[way] = Some(far[way].map_or(on, |far| far.max(on)));
                    }
                }
            }
        }
        far
    }

    /// Where a way can begin. `within` says that the other end is inside this element.
    fn ports(&self, within: bool, gap: f32) -> Vec<Port> {
        let free = |way| Port {
            end: self.at,
            out: self.at,
            way,
        };
        let Some(held) = &self.held else {
            return (0..4).map(free).collect();
        };
        if within && held.central {
            return (0..4).map(free).collect();
        }
        let sides = [0, 1, 2, 3].map(|way: usize| {
            let [low, high] = span(held.bounds, way / 2);
            let at = held.aim[way / 2];
            if way.is_multiple_of(2) {
                high - at
            } else {
                at - low
            }
        });
        let mut far = End::ways_out(held);
        if far.iter().all(Option::is_none) {
            far = sides.map(Some);
        }
        let port = |way: usize| {
            let far = far[way]?;
            let on = |far: f32| [0, 1].map(|i| held.aim[i] + WAYS[way][i] * far);
            Some(if within {
                let end = on(far - gap);
                let way = way ^ 1;
                Port { end, out: end, way }
            } else {
                Port {
                    end: on(far + gap),
                    out: on(far.max(sides[way]) + gap),
                    way,
                }
            })
        };
        if held.central {
            return (0..4).filter_map(port).collect();
        }
        // The side that the aim is nearest to, compared with the size of the element.
        let size = |way: usize| held.bounds[way / 2 + 2].max(f32::MIN_POSITIVE);
        let near = |way: &usize| far[*way].map_or(f32::INFINITY, |_| sides[*way] / size(*way));
        let side = (0..4).min_by(|a, b| near(a).total_cmp(&near(b)));
        side.and_then(port).into_iter().collect()
    }
}

/// The room between two boxes on each axis, less than 0 where they cover each other.
fn room(a: [f32; 4], b: [f32; 4]) -> [f32; 2] {
    [0, 1].map(|axis| {
        let (a, b) = (span(a, axis), span(b, axis));
        (b[0] - a[1]).max(a[0] - b[1])
    })
}

/// Finds the way. `itself` says that both ends hold on to the same element, `aside` how far the way
/// goes beside that of another arrow between the same two.
pub(super) fn route(mut ends: [End; 2], itself: bool, aside: [f32; 2], pins: &[Pin]) -> Route {
    let within = [0, 1].map(|i| {
        let held = ends[i].held.as_ref();
        !itself && held.is_some_and(|held| holds(held, &ends[1 - i]))
    });
    let apart = room(ends[0].area(), ends[1].area());
    if !itself && ends.iter().all(End::central) {
        level(&mut ends, apart);
    }
    let gaps = ends
        .each_ref()
        .map(|end| end.held.as_ref().map_or(0.0, |h| h.gap));
    let least = apart[0].max(apart[1]);
    let sum = gaps[0] + gaps[1];
    let share = if itself || least < SHORT || sum <= 0.0 {
        1.0
    } else {
        ((least - SHORT) / sum).clamp(0.0, 1.0)
    };
    let from = ends[0].ports(within[0], gaps[0] * share);
    let mut to = ends[1].ports(within[1], gaps[1] * share);
    if itself && from.len() == 1 && to.len() == 1 && from[0].out == to[0].out {
        // An arrow that starts and ends at the same point has to end at another side.
        if let Some(held) = &mut ends[1].held {
            held.aim = middle(held.bounds);
            held.central = true;
        }
        to = ends[1].ports(false, gaps[1]);
        to.retain(|port| port.way != from[0].way);
    }
    let boxes: Vec<[f32; 4]> = (0..2)
        .filter(|i| ends[*i].held.is_some() && !within[*i])
        .map(|i| ends[i].area())
        .collect();
    let mut pins = pins.to_vec();
    pins.dedup();
    pins.truncate(PINS);
    let areas = [0, 1].map(|i| {
        let point = [ends[i].at[0], ends[i].at[1], 0.0, 0.0];
        if within[i] { point } else { ends[i].area() }
    });
    let near = if least > 0.0 && !itself {
        NEAR.min(least * 0.4)
    } else {
        NEAR
    };
    let grid = Grid {
        lines: [0, 1].map(|axis| lines(axis, areas, [&from, &to], aside, &pins)),
        boxes,
        near,
        pins,
        itself,
    };
    grid.route(&from, &to)
}

/// Lets an arrow go straight between two elements that stand almost level.
fn level(ends: &mut [End; 2], apart: [f32; 2]) {
    for axis in 0..2 {
        let [a, b] = [ends[0].at[axis], ends[1].at[axis]];
        if apart[1 - axis] > 0.0 && (a - b).abs() <= LEVEL {
            for end in ends.iter_mut() {
                end.at[axis] = f32::midpoint(a, b);
                if let Some(held) = &mut end.held {
                    held.aim[axis] = f32::midpoint(a, b);
                }
            }
        }
    }
}

/// Where the lines across an axis lie.
fn lines(
    axis: usize,
    areas: [[f32; 4]; 2],
    ports: [&[Port]; 2],
    aside: [f32; 2],
    pins: &[Pin],
) -> Vec<f32> {
    let mut out: Vec<f32> = ports
        .iter()
        .copied()
        .flatten()
        .map(|p| p.out[axis])
        .collect();
    let [a, b] = areas.map(|area| span(area, axis));
    let (low, high) = if a[0] <= b[0] { (a, b) } else { (b, a) };
    let outer = aside[axis].clamp(NEAR - AROUND, AROUND - NEAR);
    if low[1] < high[0] {
        out.extend([low[0] - AROUND + outer, high[1] + AROUND + outer]);
        let half = f32::midpoint(low[1], high[0]);
        let most = ((high[0] - low[1]) / 2.0 - NEAR).max(0.0);
        out.push(half + aside[axis].clamp(-most, most));
    } else {
        out.extend(
            [a, b]
                .iter()
                .flat_map(|s| [s[0] - AROUND + outer, s[1] + AROUND + outer]),
        );
    }
    out.extend(pins.iter().filter(|p| p.axis != axis).map(|p| p.at));
    // Around all of it, so that there always is a way.
    let least = out.iter().copied().fold(f32::INFINITY, f32::min);
    let most = out.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    out.extend([least - AROUND, most + AROUND]);
    out.sort_by(f32::total_cmp);
    out.dedup_by(|b, a| (*b - *a).abs() <= SAME);
    out
}

struct Grid {
    /// Where the upright lines lie, and where the level ones.
    lines: [Vec<f32>; 2],
    boxes: Vec<[f32; 4]>,
    near: f32,
    pins: Vec<Pin>,
    itself: bool,
}

/// A place on the way: a crossing of the grid, the direction in which the way comes there, and how many
/// parts of the user it has passed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Step {
    at: [usize; 2],
    way: usize,
    passed: usize,
}

impl Grid {
    fn index(&self, step: Step) -> usize {
        let places = step.at[0] * self.lines[1].len() + step.at[1];
        (places * 4 + step.way) * (self.pins.len() + 1) + step.passed
    }

    /// The crossing at a point through which lines go.
    fn crossing(&self, point: [f32; 2]) -> [usize; 2] {
        [0, 1].map(|axis| {
            let away = |i: &usize| (self.lines[axis][*i] - point[axis]).abs();
            let all = 0..self.lines[axis].len();
            all.min_by(|a, b| away(a).total_cmp(&away(b))).unwrap_or(0)
        })
    }

    fn place(&self, at: [usize; 2]) -> [f32; 2] {
        [self.lines[0][at[0]], self.lines[1][at[1]]]
    }

    /// Whether the line across `axis` with this number is the one of a part of the user.
    fn is_pin(&self, pin: &Pin, line: usize) -> bool {
        (self.lines[1 - pin.axis][line] - pin.at).abs() <= SAME
    }

    /// What it costs to go from a crossing to the next one, without corners.
    fn cost(&self, from: [f32; 2], to: [f32; 2], axis: usize) -> u64 {
        let (low, high) = (from[axis].min(to[axis]), from[axis].max(to[axis]));
        let at = from[1 - axis];
        let mut cost = ((high - low) * 8.0) as u64;
        for area in &self.boxes {
            let ([a, b], [c, d]) = (span(*area, axis), span(*area, 1 - axis));
            if high <= a + 0.5 || low >= b - 0.5 {
                continue;
            }
            if at > c + 0.5 && at < d - 0.5 {
                cost += THROUGH;
            } else if at > c - self.near && at < d + self.near {
                cost += BESIDE;
            }
        }
        cost
    }

    /// The places to go to from one, with what it costs.
    fn next(&self, step: Step, begins: bool) -> Vec<(Step, u64)> {
        let mut out = Vec::with_capacity(4);
        let pin = self.pins.get(step.passed);
        if let Some(pin) = pin
            && self.is_pin(pin, step.at[1 - pin.axis])
        {
            let passed = step.passed + 1;
            out.push((Step { passed, ..step }, PASS));
        }
        for way in 0..4 {
            if way == step.way ^ 1 || (begins && way != step.way) {
                continue;
            }
            let axis = way / 2;
            let mut at = step.at;
            at[axis] = match way % 2 {
                0 if at[axis] + 1 < self.lines[axis].len() => at[axis] + 1,
                1 if at[axis] > 0 => at[axis] - 1,
                _ => continue,
            };
            let mut cost = self.cost(self.place(step.at), self.place(at), axis);
            if way != step.way {
                cost += CORNER;
            }
            let follows = |pin: &Pin| pin.axis == axis && self.is_pin(pin, at[1 - axis]);
            let passed = step.passed + usize::from(pin.is_some_and(follows));
            out.push((Step { at, way, passed }, cost));
        }
        out
    }

    /// The cheapest way from one of the ports to one of the others.
    fn route(&self, from: &[Port], to: &[Port]) -> Route {
        let states = self.lines[0].len() * self.lines[1].len() * 4 * (self.pins.len() + 1);
        let mut costs = vec![u64::MAX; states];
        let mut before: Vec<Option<Step>> = vec![None; states];
        let mut heap = BinaryHeap::new();
        for port in from {
            let step = Step {
                at: self.crossing(port.out),
                way: port.way,
                passed: 0,
            };
            // Among equal ways, the first direction wins.
            let cost = port.way as u64;
            let index = self.index(step);
            if cost < costs[index] {
                costs[index] = cost;
                heap.push(Reverse((cost, step)));
            }
        }
        let goals: Vec<([usize; 2], usize, &Port)> = to
            .iter()
            .map(|port| (self.crossing(port.out), port.way ^ 1, port))
            .collect();
        while let Some(Reverse((cost, step))) = heap.pop() {
            let index = self.index(step);
            if cost > costs[index] {
                continue;
            }
            let begins = self.begins(&before, step);
            let mut there = goals.iter();
            if step.passed == self.pins.len()
                && !(begins && self.itself)
                && let Some((_, _, goal)) =
                    there.find(|(at, way, _)| *at == step.at && *way == step.way)
            {
                let steps = self.walk(&before, step);
                let first = steps.first().copied().unwrap_or(step);
                let start = from
                    .iter()
                    .find(|p| p.way == first.way && self.crossing(p.out) == first.at);
                return self.drawn(&steps, start.unwrap_or(goal), goal);
            }
            for (next, more) in self.next(step, begins) {
                let index = self.index(next);
                let cost = cost.saturating_add(more);
                if cost < costs[index] {
                    costs[index] = cost;
                    before[index] = Some(step);
                    heap.push(Reverse((cost, next)));
                }
            }
        }
        // There always is a way; this keeps the line should there be none.
        let ends = [from, to].map(|ports| ports.first().map_or([0.0; 2], |p| p.end));
        Route {
            points: ends.to_vec(),
            pinned: Vec::new(),
        }
    }

    /// Whether the way has not left its first crossing yet.
    fn begins(&self, before: &[Option<Step>], mut step: Step) -> bool {
        while let Some(last) = before[self.index(step)] {
            if last.at != step.at {
                return false;
            }
            step = last;
        }
        true
    }

    fn walk(&self, before: &[Option<Step>], last: Step) -> Vec<Step> {
        let mut steps = vec![last];
        let mut at = last;
        while let Some(step) = before[self.index(at)] {
            steps.push(step);
            at = step;
        }
        steps.reverse();
        steps
    }

    /// The points of a way, without those between parts in the same direction.
    fn drawn(&self, steps: &[Step], start: &Port, goal: &Port) -> Route {
        // Each part with its direction and whether the user has set it.
        let mut points = vec![start.end];
        let mut parts: Vec<(usize, bool)> = Vec::new();
        let mut go = |to: [f32; 2], way: usize, set: bool| match parts.last_mut() {
            Some((last, was)) if *last == way => {
                *was |= set;
                if let Some(end) = points.last_mut() {
                    *end = to;
                }
            }
            _ => {
                parts.push((way, set));
                points.push(to);
            }
        };
        if start.out != start.end {
            go(start.out, start.way, false);
        }
        for pair in steps.windows(2) {
            if pair[0].at != pair[1].at {
                let set = pair[0].passed != pair[1].passed;
                go(self.place(pair[1].at), pair[1].way, set);
            }
        }
        if goal.out != goal.end {
            go(goal.end, goal.way ^ 1, false);
        }
        if let [only] = points[..] {
            points.push(only);
        }
        // The ends lie on the grid to a fraction of a point; the first and last part take it over.
        let last = points.len() - 1;
        for (end, beside, part) in [(0, 1, parts.first()), (last, last - 1, parts.last())] {
            if let Some((way, _)) = part {
                let across = 1 - way / 2;
                if last > 1 {
                    points[beside][across] = points[end][across];
                }
            }
        }
        let set = parts.iter().enumerate().filter(|(_, (_, set))| *set);
        Route {
            pinned: set.map(|(at, _)| at).collect(),
            points,
        }
    }
}
