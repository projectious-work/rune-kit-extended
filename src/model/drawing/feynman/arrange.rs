//! Where the points of a Feynman diagram stand when the host does not say it: what comes in at the
//! left, what goes out at the right, and lines of about one length between them.

use std::collections::VecDeque;

use super::Role;

/// The rows between the ends of two particles at one side, and between more of them.
const TWO: f32 = 2.0;
const MORE: f32 = 1.3;
/// The fewest columns between what comes in and what goes out.
const LEAST_WIDE: usize = 2;
/// How often the points move, and from how many starts, for a diagram of the usual size.
const ROUNDS: usize = 240;
const STARTS: usize = 12;
/// How much work all starts together may be, in pairs of points.
const WORK: usize = 4_000_000;
/// How far two groups of points that no line connects stay apart, and how strongly.
const STRANGERS: f32 = 1.5;
const LOOSE: f32 = 0.2;
/// How near a point may come to a line that is not its own.
const CLEAR: f32 = 0.3;
/// Coordinates this near to each other become one.
const ALIGNED: f32 = 0.08;

type At = [f32; 2];

/// Steps along lines between all points.
fn steps(count: usize, ends: &[[usize; 2]]) -> Vec<Vec<Option<usize>>> {
    let mut near = vec![Vec::new(); count];
    for [a, b] in ends {
        near[*a].push(*b);
        near[*b].push(*a);
    }
    let from = |start: usize| {
        let mut far = vec![None; count];
        far[start] = Some(0);
        let mut next = VecDeque::from([(start, 0)]);
        while let Some((at, step)) = next.pop_front() {
            for to in &near[at] {
                if far[*to].is_none() {
                    far[*to] = Some(step + 1);
                    next.push_back((*to, step + 1));
                }
            }
        }
        far
    };
    (0..count).map(from).collect()
}

/// The places that are fixed: the ends of the particles, or two points far from each other if there
/// are none.
fn pinned(roles: &[Role], steps: &[Vec<Option<usize>>]) -> Vec<Option<At>> {
    let side = |role: Role| (0..roles.len()).filter(move |at| roles[*at] == role);
    let nearest = |at: usize, others: Role| side(others).filter_map(|o| steps[at][o]).min();
    let far = |own: Role, others: Role| side(own).filter_map(|at| nearest(at, others)).max();
    let wide = far(Role::Incoming, Role::Outgoing).max(far(Role::Outgoing, Role::Incoming));
    let wide = wide.unwrap_or(LEAST_WIDE).max(LEAST_WIDE) as f32;
    let mut pins = vec![None; roles.len()];
    let mut any = false;
    for (role, x) in [(Role::Incoming, 0.0), (Role::Outgoing, wide)] {
        let own: Vec<_> = side(role).collect();
        let least = if own.len() == 2 { TWO } else { MORE };
        // Where many lines lead from one end to the next, both stand farther apart.
        let gaps = own.windows(2).map(|pair| {
            let far = steps[pair[0]][pair[1]].unwrap_or(0) as f32;
            least.max(far - 2.0)
        });
        let gaps: Vec<_> = gaps.collect();
        let mut y = -gaps.iter().sum::<f32>() / 2.0;
        for (at, gap) in own.iter().zip(gaps.iter().chain([&0.0])) {
            pins[*at] = Some([x, y]);
            y += gap;
            any = true;
        }
    }
    if !any && !roles.is_empty() {
        let farthest = |from: usize| {
            let known = (0..roles.len()).filter_map(|at| Some((steps[from][at]?, at)));
            known.max_by_key(|(far, at)| (*far, std::cmp::Reverse(*at)))
        };
        let (_, a) = farthest(0).unwrap_or((0, 0));
        let (long, b) = farthest(a).unwrap_or((0, a));
        pins[a] = Some([0.0, 0.0]);
        if a != b {
            pins[b] = Some([long as f32, 0.0]);
        }
    }
    pins
}

/// A number from -1 to 1 that looks random and is the same every time.
fn scatter(seed: usize) -> f32 {
    let mut x = (seed as u64)
        .wrapping_add(1)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    (x % 2_001) as f32 / 1_000.0 - 1.0
}

/// Where the points begin: in a column by how far they are from both sides, in the middle of the
/// rows of their neighbors, and each a little aside.
fn start(pins: &[Option<At>], ends: &[[usize; 2]], turn: usize) -> Vec<At> {
    let mut at: Vec<At> = pins.iter().map(|p| p.unwrap_or_default()).collect();
    let wide = at.iter().map(|p| p[0]).fold(0.0, f32::max);
    for (place, pin) in at.iter_mut().zip(pins) {
        if pin.is_none() {
            *place = [wide / 2.0, 0.0];
        }
    }
    for _ in 0..24 {
        let mut sum = vec![[0.0_f32; 3]; at.len()];
        for [a, b] in ends {
            for (to, from) in [(*a, *b), (*b, *a)] {
                let s = &mut sum[to];
                *s = [s[0] + at[from][0], s[1] + at[from][1], s[2] + 1.0];
            }
        }
        for ((place, pin), [x, y, count]) in at.iter_mut().zip(pins).zip(sum) {
            if pin.is_none() && count > 0.0 {
                *place = [x / count, y / count];
            }
        }
    }
    let aside = if turn == 0 { 0.1 } else { 0.9 };
    for (n, (place, pin)) in at.iter_mut().zip(pins).enumerate() {
        if pin.is_none() {
            let seed = 2 * (n + turn * pins.len());
            place[0] += scatter(seed) * aside;
            place[1] += scatter(seed + 1) * aside;
        }
    }
    at
}

/// Moves the points until each is as far from the others as there are steps between them.
fn settle(at: &mut [At], pins: &[Option<At>], steps: &[Vec<Option<usize>>], rounds: usize) {
    for _ in 0..rounds {
        let mut moved = 0.0_f32;
        for n in 0..at.len() {
            if pins[n].is_some() {
                continue;
            }
            let (mut sum, mut all) = ([0.0_f32; 2], 0.0_f32);
            for (other, place) in at.iter().enumerate() {
                if other == n {
                    continue;
                }
                let [dx, dy] = [at[n][0] - place[0], at[n][1] - place[1]];
                let now = dx.hypot(dy);
                let (want, pull) = match steps[n][other] {
                    Some(far) => (far as f32, 1.0 / (far * far).max(1) as f32),
                    None if now < STRANGERS => (STRANGERS, LOOSE),
                    None => continue,
                };
                let way = if now > 1e-4 {
                    [dx / now, dy / now]
                } else {
                    [0.0, 1.0]
                };
                sum = [0, 1].map(|i| sum[i] + pull * (place[i] + want * way[i]));
                all += pull;
            }
            if all > 0.0 {
                let to = sum.map(|v| v / all);
                moved = moved.max((to[0] - at[n][0]).abs() + (to[1] - at[n][1]).abs());
                at[n] = to;
            }
        }
        if moved < 1e-4 {
            break;
        }
    }
}

fn side(a: At, b: At, p: At) -> f32 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

fn from_line(p: At, a: At, b: At) -> f32 {
    super::super::Area::Along(vec![a, b]).distance(p)
}

/// How bad an arrangement is: lines that cross and points on foreign lines count most.
fn faults(at: &[At], ends: &[[usize; 2]], steps: &[Vec<Option<usize>>]) -> f32 {
    let mut bad = 0.0;
    for (n, [a, b]) in ends.iter().enumerate() {
        let own = [at[*a], at[*b]];
        for (p, place) in at.iter().enumerate() {
            if p != *a && p != *b && from_line(*place, own[0], own[1]) < CLEAR {
                bad += 10.0;
            }
        }
        for [c, d] in &ends[n + 1..] {
            if a == c || a == d || b == c || b == d {
                continue;
            }
            let other = [at[*c], at[*d]];
            let split = |[a, b]: [At; 2], [c, d]: [At; 2]| side(a, b, c) * side(a, b, d) < 0.0;
            if split(own, other) && split(other, own) {
                bad += 10.0;
            }
        }
    }
    for (n, place) in at.iter().enumerate() {
        for (other, to) in at.iter().enumerate().skip(n + 1) {
            if let Some(far) = steps[n][other] {
                let far = far.max(1) as f32;
                let off = (place[0] - to[0]).hypot(place[1] - to[1]) / far - 1.0;
                bad += off * off;
            }
        }
    }
    bad
}

/// Coordinates that are almost the same become the same, so that lines are quite straight.
fn align(at: &mut [At], pins: &[Option<At>]) {
    for axis in [0, 1] {
        let mut order: Vec<usize> = (0..at.len()).collect();
        order.sort_by(|a, b| at[*a][axis].total_cmp(&at[*b][axis]));
        let mut rest = order.as_slice();
        while let Some(first) = rest.first() {
            let low = at[*first][axis];
            let long = rest.iter().take_while(|n| at[**n][axis] - low < ALIGNED);
            let (group, others) = rest.split_at(long.count().max(1));
            rest = others;
            let pin = group.iter().find_map(|n| pins[*n]).map(|p| p[axis]);
            let sum: f32 = group.iter().map(|n| at[*n][axis]).sum();
            let one = pin.unwrap_or(sum / group.len() as f32);
            for n in group {
                if pins[*n].is_none() {
                    at[*n][axis] = one;
                }
            }
        }
    }
}

/// The column and row of each point. The same diagram always gets the same places.
pub(super) fn places(roles: &[Role], ends: &[[usize; 2]]) -> Vec<At> {
    let steps = steps(roles.len(), ends);
    let pins = pinned(roles, &steps);
    let pairs = (roles.len() * roles.len()).max(1);
    let rounds = (WORK / pairs).clamp(20, ROUNDS);
    let starts = (WORK / (pairs * rounds)).clamp(1, STARTS);
    let tries = (0..starts).map(|turn| {
        let mut at = start(&pins, ends, turn);
        settle(&mut at, &pins, &steps, rounds);
        (faults(&at, ends, &steps), at)
    });
    let best = tries.min_by(|a, b| a.0.total_cmp(&b.0));
    let mut at = best.map(|(_, at)| at).unwrap_or_default();
    align(&mut at, &pins);
    at
}
