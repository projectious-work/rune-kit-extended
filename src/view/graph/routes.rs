//! The ways of the lines of a graph between the nodes of the host: each line has its own point at
//! the side of a node and its own lane between them, and goes around nodes in its way.

use std::collections::BTreeMap;

use super::data::Graph;

/// The most nodes that the search for free ways looks at; later lines turn in the middle.
const MOST_LOOKS: usize = 400_000;
/// Up to so many lines at one place are sorted into as few lanes as they need.
const MOST_SORTED: usize = 1_000;
/// How far a line may touch a node without crossing it.
const TOUCH: f32 = 1.0;

/// The corners of each line; each part runs along an axis.
pub(super) type Routes = Vec<Vec<[f32; 2]>>;

/// The row or column that nodes share, for positions that differ by rounding only.
fn band(value: f32) -> i64 {
    value.round() as i64
}

/// A point given along the axis of the line and across it.
fn point(axis: usize, along: f32, across: f32) -> [f32; 2] {
    if axis == 0 {
        [along, across]
    } else {
        [across, along]
    }
}

/// How the nodes stand along one axis.
struct Line {
    /// The node before each node in the same row or column.
    before: Vec<Option<usize>>,
    /// The narrowest gap between two such nodes.
    gap: f32,
}

impl Line {
    fn new(graph: &Graph, axis: usize, size: [f32; 2], usual: f32) -> Line {
        let place = |n: usize| graph.nodes[n].at();
        let mut order: Vec<usize> = (0..graph.nodes.len()).collect();
        order.sort_by(|&a, &b| {
            let (a, b) = (place(a), place(b));
            let across = band(a[1 - axis]).cmp(&band(b[1 - axis]));
            across.then(a[axis].total_cmp(&b[axis]))
        });
        let mut before = vec![None; order.len()];
        let mut gap = f32::INFINITY;
        for pair in order.windows(2) {
            let (a, b) = (place(pair[0]), place(pair[1]));
            if band(a[1 - axis]) != band(b[1 - axis]) {
                continue;
            }
            before[pair[1]] = Some(pair[0]);
            let free = b[axis] - a[axis] - size[axis];
            if free > TOUCH {
                gap = gap.min(free);
            }
        }
        let gap = if gap.is_finite() { gap } else { usual };
        Line { before, gap }
    }
}

/// Where a line turns.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Straight,
    /// One part across, here.
    Step(f32),
    /// A part across, one along at this height, and a part across.
    Around(f32, f32, f32),
}

/// A line that leaves a node on one side and arrives at the facing side of another.
struct Run {
    link: usize,
    axis: usize,
    /// Whether it goes to greater positions.
    forward: bool,
    /// Where it leaves and arrives, along its axis.
    ends: [f32; 2],
    /// The middles of the sides, across it.
    middles: [f32; 2],
    way: Way,
}

/// The search for ways past the nodes.
struct Search<'a> {
    graph: &'a Graph,
    size: [f32; 2],
    looks: usize,
}

impl Search<'_> {
    /// How many nodes the straight parts between these corners cross.
    fn crossed(&mut self, points: &[[f32; 2]]) -> usize {
        let mut count = 0;
        for part in points.windows(2) {
            let low = [0, 1].map(|i| part[0][i].min(part[1][i]) - self.size[i] + TOUCH);
            let high = [0, 1].map(|i| part[0][i].max(part[1][i]) - TOUCH);
            // A part along an axis has no width, so the area across it is that of a node.
            if low[0] >= high[0] || low[1] >= high[1] {
                continue;
            }
            let (nodes, _) = self.graph.near([low[0], low[1], high[0], high[1]]);
            self.looks += nodes.len() + 1;
            count += nodes.len();
        }
        count
    }

    fn way(&mut self, run: &Run, gaps: [f32; 2]) -> Way {
        let ([from, to], [a, b], axis) = (run.ends, run.middles, run.axis);
        let long = (to - from).abs();
        let turn = gaps[axis].min(long) / 2.0 * if run.forward { 1.0 } else { -1.0 };
        let middle = f32::midpoint(from, to);
        if self.looks > MOST_LOOKS || long < TOUCH {
            return Way::Step(middle);
        }
        let near = long < 1.5 * gaps[axis];
        let turns = [from + turn, to - turn, middle];
        for &at in if near { &turns[2..] } else { &turns[..] } {
            let corners = [[from, a], [at, a], [at, b], [to, b]].map(|[x, y]| point(axis, x, y));
            if self.crossed(&corners) == 0 {
                return Way::Step(at);
            }
        }
        if near {
            return Way::Step(middle);
        }
        // Beside one of the two nodes, between their rows where there is a choice.
        let aside = (self.size[1 - axis] + gaps[1 - axis]) / 2.0;
        let side = if b < a { -aside } else { aside };
        let (first, last) = (from + turn, to - turn);
        let free = [b - side, a + side, a - side, b + side].map(|across| {
            let corners = [
                [from, a],
                [first, a],
                [first, across],
                [last, across],
                [last, b],
                [to, b],
            ];
            let corners = corners.map(|[x, y]| point(axis, x, y));
            (self.crossed(&corners), across)
        });
        let best = free.into_iter().min_by_key(|(crossed, _)| *crossed);
        Way::Around(first, best.map_or(a, |(_, across)| across), last)
    }
}

/// One end of a line at the side of a node. The facing sides of two neighbours are one place, so
/// that a line that leaves the one never runs into a line that arrives at the other.
struct Side {
    place: (usize, bool, usize),
    /// How high the next corner of the line stands.
    toward: f32,
    run: usize,
    end: usize,
    straight: bool,
}

/// How far each end stands from the middle of its side.
fn ports(mut sides: Vec<Side>, runs: usize, heights: [f32; 2], step: f32) -> Vec<[f32; 2]> {
    sides.sort_by(|a, b| {
        (a.place.cmp(&b.place))
            .then(a.toward.total_cmp(&b.toward))
            .then(b.straight.cmp(&a.straight))
            .then((a.run, a.end).cmp(&(b.run, b.end)))
    });
    let mut out = vec![[0.0; 2]; runs];
    for group in sides.chunk_by(|a, b| a.place == b.place) {
        let mut at = 0_usize;
        let mut places = Vec::with_capacity(group.len());
        for (n, side) in group.iter().enumerate() {
            // Both ends of a straight line are one.
            let same = n > 0 && side.straight && group[n - 1].run == side.run;
            at += usize::from(n > 0 && !same);
            places.push(at as f32);
        }
        let last = at as f32;
        let middle = group
            .iter()
            .position(|s| s.straight)
            .map_or(last / 2.0, |n| places[n]);
        let half = heights[group[0].place.0] / 2.0;
        let step = step.min(half / (middle.max(last - middle) + 1.0));
        for (side, place) in group.iter().zip(places) {
            out[side.run][side.end] = (place - middle) * step;
        }
    }
    out
}

/// A part of a line that would share its place with others.
struct Part {
    run: usize,
    second: bool,
    /// The axis that it runs along.
    along: usize,
    /// Where it runs, and how much room there is.
    at: f32,
    room: f32,
    from: f32,
    to: f32,
}

/// What parts at one place have in common.
type Place = (usize, i64);

fn place(part: &Part) -> Place {
    (part.along, band(part.at))
}

/// The lanes of parts at one place, so that none touches another, and how many there are. The
/// order of `parts` is that of the lanes.
fn lanes(parts: &[Part], step: f32) -> (Vec<usize>, BTreeMap<Place, usize>) {
    let mut groups: BTreeMap<Place, Vec<usize>> = BTreeMap::new();
    for (n, part) in parts.iter().enumerate() {
        groups.entry(place(part)).or_default().push(n);
    }
    let span = |p: usize| {
        let (a, b) = (parts[p].from, parts[p].to);
        [a.min(b), a.max(b)]
    };
    let mut out = vec![0; parts.len()];
    let mut counts = BTreeMap::new();
    for (key, group) in groups {
        let mut most = 0;
        for (n, &part) in group.iter().enumerate() {
            let [low, high] = span(part);
            let lane = if group.len() > MOST_SORTED {
                n
            } else {
                let touching = group[..n].iter().filter(|&&other| {
                    let [a, b] = span(other);
                    a <= high + step / 2.0 && b >= low - step / 2.0
                });
                touching.map(|&other| out[other] + 1).max().unwrap_or(0)
            };
            out[part] = lane;
            most = most.max(lane + 1);
        }
        counts.insert(key, most);
    }
    (out, counts)
}

/// Where a part runs in its lane, of so many around the middle of its place.
fn beside(part: &Part, lane: usize, count: usize, step: f32) -> f32 {
    let step = step.min(part.room / (count + 1) as f32);
    part.at + (lane as f32 - (count as f32 - 1.0) / 2.0) * step
}

/// The loop of a link from a node to itself, above its right end.
fn around([x, y]: [f32; 2], [w, h]: [f32; 2]) -> Vec<[f32; 2]> {
    let (left, above, right) = (x + w - h, y - h / 2.0, x + w - h / 4.0);
    vec![[left, y], [left, above], [right, above], [right, y]]
}

fn runs(graph: &Graph, size: [f32; 2], lines: &[Line; 2]) -> Vec<Run> {
    let mut search = Search {
        graph,
        size,
        looks: 0,
    };
    let gaps = [lines[0].gap, lines[1].gap];
    let mut out = Vec::with_capacity(graph.ends.len());
    for (link, &[from, to]) in graph.ends.iter().enumerate() {
        if from == to {
            continue;
        }
        let (a, b) = (graph.nodes[from].at(), graph.nodes[to].at());
        let away = [0, 1].map(|i| (b[i] - a[i]).abs());
        let axis = usize::from(away[0] < size[0] && away[1] >= size[1]);
        let forward = b[axis] >= a[axis];
        let (leave, arrive) = if forward {
            (size[axis], 0.0)
        } else {
            (0.0, size[axis])
        };
        let mut run = Run {
            link,
            axis,
            forward,
            ends: [a[axis] + leave, b[axis] + arrive],
            middles: [a, b].map(|p| p[1 - axis] + size[1 - axis] / 2.0),
            way: Way::Straight,
        };
        let (first, last) = if forward { (from, to) } else { (to, from) };
        if lines[axis].before[last] != Some(first) {
            run.way = search.way(&run, gaps);
        }
        out.push(run);
    }
    out
}

/// The sides at which the lines leave and arrive.
fn sides(graph: &Graph, runs: &[Run], lines: &[Line; 2]) -> Vec<Side> {
    let mut out = Vec::with_capacity(2 * runs.len());
    for (n, run) in runs.iter().enumerate() {
        for end in 0..2 {
            let node = graph.ends[run.link][end];
            let after = run.forward == (end == 0);
            let place = match lines[run.axis].before[node] {
                _ if after => (run.axis, false, node),
                Some(before) => (run.axis, false, before),
                None => (run.axis, true, node),
            };
            let toward = match run.way {
                Way::Around(_, across, _) => across,
                _ => run.middles[1 - end],
            };
            out.push(Side {
                place,
                toward,
                run: n,
                end,
                straight: run.way == Way::Straight,
            });
        }
    }
    out
}

/// The parts across the axes of the lines. In their order lines that go the same way do not
/// cross: of two that go up the upper one turns first, of two that go down the lower one.
fn rises(runs: &[Run], heights: &[[f32; 3]], gaps: [f32; 2]) -> Vec<Part> {
    let mut out = Vec::new();
    for (n, run) in runs.iter().enumerate() {
        let room = gaps[run.axis].min((run.ends[1] - run.ends[0]).abs());
        let [a, level, b] = heights[n];
        let mut rise = |at, second, [from, to]: [f32; 2]| {
            // Read from the lower position, whichever way the line goes.
            let (from, to) = if run.forward { (from, to) } else { (to, from) };
            out.push(Part {
                run: n,
                second,
                along: 1 - run.axis,
                at,
                room,
                from,
                to,
            });
        };
        match run.way {
            Way::Straight => {}
            Way::Step(at) => rise(at, false, [a, b]),
            Way::Around(first, _, last) => {
                rise(first, false, [a, level]);
                rise(last, true, [level, b]);
            }
        }
    }
    out.sort_by(|a, b| {
        let (up, other) = (a.to < a.from, b.to < b.from);
        let start = a.from.total_cmp(&b.from);
        (other.cmp(&up))
            .then(if up { start } else { start.reverse() })
            .then(a.run.cmp(&b.run))
    });
    out
}

/// The lines of all links between nodes of this size, up to `step` apart.
pub(super) fn routes(graph: &Graph, size: [f32; 2], step: f32) -> Routes {
    let lines = [0, 1].map(|axis| Line::new(graph, axis, size, 4.0 * step));
    let gaps = [lines[0].gap, lines[1].gap];
    let runs = runs(graph, size, &lines);
    let ports = ports(
        sides(graph, &runs, &lines),
        runs.len(),
        [size[1], size[0]],
        step,
    );
    // How high each line leaves, runs around others, and arrives.
    let mut heights: Vec<[f32; 3]> = runs
        .iter()
        .zip(&ports)
        .map(|(run, port)| {
            let [a, b] = [0, 1].map(|end| run.middles[end] + port[end]);
            [a, a, b]
        })
        .collect();
    let mut tracks = Vec::new();
    for (n, run) in runs.iter().enumerate() {
        if let Way::Around(first, across, last) = run.way {
            heights[n][1] = across;
            tracks.push(Part {
                run: n,
                second: false,
                along: run.axis,
                at: across,
                room: gaps[1 - run.axis],
                from: first,
                to: last,
            });
        }
    }
    tracks.sort_by(|a, b| {
        let long = |p: &Part| (p.to - p.from).abs();
        long(a).total_cmp(&long(b)).then(a.run.cmp(&b.run))
    });
    // Lines along the other axis can turn where these run: they get the first lanes.
    let (level, tracked) = lanes(&tracks, step);
    let (_, rising) = lanes(&rises(&runs, &heights, gaps), step);
    let count = |of: &BTreeMap<Place, usize>, part: &Part| of.get(&place(part)).copied();
    for (part, lane) in tracks.iter().zip(level) {
        let before = count(&rising, part).unwrap_or(0);
        let all = before + count(&tracked, part).unwrap_or(0);
        heights[part.run][1] = beside(part, before + lane, all, step);
    }
    let parts = rises(&runs, &heights, gaps);
    let (lane, rising) = lanes(&parts, step);
    let mut turns = vec![[0.0; 2]; runs.len()];
    for (part, lane) in parts.iter().zip(lane) {
        let all = count(&rising, part).unwrap_or(0) + count(&tracked, part).unwrap_or(0);
        turns[part.run][usize::from(part.second)] = beside(part, lane, all, step);
    }
    let mut out: Routes = graph
        .ends
        .iter()
        .map(|&[node, _]| around(graph.nodes[node].at(), size))
        .collect();
    for ((run, [a, level, b]), [first, last]) in runs.iter().zip(heights).zip(turns) {
        let [from, to] = run.ends;
        let corners = match run.way {
            Way::Straight => vec![[from, a], [to, b]],
            Way::Step(_) => vec![[from, a], [first, a], [first, b], [to, b]],
            Way::Around(..) => vec![
                [from, a],
                [first, a],
                [first, level],
                [last, level],
                [last, b],
                [to, b],
            ],
        };
        out[run.link] = corners
            .into_iter()
            .map(|[along, across]| point(run.axis, along, across))
            .collect();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::data::{Graph, GraphLink, GraphNode};
    use super::{Routes, routes};

    const SIZE: [f32; 2] = [100.0, 40.0];

    /// Nodes named by their place in the list, and their links.
    fn lines(at: &[[f32; 2]], links: &[[usize; 2]]) -> Routes {
        let nodes = at.iter().enumerate();
        let nodes = nodes.map(|(n, &at)| GraphNode::new(n.to_string(), "", at));
        let links = links.iter().enumerate();
        let links =
            links.map(|(n, [a, b])| GraphLink::new(format!("l{n}"), a.to_string(), b.to_string()));
        let graph = Graph::new(nodes.collect(), links.collect()).unwrap();
        routes(&graph, SIZE, 12.0)
    }

    /// The parts of a line as its axis, where it runs, and from where to where.
    fn parts(line: &[[f32; 2]]) -> Vec<(usize, f32, f32, f32)> {
        let axis = |a: [f32; 2], b: [f32; 2]| usize::from((a[0] - b[0]).abs() < 0.01);
        line.windows(2)
            .map(|w| {
                let i = axis(w[0], w[1]);
                assert!(
                    (w[0][1 - i] - w[1][1 - i]).abs() < 0.01,
                    "{line:?} is askew"
                );
                (i, w[0][1 - i], w[0][i].min(w[1][i]), w[0][i].max(w[1][i]))
            })
            .collect()
    }

    fn check(at: &[[f32; 2]], links: &[[usize; 2]]) {
        let lines = lines(at, links);
        for (n, line) in lines.iter().enumerate() {
            for (axis, across, low, high) in parts(line) {
                for other in lines[n + 1..].iter().flat_map(|l| parts(l)) {
                    let apart = other.0 != axis
                        || (other.1 - across).abs() > 0.5
                        || other.2 >= high - 0.01
                        || other.3 <= low + 0.01;
                    assert!(apart, "line {n} covers another: {lines:?}");
                }
                for corner in at {
                    let inside = |i: usize, low: f32, high: f32| {
                        low < corner[i] + SIZE[i] - 0.5 && high > corner[i] + 0.5
                    };
                    let hit = inside(axis, low, high) && inside(1 - axis, across, across);
                    assert!(!hit, "line {n} runs through a node: {lines:?}");
                }
            }
        }
    }

    #[test]
    fn dgm020_a_line_leaves_and_enters_the_facing_sides() {
        let right = lines(&[[0.0, 0.0], [300.0, 100.0]], &[[0, 1]]).remove(0);
        assert_eq!(right.first(), Some(&[100.0, 20.0]));
        assert_eq!(right.last(), Some(&[300.0, 120.0]));
        let up = lines(&[[0.0, 200.0], [10.0, 0.0]], &[[0, 1]]).remove(0);
        assert_eq!(up.first(), Some(&[50.0, 200.0]));
        assert_eq!(up.last(), Some(&[60.0, 40.0]));
        let own = lines(&[[0.0, 0.0]], &[[0, 0]]).remove(0);
        assert_eq!(own[0], [60.0, 0.0]);
    }

    #[test]
    fn dgm020_no_line_covers_another_or_runs_through_a_node() {
        let column = |x: f32| [0.0, 80.0, 160.0].map(|y| [x, y]);
        let grid: Vec<[f32; 2]> = [0.0, 180.0, 360.0, 540.0]
            .iter()
            .flat_map(|&x| column(x))
            .collect();
        // All to the middle and from it to all.
        check(
            &grid[..9],
            &[[0, 4], [1, 4], [2, 4], [4, 6], [4, 7], [4, 8]],
        );
        // Crosswise between the same rows, there and back.
        check(
            &grid[..6],
            &[[0, 4], [1, 3], [0, 3], [1, 4], [4, 1], [2, 4], [5, 1]],
        );
        // Past the nodes between, on the same row and on another one.
        check(
            &grid,
            &[[0, 9], [0, 3], [1, 11], [4, 10], [2, 6], [11, 1], [3, 5]],
        );
    }
}
