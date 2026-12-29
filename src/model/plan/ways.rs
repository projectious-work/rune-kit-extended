//! The ways of the lines of a network (`task-network`): each line gets a lane of its own in the
//! gaps between columns and a track of its own in the gaps between rows, and an own point at the
//! side of its box, so that no line covers another one.

use super::network::NetworkNode;

/// The most lanes that widen a gap; more of them stand closer together.
const MOST_LANES: usize = 24;

/// How a line goes from its first box to its second.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Way {
    /// Along the row of both boxes, with nothing between them.
    #[default]
    Straight,
    /// To the next column, with one upright part in this lane.
    Step(usize),
    /// Around the boxes between: by a lane, a track of the gap above a row, and another lane.
    Around {
        first: usize,
        gap: usize,
        track: usize,
        last: usize,
    },
}

/// Where a line meets the side of its box: so many steps from the middle, with this many steps on
/// the fuller half.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Port {
    steps: f32,
    most: f32,
}

impl Port {
    /// The distance from the middle of a side of this height.
    pub(super) fn offset(self, height: f32, line: f32) -> f32 {
        self.steps * line.min(height / 2.0 / (self.most + 1.0))
    }
}

/// How many lanes or tracks stand before each gap, and in it.
#[derive(Clone, Debug, Default)]
pub(super) struct Lanes {
    /// The lanes that count for the width, summed up before each gap.
    before: Vec<usize>,
    count: Vec<usize>,
}

impl Lanes {
    fn new(count: Vec<usize>) -> Lanes {
        let mut before = vec![0];
        before.extend(count.iter().scan(0, |sum, &n| {
            *sum += n.min(MOST_LANES);
            Some(*sum)
        }));
        Lanes { before, count }
    }

    /// The lanes in all gaps before this one.
    pub(super) fn before(&self, gap: usize) -> f32 {
        let last = self.before.len().saturating_sub(1);
        self.before
            .get(gap.min(last))
            .map_or(0.0, |&lanes| lanes as f32)
    }

    /// The middle of a lane, in lanes from the first one of its gap.
    pub(super) fn middle(&self, gap: usize, lane: usize) -> f32 {
        let count = self.count.get(gap).copied().unwrap_or(1).max(1);
        (lane as f32 + 0.5) * count.min(MOST_LANES) as f32 / count as f32
    }
}

/// The ways of all lines.
#[derive(Clone, Debug, Default)]
pub(super) struct Ways {
    /// By link: its way and its two ports.
    pub(super) of: Vec<(Way, [Port; 2])>,
    /// The upright lanes in the gap to the right of each layer.
    pub(super) lanes: Lanes,
    /// The level tracks in the gap above each row, and below the last one.
    pub(super) tracks: Lanes,
}

/// The highest number of any place in a range, for ranges that are numbered one after another.
struct Tops {
    size: usize,
    /// The highest number within a part of the tree, and the one that holds for all of the part.
    tree: Vec<(usize, usize)>,
}

impl Tops {
    fn new(places: usize) -> Tops {
        let size = places.next_power_of_two();
        Tops {
            size,
            tree: vec![(0, 0); 2 * size],
        }
    }

    /// Numbers the places `from..=to` one higher than the highest of them; gives the old number.
    fn put(&mut self, from: usize, to: usize) -> usize {
        let top = self.most(1, 0, self.size, from, to);
        self.raise(1, 0, self.size, (from, to), top + 1);
        top
    }

    fn most(&self, at: usize, start: usize, end: usize, from: usize, to: usize) -> usize {
        if to < start || end <= from {
            return 0;
        }
        let (most, all) = self.tree[at];
        if from <= start && end <= to + 1 {
            return most;
        }
        let middle = usize::midpoint(start, end);
        all.max(self.most(2 * at, start, middle, from, to))
            .max(self.most(2 * at + 1, middle, end, from, to))
    }

    fn raise(&mut self, at: usize, start: usize, end: usize, range: (usize, usize), to: usize) {
        if range.1 < start || end <= range.0 {
            return;
        }
        // Numbers only grow: `to` is higher than all in the range.
        self.tree[at].0 = self.tree[at].0.max(to);
        if range.0 <= start && end <= range.1 + 1 {
            self.tree[at].1 = to;
            return;
        }
        let middle = usize::midpoint(start, end);
        self.raise(2 * at, start, middle, range, to);
        self.raise(2 * at + 1, middle, end, range, to);
    }
}

/// A level part of a line in the gap above row `gap`.
struct Run {
    link: usize,
    gap: usize,
    /// 0 where both boxes stand above the gap, 2 where both stand below, 1 for one on each side.
    side: usize,
    layers: [usize; 2],
}

/// An upright part of a line in the gap to the right of a layer.
struct Rise {
    link: usize,
    layer: usize,
    from: f64,
    to: f64,
    /// Whether it is the second one of its line.
    second: bool,
}

/// Which links run straight: the first one between two boxes that stand beside each other in a
/// row, with no box between them.
fn straight(nodes: &[NetworkNode], ends: &[[usize; 2]], rows: usize) -> Vec<bool> {
    let mut last = vec![None; rows];
    let mut next = vec![None; nodes.len()];
    for (at, node) in nodes.iter().enumerate() {
        if let Some(before) = last[node.row].replace(at) {
            next[before] = Some(at);
        }
    }
    ends.iter()
        .map(|&[from, to]| next[from] == Some(to) && next[from].take().is_some())
        .collect()
}

/// The gap in which each line around other boxes runs: next to one of its boxes and between their
/// rows, where fewer lines run already.
fn runs(nodes: &[NetworkNode], ends: &[[usize; 2]], line: &[bool], rows: usize) -> Vec<Run> {
    let mut used = vec![0_usize; rows + 1];
    let mut out = Vec::new();
    for (link, &[from, to]) in ends.iter().enumerate() {
        let (a, b) = (nodes[from], nodes[to]);
        if line[link] || b.layer == a.layer + 1 {
            continue;
        }
        let [near, far] = match a.row.cmp(&b.row) {
            // At the edge of the network it is out of the way of all others.
            std::cmp::Ordering::Equal if a.row == 0 => [0, 0],
            std::cmp::Ordering::Equal if a.row + 1 == rows => [rows, rows],
            std::cmp::Ordering::Equal => [a.row, a.row + 1],
            std::cmp::Ordering::Less => [b.row, a.row + 1],
            std::cmp::Ordering::Greater => [b.row + 1, a.row],
        };
        let gap = if used[far] < used[near] { far } else { near };
        used[gap] += 1;
        let side = usize::from(a.row >= gap) + usize::from(b.row >= gap);
        out.push(Run {
            link,
            gap,
            side,
            layers: [a.layer, b.layer - 1],
        });
    }
    out
}

/// Gives each run a track of its gap: lines of boxes above it hang at its top, those of boxes
/// below it stand at its bottom, the shorter ones nearer to their boxes.
fn tracks(mut runs: Vec<Run>, layers: usize, rows: usize) -> (Vec<(Run, usize)>, Lanes) {
    runs.sort_by_key(|r| {
        (
            r.gap,
            r.side,
            r.layers[1] - r.layers[0],
            r.layers[0],
            r.link,
        )
    });
    let mut count = vec![0; rows + 1];
    let mut out: Vec<(Run, usize)> = Vec::with_capacity(runs.len());
    let mut runs = runs.into_iter().peekable();
    while let Some(first) = runs.next() {
        let (gap, side, start) = (first.gap, first.side, out.len());
        let mut tops = Tops::new(layers);
        let mut most = 0;
        let mut open = Some(first);
        while let Some(run) = open {
            let track = tops.put(run.layers[0], run.layers[1]);
            most = most.max(track + 1);
            out.push((run, count[gap] + track));
            open = runs.next_if(|r| (r.gap, r.side) == (gap, side));
        }
        if side == 2 {
            let ends = 2 * count[gap] + most - 1;
            for (_, track) in &mut out[start..] {
                *track = ends - *track;
            }
        }
        count[gap] += most;
    }
    (out, Lanes::new(count))
}

/// One end of a line at a side of a box.
struct Side {
    layer: usize,
    row: usize,
    /// How high the next corner of the line stands.
    toward: f64,
    link: usize,
    arrives: bool,
    straight: bool,
}

/// A row stands at twice its number plus one, the gap above it at twice its number.
fn height(band: usize, at: usize, of: usize) -> f64 {
    band as f64 + (at + 1) as f64 / (of + 1) as f64
}

/// The ports of all lines, and how high each stands. The two boxes at a gap in one row share
/// their heights, so that a line that leaves the left one never runs into one that arrives at
/// the right one.
fn ports(mut sides: Vec<Side>, links: usize) -> (Vec<[Port; 2]>, Vec<[f64; 2]>) {
    sides.sort_by(|a, b| {
        (a.layer, a.row)
            .cmp(&(b.layer, b.row))
            .then(a.toward.total_cmp(&b.toward))
            .then(b.straight.cmp(&a.straight))
            .then((a.link, a.arrives).cmp(&(b.link, b.arrives)))
    });
    let mut ports = vec![[Port::default(); 2]; links];
    let mut heights = vec![[0.0; 2]; links];
    for group in sides.chunk_by(|a, b| (a.layer, a.row) == (b.layer, b.row)) {
        // Both ends of a line to the next box are one.
        let mut place = 0;
        let mut places = Vec::with_capacity(group.len());
        for (at, side) in group.iter().enumerate() {
            let same = at > 0 && side.straight && group[at - 1].link == side.link;
            place += usize::from(at > 0 && !same);
            places.push(place);
        }
        let last = place as f32;
        let middle = group
            .iter()
            .position(|s| s.straight)
            .map_or(last / 2.0, |at| places[at] as f32);
        for (side, &at) in group.iter().zip(&places) {
            let end = usize::from(side.arrives);
            ports[side.link][end] = Port {
                steps: at as f32 - middle,
                most: middle.max(last - middle),
            };
            heights[side.link][end] = height(2 * side.row + 1, at, place + 1);
        }
    }
    (ports, heights)
}

/// Gives each upright part a lane of its gap. In this order lines that go the same way do not
/// cross: of two that go up the upper one turns first, of two that go down the lower one.
fn lanes(mut rises: Vec<Rise>, layers: usize) -> (Vec<(Rise, usize)>, Lanes) {
    rises.sort_by(|a, b| {
        let (up, other) = (a.to < a.from, b.to < b.from);
        let start = a.from.total_cmp(&b.from);
        a.layer
            .cmp(&b.layer)
            .then(other.cmp(&up))
            .then(if up { start } else { start.reverse() })
            .then(a.link.cmp(&b.link))
    });
    let mut count = vec![0; layers];
    let mut out = Vec::with_capacity(rises.len());
    let sizes: Vec<usize> = rises
        .chunk_by(|a, b| a.layer == b.layer)
        .map(<[Rise]>::len)
        .collect();
    let mut rises = rises.into_iter();
    for size in sizes {
        let group: Vec<Rise> = rises.by_ref().take(size).collect();
        let mut stops: Vec<f64> = group.iter().flat_map(|r| [r.from, r.to]).collect();
        stops.sort_by(f64::total_cmp);
        stops.dedup();
        let stop = |height: f64| stops.partition_point(|&s| s < height);
        let mut tops = Tops::new(stops.len());
        for rise in group {
            let (a, b) = (stop(rise.from), stop(rise.to));
            let lane = tops.put(a.min(b), a.max(b));
            count[rise.layer] = count[rise.layer].max(lane + 1);
            out.push((rise, lane));
        }
    }
    (out, Lanes::new(count))
}

/// The ways of the lines between these boxes, whose ends are positions in `nodes`.
pub(super) fn ways(nodes: &[NetworkNode], ends: &[[usize; 2]], rows: usize) -> Ways {
    let layers = nodes.last().map_or(0, |n| n.layer + 1);
    let line = straight(nodes, ends, rows);
    let (runs, tracks) = tracks(runs(nodes, ends, &line, rows), layers, rows);
    let mut of = vec![(Way::Straight, [Port::default(); 2]); ends.len()];
    // How high the level part of each line around others stands.
    let mut level = vec![None; ends.len()];
    for (run, track) in &runs {
        let (gap, track) = (run.gap, *track);
        level[run.link] = Some(height(2 * gap, track, tracks.count[gap]));
        of[run.link].0 = Way::Around {
            first: 0,
            gap,
            track,
            last: 0,
        };
    }
    let mut sides = Vec::with_capacity(2 * ends.len());
    for (link, &[from, to]) in ends.iter().enumerate() {
        let (a, b) = (nodes[from], nodes[to]);
        let toward = |row| level[link].unwrap_or(height(2 * row + 1, 0, 1));
        let side = |layer, row, other, arrives| Side {
            layer,
            row,
            toward: toward(other),
            link,
            arrives,
            straight: line[link],
        };
        sides.push(side(a.layer, a.row, b.row, false));
        sides.push(side(b.layer - 1, b.row, a.row, true));
    }
    let (ports, heights) = ports(sides, ends.len());
    let mut rises = Vec::new();
    for (link, &[from, to]) in ends.iter().enumerate() {
        of[link].1 = ports[link];
        let [start, end] = heights[link];
        let mut rise = |layer, from, to, second| {
            rises.push(Rise {
                link,
                layer,
                from,
                to,
                second,
            });
        };
        let first = nodes[from].layer;
        match level[link] {
            _ if line[link] => {}
            None => rise(first, start, end, false),
            Some(level) => {
                rise(first, start, level, false);
                rise(nodes[to].layer - 1, level, end, true);
            }
        }
    }
    let (rises, lanes) = lanes(rises, layers);
    for (rise, lane) in rises {
        match &mut of[rise.link].0 {
            Way::Around { last, .. } if rise.second => *last = lane,
            Way::Around { first, .. } => *first = lane,
            way => *way = Way::Step(lane),
        }
    }
    Ways { of, lanes, tracks }
}
