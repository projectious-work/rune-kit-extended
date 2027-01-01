//! Nodes with a round or straight outline and the arrows between them: how an arrow leaves its node,
//! goes around others and where its name stands. Automata and Petri nets share this.

use std::collections::BTreeMap;

use super::lines::{bezier, bow, crosses_box, middle, part_way, runs_into};
use super::sketch::{Anchor, Area, Sketch, Stroke, Tone, Type, from_segment};
use crate::model::base::ModelError;
use crate::model::graph::{Arrangement, Direction, arrange};

/// The angles in which an arrow may bend to miss a node, in degrees, the first ones first.
const BOWS: [f32; 9] = [0.0, 25.0, -25.0, 40.0, -40.0, 55.0, -55.0, 70.0, -70.0];
/// The bend of two arrows that lead to and fro between two nodes.
const PAIR: f32 = 22.0;
/// How near an arrow may come to a node that it does not belong to.
const CLEAR: f32 = 8.0;
/// Half the angle between the two ends of a loop, in degrees, and the directions of loops, the
/// first ones first.
const LOOP: f32 = 20.0;
const LOOPS: [f32; 8] = [90.0, 270.0, 0.0, 180.0, 45.0, 135.0, 315.0, 225.0];
/// Up to so many nodes and links each arrow looks for a way around the nodes.
const LOOKS: usize = 400_000;
/// Up to so many links each name looks for a free place.
const MOST_NAMES: usize = 200;
/// Where along its line a name may stand, the best place first.
const ALONG: [f32; 7] = [0.5, 0.4, 0.6, 0.3, 0.7, 0.2, 0.8];

/// The outline of a node around its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Form {
    Disc(f32),
    /// Half its width and height.
    Rect([f32; 2]),
}

impl Form {
    pub(super) fn half(self) -> [f32; 2] {
        match self {
            Form::Disc(r) => [r, r],
            Form::Rect(half) => half,
        }
    }

    /// The point of the outline in a direction, which is counted as in mathematics.
    pub(super) fn point(self, [x, y]: [f32; 2], degrees: f32) -> [f32; 2] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let far = match self {
            Form::Disc(r) => r,
            Form::Rect([w, h]) => {
                (w / cos.abs().max(f32::EPSILON)).min(h / sin.abs().max(f32::EPSILON))
            }
        };
        [x + far * cos, y - far * sin]
    }

    /// The box around it at a point.
    fn bounds(self, [x, y]: [f32; 2]) -> [f32; 4] {
        let [w, h] = self.half();
        [x - w, y - h, 2.0 * w, 2.0 * h]
    }

    /// The area at a point.
    pub(super) fn area(self, at: [f32; 2]) -> Area {
        match self {
            Form::Disc(r) => Area::Disc(at, r),
            Form::Rect(_) => Area::Rect(self.bounds(at)),
        }
    }
}

/// A node with its place.
#[derive(Clone, Copy, Debug)]
pub(super) struct Node {
    pub(super) at: [f32; 2],
    pub(super) form: Form,
}

/// An arrow between two nodes and its name.
#[derive(Clone, Debug)]
pub(super) struct Link {
    pub(super) ends: [usize; 2],
    pub(super) words: String,
    pub(super) stroke: Stroke,
    pub(super) tone: Tone,
}

/// The room between two nodes, across and down.
fn gap(links: &[Link], pen: &Sketch<'_>) -> [f32; 2] {
    let space = pen.spacing();
    let widest = links.iter().map(|l| pen.measure(&l.words, Type::Small)[0]);
    let widest = widest.fold(0.0, f32::max);
    [
        space.section.max(widest + 2.0 * space.group),
        space.section * 0.8,
    ]
}

/// How far a column and a row are from the next one, where the host gives the places.
pub(super) fn pitch(forms: &[Form], links: &[Link], pen: &Sketch<'_>) -> [f32; 2] {
    let most = |i: usize| forms.iter().map(|f| 2.0 * f.half()[i]).fold(0.0, f32::max);
    let gap = gap(links, pen);
    [most(0) + gap[0], most(1) + gap[1]]
}

/// The places in columns and rows where some nodes have one: the others stand in a row below them, so
/// that a node that is new in a text does not move all of them. Without any, all are arranged.
pub(super) fn completed(given: impl Iterator<Item = Option<[f32; 2]>>) -> Vec<Option<[f32; 2]>> {
    let mut given: Vec<_> = given.collect();
    let set = given.iter().flatten();
    let low = set.clone().map(|[_, row]| *row).reduce(f32::max);
    let first = set.map(|[column, _]| *column).reduce(f32::min);
    if let (Some(low), Some(mut column)) = (low, first) {
        for place in given.iter_mut().filter(|place| place.is_none()) {
            *place = Some([column, low + 1.0]);
            column += 1.0;
        }
    }
    given
}

/// Where the nodes stand: at the places that the host gives in columns and rows, or in layers from
/// left to right if one has none.
pub(super) fn places(
    given: &[Option<[f32; 2]>],
    forms: &[Form],
    links: &[Link],
    pen: &Sketch<'_>,
) -> Result<Vec<Node>, ModelError> {
    if let Some(given) = given.iter().copied().collect::<Option<Vec<[f32; 2]>>>() {
        let pitch = pitch(forms, links, pen);
        let at = |[column, row]: [f32; 2]| [column * pitch[0], row * pitch[1]];
        let nodes = given.into_iter().zip(forms);
        return Ok(nodes
            .map(|(place, form)| Node {
                at: at(place),
                form: *form,
            })
            .collect());
    }
    let sizes: Vec<_> = forms.iter().map(|f| f.half().map(|v| 2.0 * v)).collect();
    let ends: Vec<_> = links.iter().map(|l| l.ends).collect();
    let done = arrange(
        Arrangement::Layers(Direction::Right),
        &sizes,
        &ends,
        gap(links, pen),
    )?;
    let nodes = done.places().iter().zip(forms);
    Ok(nodes
        .map(|([x, y], form)| {
            let [w, h] = form.half();
            Node {
                at: [x + w, y + h],
                form: *form,
            }
        })
        .collect())
}

/// The direction from one point to another in degrees, as in mathematics.
fn degrees(from: [f32; 2], to: [f32; 2]) -> f32 {
    (from[1] - to[1]).atan2(to[0] - from[0]).to_degrees()
}

/// How far two directions are apart, from 0 to 180.
fn apart(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

/// Whether the straight way between two points keeps clear of a node.
fn passes([a, b]: [[f32; 2]; 2], node: &Node) -> bool {
    let [left, top, w, h] = node.form.bounds(node.at);
    // Most ways are far away from most nodes.
    let beyond = |a: f32, b: f32, low: f32, long: f32| {
        a.max(b) < low - CLEAR || a.min(b) > low + long + CLEAR
    };
    if beyond(a[0], b[0], left, w) || beyond(a[1], b[1], top, h) {
        return true;
    }
    match node.form {
        Form::Disc(r) => from_segment(node.at, a, b) > r + CLEAR,
        Form::Rect(_) => {
            let area = Area::Rect([left, top, w, h]);
            let mut corners = [[0.0, 0.0], [w, 0.0], [0.0, h], [w, h]].into_iter();
            !runs_into(a, b, [left, top, w, h])
                && area.distance(a).min(area.distance(b)) > CLEAR
                && corners.all(|[x, y]| from_segment([left + x, top + y], a, b) > CLEAR)
        }
    }
}

/// The ways of all arrows. `busy` names directions of nodes that something else takes, such as the
/// arrow of a start.
pub(super) struct Ways<'n> {
    nodes: &'n [Node],
    busy: BTreeMap<usize, Vec<f32>>,
}

impl<'n> Ways<'n> {
    pub(super) fn new(nodes: &'n [Node]) -> Ways<'n> {
        Ways {
            nodes,
            busy: BTreeMap::new(),
        }
    }

    /// Takes a direction at a node, so that no loop stands there.
    pub(super) fn take(&mut self, node: usize, degrees: f32) {
        self.busy.entry(node).or_default().push(degrees);
    }

    /// Where a name beside a node keeps clear of its arrows: below it if there is room.
    pub(super) fn side(&self, node: usize) -> (Anchor, f32) {
        let busy = self.busy.get(&node).map_or(&[][..], Vec::as_slice);
        let room = |way: f32| {
            let near = busy.iter().map(|b| apart(*b, way));
            near.fold(180.0, f32::min)
        };
        let sides = [
            (Anchor::Below, 270.0),
            (Anchor::Above, 90.0),
            (Anchor::Right, 0.0),
            (Anchor::Left, 180.0),
        ];
        let found = sides.iter().find(|(_, way)| room(*way) >= 40.0);
        let most = sides.iter().max_by(|a, b| room(a.1).total_cmp(&room(b.1)));
        *found.or(most).unwrap_or(&sides[0])
    }

    fn straight(&self, [from, to]: [usize; 2], bend: f32) -> Vec<[f32; 2]> {
        let (a, b) = (self.nodes[from], self.nodes[to]);
        let way = degrees(a.at, b.at);
        let start = a.form.point(a.at, way + bend);
        let end = b.form.point(b.at, way + 180.0 - bend);
        bow(start, end, bend)
    }

    /// Whether a line keeps clear of the nodes that it does not belong to.
    fn free(&self, line: &[[f32; 2]], ends: [usize; 2]) -> bool {
        self.nodes.iter().enumerate().all(|(at, node)| {
            ends.contains(&at) || line.windows(2).all(|p| passes([p[0], p[1]], node))
        })
    }

    /// The lines of all links, each from outline to outline.
    pub(super) fn lead(&mut self, links: &[Link]) -> Vec<Vec<[f32; 2]>> {
        let pairs: std::collections::BTreeSet<_> = links.iter().map(|l| l.ends).collect();
        let looks = self.nodes.len().saturating_mul(links.len()) <= LOOKS;
        let mut lines = vec![Vec::new(); links.len()];
        for (line, link) in lines.iter_mut().zip(links) {
            let [from, to] = link.ends;
            if from == to {
                continue;
            }
            let own = if pairs.contains(&[to, from]) {
                PAIR
            } else {
                0.0
            };
            let bends = BOWS
                .iter()
                .map(|b| if own > 0.0 { own + b.abs() } else { *b });
            let mut ways = bends.map(|bend| self.straight(link.ends, bend));
            let first = ways.next().unwrap_or_default();
            *line = if !looks || self.free(&first, link.ends) {
                first
            } else {
                ways.find(|way| self.free(way, link.ends)).unwrap_or(first)
            };
            if let [start, second, .., before, end] = line.as_slice() {
                let (out, back) = (degrees(*start, *second), degrees(*end, *before));
                self.take(from, out);
                self.take(to, back);
            } else {
                let way = degrees(self.nodes[from].at, self.nodes[to].at);
                self.take(from, way);
                self.take(to, way + 180.0);
            }
        }
        for (line, link) in lines.iter_mut().zip(links) {
            let [from, to] = link.ends;
            if from == to {
                *line = self.turn(from);
            }
        }
        lines
    }

    /// A loop at a node, where there is the most room.
    fn turn(&mut self, node: usize) -> Vec<[f32; 2]> {
        let busy = self.busy.entry(node).or_default();
        let room = |way: f32| {
            let near = busy.iter().map(|b| apart(*b, way));
            near.fold(180.0, f32::min)
        };
        // The first direction with enough room, or the one with the most.
        let found = LOOPS.iter().copied().find(|way| room(*way) >= 60.0);
        let most = LOOPS
            .iter()
            .copied()
            .max_by(|a, b| room(*a).total_cmp(&room(*b)));
        let way = found.or(most).unwrap_or(90.0);
        busy.push(way);
        let Node { at, form } = self.nodes[node];
        // From left to right, seen from outside.
        let (start, end) = (form.point(at, way + LOOP), form.point(at, way - LOOP));
        let [w, h] = form.half();
        let pull = w.max(h) * 1.2 + 18.0;
        let toward = |[x, y]: [f32; 2], degrees: f32| {
            let (sin, cos) = degrees.to_radians().sin_cos();
            [x + pull * cos, y - pull * sin]
        };
        let (lead, trail) = (toward(start, way + LOOP), toward(end, way - LOOP));
        bezier(start, lead, trail, end)
    }
}

/// Whether two boxes `[left, top, width, height]` lie over each other.
pub(super) fn over(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

/// Draws the arrows and their names. A name stands beside the middle of its line, on the outer side of
/// a bend, and on the other side where something is in its way.
pub(super) fn draw(links: &[Link], lines: &[Vec<[f32; 2]>], nodes: &[Node], pen: &mut Sketch<'_>) {
    for (link, line) in links.iter().zip(lines) {
        pen.line(line.clone(), link.stroke);
    }
    let gap = pen.spacing().control;
    // Each name looks at every line.
    let looks = links.len() <= MOST_NAMES;
    let mut taken: Vec<[f32; 4]> = nodes.iter().map(|n| n.form.bounds(n.at)).collect();
    for (own, (link, line)) in links.iter().zip(lines).enumerate() {
        if link.words.is_empty() || line.is_empty() {
            continue;
        }
        let (at, along) = middle(line);
        let (first, last) = (line[0], line[line.len() - 1]);
        // Which side of the straight way the line bends to; a straight one has its name above it.
        let way = [last[0] - first[0], last[1] - first[1]];
        let side = way[0] * (at[1] - first[1]) - way[1] * (at[0] - first[0]);
        let left = if side.abs() / way[0].hypot(way[1]).max(1.0) > 1.0 {
            side < 0.0
        } else {
            along[0] > 0.01 || (along[0].abs() <= 0.01 && along[1] < 0.0)
        };
        let size = pen.measure(&link.words, Type::Small);
        // Lying on a name or a node is worse than touching a line.
        let trouble = |rect: [f32; 4]| {
            let covers = taken.iter().filter(|other| over(rect, **other)).count();
            let crosses = lines
                .iter()
                .enumerate()
                .filter(|(at, line)| *at != own && crosses_box(line, rect));
            10 * covers + crosses.count()
        };
        let mut best = (usize::MAX, at, Anchor::beside(along, left));
        for share in ALONG.into_iter().take(if looks { ALONG.len() } else { 0 }) {
            for left in [left, !left] {
                let (at, along) = part_way(line, share);
                let anchor = Anchor::beside(along, left);
                if best.0 > 0 {
                    let found = trouble(anchor.rect(at, size, gap));
                    if found < best.0 {
                        best = (found, at, anchor);
                    }
                }
            }
        }
        let (_, at, anchor) = best;
        let rect = pen.text(at, anchor, &link.words, Type::Small, link.tone);
        taken.push(rect);
    }
}

#[cfg(test)]
mod tests;
