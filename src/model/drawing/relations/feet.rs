//! Tables and lines with crow's feet.

use std::collections::{BTreeMap, BTreeSet};

use super::ways::{BESIDE, Bounds, MOST, Room, around, beside, places, turned, turned_area};
use super::{Attribute, Cardinality, EntityDiagram, Sketch, Type, loose, short};
use crate::model::graph::{Arranged, Arrangement, Direction, arrange};

/// The least width of a table, the height of its title and of a row, and the room beside its text.
const TABLE: f32 = 112.0;
const TITLE: f32 = 32.0;
pub(super) const ROW: f32 = 24.0;
pub(super) const PAD: f32 = 12.0;
/// Below the last row.
const END: f32 = 4.0;
/// Between the marks, the name and the type of a row.
const COLUMN: f32 = 8.0;
/// How far a foot reaches from its table, with a little of its line.
pub(super) const FOOT: f32 = 24.0;
/// Half the width of a foot.
pub(super) const HALF: f32 = 6.0;
/// Between two lines that run beside each other, and between two feet at a side.
const LANE: f32 = 10.0;
const PORT: f32 = 22.0;
/// The least room between two tables.
const GAP: [f32; 2] = [32.0, 32.0];
/// How far the line of a table to itself reaches from it, and between its two ends.
const LOOP: f32 = 36.0;
const LOOP_WIDE: f32 = 48.0;

/// One row of a table.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Row {
    pub(super) mark: &'static str,
    pub(super) name: String,
    pub(super) kind: String,
}

/// What a table stands for: an entity, or a relation that a line alone cannot show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Of {
    Entity(usize),
    Relation(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Table {
    pub(super) of: Of,
    pub(super) title: String,
    pub(super) rows: Vec<Row>,
    pub(super) area: Bounds,
    /// The height of the title, and where the names begin.
    pub(super) title_high: f32,
    pub(super) names: f32,
}

/// A line between two tables. At each end the way out of the table and how many there are.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Wire {
    pub(super) relation: usize,
    pub(super) points: Vec<[f32; 2]>,
    pub(super) counts: [Cardinality; 2],
    pub(super) texts: Vec<(String, [f32; 2])>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Feet {
    pub(super) tables: Vec<Table>,
    pub(super) wires: Vec<Wire>,
}

/// A line before it has a way.
struct Edge {
    relation: usize,
    tables: [usize; 2],
    counts: [Cardinality; 2],
    /// In the middle, and at the two ends.
    name: Option<String>,
    roles: [Option<String>; 2],
}

/// A stretch between two layers, from `[along, across]` to the next one.
struct Stretch {
    wire: usize,
    /// Its first point in the wire.
    first: usize,
    ends: [[f32; 2]; 2],
}

/// The marks of a row: a part of the key, and the key of another table.
fn mark(attribute: &Attribute) -> &'static str {
    match (attribute.key, attribute.foreign) {
        (true, true) => "PK FK",
        (true, false) => "PK",
        (false, true) => "FK",
        (false, false) => "",
    }
}

/// The table and the size that it needs.
fn table(of: Of, name: &str, attributes: &[Attribute], pen: &Sketch<'_>) -> (Table, [f32; 2]) {
    let title = short(name);
    let mut wide = [pen.measure(&title, Type::Strong)[0], 0.0];
    let rows: Vec<Row> = attributes
        .iter()
        .map(|a| Row {
            mark: mark(a),
            name: format!(
                "{}{}{}",
                if a.derived { "/" } else { "" },
                short(&a.name),
                if a.many { " [*]" } else { "" }
            ),
            kind: short(a.kind().unwrap_or_default()),
        })
        .collect();
    let widest = |text: fn(&Row) -> &str, face: Type| {
        let texts = rows.iter().map(text).filter(|t| !t.is_empty());
        let texts = texts.map(|t| pen.measure(t, face)[0]).fold(0.0, f32::max);
        if texts > 0.0 { texts + COLUMN } else { 0.0 }
    };
    let marks = widest(|row| row.mark, Type::Small);
    wide[1] = marks + widest(|row| &row.name, Type::Label) - COLUMN;
    let kinds = widest(|row| &row.kind, Type::Small);
    if kinds > 0.0 {
        wide[1] += kinds + COLUMN;
    }
    let width = (wide[0].max(wide[1]) + 2.0 * PAD).max(TABLE);
    let mut size = [width.min(4_000.0).ceil(), TITLE];
    let mut title_high = TITLE;
    if rows.is_empty() {
        title_high += 8.0;
        size[1] = title_high;
    } else {
        size[1] += rows.len() as f32 * ROW + END;
    }
    let table = Table {
        of,
        title,
        rows,
        area: [0.0; 4],
        title_high,
        names: PAD + marks,
    };
    (table, size)
}

/// Whether a relation is a table of its own.
fn stands_alone(diagram: &EntityDiagram, relation: usize) -> bool {
    let relation = &diagram.relations[relation];
    relation.ends.len() > 2 || !relation.attributes.is_empty()
}

fn edges(
    diagram: &EntityDiagram,
    tables: &mut Vec<(Table, [f32; 2])>,
    pen: &Sketch<'_>,
) -> Vec<Edge> {
    let mut edges = Vec::new();
    for (at, relation) in diagram.relations.iter().enumerate() {
        let entities = &diagram.ends[at];
        let role = |end: usize| relation.ends[end].role().map(short);
        if !stands_alone(diagram, at) {
            edges.push(Edge {
                relation: at,
                tables: [entities[0], entities[1]],
                counts: [0, 1].map(|end| relation.ends[end].count),
                name: Some(short(&relation.name)).filter(|name| !name.is_empty()),
                roles: [role(0), role(1)],
            });
            continue;
        }
        // Each row of the table names one thing at every end. How many rows a thing has follows from the
        // other end where there are two, and is open for more.
        let own = tables.len();
        tables.push(table(
            Of::Relation(at),
            &relation.name,
            &relation.attributes,
            pen,
        ));
        for (end, &entity) in entities.iter().enumerate() {
            let rows = match relation.ends.len() {
                2 => relation.ends[1 - end].count,
                _ => Cardinality::ZeroOrMore,
            };
            let (mut tables, mut counts) = ([entity, own], [Cardinality::One, rows]);
            let mut roles = [role(end), None];
            if end > 0 {
                tables.reverse();
                counts.reverse();
                roles.reverse();
            }
            edges.push(Edge {
                relation: at,
                tables,
                counts,
                name: None,
                roles,
            });
        }
    }
    edges
}

/// Which tables hang together, as the least position in each part.
fn parts(count: usize, edges: &[Edge]) -> Vec<usize> {
    let mut of: Vec<usize> = (0..count).collect();
    fn root(of: &mut [usize], mut at: usize) -> usize {
        while of[at] != at {
            of[at] = of[of[at]];
            at = of[at];
        }
        at
    }
    for edge in edges {
        let [a, b] = edge.tables.map(|t| root(&mut of, t));
        of[a.max(b)] = a.min(b);
    }
    (0..count).map(|at| root(&mut of, at)).collect()
}

/// Everything while it is laid out from left to right; a drawing that goes down is turned at the end.
struct Plan<'a> {
    edges: &'a [Edge],
    /// The tables without the room for lines to themselves.
    sizes: Vec<[f32; 2]>,
    /// That room above each.
    above: Vec<f32>,
    /// How many lines each table has to itself.
    loops: Vec<usize>,
    /// The edges between two tables.
    links: Vec<usize>,
    areas: Vec<Bounds>,
    /// From where to where the layer of each table reaches.
    layers: Vec<[f32; 2]>,
}

impl Plan<'_> {
    fn arrange(&mut self, gap: [f32; 2]) -> Arranged {
        let cells = self.sizes.iter().zip(&self.above);
        let cells: Vec<_> = cells
            .map(|(size, above)| [size[0].min(MOST), (size[1] + above).min(MOST)])
            .collect();
        let links: Vec<_> = self.links.iter().map(|&l| self.edges[l].tables).collect();
        let how = Arrangement::Layers(Direction::Right);
        let arranged = arrange(how, &cells, &links, gap.map(|v| v.min(MOST))).unwrap_or_default();
        self.areas = places(&arranged, &cells)
            .iter()
            .enumerate()
            .map(|(at, [x, y])| {
                let [w, h] = self.sizes[at];
                let y = y + self.above[at];
                [*x, y, x + w, y + h]
            })
            .collect();
        // Tables of one layer have the same middle, and the widest one says how far it reaches.
        let parts = parts(self.areas.len(), self.edges);
        let key = |at: usize| {
            let [l, _, r, _] = self.areas[at];
            (parts[at], ((l + r) * 2.0).round() as i64)
        };
        let mut layers: BTreeMap<(usize, i64), [f32; 2]> = BTreeMap::new();
        for (at, area) in self.areas.iter().enumerate() {
            let layer = layers.entry(key(at)).or_insert([area[0], area[2]]);
            *layer = [layer[0].min(area[0]), layer[1].max(area[2])];
        }
        self.layers = (0..self.areas.len()).map(|at| layers[&key(at)]).collect();
        arranged
    }

    /// The points of each link between its ports, which stand at their edges but not yet at their height.
    fn ways(&self, arranged: &Arranged) -> Vec<Vec<[f32; 2]>> {
        let ways = self.links.iter().enumerate().map(|(at, &link)| {
            let [a, b] = self.edges[link].tables;
            let middle = |t: usize| {
                let [_, t, _, b] = self.areas[t];
                f32::midpoint(t, b)
            };
            let right = self.areas[a][0] < self.areas[b][0];
            let port =
                |t: usize, right: bool| [self.areas[t][if right { 2 } else { 0 }], middle(t)];
            let mut way = vec![port(a, right)];
            way.extend(arranged.ways().get(at).into_iter().flatten());
            way.push(port(b, !right));
            way
        });
        ways.collect()
    }

    /// The links at each side of each table, in the order in which they go on.
    fn sides(&self, ways: &[Vec<[f32; 2]>]) -> BTreeMap<(usize, bool), Vec<(usize, usize)>> {
        let mut sides: BTreeMap<_, Vec<(f32, usize, usize)>> = BTreeMap::new();
        for (at, way) in ways.iter().enumerate() {
            let tables = self.edges[self.links[at]].tables;
            let next = [way[1][1], way[way.len() - 2][1]];
            for end in 0..2 {
                let right = (self.areas[tables[0]][0] < self.areas[tables[1]][0]) == (end == 0);
                let side = sides.entry((tables[end], right)).or_default();
                side.push((next[end], at, end));
            }
        }
        let sorted = sides.into_iter().map(|(key, mut side)| {
            side.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            (
                key,
                side.into_iter().map(|(_, at, end)| (at, end)).collect(),
            )
        });
        sorted.collect()
    }

    /// Spreads the ports over the sides, and moves each as near to where its line goes on as the others
    /// allow, so that as many lines as possible stay straight.
    fn ports(&self, ways: &mut [Vec<[f32; 2]>]) {
        let sides = self.sides(ways);
        let last = |way: &[[f32; 2]], end: usize| end * (way.len() - 1);
        for (&(table, _), side) in &sides {
            let [_, top, _, bottom] = self.areas[table];
            for (i, &(at, end)) in side.iter().enumerate() {
                let y = top + (bottom - top) * (i + 1) as f32 / (side.len() + 1) as f32;
                let port = last(&ways[at], end);
                ways[at][port][1] = y;
            }
        }
        for (&(table, _), side) in sides.iter().chain(&sides) {
            let [_, top, _, bottom] = self.areas[table];
            let edge = (PORT / 2.0).min((bottom - top) / 2.0);
            let (top, bottom) = (top + edge, bottom - edge);
            let wanted = side.iter().map(|&(at, end)| {
                let port = last(&ways[at], end);
                let next = ways[at][if end == 0 { 1 } else { port - 1 }][1];
                if (top..=bottom).contains(&next) {
                    next
                } else {
                    ways[at][port][1]
                }
            });
            let mut heights: Vec<f32> = wanted.collect();
            let step = PORT.min((bottom - top) / (side.len() - 1).max(1) as f32);
            for i in 1..heights.len() {
                heights[i] = heights[i].max(heights[i - 1] + step);
            }
            let mut most = bottom;
            for height in heights.iter_mut().rev() {
                *height = height.min(most);
                most = *height - step;
            }
            for (&(at, end), height) in side.iter().zip(heights) {
                let port = last(&ways[at], end);
                ways[at][port][1] = height;
            }
        }
        // A line that has both its sides for itself is straight wherever the tables allow it.
        let mut alone = vec![0; ways.len()];
        for side in sides.values() {
            if let [(at, _)] = side[..] {
                alone[at] += 1;
            }
        }
        for (at, way) in ways.iter_mut().enumerate() {
            if alone[at] < 2 || way.len() > 2 {
                continue;
            }
            let [a, b] = self.edges[self.links[at]].tables.map(|t| self.areas[t]);
            let top = a[1].max(b[1]) + HALF + 2.0;
            let bottom = a[3].min(b[3]) - HALF - 2.0;
            if top <= bottom {
                let y = f32::midpoint(way[0][1], way[1][1]).clamp(top, bottom);
                way[0][1] = y;
                way[1][1] = y;
            }
        }
    }

    /// The parts of the ways that change their height between two layers, by the room that they do it in.
    fn stretches(&self, ways: &[Vec<[f32; 2]>]) -> BTreeMap<[i64; 2], Vec<Stretch>> {
        let mut rooms: BTreeMap<[i64; 2], Vec<Stretch>> = BTreeMap::new();
        for (wire, way) in ways.iter().enumerate() {
            let tables = self.edges[self.links[wire]].tables;
            let last = way.len() - 1;
            for (first, pair) in way.windows(2).enumerate() {
                // The points between the ends come in twos, for the two edges of a layer.
                if first % 2 == 1 || (pair[0][1] - pair[1][1]).abs() < 0.5 {
                    continue;
                }
                let right = pair[0][0] < pair[1][0];
                let border = |end: usize, right: bool| self.layers[tables[end]][usize::from(right)];
                let from = if first == 0 {
                    border(0, right)
                } else {
                    pair[0][0]
                };
                let to = if first + 1 == last {
                    border(1, !right)
                } else {
                    pair[1][0]
                };
                let mut ends = [[from, pair[0][1]], [to, pair[1][1]]];
                if !right {
                    ends.reverse();
                }
                let key = ends.map(|end| end[0].round() as i64);
                rooms
                    .entry(key)
                    .or_default()
                    .push(Stretch { wire, first, ends });
            }
        }
        rooms
    }
}

/// Orders the stretches of one room from left to right, so that they cross as little as possible and no
/// two lie on each other.
fn lanes(mut room: Vec<Stretch>) -> Vec<Stretch> {
    let height = |s: &Stretch| s.ends[1][1] - s.ends[0][1];
    // Those that go down, the lowest first, then those that go up, the highest first.
    room.sort_by(|a, b| {
        let up = [height(a) < 0.0, height(b) < 0.0];
        let from = [a.ends[0][1], b.ends[0][1]];
        up[0].cmp(&up[1]).then(if up[0] {
            from[0].total_cmp(&from[1])
        } else {
            from[1].total_cmp(&from[0])
        })
    });
    // Where one arrives at the height at which another one starts, the other one has to turn first.
    let blocks = |o: &Stretch, s: &Stretch| (o.ends[0][1] - s.ends[1][1]).abs() < LANE / 2.0;
    // For how many others each one waits.
    let waits = room.iter().enumerate().map(|(own, s)| {
        let others = room.iter().enumerate();
        others.filter(|(at, o)| *at != own && blocks(o, s)).count()
    });
    let mut waits: Vec<usize> = waits.collect();
    let mut rest: Vec<Option<Stretch>> = room.into_iter().map(Some).collect();
    let mut out = Vec::with_capacity(rest.len());
    while out.len() < rest.len() {
        let mut free = rest.iter().zip(&waits);
        let free = free.position(|(s, waits)| s.is_some() && *waits == 0);
        // Two that wait for each other cross in any order.
        let next = free.or_else(|| rest.iter().position(Option::is_some));
        let Some(stretch) = next.and_then(|at| rest[at].take()) else {
            break;
        };
        for (s, waits) in rest.iter().zip(&mut waits) {
            if s.as_ref().is_some_and(|s| blocks(&stretch, s)) {
                *waits -= 1;
            }
        }
        out.push(stretch);
    }
    out
}

/// The room beside a stretch that its feet need.
fn wide(lanes: usize) -> f32 {
    2.0 * FOOT + LANE * (lanes.saturating_sub(1)) as f32
}

impl Feet {
    pub(super) fn of(diagram: &EntityDiagram, pen: &Sketch<'_>) -> Feet {
        let down = diagram.direction == Direction::Down;
        let mut tables: Vec<_> = Vec::new();
        for (at, entity) in diagram.entities.iter().enumerate() {
            tables.push(table(Of::Entity(at), &entity.name, &entity.attributes, pen));
        }
        let edges = edges(diagram, &mut tables, pen);
        let size = |text: &Option<String>| match text {
            Some(text) => turned(pen.measure(text, Type::Small), down),
            None => [0.0; 2],
        };
        let names: Vec<[f32; 2]> = edges.iter().map(|e| size(&e.name)).collect();
        let roles: Vec<[[f32; 2]; 2]> = edges
            .iter()
            .map(|e| [size(&e.roles[0]), size(&e.roles[1])])
            .collect();
        let (mut tables, sizes): (Vec<_>, Vec<_>) = tables.into_iter().unzip();
        let mut plan = Plan {
            edges: &edges,
            above: vec![0.0; tables.len()],
            loops: vec![0; tables.len()],
            links: Vec::new(),
            sizes: sizes.into_iter().map(|s| turned(s, down)).collect(),
            areas: Vec::new(),
            layers: Vec::new(),
        };
        for (at, edge) in edges.iter().enumerate() {
            let [a, b] = edge.tables;
            if a == b {
                plan.loops[a] += 1;
                plan.above[a] = plan.above[a].max(LOOP + names[at][1] + 8.0);
            } else {
                plan.links.push(at);
            }
        }
        for (at, size) in plan.sizes.iter_mut().enumerate() {
            // Beside the line of a table to itself stand what its ends are.
            let own = edges
                .iter()
                .zip(&roles)
                .filter(|(e, _)| e.tables == [at; 2]);
            let wide = own.flat_map(|(_, roles)| roles).map(|r| r[0] + BESIDE);
            let wide = wide.fold(0.0, f32::max);
            size[0] = size[0].max(plan.loops[at] as f32 * (LOOP_WIDE + PORT + 2.0 * wide));
        }
        let texts = names.iter().chain(roles.iter().flatten());
        let widest = texts.map(|size| size[0]).fold(0.0, f32::max).min(240.0);
        let mut gap = [wide(2).max(widest + wide(1) + BESIDE), GAP[1] * loose(pen)];
        let ways = plan.arrange(gap);
        // Now it is known how many lines each side and each room takes.
        let mut ways = plan.ways(&ways);
        for (&(table, _), side) in &plan.sides(&ways) {
            let high = &mut plan.sizes[table][1];
            *high = high.max(side.len() as f32 * PORT + 8.0);
        }
        plan.ports(&mut ways);
        let most = plan.stretches(&ways).values().map(Vec::len).max();
        // Very many lines lie closer together.
        gap[0] = gap[0].max(wide(most.unwrap_or(0))).min(MOST);
        let arranged = plan.arrange(gap);
        let mut ways = plan.ways(&arranged);
        plan.ports(&mut ways);
        let ways = bent(&plan, ways, gap[0]);
        for (table, area) in tables.iter_mut().zip(&plan.areas) {
            table.area = turned_area(*area, down);
        }
        let mut wires: Vec<Option<Vec<[f32; 2]>>> = vec![None; edges.len()];
        for (&at, way) in plan.links.iter().zip(ways) {
            wires[at] = Some(way);
        }
        let mut used: BTreeSet<(usize, usize)> = BTreeSet::new();
        for (at, edge) in edges.iter().enumerate() {
            let table = edge.tables[0];
            if edge.tables[1] != table {
                continue;
            }
            let count = plan.loops[table];
            let before = (0..count).find(|n| used.insert((table, *n))).unwrap_or(0);
            let [left, top, right, _] = plan.areas[table];
            let middle = left + (right - left) * (before as f32 + 0.5) / count as f32;
            let [a, b] = [middle - LOOP_WIDE / 2.0, middle + LOOP_WIDE / 2.0];
            wires[at] = Some(vec![[a, top], [a, top - LOOP], [b, top - LOOP], [b, top]]);
        }
        let wires = edges.iter().zip(wires).map(|(edge, points)| Wire {
            relation: edge.relation,
            points: points
                .unwrap_or_default()
                .into_iter()
                .map(|p| turned(p, down))
                .collect(),
            counts: edge.counts,
            texts: Vec::new(),
        });
        let mut feet = Feet {
            tables,
            wires: wires.collect(),
        };
        feet.write(&edges, pen);
        feet
    }

    /// Finds room for the names and roles.
    fn write(&mut self, edges: &[Edge], pen: &Sketch<'_>) {
        let boxes: Vec<Bounds> = self.tables.iter().map(|table| table.area).collect();
        let lines = self.wires.iter().flat_map(|wire| wire.points.windows(2));
        let lines = lines.map(|w| [w[0], w[1]]).collect();
        let mut feet = Vec::new();
        // Nothing is written over the feet.
        for wire in &self.wires {
            for way in [[0, 1], [wire.points.len() - 1, wire.points.len() - 2]] {
                let [a, b] = way.map(|at| wire.points[at]);
                let out = [0, 1].map(|i: usize| (b[i] - a[i]).clamp(-1.0, 1.0));
                let middle = [0, 1].map(|i: usize| a[i] + out[i] * FOOT / 2.0);
                let size = [0, 1].map(|i: usize| 2.0 * HALF + out[i].abs() * (FOOT - 2.0 * HALF));
                feet.push(around(middle, size));
            }
        }
        let mut room = Room::new(boxes, lines, feet);
        for (wire, edge) in self.wires.iter_mut().zip(edges) {
            for (end, role) in edge.roles.iter().enumerate() {
                let Some(role) = role else { continue };
                let size = pen.measure(role, Type::Small);
                let mut points = wire.points.clone();
                if end == 1 {
                    points.reverse();
                }
                let mut middles = Vec::new();
                for pair in points.windows(2) {
                    for off in [BESIDE, BESIDE + HALF] {
                        let at = beside(pair[0], pair[1], size, off, &[0.25, 0.5, 0.75, 0.9]);
                        middles.extend(at);
                    }
                }
                wire.texts.push((role.clone(), room.take(size, &middles)));
            }
        }
        for (wire, edge) in self.wires.iter_mut().zip(edges) {
            let Some(name) = &edge.name else { continue };
            let size = pen.measure(name, Type::Small);
            let mut pairs: Vec<_> = wire.points.windows(2).collect();
            // First where the line is long enough for the text.
            let long = |p: &[[f32; 2]]| (p[1][0] - p[0][0]).abs() + (p[1][1] - p[0][1]).abs();
            pairs.sort_by(|a, b| long(b).total_cmp(&long(a)));
            let mut middles = Vec::new();
            for off in [BESIDE, BESIDE + HALF] {
                for share in [&[0.5_f32][..], &[0.4, 0.6, 0.3, 0.7, 0.15, 0.85]] {
                    for pair in &pairs {
                        middles.extend(beside(pair[0], pair[1], size, off, share));
                    }
                }
            }
            wire.texts
                .insert(0, (name.clone(), room.take(size, &middles)));
        }
    }
}

/// Gives every change of height a lane of its own.
fn bent(plan: &Plan<'_>, ways: Vec<Vec<[f32; 2]>>, gap: f32) -> Vec<Vec<[f32; 2]>> {
    let mut turns: BTreeMap<(usize, usize), f32> = BTreeMap::new();
    for room in plan.stretches(&ways).into_values() {
        let count = room.len();
        let step = if count > 1 {
            ((gap - 2.0 * FOOT) / (count - 1) as f32).min(2.0 * LANE)
        } else {
            0.0
        };
        for (at, stretch) in lanes(room).into_iter().enumerate() {
            let middle = f32::midpoint(stretch.ends[0][0], stretch.ends[1][0]);
            let x = middle + (at as f32 - (count - 1) as f32 / 2.0) * step;
            turns.insert((stretch.wire, stretch.first), x);
        }
    }
    let bent = ways.into_iter().enumerate().map(|(wire, way)| {
        let mut points: Vec<[f32; 2]> = Vec::with_capacity(2 * way.len());
        for (at, &point) in way.iter().enumerate() {
            points.push(point);
            if let (Some(x), Some(next)) = (turns.get(&(wire, at)), way.get(at + 1)) {
                points.extend([[*x, point[1]], [*x, next[1]]]);
            }
        }
        // Only the corners are left.
        let mut kept: Vec<[f32; 2]> = Vec::with_capacity(points.len());
        for (at, &point) in points.iter().enumerate() {
            let flat = |i: usize| match (kept.last(), points.get(at + 1)) {
                (Some(a), Some(b)) => {
                    (a[i] - point[i]).abs() < 0.5 && (point[i] - b[i]).abs() < 0.5
                }
                _ => false,
            };
            if !flat(0) && !flat(1) {
                kept.push(point);
            }
        }
        kept
    });
    bent.collect()
}
