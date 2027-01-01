//! The wires between two columns: each signal gets one vertical line, and no two signals share a
//! piece of a line.

use super::arrange::Wire;

/// Free space between a column and the first vertical line.
const MARGIN: f32 = 16.0;
/// Between two vertical lines.
const TRACK: f32 = 12.0;
/// Horizontal lines nearer than this would look like one.
const NEAR: f32 = 6.0;

/// A signal between two columns: the heights of its ends at the left and at the right.
#[derive(Clone, Copy, Debug)]
pub(super) struct Net<'a> {
    pub left: &'a [f32],
    pub right: &'a [f32],
    /// The topmost and the lowest end.
    pub span: [f32; 2],
}

impl<'a> Net<'a> {
    pub fn new(left: &'a [f32], right: &'a [f32]) -> Net<'a> {
        let ends = left.iter().chain(right);
        let span = ends.fold([f32::INFINITY, f32::NEG_INFINITY], |[low, high], end| {
            [low.min(*end), high.max(*end)]
        });
        Net { left, right, span }
    }

    /// Whether all ends have one height, so that no vertical line is needed.
    fn is_straight(&self) -> bool {
        let [low, high] = self.span;
        high - low < 0.1
    }

    /// Whether its vertical line has to stand before that of `other`: one of its lines from the left
    /// has the height of one of the other's lines to the right.
    fn before(&self, other: &Net<'_>) -> bool {
        let near = |y: &f32| other.right.iter().any(|end| (end - y).abs() < NEAR);
        self.left.iter().any(near)
    }
}

/// How often two signals cross if the vertical line of `a` stands before that of `b`.
fn cost(a: &Net<'_>, b: &Net<'_>) -> usize {
    let within = |ends: &[f32], [low, high]: [f32; 2]| {
        ends.iter().filter(|y| **y > low && **y < high).count()
    };
    within(b.left, a.span) + within(a.right, b.span)
}

/// How often the signals between two columns cross at least.
pub(super) fn crossings(nets: &[Net<'_>]) -> usize {
    // From top to bottom: behind the first signal that begins below `a`, none crosses it.
    let mut nets = nets.to_vec();
    nets.sort_by(|a, b| a.span[0].total_cmp(&b.span[0]));
    let mut sum = 0;
    for (at, a) in nets.iter().enumerate() {
        let others = nets[at + 1..].iter();
        for b in others.take_while(|b| b.span[0] < a.span[1]) {
            sum += cost(a, b).min(cost(b, a));
        }
    }
    sum
}

/// The wires between two columns, from the right edge of the left one.
#[derive(Debug, Default)]
pub(super) struct Routed {
    pub width: f32,
    /// One per net.
    pub wires: Vec<Wire>,
}

/// One vertical line: which net it belongs to and what it joins.
struct Trunk {
    net: usize,
    left: Vec<f32>,
    right: Vec<f32>,
    /// The topmost and the lowest end.
    span: [f32; 2],
    /// Whether it leads on to a second vertical line of its net, at this height.
    onward: Option<f32>,
}

impl Trunk {
    fn new(net: usize, left: &[f32], right: &[f32], onward: Option<f32>) -> Trunk {
        Trunk {
            net,
            left: left.to_vec(),
            right: right.to_vec(),
            span: Net::new(left, right).span,
            onward,
        }
    }
}

/// The vertical lines from left to right. A net whose place contradicts others gets two of them,
/// joined at a height that no other line has.
fn trunks(nets: &[Net<'_>]) -> Vec<Trunk> {
    let bent: Vec<usize> = (0..nets.len())
        .filter(|at| !nets[*at].is_straight())
        .collect();
    let mut left: Vec<usize> = bent.clone();
    let mut used: Vec<f32> = nets
        .iter()
        .flat_map(|net| net.left.iter().chain(net.right).copied())
        .collect();
    let (mut first, mut middle, mut last) = (Vec::new(), Vec::new(), Vec::new());
    let gain = |at: usize, rest: &[usize]| -> isize {
        let others = rest.iter().filter(|other| **other != at);
        others
            .map(|other| {
                let [own, turned] =
                    [(at, *other), (*other, at)].map(|(a, b)| cost(&nets[a], &nets[b]));
                own as isize - turned as isize
            })
            .sum()
    };
    let mut gains: Vec<isize> = left.iter().map(|at| gain(*at, &left)).collect();
    // How many of the others have to stand before each.
    let waits = |at: &usize| {
        let others = left.iter().filter(|other| *other != at);
        others
            .filter(|other| nets[**other].before(&nets[*at]))
            .count()
    };
    let mut waiting: Vec<usize> = left.iter().map(waits).collect();
    while !left.is_empty() {
        let best = (0..left.len())
            .filter(|at| waiting[*at] == 0)
            .min_by_key(|at| (gains[*at], left[*at]));
        let split = best.is_none();
        let at = best.unwrap_or(0);
        let net = left.remove(at);
        gains.remove(at);
        waiting.remove(at);
        for (count, other) in waiting.iter_mut().zip(&left) {
            *count -= usize::from(nets[net].before(&nets[*other]));
        }
        for (gain, other) in gains.iter_mut().zip(&left) {
            let [own, turned] =
                [(*other, net), (net, *other)].map(|(a, b)| cost(&nets[a], &nets[b]));
            *gain -= own as isize - turned as isize;
        }
        if split {
            let height = free_height(&used, nets[net].span);
            used.push(height);
            let part = |left: &[f32], right: &[f32], onward| Trunk::new(net, left, right, onward);
            first.push(part(nets[net].left, &[height], Some(height)));
            last.push(part(&[height], nets[net].right, None));
        } else {
            middle.push(Trunk::new(net, nets[net].left, nets[net].right, None));
        }
    }
    first.extend(middle);
    first.extend(last);
    first
}

/// The height nearest to the middle of `span` that is apart from all `used` ones.
fn free_height(used: &[f32], [low, high]: [f32; 2]) -> f32 {
    let middle = f32::midpoint(low, high).round();
    let distances = (0..).map(|step| step as f32 * 2.0);
    let mut heights = distances.flat_map(|away| [middle - away, middle + away]);
    let is_free = |y: &f32| used.iter().all(|other| (other - y).abs() >= NEAR);
    // Beyond the outermost line there is always room.
    heights.find(is_free).unwrap_or(middle)
}

/// Draws the signals between two columns.
pub(super) fn route(nets: &[Net<'_>]) -> Routed {
    let trunks = trunks(nets);
    let mut tracks: Vec<usize> = Vec::with_capacity(trunks.len());
    for (at, trunk) in trunks.iter().enumerate() {
        let [low, high] = trunk.span;
        let blocked = trunks[..at].iter().zip(&tracks).filter(|(other, _)| {
            let [other_low, other_high] = other.span;
            low < other_high + NEAR && other_low < high + NEAR || other.net == trunk.net
        });
        tracks.push(blocked.map(|(_, track)| track + 1).max().unwrap_or(0));
    }
    let count = tracks.iter().max().map_or(0, |last| last + 1);
    let width = 2.0 * MARGIN + TRACK * count.saturating_sub(1) as f32;
    let mut wires = vec![Wire::default(); nets.len()];
    for (net, wire) in nets.iter().zip(&mut wires) {
        if net.is_straight() {
            let y = net.span[0];
            wire.lines.push(vec![[0.0, y], [width, y]]);
        }
    }
    let x = |at: usize| MARGIN + TRACK * tracks[at] as f32;
    for (at, trunk) in trunks.iter().enumerate() {
        let (wire, x) = (&mut wires[trunk.net], x(at));
        let [low, high] = trunk.span;
        wire.lines.push(vec![[x, low], [x, high]]);
        let onward = (at + 1..trunks.len()).find(|later| trunks[*later].net == trunk.net);
        let to = match (trunk.onward, onward) {
            (Some(_), Some(later)) => MARGIN + TRACK * tracks[later] as f32,
            _ => width,
        };
        let comes_from_first = trunks[..at].iter().any(|other| other.net == trunk.net);
        if !comes_from_first {
            let stubs = trunk.left.iter();
            wire.lines.extend(stubs.map(|y| vec![[0.0, *y], [x, *y]]));
        }
        let stubs = trunk.right.iter();
        wire.lines.extend(stubs.map(|y| vec![[x, *y], [to, *y]]));
        let ends = trunk.left.iter().chain(&trunk.right);
        for (index, y) in ends.clone().enumerate() {
            let met = ends.clone().filter(|other| (*other - y).abs() < 0.1);
            let ways = met.count() + usize::from(*y > low) + usize::from(*y < high);
            let seen = ends
                .clone()
                .take(index)
                .any(|other| (other - y).abs() < 0.1);
            if ways > 2 && !seen {
                wire.dots.push([x, *y]);
            }
        }
    }
    Routed { width, wires }
}
