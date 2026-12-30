//! Puts an arranged diagram on the sheet.

use super::chen::{Body, Chen, Link, Owner};
use super::feet::{Feet, HALF, Of, PAD, ROW, Table, Wire};
use super::ways::Bounds;
use super::{Attribute, Cardinality, Entity, EntityDiagram};
use crate::model::drawing::lines::{arc, corners};
use crate::model::drawing::sketch::{
    Anchor, Area, Dash, Paint, Sketch, Stroke, Tone, Type, Weight,
};

/// The colors of entities and relations.
const ENTITY: Tone = Tone::Series(0);
const RELATION: Tone = Tone::Series(1);
/// Between the two outlines of a weak entity and the like.
const DOUBLE: f32 = 4.0;
/// The corners of lines, tables and tables of weak entities.
const BEND: f32 = 6.0;
const CORNER: f32 = 3.0;
const ROUND: f32 = 12.0;

const LINE: Stroke = Stroke {
    tone: Tone::Ink,
    weight: Weight::Line,
    dash: Dash::Solid,
    tips: [crate::model::drawing::sketch::Tip::None; 2],
};

/// Left, top, width and height.
fn rect([l, t, r, b]: Bounds) -> [f32; 4] {
    [l, t, r - l, b - t]
}

fn middle([l, t, r, b]: Bounds) -> [f32; 2] {
    [f32::midpoint(l, r), f32::midpoint(t, b)]
}

/// The area without a margin on all sides.
fn within([l, t, r, b]: Bounds, by: f32) -> Bounds {
    [l + by, t + by, r - by, b - by]
}

fn diamond(area: Bounds) -> Vec<[f32; 2]> {
    let [l, t, r, b] = area;
    let [x, y] = middle(area);
    vec![[x, t], [r, y], [x, b], [l, y]]
}

fn ellipse(area: Bounds) -> Vec<[f32; 2]> {
    let [_, _, w, h] = rect(area);
    let mut points = arc(middle(area), [w / 2.0, h / 2.0], 0.0, 360.0);
    points.pop();
    points
}

/// The line beside a line, `by` to its right.
fn shifted(points: &[[f32; 2]], by: f32) -> Vec<[f32; 2]> {
    let normal = |a: [f32; 2], b: [f32; 2]| {
        let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(f32::EPSILON);
        [-(b[1] - a[1]) / long, (b[0] - a[0]) / long]
    };
    let last = points.len().saturating_sub(1);
    let moved = points.iter().enumerate().map(|(at, &[x, y])| {
        let before = (at > 0).then(|| normal(points[at - 1], [x, y]));
        let after = (at < last).then(|| normal([x, y], points[at + 1]));
        let [a, b] = [before.or(after), after.or(before)].map(Option::unwrap_or_default);
        let sum = [a[0] + b[0], a[1] + b[1]];
        // As far along the bisector as both lines need, but not to a far peak at a sharp corner.
        let far = 2.0 * by / (sum[0] * sum[0] + sum[1] * sum[1]).max(1.0);
        [x + sum[0] * far, y + sum[1] * far]
    });
    moved.collect()
}

/// Attributes with what is special about them, for reading out.
fn list(attributes: &[Attribute], pen: &Sketch<'_>) -> Vec<String> {
    let said = attributes.iter().map(|a| {
        let marks = [
            (a.key, "key"),
            (a.foreign, "foreign key"),
            (a.many, "several values"),
            (a.derived, "calculated"),
        ];
        let marks = marks.iter().filter(|m| m.0).map(|m| pen.words(m.1, &[]));
        let marks: Vec<_> = a.kind.clone().into_iter().chain(marks).collect();
        if marks.is_empty() {
            a.name.clone()
        } else {
            format!("{} ({})", a.name, marks.join(", "))
        }
    });
    said.collect()
}

fn entity_detail(entity: &Entity, pen: &Sketch<'_>) -> String {
    let mut said = Vec::new();
    if entity.weak {
        said.push(pen.words("weak entity", &[]));
    }
    said.extend(list(&entity.attributes, pen));
    said.join(", ")
}

/// How many of each entity belong to a relation.
fn ends(diagram: &EntityDiagram, at: usize, pen: &Sketch<'_>) -> String {
    let ends = diagram.relations[at].ends.iter().zip(&diagram.ends[at]);
    let said = ends.map(|(end, &entity)| {
        let name = &diagram.entities[entity].name;
        let count = pen.words(end.count.words(), &[]);
        match &end.role {
            Some(role) => format!("{name} ({role}): {count}"),
            None => format!("{name}: {count}"),
        }
    });
    said.collect::<Vec<_>>().join("; ")
}

/// What is read out for a relation: its ends and its attributes.
fn relation_detail(diagram: &EntityDiagram, at: usize, pen: &Sketch<'_>) -> String {
    let mut said = vec![ends(diagram, at, pen)];
    let attributes = list(&diagram.relations[at].attributes, pen);
    if !attributes.is_empty() {
        said.push(attributes.join(", "));
    }
    said.join("; ")
}

/// The name of a relation, or its ends where it has none.
fn relation_name(diagram: &EntityDiagram, at: usize, pen: &Sketch<'_>) -> String {
    let name = diagram.relations[at].name.trim();
    if name.is_empty() {
        ends(diagram, at, pen)
    } else {
        name.to_owned()
    }
}

impl Chen {
    pub(super) fn paint(&self, diagram: &EntityDiagram, pen: &mut Sketch<'_>) {
        for link in &self.links {
            link.paint(pen);
        }
        for body in &self.bodies {
            body.paint(diagram, pen);
        }
    }
}

impl Link {
    fn paint(&self, pen: &mut Sketch<'_>) {
        if self.double {
            for by in [-DOUBLE / 2.0, DOUBLE / 2.0] {
                pen.line(shifted(&self.points, by), LINE);
            }
        } else {
            pen.line(self.points.clone(), LINE);
        }
        let (count, at) = &self.count;
        pen.text(*at, Anchor::Middle, count, Type::Small, Tone::Ink);
        if let Some((role, at)) = &self.role {
            pen.text(*at, Anchor::Middle, role, Type::Small, Tone::Quiet);
        }
    }
}

impl Body {
    fn paint(&self, diagram: &EntityDiagram, pen: &mut Sketch<'_>) {
        let attributes = match self.owner {
            Owner::Entity(at) => &diagram.entities[at].attributes,
            Owner::Relation(at) => &diagram.relations[at].attributes,
        };
        for oval in &self.ovals {
            let attribute = &attributes[oval.attribute];
            pen.line(oval.stalk, LINE);
            let mut outline = Stroke::new(Tone::Quiet, Weight::Line);
            if attribute.derived {
                outline = outline.dash(Dash::Dashed);
            }
            pen.shape(ellipse(oval.area), Paint::node(Tone::Ink).with(outline));
            if attribute.many {
                let inner = ellipse(within(oval.area, DOUBLE - 1.0));
                pen.shape(inner, Paint::outline(outline));
            }
            let at = middle(oval.area);
            let [l, t, w, h] = pen.text(at, Anchor::Middle, &oval.text, Type::Label, Tone::Ink);
            if attribute.key {
                pen.line([[l, t + h - 1.0], [l + w, t + h - 1.0]], LINE);
            }
        }
        let at = middle(self.area);
        match self.owner {
            Owner::Entity(n) => {
                let entity = &diagram.entities[n];
                pen.rect(rect(self.area), CORNER, Paint::node(ENTITY));
                if entity.weak {
                    let outline = Paint::outline(Stroke::new(ENTITY, Weight::Line));
                    pen.rect(rect(within(self.area, DOUBLE)), 0.0, outline);
                }
                pen.text(at, Anchor::Middle, &self.text, Type::Strong, Tone::Ink);
                let area = Area::Rect(rect(self.area));
                let detail = entity_detail(entity, pen);
                pen.part(&entity.id, &entity.name, detail, area);
            }
            Owner::Relation(n) => {
                let relation = &diagram.relations[n];
                let shape = diamond(self.area);
                pen.shape(shape.clone(), Paint::node(RELATION));
                if relation.identifying {
                    let [l, t, r, b] = self.area;
                    // The same distance between the slanted sides as everywhere.
                    let by = DOUBLE * ((r - l) / (b - t)).hypot(1.0);
                    let inner = [
                        l + by,
                        t + by * (b - t) / (r - l),
                        r - by,
                        b - by * (b - t) / (r - l),
                    ];
                    let outline = Paint::outline(Stroke::new(RELATION, Weight::Line));
                    pen.shape(diamond(inner), outline);
                }
                pen.text(at, Anchor::Middle, &self.text, Type::Label, Tone::Ink);
                let (name, detail) = (
                    relation_name(diagram, n, pen),
                    relation_detail(diagram, n, pen),
                );
                pen.part(&relation.id, name, detail, Area::Region(vec![shape]));
            }
        }
    }
}

impl Feet {
    pub(super) fn paint(&self, diagram: &EntityDiagram, pen: &mut Sketch<'_>) {
        for wire in &self.wires {
            wire.paint(pen);
        }
        for table in &self.tables {
            table.paint(diagram, pen);
        }
        for (at, relation) in diagram.relations.iter().enumerate() {
            // One with a table of its own is selected there.
            let wires: Vec<_> = self.wires.iter().filter(|w| w.relation == at).collect();
            if let [wire] = wires[..] {
                let (name, detail) = (
                    relation_name(diagram, at, pen),
                    relation_detail(diagram, at, pen),
                );
                pen.part(&relation.id, name, detail, Area::Along(wire.points.clone()));
            }
        }
    }
}

impl Wire {
    fn paint(&self, pen: &mut Sketch<'_>) {
        pen.line(corners(&self.points, BEND), LINE);
        let last = self.points.len().saturating_sub(1);
        for (count, [at, next]) in self
            .counts
            .iter()
            .zip([[0, 1], [last, last.saturating_sub(1)]])
        {
            if let (Some(at), Some(next)) = (self.points.get(at), self.points.get(next)) {
                foot(*count, *at, *next, pen);
            }
        }
        for (words, at) in &self.texts {
            pen.text(*at, Anchor::Middle, words, Type::Small, Tone::Ink);
        }
    }
}

/// The end of a line at `at`, which comes from `from`: near the table the greatest number, a foot
/// or a line across, and behind it the least one, a circle or a line across.
fn foot(count: Cardinality, at: [f32; 2], from: [f32; 2], pen: &mut Sketch<'_>) {
    let long = (from[0] - at[0]).hypot(from[1] - at[1]).max(f32::EPSILON);
    let out = [(from[0] - at[0]) / long, (from[1] - at[1]) / long];
    let point = |far: f32, side: f32| {
        [
            at[0] + out[0] * far - out[1] * side,
            at[1] + out[1] * far + out[0] * side,
        ]
    };
    let bar = |far: f32| [point(far, -HALF), point(far, HALF)];
    if count.many() {
        pen.line(
            [point(0.0, -HALF), point(12.0, 0.0), point(0.0, HALF)],
            LINE,
        );
    } else {
        pen.line(bar(8.0), LINE);
    }
    if count.none() {
        let far = if count.many() { 16.0 } else { 13.0 };
        pen.circle(point(far, 0.0), 4.0, Paint::plain(LINE));
    } else {
        pen.line(bar(if count.many() { 16.0 } else { 13.0 }), LINE);
    }
}

impl Table {
    fn paint(&self, diagram: &EntityDiagram, pen: &mut Sketch<'_>) {
        let (tone, weak) = match self.of {
            Of::Entity(at) => (ENTITY, diagram.entities[at].weak),
            Of::Relation(_) => (RELATION, false),
        };
        let radius = if weak { ROUND } else { CORNER };
        let [left, top, width, height] = rect(self.area);
        let right = left + width;
        let outline = Stroke::new(tone, Weight::Outline);
        if self.rows.is_empty() {
            pen.rect([left, top, width, height], radius, Paint::node(tone));
        } else {
            pen.rect(
                [left, top, width, height],
                radius,
                Paint::full(Tone::Ground),
            );
            let line = top + self.title_high;
            let corner = |x: f32, from: f32| arc([x, top + radius], [radius; 2], from + 90.0, from);
            let mut head = vec![[left, line]];
            head.extend(corner(left + radius, 90.0));
            head.extend(corner(right - radius, 0.0));
            head.push([right, line]);
            let soft = Paint {
                outline: None,
                ..Paint::node(tone)
            };
            pen.shape(head, soft);
            pen.line(
                [[left, line], [right, line]],
                Stroke::new(tone, Weight::Line),
            );
            pen.rect([left, top, width, height], radius, Paint::outline(outline));
        }
        let head = [left + width / 2.0, top + self.title_high.min(height) / 2.0];
        pen.text(head, Anchor::Middle, &self.title, Type::Strong, Tone::Ink);
        for (at, row) in self.rows.iter().enumerate() {
            let y = top + self.title_high + (at as f32 + 0.5) * ROW + 2.0;
            pen.text(
                [left + PAD, y],
                Anchor::Start,
                row.mark,
                Type::Small,
                Tone::Quiet,
            );
            pen.text(
                [left + self.names, y],
                Anchor::Start,
                &row.name,
                Type::Label,
                Tone::Ink,
            );
            pen.text(
                [right - PAD, y],
                Anchor::End,
                &row.kind,
                Type::Small,
                Tone::Quiet,
            );
        }
        let area = Area::Rect([left, top, width, height]);
        match self.of {
            Of::Entity(at) => {
                let entity = &diagram.entities[at];
                let detail = entity_detail(entity, pen);
                pen.part(&entity.id, &entity.name, detail, area);
            }
            Of::Relation(at) => {
                let (name, detail) = (
                    relation_name(diagram, at, pen),
                    relation_detail(diagram, at, pen),
                );
                pen.part(&diagram.relations[at].id, name, detail, area);
            }
        }
    }
}
