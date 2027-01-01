//! Rectangles, diamonds and ellipses, after Chen.

use std::collections::BTreeMap;

use super::ways::{
    BESIDE, Blocks, Bounds, MOST, Room, around, beside, meets, places, turned, turned_area,
};
use super::{Attribute, Cardinality, EntityDiagram, Sketch, Type, loose, short};
use crate::model::graph::{Arrangement, Direction, arrange};

/// The least size of a rectangle, and the room between its name and its edge on both sides.
const ENTITY: [f32; 2] = [88.0, 40.0];
const ENTITY_PAD: [f32; 2] = [32.0, 16.0];
/// The same for an ellipse, whose corners are lost.
const OVAL: [f32; 2] = [56.0, 28.0];
const OVAL_PAD: [f32; 2] = [28.0, 12.0];
/// A diamond is so many times as wide as high.
const FLAT: f32 = 1.75;
/// The least height of a diamond.
const DIAMOND: f32 = 44.0;
/// From a body to its attributes, and between two of them.
const LEAD: f32 = 24.0;
const APART: f32 = 10.0;
/// The least room between two bodies with their attributes.
const GAP: [f32; 2] = [36.0, 28.0];
/// Between two lines that join the same two bodies.
const PARALLEL: f32 = 32.0;
/// Between two lines that leave a side beside each other.
const PORT: f32 = 14.0;
/// How far a line stays away from what it passes.
const CLEAR: f32 = 6.0;
/// The letters for more than one, in the order of the ends of a relation.
const LETTERS: [&str; 6] = ["N", "M", "K", "L", "P", "Q"];

/// What a body stands for: the entity or the relation at a position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Owner {
    Entity(usize),
    Relation(usize),
}

/// An attribute with the line that leads to it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Oval {
    pub(super) attribute: usize,
    pub(super) text: String,
    pub(super) area: Bounds,
    pub(super) stalk: [[f32; 2]; 2],
}

/// A rectangle or a diamond with its attributes.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Body {
    pub(super) owner: Owner,
    pub(super) text: String,
    pub(super) area: Bounds,
    pub(super) ovals: Vec<Oval>,
}

/// The line between an entity and a relation.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Link {
    /// The relation and which of its ends.
    pub(super) end: (usize, usize),
    /// From the entity to the relation.
    pub(super) points: Vec<[f32; 2]>,
    /// Drawn as two lines: every thing takes part.
    pub(super) double: bool,
    pub(super) count: (&'static str, [f32; 2]),
    pub(super) role: Option<(String, [f32; 2])>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Chen {
    pub(super) bodies: Vec<Body>,
    pub(super) links: Vec<Link>,
}

/// A body before it has a place: everything is measured from its middle.
struct Form {
    size: [f32; 2],
    ovals: Vec<([f32; 2], [f32; 2])>,
    /// What the attributes on each side cover, with their lines.
    blocks: Vec<Bounds>,
    cell: [f32; 2],
}

/// Puts the attributes in two rows beside a body. The lines to them never cross each other, because
/// each ends at the near edge of its row.
fn shape(size: [f32; 2], ovals: &[[f32; 2]]) -> Form {
    let mut shape = Form {
        size,
        ovals: Vec::new(),
        blocks: Vec::new(),
        cell: size,
    };
    let (first, second) = ovals.split_at(ovals.len().div_ceil(2));
    for (row, side) in [(first, -1.0_f32), (second, 1.0)] {
        if row.is_empty() {
            continue;
        }
        let long = row.iter().map(|o| o[0] + APART).sum::<f32>() - APART;
        let deep = row.iter().map(|o| o[1]).fold(0.0, f32::max);
        let near = size[1] / 2.0 + LEAD;
        let mut at = -long / 2.0;
        for oval in row {
            let middle = [at + oval[0] / 2.0, side * (near + oval[1] / 2.0)];
            shape.ovals.push((middle, *oval));
            at += oval[0] + APART;
        }
        let (a, b) = (side * size[1] / 2.0, side * (near + deep));
        shape
            .blocks
            .push([-long / 2.0, a.min(b), long / 2.0, a.max(b)]);
        // The same on both sides, so that bodies in a row stand on one line.
        shape.cell[0] = shape.cell[0].max(long);
        shape.cell[1] = shape.cell[1].max(2.0 * (near + deep));
    }
    shape
}

fn moved(area: Bounds, [x, y]: [f32; 2]) -> Bounds {
    [area[0] + x, area[1] + y, area[2] + x, area[3] + y]
}

/// The point at which the line from the middle of a body to `to` leaves it, `off` beside the middle.
fn edge(body: &Body, to: [f32; 2], off: f32) -> [f32; 2] {
    let [l, t, r, b] = body.area;
    let half = [(r - l) / 2.0, (b - t) / 2.0];
    let from = [f32::midpoint(l, r), f32::midpoint(t, b) + off];
    let way = [to[0] - from[0], to[1] - from[1]];
    if way[0].abs() + way[1].abs() < 1e-3 {
        return from;
    }
    let share = match body.owner {
        Owner::Entity(_) => {
            let one = |i: usize, half: f32, off: f32| {
                if way[i].abs() < 1e-3 {
                    f32::INFINITY
                } else {
                    (half * way[i].signum() - off) / way[i]
                }
            };
            one(0, half[0], 0.0).min(one(1, half[1], off))
        }
        // |x| / width + |y| / height = 1, from a point on the upright axis.
        Owner::Relation(_) => {
            let slope = |v: f32| way[0].abs() / half[0] + v * way[1] / half[1];
            let out = |v: f32| (1.0 - v * off / half[1]) / slope(v);
            let ways = [out(1.0), out(-1.0)];
            ways.into_iter()
                .filter(|s| *s > 0.0)
                .fold(f32::INFINITY, f32::min)
        }
    };
    let share = if share.is_finite() {
        share.clamp(0.0, 1.0)
    } else {
        0.0
    };
    [from[0] + way[0] * share, from[1] + way[1] * share]
}

/// Leaves out every point that a straight line can pass by.
fn straight(points: Vec<[f32; 2]>, clear: impl Fn([f32; 2], [f32; 2]) -> bool) -> Vec<[f32; 2]> {
    let mut kept = Vec::with_capacity(points.len());
    let mut at = 0;
    while let Some(&point) = points.get(at) {
        kept.push(point);
        let next = (at + 2..points.len())
            .rev()
            .find(|&to| clear(point, points[to]));
        at = next.unwrap_or(at + 1);
    }
    kept
}

/// What a link says about its number: "1", or a letter of its own for each end with more.
fn letter(diagram: &EntityDiagram, relation: usize, end: usize) -> &'static str {
    let ends = &diagram.relations[relation].ends;
    if !ends[end].count.many() {
        return if ends[end].count == Cardinality::One || ends.len() == 2 {
            "1"
        } else {
            ends[end].count.range()
        };
    }
    let before = ends[..end].iter().filter(|e| e.count.many()).count();
    LETTERS[before % LETTERS.len()]
}

/// One end of a relation: the entity and the body of the relation that its line joins.
struct End {
    relation: usize,
    end: usize,
    entity: usize,
    body: usize,
}

/// How far each line runs beside the middles, where several join the same two bodies.
fn offs(ends: &[End]) -> Vec<f32> {
    let mut same: BTreeMap<[usize; 2], (usize, usize)> = BTreeMap::new();
    for end in ends {
        same.entry([end.entity, end.body]).or_default().1 += 1;
    }
    let offs = ends.iter().map(|end| {
        let (before, count) = same.entry([end.entity, end.body]).or_default();
        *before += 1;
        ((*before - 1) as f32 - (*count - 1) as f32 / 2.0) * PARALLEL
    });
    offs.collect()
}

impl Chen {
    pub(super) fn of(diagram: &EntityDiagram, pen: &Sketch<'_>) -> Chen {
        let down = diagram.direction == Direction::Down;
        let (mut bodies, shapes) = bodies(diagram, down, pen);
        // From the first end over the relation to the others.
        let (mut ends, mut links) = (Vec::new(), Vec::new());
        for (relation, entities) in diagram.ends.iter().enumerate() {
            for (end, &entity) in entities.iter().enumerate() {
                let body = diagram.entities.len() + relation;
                ends.push(End {
                    relation,
                    end,
                    entity,
                    body,
                });
                links.push(if end == 0 {
                    [entity, body]
                } else {
                    [body, entity]
                });
            }
        }
        // Between a rectangle and a diamond the names of the roles need room.
        let roles = diagram.relations.iter().flat_map(|r| &r.ends);
        let roles = roles.filter_map(|end| Some(pen.measure(&short(end.role()?), Type::Small)));
        let wide = roles.map(|size| turned(size, down)[0]).fold(0.0, f32::max);
        let loose = loose(pen);
        let gap = [GAP[0] * loose + wide, GAP[1] * loose].map(|v| v.min(MOST));
        let cells: Vec<_> = shapes.iter().map(|s| s.cell.map(|v| v.min(MOST))).collect();
        let how = Arrangement::Layers(Direction::Right);
        let arranged = arrange(how, &cells, &links, gap).unwrap_or_default();
        let mut blocks = Vec::new();
        for (at, place) in places(&arranged, &cells).iter().enumerate() {
            let middle = [0, 1].map(|i| place[i] + cells[at][i] / 2.0);
            let shape = &shapes[at];
            let body = &mut bodies[at];
            body.area = around(middle, shape.size);
            let half = shape.size.map(|v| v / 2.0);
            for (oval, &([x, y], size)) in body.ovals.iter_mut().zip(&shape.ovals) {
                oval.area = moved(around([x, y], size), middle);
                let side = y.signum();
                let root = match body.owner {
                    Owner::Entity(_) => (x * 0.4).clamp(8.0 - half[0], half[0] - 8.0),
                    Owner::Relation(_) => 0.0,
                };
                oval.stalk = [
                    [root, side * half[1]],
                    [x, side * (y.abs() - size[1] / 2.0)],
                ]
                .map(|p| [p[0] + middle[0], p[1] + middle[1]]);
            }
            blocks.push((at, body.area));
            blocks.extend(shape.blocks.iter().map(|b| (at, moved(*b, middle))));
        }
        let mut chen = Chen {
            bodies,
            links: Vec::new(),
        };
        chen.join(diagram, &ends, arranged.ways(), &cells, &blocks);
        chen.turn(down);
        chen.write(diagram, pen);
        chen
    }

    /// Draws the lines: straight from middle to middle where nothing stands in the way, and else around it.
    fn join(
        &mut self,
        diagram: &EntityDiagram,
        ends: &[End],
        ways: &[Vec<[f32; 2]>],
        cells: &[[f32; 2]],
        blocks: &[(usize, Bounds)],
    ) {
        let offs = offs(ends);
        let middle = |at: usize| {
            let [l, t, r, b] = self.bodies[at].area;
            [f32::midpoint(l, r), f32::midpoint(t, b)]
        };
        let near = Blocks::new(blocks.iter().map(|(_, area)| *area), CLEAR);
        let clear = |pair: [usize; 2], a: [f32; 2], b: [f32; 2]| {
            near.on_way(a, b).all(|at| {
                let (of, area) = blocks[at];
                let own = pair.contains(&of);
                let [l, t, r, b2] = area;
                let grown = [l - CLEAR, t - CLEAR, r + CLEAR, b2 + CLEAR];
                (own && area == self.bodies[of].area)
                    || !meets(a, b, if own { area } else { grown })
            })
        };
        // The way of each line without its ends, the straight ones first of all.
        let middles = |at: usize| {
            let end = &ends[at];
            [end.entity, end.body].map(|n| [middle(n)[0], middle(n)[1] + offs[at]])
        };
        let direct = |at: usize| {
            let [a, b] = middles(at);
            clear([ends[at].entity, ends[at].body], a, b)
        };
        let direct: Vec<bool> = (0..ends.len()).map(direct).collect();
        let bent = |at: usize| {
            let mut way = ways.get(at).cloned().unwrap_or_default();
            if ends[at].end != 0 {
                way.reverse();
            }
            way
        };
        let ports = self.ports(ends, &direct, |at| {
            bent(at).first().copied().unwrap_or(middles(at)[1])
        });
        let mut links = Vec::with_capacity(ends.len());
        for (at, end) in ends.iter().enumerate() {
            let pair = [end.entity, end.body];
            let [_, goal] = middles(at);
            let entity = &self.bodies[end.entity];
            let body = &self.bodies[end.body];
            let points = match ports[at] {
                None => vec![
                    edge(entity, goal, offs[at]),
                    edge(body, middles(at)[0], offs[at]),
                ],
                Some(port) => {
                    let mut points = vec![port];
                    let way = bent(at);
                    // Lines that belong together take the same way.
                    let mut near = ends
                        .iter()
                        .enumerate()
                        .filter(|(_, e)| [e.entity, e.body] == pair);
                    let free = near
                        .all(|(n, _)| ports[n].is_none_or(|port| clear(pair, port, middles(n)[1])));
                    if !free {
                        // Out of the cell first, so that the line passes beside the own attributes.
                        let gate = |n: usize, y: f32, to: [f32; 2]| {
                            let half = cells[n][0] / 2.0 + GAP[0] / 4.0;
                            [middle(n)[0] + half * (to[0] - middle(n)[0]).signum(), y]
                        };
                        let first = way.first().copied().unwrap_or(goal);
                        let last = way.last().copied().unwrap_or(port);
                        points.push(gate(end.entity, port[1], first));
                        points.extend(way);
                        points.push(gate(end.body, goal[1], last));
                    }
                    points.push(goal);
                    let mut points = if free || offs[at] != 0.0 {
                        points
                    } else {
                        straight(points, |a, b| clear(pair, a, b))
                    };
                    let last = points.len() - 1;
                    points[last] = edge(body, points[last - 1], offs[at]);
                    points
                }
            };
            links.push(Link {
                end: (end.relation, end.end),
                points,
                double: diagram.relations[end.relation].total(end.end),
                count: (letter(diagram, end.relation, end.end), [0.0; 2]),
                role: None,
            });
        }
        self.links = links;
    }

    /// Where the lines leave the side of an entity, in the order in which they go on. None at a side whose
    /// lines all lead straight from its middle.
    fn ports(
        &self,
        ends: &[End],
        direct: &[bool],
        next: impl Fn(usize) -> [f32; 2],
    ) -> Vec<Option<[f32; 2]>> {
        let mut sides: BTreeMap<(usize, bool), Vec<(f32, usize)>> = BTreeMap::new();
        for (at, end) in ends.iter().enumerate() {
            let [x, y] = next(at);
            let [l, _, r, _] = self.bodies[end.entity].area;
            let side = sides.entry((end.entity, x > f32::midpoint(l, r)));
            side.or_default().push((y, at));
        }
        let mut ports = vec![None; ends.len()];
        for ((entity, right), mut side) in sides {
            if side.iter().all(|(_, at)| direct[*at]) {
                continue;
            }
            side.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let [l, t, r, b] = self.bodies[entity].area;
            let step = ((b - t - 12.0) / (side.len().max(2) - 1) as f32).min(PORT);
            for (i, (_, at)) in side.iter().enumerate() {
                let y = f32::midpoint(t, b) + (i as f32 - (side.len() - 1) as f32 / 2.0) * step;
                ports[*at] = Some([if right { r } else { l }, y]);
            }
        }
        ports
    }

    fn turn(&mut self, down: bool) {
        for body in &mut self.bodies {
            body.area = turned_area(body.area, down);
            for oval in &mut body.ovals {
                oval.area = turned_area(oval.area, down);
                oval.stalk = oval.stalk.map(|p| turned(p, down));
            }
        }
        for link in &mut self.links {
            for point in &mut link.points {
                *point = turned(*point, down);
            }
        }
    }

    /// Finds room for the numbers and roles.
    fn write(&mut self, diagram: &EntityDiagram, pen: &Sketch<'_>) {
        let boxes: Vec<Bounds> = self
            .bodies
            .iter()
            .flat_map(|body| body.ovals.iter().map(|o| o.area).chain([body.area]))
            .collect();
        let lines = self.links.iter().flat_map(|link| link.points.windows(2));
        let mut lines: Vec<_> = lines.map(|w| [w[0], w[1]]).collect();
        lines.extend(
            self.bodies
                .iter()
                .flat_map(|b| b.ovals.iter().map(|o| o.stalk)),
        );
        let mut room = Room::new(boxes, lines, Vec::new());
        for link in &mut self.links {
            let (a, b) = (link.points[0], link.points[1]);
            let size = pen.measure(link.count.0, Type::Small);
            let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(1.0);
            // Near the entity, whose number it is, and half its own size away from it.
            let shares =
                [1.0, 1.6, 2.4, 3.4, 4.6].map(|n| (n * (size[0] / 2.0 + 6.0) / long).min(0.9));
            let middles = shares.iter().flat_map(|share| {
                let near = [BESIDE, BESIDE / 2.0];
                near.map(|off| beside(a, b, size, off, &[*share])).concat()
            });
            link.count.1 = room.take(size, &middles.collect::<Vec<_>>());
        }
        for link in &mut self.links {
            let (relation, end) = link.end;
            let Some(role) = diagram.relations[relation].ends[end].role() else {
                continue;
            };
            let role = short(role);
            let size = pen.measure(&role, Type::Small);
            let mut middles = Vec::new();
            for pair in link.points.windows(2) {
                middles.extend(beside(
                    pair[0],
                    pair[1],
                    size,
                    BESIDE,
                    &[0.5, 0.35, 0.65, 0.8],
                ));
            }
            let middle = room.take(size, &middles);
            link.role = Some((role, middle));
        }
    }
}

/// All bodies without places: the entities, then the relations.
fn bodies(diagram: &EntityDiagram, down: bool, pen: &Sketch<'_>) -> (Vec<Body>, Vec<Form>) {
    let grown = |size: [f32; 2], pad: [f32; 2], least: [f32; 2]| {
        [0, 1].map(|i: usize| (size[i] + pad[i]).max(least[i]))
    };
    let mut lines = vec![0_usize; diagram.entities.len()];
    for &entity in diagram.ends.iter().flatten() {
        lines[entity] += 1;
    }
    let body = |owner, name: &str, attributes: &[Attribute]| {
        let text = short(name);
        let size = match owner {
            Owner::Entity(at) => {
                // Room for half of its lines on each side.
                let high = lines[at].div_ceil(2) as f32 * PORT + 12.0;
                let least = [ENTITY[0], ENTITY[1].max(high)];
                grown(pen.measure(&text, Type::Strong), ENTITY_PAD, least)
            }
            Owner::Relation(_) => {
                let [w, h] = pen.measure(&text, Type::Label);
                // The corners of the text touch the edge at w / width + h / height = 1.
                let high = (w / FLAT + h + 12.0).max(DIAMOND);
                [high * FLAT, high]
            }
        };
        let texts: Vec<_> = attributes.iter().map(|a| short(&a.name)).collect();
        let sizes: Vec<_> = texts
            .iter()
            .map(|t| turned(grown(pen.measure(t, Type::Label), OVAL_PAD, OVAL), down))
            .collect();
        let ovals = texts.into_iter().enumerate().map(|(attribute, text)| Oval {
            attribute,
            text,
            area: [0.0; 4],
            stalk: [[0.0; 2]; 2],
        });
        let body = Body {
            owner,
            text,
            area: [0.0; 4],
            ovals: ovals.collect(),
        };
        (body, shape(turned(size, down), &sizes))
    };
    let mut all = Vec::new();
    for (at, entity) in diagram.entities.iter().enumerate() {
        all.push(body(Owner::Entity(at), &entity.name, &entity.attributes));
    }
    for (at, relation) in diagram.relations.iter().enumerate() {
        all.push(body(
            Owner::Relation(at),
            &relation.name,
            &relation.attributes,
        ));
    }
    all.into_iter().unzip()
}
