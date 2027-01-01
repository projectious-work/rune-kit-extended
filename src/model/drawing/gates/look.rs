//! How a logic diagram looks.

use std::sync::Arc;

use super::arrange::{BUBBLE, Measured, OR_BACK, ROW, ROW_STEP, places};
use super::{
    FARTHEST_LOGIC_COLUMN, FARTHEST_LOGIC_ROW, GateKind, Logic, LogicKind, LogicPart, Norm,
};
use crate::model::drawing::circuit::write::{listed, said, spoken, width, write};
use crate::model::drawing::grip::Lane;
use crate::model::drawing::{
    Anchor, Area, Paint, Picture, Sketch, Stroke, Tip, Tone, Type, Weight, arc, bezier,
};

/// The corners of a block.
const ROUND: f32 = 2.0;
/// How far apart columns beyond the last one are, while something is dragged there.
const FURTHER: f32 = 80.0;

fn word(kind: LogicKind) -> &'static str {
    match kind {
        LogicKind::Input => "Input",
        LogicKind::Output => "Output",
        LogicKind::Block => "Logic block",
        LogicKind::Gate(kind) => match kind {
            GateKind::And => "AND gate",
            GateKind::Nand => "NAND gate",
            GateKind::Or => "OR gate",
            GateKind::Nor => "NOR gate",
            GateKind::Xor => "XOR gate",
            GateKind::Xnor => "XNOR gate",
            GateKind::Not => "NOT gate",
            GateKind::Buffer => "Buffer",
        },
    }
}

/// The sign that a gate carries as a rectangle.
fn sign(kind: GateKind) -> &'static str {
    match kind {
        GateKind::And | GateKind::Nand => "&",
        GateKind::Or | GateKind::Nor => "≥1",
        GateKind::Xor | GateKind::Xnor => "=1",
        GateKind::Not | GateKind::Buffer => "1",
    }
}

fn digit(value: bool) -> &'static str {
    if value { "1" } else { "0" }
}

/// Signals that are 1 stand out by color and strength.
fn stroke(value: Option<bool>) -> Stroke {
    match value {
        Some(true) => Stroke::new(Tone::Series(0), Weight::Data),
        _ => Stroke::new(Tone::Ink, Weight::Outline),
    }
}

fn paint(value: Option<bool>) -> Paint {
    match value {
        Some(true) => Paint::node(Tone::Series(0)),
        _ => Paint::plain(stroke(None)),
    }
}

/// The curved back of an OR gate, from top to bottom, whose upper corner is at `[x, top]`.
fn back([x, top]: [f32; 2], height: f32) -> Vec<[f32; 2]> {
    let pull = x + OR_BACK * 4.0 / 3.0;
    let bottom = top + height;
    bezier(
        [x, top],
        [pull, top + height / 3.0],
        [pull, bottom - height / 3.0],
        [x, bottom],
    )
}

/// The curved shapes. `[x, y]` is the left end of the middle line, `high` the height of the body.
fn curved(
    pen: &mut Sketch<'_>,
    kind: GateKind,
    [x, y]: [f32; 2],
    [wide, high]: [f32; 2],
    paint: Paint,
) {
    let half = high / 2.0;
    let (top, bottom, tip) = (y - half, y + half, x + wide);
    match kind {
        GateKind::And | GateKind::Nand => {
            let mut points = vec![[x, bottom], [x, top]];
            points.extend(arc([tip - half, y], [half, half], 90.0, -90.0));
            pen.shape(points, paint);
        }
        GateKind::Not | GateKind::Buffer => {
            pen.shape([[x, top], [tip, y], [x, bottom]], paint);
        }
        _ => {
            let double = matches!(kind, GateKind::Xor | GateKind::Xnor);
            let left = if double { x + 5.0 } else { x };
            let mut points = back([left, top], high);
            let (near, far) = (left + 0.4 * wide, tip - 0.22 * wide);
            points.extend(bezier(
                [left, bottom],
                [near, bottom],
                [far, y + 0.7 * half],
                [tip, y],
            ));
            points.extend(bezier(
                [tip, y],
                [far, y - 0.7 * half],
                [near, top],
                [left, top],
            ));
            pen.shape(points, paint);
            if let (true, Some(outline)) = (double, paint.outline) {
                pen.line(back([x, top], high), outline);
            }
        }
    }
}

impl Logic {
    fn draw_gate(
        &self,
        pen: &mut Sketch<'_>,
        at: usize,
        kind: GateKind,
        shape: &Measured,
        place: [f32; 2],
    ) {
        let [x, y] = place;
        let value = self.values[self.first[at]];
        let paint = paint(value);
        let bubble = if kind.is_negated() { BUBBLE } else { 0.0 };
        let [wide, high] = [shape.size[0] - bubble, shape.size[1]];
        if self.norm == Norm::Iec {
            pen.rect([x, y - high / 2.0, wide, high], 0.0, paint);
            let middle = [x + wide / 2.0, y - high / 2.0 + 13.0];
            pen.text(middle, Anchor::Middle, sign(kind), Type::Label, Tone::Ink);
        } else {
            let body = shape.body;
            curved(pen, kind, place, [wide, body], paint);
            if high > body {
                // More inputs than fit get a line that carries them.
                let edge = paint.outline.unwrap_or_default();
                for side in [-0.5, 0.5] {
                    pen.line([[x, y + side * body], [x, y + side * high]], edge);
                }
            }
        }
        if kind.is_negated() {
            let middle = [x + wide + BUBBLE / 2.0, y];
            pen.circle(middle, BUBBLE / 2.0, paint_ring(value));
        }
    }

    fn draw_block(
        &self,
        pen: &mut Sketch<'_>,
        part: &LogicPart,
        shape: &Measured,
        [x, y]: [f32; 2],
    ) {
        let [wide, high] = shape.size;
        let edge = stroke(None);
        pen.rect([x, y - high / 2.0, wide, high], ROUND, Paint::plain(edge));
        let gap = pen.spacing().related;
        for (name, pin) in part.input_names.iter().zip(&shape.inputs) {
            let y = y + pin;
            let clock = name.strip_prefix('>');
            let start = if clock.is_some() { x + 9.0 } else { x };
            if clock.is_some() {
                pen.line([[x, y - 5.0], [x + 9.0, y], [x, y + 5.0]], edge);
            }
            let name = clock.unwrap_or(name);
            write(
                pen,
                [start + gap, y],
                Anchor::Start,
                name,
                Type::Small,
                Tone::Ink,
            );
        }
        for (name, pin) in part.output_names.iter().zip(&shape.outputs) {
            let end = [x + wide - gap, y + pin];
            write(pen, end, Anchor::End, name, Type::Small, Tone::Ink);
        }
        let above = [x + wide / 2.0, y - high / 2.0];
        write(
            pen,
            above,
            Anchor::Above,
            &part.name,
            Type::Label,
            Tone::Ink,
        );
    }

    fn draw_end(&self, pen: &mut Sketch<'_>, at: usize, shape: &Measured, [x, y]: [f32; 2]) {
        let part = &self.parts[at];
        let gap = pen.spacing().control;
        let value = self.value(&part.id);
        let tone = if value == Some(true) {
            Tone::Series(0)
        } else {
            Tone::Ink
        };
        // Input: the name, then its value at the wire. Output: the other way round.
        let (edge, step, anchor) = match part.kind {
            LogicKind::Input => (x + shape.size[0] - gap, -1.0, Anchor::End),
            _ => (x + gap, 1.0, Anchor::Start),
        };
        let mut from = edge;
        if let Some(value) = value {
            let taken = pen.text([from, y], anchor, digit(value), Type::Strong, tone);
            from += step * (taken[2] + 2.0 * gap);
        }
        write(pen, [from, y], anchor, &part.name, Type::Label, Tone::Ink);
    }

    /// The name that is read out: its own one, else what it is.
    fn name(&self, at: usize, pen: &Sketch<'_>) -> String {
        let part = &self.parts[at];
        match part.name.as_str() {
            "" => pen.words(word(part.kind), &[]),
            name => spoken(pen, name),
        }
    }

    /// What there is to say about a part besides its name.
    fn detail(&self, at: usize, pen: &Sketch<'_>) -> String {
        let part = &self.parts[at];
        let mut told = Vec::new();
        if !part.name.is_empty() {
            told.push(pen.words(word(part.kind), &[]));
        }
        if part.kind == LogicKind::Block {
            let outputs = part.output_names.iter().zip(&self.values[self.first[at]..]);
            let known = outputs.filter_map(|(name, value)| Some((name, (*value)?)));
            told.extend(
                known.map(|(name, value)| format!("{} = {}", spoken(pen, name), digit(value))),
            );
        } else {
            told.push(match self.value(&part.id) {
                Some(value) => pen.words("value {value}", &[("value", digit(value))]),
                None => pen.words("value not known", &[]),
            });
        }
        let taken = self.links[at].iter().zip(&part.inputs);
        let taken = taken.map(|(link, signal)| {
            let name = self.name(self.source[*link], pen);
            if signal.inverted {
                pen.words("not {name}", &[("name", &name)])
            } else {
                name
            }
        });
        let names = listed(pen, taken);
        if !names.is_empty() {
            told.push(pen.words("takes {names}", &[("names", &names)]));
        }
        said(&told)
    }
}

fn paint_ring(value: Option<bool>) -> Paint {
    let mut ring = Paint::plain(stroke(value));
    if let Some(outline) = &mut ring.outline {
        outline.weight = Weight::Outline;
    }
    ring
}

impl Picture for Logic {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let gap = pen.spacing().control;
        let places = places(self, |text, style| width(pen, text, style), gap);
        // What is 1 lies above what is 0.
        for on in [false, true] {
            for (wire, value) in places.wires.iter().zip(&self.values) {
                if (*value == Some(true)) != on {
                    continue;
                }
                let stroke = stroke(*value);
                for line in &wire.lines {
                    pen.line(line.clone(), stroke);
                }
                for dot in &wire.dots {
                    // A dot around the end of a line that is too short to be seen.
                    let near = [dot[0] - 0.1, dot[1]];
                    pen.line([near, *dot], stroke.tip(Tip::Dot));
                }
            }
        }
        let rows = Lane {
            at: vec![places.top],
            first: 0.0,
            gap: ROW,
            step: ROW_STEP,
            range: [-FARTHEST_LOGIC_ROW, FARTHEST_LOGIC_ROW],
        };
        // What takes a signal begins at column 1.
        let lanes = [0.0, 1.0].map(|first| {
            let columns = Lane {
                at: places.columns.clone(),
                first: 0.0,
                gap: FURTHER,
                step: 1.0,
                range: [first, FARTHEST_LOGIC_COLUMN as f32],
            };
            Arc::new([columns, rows.clone()])
        });
        for (at, part) in self.parts.iter().enumerate() {
            let (shape, place) = (&places.shapes[at], places.parts[at]);
            match part.kind {
                LogicKind::Gate(kind) => self.draw_gate(pen, at, kind, shape, place),
                LogicKind::Block => self.draw_block(pen, part, shape, place),
                LogicKind::Input | LogicKind::Output => self.draw_end(pen, at, shape, place),
            }
            for (pin, signal) in shape.inputs.iter().zip(&part.inputs) {
                if signal.inverted {
                    let middle = [place[0] - BUBBLE / 2.0, place[1] + pin];
                    pen.circle(middle, BUBBLE / 2.0, paint_ring(None));
                }
            }
            let [w, h] = shape.size;
            let area = Area::Rect([place[0], place[1] - h / 2.0, w, h]);
            let (name, detail) = (self.name(at, pen), self.detail(at, pen));
            pen.part(&part.id, name, detail, area);
            let from = [places.column[at] as f32, (place[1] - places.top) / ROW];
            pen.movable_between(&part.id, from, &lanes[usize::from(!part.inputs.is_empty())]);
        }
        let count = self.parts.len().to_string();
        pen.summarize(pen.words("Parts: {count}", &[("count", &count)]));
    }
}
