//! Where the systems, groups and connections of a topology stand (`topology-view`).
//!
//! Each open group arranges what is in it in layers, from the innermost to the outermost. A connection
//! that leaves a group does so at one point of its left or right side, its gate, and the gate takes part
//! in the arrangement inside. So a line passes beside the systems on its way.

use std::collections::{BTreeMap, BTreeSet};

use super::arrange::{ArrangeWork, Arranged, Arrangement, Direction, check};
use super::layers::{backwards, layer_of};
use super::topology::{Health, Topology};
use crate::model::base::ModelError;

/// The sizes of the boxes, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxSizes {
    /// A system.
    pub system: [f32; 2],
    /// A group that is closed.
    pub closed: [f32; 2],
    /// The height of the title of an open group.
    pub title: f32,
    /// The room between the edge of an open group and what is in it.
    pub inside: f32,
    /// The least room between two boxes, beside and below each other.
    pub gap: [f32; 2],
}

/// One line: all connections between the same two boxes.
#[derive(Clone, Debug, PartialEq)]
pub struct BoxLine {
    /// The connections in it, by position.
    pub connections: Vec<usize>,
    /// The parts whose boxes it joins, from the start to the end.
    pub ends: [usize; 2],
    /// The points that it goes through, from the start to the end.
    pub points: Vec<[f32; 2]>,
    /// The worst state of its connections.
    pub health: Health,
}

/// Where everything of a [`Topology`] stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Boxes {
    boxes: Vec<(usize, [f32; 4])>,
    lines: Vec<BoxLine>,
    size: [f32; 2],
}

impl Boxes {
    /// The position of each part that shows and its box `[left, top, width, height]`, a group right
    /// before what is in it.
    pub fn boxes(&self) -> &[(usize, [f32; 4])] {
        &self.boxes
    }

    /// The lines between the boxes.
    pub fn lines(&self) -> &[BoxLine] {
        &self.lines
    }

    /// The width and height of everything together.
    pub fn size(&self) -> [f32; 2] {
        self.size
    }
}

/// The side of a box at which a line leaves it: 0 on the left, 1 on the right.
type Side = usize;

/// What is in one group, or at the top, while it is arranged.
#[derive(Default)]
struct Room {
    /// The parts in it that show.
    inside: Vec<usize>,
    /// The lines between two of them, from the left to the right one.
    links: Vec<[usize; 2]>,
    /// The parts whose lines leave on a side.
    leaving: BTreeSet<(usize, Side)>,
    /// Where the parts stand in it, by their order in `inside`.
    places: Vec<[f32; 2]>,
    /// The ways of `links`, and of `leaving` from the part to the gate.
    ways: BTreeMap<[usize; 2], Vec<[f32; 2]>>,
    gates: [Option<f32>; 2],
    to_gate: BTreeMap<(usize, Side), Vec<[f32; 2]>>,
}

struct Work<'a> {
    topology: &'a Topology,
    sizes: BoxSizes,
    open: Vec<bool>,
    /// One for each part, and the last for the top.
    rooms: Vec<Room>,
    size: Vec<[f32; 2]>,
    corner: Vec<[f32; 2]>,
}

/// A line before it has points: its ends, and the parts next to each other that they stand in.
struct Way {
    ends: [usize; 2],
    connections: Vec<usize>,
    /// The room that holds both `halves`.
    room: usize,
    halves: [usize; 2],
    /// Whether the start stands on the right.
    flipped: bool,
}

impl Topology {
    /// Arranges everything that shows. `closed` says which groups hide what is in them, and `shown`
    /// which systems and which groups without anything in them show at all; every other group shows where
    /// something in it does.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`] for a size that is no number, and [`ModelError::InvalidDomain`] for one
    /// below 0 or above 10,000.
    pub fn arranged(
        &self,
        closed: impl Fn(usize) -> bool,
        shown: impl Fn(usize) -> bool,
        sizes: BoxSizes,
    ) -> Result<Boxes, ModelError> {
        let edge = [sizes.title, sizes.inside];
        check(&[sizes.system, sizes.closed, edge], &[], sizes.gap)?;
        let tree = self.parts();
        let count = tree.items().len();
        // From the bottom: whether something in it shows.
        let mut wanted: Vec<bool> = (0..count)
            .map(|at| tree.below(at) == 0 && shown(at))
            .collect();
        // Each part before those in it.
        let mut order = Vec::with_capacity(count);
        let mut next: Vec<usize> = tree.roots().iter().rev().copied().collect();
        while let Some(at) = next.pop() {
            order.push(at);
            next.extend(tree.children(at).iter().rev());
        }
        for &at in order.iter().rev() {
            if let Some(parent) = tree.parent(at).filter(|_| wanted[at]) {
                wanted[parent] = true;
            }
        }
        // From the top: which part stands for each, itself or the closed group around it.
        let mut stands: Vec<Option<usize>> = vec![None; count];
        let mut open = vec![false; count];
        let mut work = Work {
            topology: self,
            sizes,
            open: Vec::new(),
            rooms: std::iter::repeat_with(Room::default)
                .take(count + 1)
                .collect(),
            size: vec![[0.0; 2]; count + 1],
            corner: vec![[0.0; 2]; count + 1],
        };
        for &at in &order {
            let parent = tree.parent(at);
            let visible = parent.is_none_or(|p| open[p]);
            if visible && wanted[at] {
                stands[at] = Some(at);
                open[at] = self.is_group(at) && tree.below(at) > 0 && !closed(at);
                work.rooms[parent.unwrap_or(count)].inside.push(at);
            } else {
                stands[at] = parent.and_then(|p| stands[p]).filter(|_| wanted[at]);
            }
        }
        for room in &mut work.rooms {
            room.inside.sort_unstable();
        }
        work.open = open;
        let ways = work.ways(&stands);
        for &at in order.iter().rev() {
            if stands[at] == Some(at) {
                work.size[at] = if work.open[at] {
                    work.fill(at)
                } else if self.is_group(at) {
                    sizes.closed
                } else {
                    sizes.system
                };
            }
        }
        let size = work.fill(count);
        Ok(work.finish(&order, &stands, ways, size))
    }
}

impl Work<'_> {
    fn room_of(&self, at: usize) -> usize {
        let parent = self.topology.parts().parent(at);
        parent.unwrap_or(self.rooms.len() - 1)
    }

    /// Joins the connections between the same boxes, finds the room in which the two sides meet, and
    /// decides there which one stands on the left.
    fn ways(&mut self, stands: &[Option<usize>]) -> Vec<Way> {
        let mut joined: BTreeMap<[usize; 2], Vec<usize>> = BTreeMap::new();
        for link in 0..self.topology.connections().len() {
            let ends = self
                .topology
                .ends(link)
                .map(|ends| ends.map(|at| stands[at]));
            if let Some([Some(from), Some(to)]) = ends
                && from != to
            {
                joined.entry([from, to]).or_default().push(link);
            }
        }
        let tree = self.topology.parts();
        let mut ways = Vec::with_capacity(joined.len());
        let mut met: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (ends, connections) in joined {
            let mut halves = ends;
            while self.room_of(halves[0]) != self.room_of(halves[1]) {
                let lower = usize::from(tree.level(halves[1]) > tree.level(halves[0]));
                match tree.parent(halves[lower]) {
                    Some(parent) => halves[lower] = parent,
                    None => break,
                }
                // Two rooms on the same level: both sides go up.
                if tree.level(halves[0]) == tree.level(halves[1])
                    && self.room_of(halves[0]) != self.room_of(halves[1])
                {
                    for half in &mut halves {
                        *half = tree.parent(*half).unwrap_or(*half);
                    }
                }
            }
            let room = self.room_of(halves[0]);
            met.entry(room).or_default().push(ways.len());
            ways.push(Way {
                ends,
                connections,
                room,
                halves,
                flipped: false,
            });
        }
        for (room, members) in met {
            let inside = &self.rooms[room].inside;
            let place = |at: usize| inside.binary_search(&at).unwrap_or_default();
            let pairs: Vec<[usize; 2]> = members
                .iter()
                .map(|&way| ways[way].halves.map(place))
                .collect();
            let back = backwards(inside.len(), &pairs);
            let mut links = BTreeSet::new();
            for (&way, back) in members.iter().zip(back) {
                ways[way].flipped = back;
                let [a, b] = ways[way].halves;
                links.insert(if back { [b, a] } else { [a, b] });
                // From each end up to that room the line leaves every group on the same side.
                for (n, end) in ways[way].ends.into_iter().enumerate() {
                    let side = usize::from((n == 0) != back);
                    let mut at = end;
                    while at != ways[way].halves[n] {
                        let around = self.topology.parts().parent(at);
                        let Some(around) = around else { break };
                        self.rooms[around].leaving.insert((at, side));
                        at = around;
                    }
                }
            }
            self.rooms[room].links = links.into_iter().collect();
        }
        ways
    }

    /// Arranges a room and gives the size of the box around it.
    fn fill(&mut self, at: usize) -> [f32; 2] {
        let top = at + 1 == self.rooms.len();
        let mut room = std::mem::take(&mut self.rooms[at]);
        let count = room.inside.len();
        let place = |part: usize| room.inside.binary_search(&part).unwrap_or_default();
        let mut links: Vec<[usize; 2]> = room.links.iter().map(|l| l.map(place)).collect();
        // The gates are two more nodes without a size.
        let sided = |side: Side| room.leaving.iter().any(|l| l.1 == side);
        let gates = [sided(0), sided(1)];
        links.extend(room.leaving.iter().map(|&(part, side)| match side {
            0 => [count, place(part)],
            _ => [place(part), count + 1],
        }));
        let hold = guide(count, &mut links, gates);
        let mut sizes: Vec<[f32; 2]> = room.inside.iter().map(|&p| self.size[p]).collect();
        sizes.extend([[0.0; 2]; 2]);
        let (places, ways, size, gate) = both(&hold, &sizes, &links, self.sizes.gap);
        // The room for the title and the edge.
        let shift = if top {
            [0.0; 2]
        } else {
            [self.sizes.inside, self.sizes.title + self.sizes.inside]
        };
        let moved = |p: &[f32; 2]| [p[0] + shift[0], p[1] + shift[1]];
        room.places = places.iter().take(count).map(moved).collect();
        for side in 0..2 {
            room.gates[side] = gates[side].then(|| gate[side] + shift[1]);
        }
        let mut ways = ways
            .iter()
            .map(|way| way.iter().map(moved).collect::<Vec<_>>());
        room.ways = room.links.iter().copied().zip(ways.by_ref()).collect();
        room.to_gate = room.leaving.iter().copied().zip(ways).collect();
        self.rooms[at] = room;
        if top {
            return size;
        }
        // A title needs its room too.
        let least = self.sizes.closed[0];
        [
            (size[0] + 2.0 * shift[0]).max(least),
            size[1] + shift[1] + self.sizes.inside,
        ]
    }

    /// Puts all rooms into each other and draws the lines through them.
    fn finish(
        mut self,
        order: &[usize],
        stands: &[Option<usize>],
        ways: Vec<Way>,
        size: [f32; 2],
    ) -> Boxes {
        let mut boxes = Vec::new();
        for &at in order {
            if stands[at] != Some(at) {
                continue;
            }
            let around = self.room_of(at);
            let room = &self.rooms[around];
            let n = room.inside.binary_search(&at).unwrap_or_default();
            let [x, y] = self.corner[around];
            let place = room.places.get(n).copied().unwrap_or_default();
            self.corner[at] = [x + place[0], y + place[1]];
            let ([x, y], [w, h]) = (self.corner[at], self.size[at]);
            boxes.push((at, [x, y, w, h]));
        }
        let lines = ways.into_iter().map(|way| self.line(way)).collect();
        Boxes { boxes, lines, size }
    }

    /// The point at which a line leaves the box of a part.
    fn gate(&self, at: usize, side: Side) -> [f32; 2] {
        let ([x, y], [w, h]) = (self.corner[at], self.size[at]);
        let down = self.rooms[at].gates[side].filter(|_| self.open[at]);
        [x + w * side as f32, y + down.unwrap_or(h / 2.0)]
    }

    /// The points from the box of an end out to the gate of the outermost group around it.
    fn out(&self, end: usize, half: usize, side: Side) -> Vec<[f32; 2]> {
        let mut points = vec![self.gate(end, side)];
        let mut at = end;
        while at != half {
            let Some(around) = self.topology.parts().parent(at) else {
                break;
            };
            let [x, y] = self.corner[around];
            if let Some(way) = self.rooms[around].to_gate.get(&(at, side)) {
                let mut way: Vec<_> = way.iter().map(|p| [p[0] + x, p[1] + y]).collect();
                if side == 0 {
                    way.reverse();
                }
                points.extend(way);
            }
            points.push(self.gate(around, side));
            at = around;
        }
        points
    }

    fn line(&self, way: Way) -> BoxLine {
        let sides = if way.flipped { [0, 1] } else { [1, 0] };
        let mut points = self.out(way.ends[0], way.halves[0], sides[0]);
        let [a, b] = way.halves;
        let [x, y] = self.corner[way.room];
        let key = if way.flipped { [b, a] } else { [a, b] };
        if let Some(middle) = self.rooms[way.room].ways.get(&key) {
            let mut middle: Vec<_> = middle.iter().map(|p| [p[0] + x, p[1] + y]).collect();
            if way.flipped {
                middle.reverse();
            }
            points.extend(middle);
        }
        let mut rest = self.out(way.ends[1], way.halves[1], sides[1]);
        rest.reverse();
        points.extend(rest);
        points.dedup();
        let links = self.topology.connections();
        let health = way.connections.iter().map(|&l| links[l].health()).max();
        BoxLine {
            connections: way.connections,
            ends: way.ends,
            points,
            health: health.unwrap_or_default(),
        }
    }
}

/// Which nodes hang together with a gate, and links that hold the gates at the two ends of them.
fn guide(count: usize, links: &mut Vec<[usize; 2]>, gates: [bool; 2]) -> Vec<bool> {
    let mut hold = vec![false; count + 2];
    if gates == [false; 2] {
        return hold;
    }
    let mut near = vec![Vec::new(); count + 2];
    for &[a, b] in links.iter() {
        near[a].push(b);
        near[b].push(a);
    }
    let mut next: Vec<usize> = (0..2).filter(|&g| gates[g]).map(|g| count + g).collect();
    while let Some(node) = next.pop() {
        if !std::mem::replace(&mut hold[node], true) {
            next.extend(&near[node]);
        }
    }
    let layers = layer_of(count + 2, links);
    let held = |at: &usize| hold[*at];
    let last = (0..count).filter(held).map(|at| layers[at]).max();
    if gates == [true; 2] {
        links.push([count, count + 1]);
    }
    let Some(last) = last else { return hold };
    // The left gate leads to one of the first that follow another, the right one follows one of the last.
    if gates[0] && layers[count] > 0 {
        links.extend(
            (0..count)
                .filter(held)
                .find(|&at| layers[at] == 1)
                .map(|at| [count, at]),
        );
    }
    if gates[1] {
        links.extend(
            (0..count)
                .filter(held)
                .find(|&at| layers[at] == last)
                .map(|at| [at, count + 1]),
        );
    }
    hold
}

/// The corner of each node, the way of each link, the size of all and the heights of the two gates.
type Both = (Vec<[f32; 2]>, Vec<Vec<[f32; 2]>>, [f32; 2], [f32; 2]);

/// Arranges what hangs together with a gate, and below it the rest, so that nothing stands between
/// a gate and the edge.
fn both(hold: &[bool], sizes: &[[f32; 2]], links: &[[usize; 2]], gap: [f32; 2]) -> Both {
    let count = sizes.len() - 2;
    let mut places = vec![[0.0; 2]; sizes.len()];
    let mut ways = vec![Vec::new(); links.len()];
    let mut size = [0.0_f32; 2];
    for held in [true, false] {
        let nodes: Vec<usize> = (0..sizes.len())
            .filter(|&n| hold[n] == held && (n < count || held))
            .collect();
        if nodes.is_empty() {
            continue;
        }
        let mut own = vec![0; sizes.len()];
        for (at, &node) in nodes.iter().enumerate() {
            own[node] = at;
        }
        let of = |l: &usize| hold[links[*l][0]] == held;
        let lines: Vec<usize> = (0..links.len()).filter(of).collect();
        let ends: Vec<_> = lines.iter().map(|&l| links[l].map(|n| own[n])).collect();
        let own_sizes: Vec<_> = nodes.iter().map(|&n| sizes[n]).collect();
        let how = Arrangement::Layers(Direction::Right);
        let done: Arranged = ArrangeWork::of(how, &own_sizes, &ends, gap).finish();
        let down = if size[1] > 0.0 { size[1] + gap[1] } else { 0.0 };
        let moved = |p: &[f32; 2]| [p[0], p[1] + down];
        for (&node, place) in nodes.iter().zip(done.places()) {
            places[node] = moved(place);
        }
        for (&line, way) in lines.iter().zip(done.ways()) {
            ways[line] = way.iter().map(moved).collect();
        }
        size = [size[0].max(done.size()[0]), down + done.size()[1]];
    }
    let gates = [places[count][1], places[count + 1][1]];
    (places, ways, size, gates)
}
