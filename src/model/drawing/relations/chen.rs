//! Rectangles, diamonds and ellipses, after Chen.

use std::collections::BTreeMap;

use super::ways::{BESIDE, Bounds, Room, around, beside, meets, turned, turned_area};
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
const PARALLEL: f32 = 20.0;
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
struct Shape {
    size: [f32; 2],
    ovals: Vec<([f32; 2], [f32; 2])>,
    /// What the attributes on each side cover, with their lines.
    blocks: Vec<Bounds>,
    cell: [f32; 2],
}

/// Puts the attributes in two rows beside a body. The lines to them never cross each other, because
/// each ends at the near edge of its row.
fn shape(size: [f32; 2], ovals: &[[f32; 2]]) -> Shape {
    let mut shape = Shape {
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

impl Chen {
    pub(super) fn of(diagram: &EntityDiagram, pen: &Sketch<'_>) -> Chen {
        let down = diagram.direction == Direction::Down;
        let (mut bodies, shapes) = bodies(diagram, down, pen);
        // From the first end over the relation to the others.
        let (mut ends, mut links) = (Vec::new(), Vec::new());
        for (relation, entities) in diagram.ends.iter().enumerate() {
            for (end, &entity) in entities.iter().enumerate() {
                let body = diagram.entities.len() + relation;
                ends.push((relation, end, entity, body));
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
        let gap = [GAP[0] * loose + wide, GAP[1] * loose];
        let cells: Vec<_> = shapes
            .iter()
            .map(|s| s.cell.map(|v| v.min(9_999.0)))
            .collect();
        let how = Arrangement::Layers(Direction::Right);
        let arranged = arrange(how, &cells, &links, gap).unwrap_or_default();
        let mut blocks = Vec::new();
        for (at, place) in arranged.places().iter().enumerate() {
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
        ends: &[(usize, usize, usize, usize)],
        ways: &[Vec<[f32; 2]>],
        cells: &[[f32; 2]],
        blocks: &[(usize, Bounds)],
    ) {
        let mut same: BTreeMap<[usize; 2], (usize, usize)> = BTreeMap::new();
        for &(_, _, entity, body) in ends {
            same.entry([entity, body]).or_default().1 += 1;
        }
        for (at, &(relation, end, entity, body)) in ends.iter().enumerate() {
            let (before, count) = same.get(&[entity, body]).copied().unwrap_or((0, 1));
            same.insert([entity, body], (before + 1, count));
            let off = (before as f32 - (count - 1) as f32 / 2.0) * PARALLEL;
            let pair = [entity, body];
            let middle = |at: usize| {
                let [l, t, r, b] = self.bodies[at].area;
                [f32::midpoint(l, r), f32::midpoint(t, b)]
            };
            let middles = pair.map(|n| [middle(n)[0], middle(n)[1] + off]);
            let grown = |area: Bounds| {
                let [l, t, r, b] = area;
                [l - CLEAR, t - CLEAR, r + CLEAR, b + CLEAR]
            };
            let clear = |a: [f32; 2], b: [f32; 2]| {
                blocks.iter().all(|&(of, area)| {
                    let own = pair.contains(&of);
                    let body = own && area == self.bodies[of].area;
                    body || !meets(a, b, if own { area } else { grown(area) })
                })
            };
            let mut points = middles.to_vec();
            if !clear(middles[0], middles[1]) {
                let way = ways.get(at).map_or(&[][..], Vec::as_slice);
                let mut way = way.to_vec();
                if end != 0 {
                    way.reverse();
                }
                // Out of the cell first, so that the line passes beside the own attributes.
                let gate = |n: usize, to: [f32; 2]| {
                    let half = (cells[n][0] / 2.0 + GAP[0] / 4.0) * (to[0] - middle(n)[0]).signum();
                    [middle(n)[0] + half, middle(n)[1] + off]
                };
                let first = way.first().copied().unwrap_or(middles[1]);
                let last = way.last().copied().unwrap_or(middles[0]);
                points = vec![middles[0], gate(entity, first)];
                points.extend(way);
                points.extend([gate(body, last), middles[1]]);
                points = straight(points, clear);
            }
            let last = points.len() - 1;
            let ends = [
                edge(&self.bodies[entity], points[1], off),
                edge(&self.bodies[body], points[last - 1], off),
            ];
            points[0] = ends[0];
            points[last] = ends[1];
            self.links.push(Link {
                end: (relation, end),
                points,
                double: diagram.relations[relation].total(end),
                count: (letter(diagram, relation, end), [0.0; 2]),
                role: None,
            });
        }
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
        let mut room = Room {
            boxes: &boxes,
            lines,
            texts: Vec::new(),
        };
        for link in &mut self.links {
            let (a, b) = (link.points[0], link.points[1]);
            let size = pen.measure(link.count.0, Type::Small);
            let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(1.0);
            // Near the entity, whose number it is, and half its own size away from it.
            let shares = [1.0, 1.6, 2.4].map(|n| (n * (size[0] / 2.0 + 6.0) / long).min(0.9));
            link.count.1 = room.take(size, &beside(a, b, size, BESIDE, &shares));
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
fn bodies(diagram: &EntityDiagram, down: bool, pen: &Sketch<'_>) -> (Vec<Body>, Vec<Shape>) {
    let grown = |size: [f32; 2], pad: [f32; 2], least: [f32; 2]| {
        [0, 1].map(|i: usize| (size[i] + pad[i]).max(least[i]))
    };
    let body = |owner, name: &str, attributes: &[Attribute]| {
        let text = short(name);
        let size = match owner {
            Owner::Entity(_) => grown(pen.measure(&text, Type::Strong), ENTITY_PAD, ENTITY),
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
