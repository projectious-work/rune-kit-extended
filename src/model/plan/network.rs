//! The layout of a plan as a network of its dependencies (`task-network`): which tasks have a box,
//! in which layer from the left and which row, and the lines of the links.
//!
//! All columns share one grid of rows. A line over several layers runs in the gap between two
//! rows, where no box stands, so no line needs points of its own in the layers it passes and the
//! work stays near linear. The gaps grow with the lines that run in them.

use std::collections::{BTreeSet, VecDeque};
use std::ops::Range;

use super::ways::{Way, Ways, ways};
use super::{Plan, Spans};
use crate::model::base::{Id, ModelError};

/// The most tasks that a network shows.
pub const MOST_NETWORK_TASKS: usize = 2_000;
/// The most dependencies of a plan that a network takes.
pub const MOST_NETWORK_LINKS: usize = 8_000;
/// How often the order within the layers is improved, to and fro.
const CROSSING_PASSES: usize = 4;

/// Which tasks and dependencies the host marks as critical. The library calculates none of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Critical {
    /// The identities of the tasks.
    pub tasks: BTreeSet<Id>,
    /// The identities of the dependencies.
    pub links: BTreeSet<Id>,
}

/// The box of one task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NetworkNode {
    /// The position of the task in the plan.
    pub task: usize,
    /// The column, from 0 at the left.
    pub layer: usize,
    /// The row, from 0 at the top.
    pub row: usize,
}

/// One dependency between two boxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NetworkLink {
    /// The position of the dependency in the plan.
    pub dependency: usize,
    /// The node it leaves.
    pub from: usize,
    /// The node it arrives at, in a later layer.
    pub to: usize,
}

/// The sizes by which boxes and lines stand, in points. All must be greater than zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NetworkFrame {
    /// The width and height of a box.
    pub node: [f32; 2],
    /// The room between columns and between rows without the lines that run there.
    pub gap: [f32; 2],
    /// The room that each line beside others takes.
    pub line: f32,
}

/// One stop on the way through the critical tasks and links.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetworkStep {
    /// A box, by its position in [`Network::nodes`].
    Node(usize),
    /// A link, by its position in [`Network::links`].
    Link(usize),
}

/// A plan laid out from left to right. The same plan always gives the same layout.
#[derive(Clone, Debug, Default)]
pub struct Network {
    /// By layer and row.
    nodes: Vec<NetworkNode>,
    links: Vec<NetworkLink>,
    /// The nodes of each layer.
    layers: Vec<Range<usize>>,
    rows: usize,
    node_of: Vec<Option<usize>>,
    outgoing: Vec<Vec<usize>>,
    incoming: Vec<Vec<usize>>,
    /// The links by the layers they reach over.
    reach: Spans,
    ways: Ways,
}

fn within_limits(boxes: usize, dependencies: usize) -> Result<(), ModelError> {
    if boxes > MOST_NETWORK_TASKS {
        return Err(ModelError::LimitExceeded {
            limit: "network_tasks",
        });
    }
    if dependencies > MOST_NETWORK_LINKS {
        return Err(ModelError::LimitExceeded {
            limit: "network_dependencies",
        });
    }
    Ok(())
}

impl Network {
    /// The network of the tasks without children and of the summary tasks that a dependency
    /// names, with all dependencies.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] for more than [`MOST_NETWORK_TASKS`] boxes or
    /// [`MOST_NETWORK_LINKS`] dependencies.
    pub fn new(plan: &Plan) -> Result<Network, ModelError> {
        let mut boxed: Vec<bool> = (0..plan.tasks().len())
            .map(|task| plan.children_of(task).is_empty())
            .collect();
        for &[from, to] in plan.links() {
            boxed[from] = true;
            boxed[to] = true;
        }
        let kept: Vec<usize> = (0..plan.links().len()).collect();
        Network::part(plan, &boxed, &kept)
    }

    /// The network of the critical tasks and links only; a critical link brings its two tasks
    /// with it. Unknown identities are passed over.
    ///
    /// # Errors
    ///
    /// As for [`Network::new`].
    pub fn critical_only(plan: &Plan, critical: &Critical) -> Result<Network, ModelError> {
        let mut boxed: Vec<bool> = plan
            .tasks()
            .iter()
            .map(|t| critical.tasks.contains(t.id()))
            .collect();
        let kept: Vec<usize> = (0..plan.links().len())
            .filter(|&at| critical.links.contains(plan.dependencies()[at].id()))
            .collect();
        for &at in &kept {
            let [from, to] = plan.links()[at];
            boxed[from] = true;
            boxed[to] = true;
        }
        Network::part(plan, &boxed, &kept)
    }

    /// The layout of the marked tasks and of these dependencies between them.
    fn part(plan: &Plan, boxed: &[bool], kept: &[usize]) -> Result<Network, ModelError> {
        let tasks: Vec<usize> = plan.order().iter().copied().filter(|&t| boxed[t]).collect();
        within_limits(tasks.len(), plan.links().len())?;
        let mut place = vec![None; plan.tasks().len()];
        for (at, &task) in tasks.iter().enumerate() {
            place[task] = Some(at);
        }
        // From here on a node is its place in `tasks` until the nodes are sorted.
        let edges: Vec<(usize, usize, usize)> = kept
            .iter()
            .filter_map(|&at| {
                let [from, to] = plan.links()[at];
                Some((place[from]?, place[to]?, at))
            })
            .collect();
        let mut after = vec![Vec::new(); tasks.len()];
        let mut before = vec![Vec::new(); tasks.len()];
        for &(from, to, _) in &edges {
            after[from].push(to);
            before[to].push(from);
        }
        let layer = layers_of(&before, &after);
        let mut columns = vec![Vec::new(); layer.iter().max().map_or(0, |&l| l + 1)];
        for (node, &l) in layer.iter().enumerate() {
            columns[l].push(node);
        }
        untangle(&mut columns, &before, &after);
        let rows = rows_of(&columns, &before);
        Ok(assemble(plan, &tasks, &columns, &rows, &edges))
    }

    /// The boxes, by layer and row.
    pub fn nodes(&self) -> &[NetworkNode] {
        &self.nodes
    }

    /// The links between them.
    pub fn links(&self) -> &[NetworkLink] {
        &self.links
    }

    /// How many layers there are.
    pub fn layers(&self) -> usize {
        self.layers.len()
    }

    /// How many rows there are.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// The box of the task at a position of the plan.
    pub fn node_of(&self, task: usize) -> Option<usize> {
        self.node_of.get(task).copied().flatten()
    }

    /// The nodes of one layer, from the top.
    pub fn layer(&self, layer: usize) -> Range<usize> {
        self.layers.get(layer).cloned().unwrap_or(0..0)
    }

    /// The links that leave a node, those to higher rows first.
    pub fn outgoing(&self, node: usize) -> &[usize] {
        self.outgoing.get(node).map_or(&[], Vec::as_slice)
    }

    /// The links that arrive at a node, those from higher rows first.
    pub fn incoming(&self, node: usize) -> &[usize] {
        self.incoming.get(node).map_or(&[], Vec::as_slice)
    }

    /// The left of the boxes of a layer.
    fn left(&self, layer: usize, frame: &NetworkFrame) -> f32 {
        let lanes = self.ways.lanes.before(layer) + 0.5;
        layer as f32 * (frame.node[0] + frame.gap[0]) + lanes * frame.line
    }

    /// The top of the boxes of a row.
    fn top(&self, row: usize, frame: &NetworkFrame) -> f32 {
        let tracks = self.ways.tracks.before(row + 1) * frame.line;
        row as f32 * (frame.node[1] + frame.gap[1]) + frame.gap[1] / 2.0 + tracks
    }

    /// The width and height of the whole network.
    pub fn size(&self, frame: &NetworkFrame) -> [f32; 2] {
        if self.nodes.is_empty() {
            return [0.0, 0.0];
        }
        let right = self.left(self.layers() - 1, frame) + frame.node[0];
        // The next row would stand half a gap below the last lines.
        let below = self.top(self.rows, frame) - frame.gap[1] / 2.0;
        [right + frame.line / 2.0, below]
    }

    /// Where the box of a node stands: left, top, width and height.
    pub fn rect(&self, node: usize, frame: &NetworkFrame) -> [f32; 4] {
        let at = &self.nodes[node];
        let [width, height] = frame.node;
        [
            self.left(at.layer, frame),
            self.top(at.row, frame),
            width,
            height,
        ]
    }

    /// The layers and rows that stand between two points, left top and right bottom, with the
    /// gaps before them.
    pub fn within(
        &self,
        from: [f32; 2],
        to: [f32; 2],
        frame: &NetworkFrame,
    ) -> (Range<usize>, Range<usize>) {
        let range = |count: usize, start: &dyn Fn(usize) -> f32, axis: usize| {
            let ends = |at: usize| start(at) + frame.node[axis] + frame.gap[axis] / 2.0;
            let first = first_where(count, |at| ends(at) > from[axis]);
            let end = first_where(count, |at| start(at) >= to[axis]);
            first..end.max(first)
        };
        (
            range(self.layers(), &|layer| self.left(layer, frame), 0),
            range(self.rows, &|row| self.top(row, frame), 1),
        )
    }

    /// The corners of the line of a link: from the right side of the first box to the left side
    /// of the second, without crossing any box or running along another line.
    pub fn route(&self, link: usize, frame: &NetworkFrame) -> Vec<[f32; 2]> {
        let (way, [out, into]) = self.ways.of[link];
        let link = &self.links[link];
        let [x0, y0, width, height] = self.rect(link.from, frame);
        let [x3, y3, ..] = self.rect(link.to, frame);
        let port = |port: super::ways::Port| height / 2.0 + port.offset(height, frame.line);
        let start = [x0 + width, y0 + port(out)];
        let end = [x3, y3 + port(into)];
        // The lanes stand nearer to the left boxes: arrows and signs need the room at the right.
        let lane = |layer: usize, lane| {
            let right = self.left(layer, frame) + width;
            right + frame.gap[0] * 0.3 + self.ways.lanes.middle(layer, lane) * frame.line
        };
        match way {
            Way::Straight => vec![start, end],
            Way::Step(at) => {
                let x = lane(self.nodes[link.from].layer, at);
                corners(vec![start, [x, start[1]], [x, end[1]], end])
            }
            Way::Around {
                first,
                gap,
                track,
                last,
            } => {
                let leaves = lane(self.nodes[link.from].layer, first);
                let arrives = lane(self.nodes[link.to].layer - 1, last);
                // From the row below up: the gap at the top has no row above it.
                let bottom = self.top(gap, frame) - frame.gap[1] / 2.0;
                let tracks = self.ways.tracks.before(gap + 1) - self.ways.tracks.before(gap);
                let from_bottom = tracks - self.ways.tracks.middle(gap, track);
                let y = bottom - from_bottom * frame.line;
                corners(vec![
                    start,
                    [leaves, start[1]],
                    [leaves, y],
                    [arrives, y],
                    [arrives, end[1]],
                    end,
                ])
            }
        }
    }

    /// The nodes in the given layers and rows.
    pub fn nodes_in(&self, layers: Range<usize>, rows: Range<usize>) -> Vec<usize> {
        let mut out = Vec::new();
        for layer in layers.start..layers.end.min(self.layers()) {
            let column = self.layer(layer);
            let nodes = &self.nodes[column.clone()];
            let first = nodes.partition_point(|n| n.row < rows.start);
            let shown = nodes[first..].iter().take_while(|n| n.row < rows.end);
            out.extend((column.start + first..).take(shown.count()));
        }
        out
    }

    /// The links that reach into the given layers.
    pub fn links_in(&self, layers: Range<usize>) -> Vec<usize> {
        let found = self
            .reach
            .overlapping(layers.start as i64, layers.end as i64);
        found.into_iter().map(|(_, _, link)| link).collect()
    }

    /// The critical tasks and links from the first layer to the last: each box before the links
    /// that leave it.
    pub fn critical_steps(&self, plan: &Plan, critical: &Critical) -> Vec<NetworkStep> {
        let mut out = Vec::new();
        for (node, at) in self.nodes.iter().enumerate() {
            if critical.tasks.contains(plan.tasks()[at.task].id()) {
                out.push(NetworkStep::Node(node));
            }
            for &link in self.outgoing(node) {
                let dependency = &plan.dependencies()[self.links[link].dependency];
                if critical.links.contains(dependency.id()) {
                    out.push(NetworkStep::Link(link));
                }
            }
        }
        out
    }
}

/// The first of `count` places for which `found` holds, where it then holds for all after it.
fn first_where(count: usize, found: impl Fn(usize) -> bool) -> usize {
    let (mut low, mut high) = (0, count);
    while low < high {
        let middle = usize::midpoint(low, high);
        if found(middle) {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    low
}

/// The line without points that are no corners: a joint within a straight part, or a part of no
/// length, would be drawn as a dot.
fn corners(mut points: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    points.dedup();
    let mut at = 1;
    while at + 1 < points.len() {
        let (a, b, c) = (points[at - 1], points[at], points[at + 1]);
        if (0..2).any(|i| a[i] == b[i] && b[i] == c[i]) {
            points.remove(at);
        } else {
            at += 1;
        }
    }
    points
}

/// The layer of each node: the longest way to it from a node without predecessors. The plan has
/// no cycle, so every node is reached.
fn layers_of(before: &[Vec<usize>], after: &[Vec<usize>]) -> Vec<usize> {
    let mut waiting: Vec<usize> = before.iter().map(Vec::len).collect();
    let mut open: VecDeque<usize> = (0..before.len()).filter(|&n| waiting[n] == 0).collect();
    let mut layer = vec![0; before.len()];
    while let Some(node) = open.pop_front() {
        for &next in &after[node] {
            layer[next] = layer[next].max(layer[node] + 1);
            waiting[next] -= 1;
            if waiting[next] == 0 {
                open.push_back(next);
            }
        }
    }
    layer
}

/// Sorts each layer by the mean position of the neighbours, a fixed number of times, forwards by
/// the predecessors and backwards by the successors.
fn untangle(columns: &mut [Vec<usize>], before: &[Vec<usize>], after: &[Vec<usize>]) {
    let mut position = vec![0_usize; before.len()];
    for column in columns.iter() {
        column
            .iter()
            .enumerate()
            .for_each(|(i, &n)| position[n] = i);
    }
    for pass in 0..CROSSING_PASSES {
        let forward = pass % 2 == 0;
        let near = if forward { before } else { after };
        for step in 0..columns.len() {
            let at = if forward {
                step
            } else {
                columns.len() - 1 - step
            };
            let mut keyed: Vec<(f64, usize, usize)> = columns[at]
                .iter()
                .map(|&n| {
                    let sum: usize = near[n].iter().map(|&m| position[m]).sum();
                    let mean = match near[n].len() {
                        0 => position[n] as f64,
                        count => sum as f64 / count as f64,
                    };
                    (mean, position[n], n)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            for (i, &(_, _, n)) in keyed.iter().enumerate() {
                columns[at][i] = n;
                position[n] = i;
            }
        }
    }
}

/// The row of each node: that of its middle predecessor where it is free, else the next one, so
/// that a chain stands in one line. The order within a layer stays.
fn rows_of(columns: &[Vec<usize>], before: &[Vec<usize>]) -> Vec<usize> {
    let mut row = vec![0; before.len()];
    for column in columns {
        let mut free = 0;
        for &node in column {
            let mut near: Vec<usize> = before[node].iter().map(|&m| row[m]).collect();
            near.sort_unstable();
            let wanted = near.get(near.len().saturating_sub(1) / 2);
            row[node] = wanted.map_or(free, |&w| w.max(free));
            free = row[node] + 1;
        }
    }
    row
}

fn assemble(
    plan: &Plan,
    tasks: &[usize],
    columns: &[Vec<usize>],
    rows: &[usize],
    edges: &[(usize, usize, usize)],
) -> Network {
    let mut net = Network {
        node_of: vec![None; plan.tasks().len()],
        rows: rows.iter().max().map_or(0, |&r| r + 1),
        ..Network::default()
    };
    let mut sorted = vec![0; tasks.len()];
    for (layer, column) in columns.iter().enumerate() {
        let start = net.nodes.len();
        for &node in column {
            sorted[node] = net.nodes.len();
            net.node_of[tasks[node]] = Some(net.nodes.len());
            net.nodes.push(NetworkNode {
                task: tasks[node],
                layer,
                row: rows[node],
            });
        }
        net.layers.push(start..net.nodes.len());
    }
    net.links = edges
        .iter()
        .map(|&(from, to, dependency)| NetworkLink {
            dependency,
            from: sorted[from],
            to: sorted[to],
        })
        .collect();
    sort_sides(&mut net);
    let ends: Vec<[usize; 2]> = net.links.iter().map(|l| [l.from, l.to]).collect();
    net.ways = ways(&net.nodes, &ends, net.rows);
    let reach = net.links.iter().enumerate().map(|(at, l)| {
        let layer = |n: usize| net.nodes[n].layer as i64;
        (layer(l.from), layer(l.to) + 1, at)
    });
    net.reach = Spans::new(reach.collect());
    net
}

/// Orders the links at each side of each box by where their other end is.
fn sort_sides(net: &mut Network) {
    net.outgoing = vec![Vec::new(); net.nodes.len()];
    net.incoming = vec![Vec::new(); net.nodes.len()];
    for (at, link) in net.links.iter().enumerate() {
        net.outgoing[link.from].push(at);
        net.incoming[link.to].push(at);
    }
    let Network {
        nodes,
        links,
        outgoing,
        incoming,
        ..
    } = net;
    let place = |n: usize| (nodes[n].row, nodes[n].layer);
    for list in outgoing.iter_mut() {
        list.sort_by_key(|&l| (place(links[l].to), links[l].dependency));
    }
    for list in incoming.iter_mut() {
        list.sort_by_key(|&l| (place(links[l].from), links[l].dependency));
    }
}
