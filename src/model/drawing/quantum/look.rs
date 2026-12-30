//! How a quantum circuit looks: wires, boxes, dots, brackets and frames, and what is said of them.

use super::arrange::{Framed, Placed};
use super::{Act, Carries, QuantumCircuit, QuantumStep, Tone};
use crate::model::drawing::{
    Anchor, Area, Dash, Paint, Picture, Sketch, Stroke, Tip, Type, Weight, arc, bezier,
};

/// The radius of the circle of a NOT.
const RING: f32 = 9.0;
/// The radius of the dot of a control or a phase.
const DOT: f32 = 3.75;
/// Half the side of the cross of a swap.
const CROSS: f32 = 5.0;
/// Half the distance of the two lines that carry bits.
const PAIR: f32 = 1.75;
/// Half the width of the arrow head of a result.
const HEAD: f32 = 4.5;
/// How far the sign for a wire that ends reaches.
const END: f32 = 9.0;
/// How deep a curly bracket is.
const BRACKET: f32 = 9.0;
/// The most names of neighbors that a part is read out with.
const MOST_NAMED: usize = 12;
/// The distance of the three dots in place of steps and wires that are left out.
const DOTS: f32 = 5.0;

/// How far a step reaches from its place: to both sides, above its first row and below its last.
#[derive(Clone, Copy, Default)]
struct Reach {
    left: f32,
    right: f32,
    above: f32,
    below: f32,
    /// The same above the first and below the last row of its own, where its controls stand apart.
    own: [f32; 2],
}

impl Reach {
    fn even(across: f32, down: f32) -> Reach {
        Reach {
            left: across,
            right: across,
            above: down,
            below: down,
            own: [down; 2],
        }
    }
}

/// Where everything stands.
struct Places {
    reach: Vec<Reach>,
    columns: Vec<f32>,
    rows: Vec<f32>,
    /// Left and right of each frame.
    frames: Vec<[f32; 2]>,
    /// How far each frame reaches above its first and below its last row.
    frame_ends: Vec<[f32; 2]>,
    start: f32,
    end: f32,
    top: f32,
    bottom: f32,
}

/// The pen, with the choice whether texts hold formulas.
struct Hand<'p, 'a> {
    pen: &'p mut Sketch<'a>,
    formulas: bool,
}

impl Hand<'_, '_> {
    fn size(&self, words: &str, style: Type) -> [f32; 2] {
        if words.is_empty() {
            [0.0; 2]
        } else if self.formulas {
            let [w, above, below] = self.pen.measure_formula(words, style);
            [w, above + below]
        } else {
            self.pen.measure(words, style)
        }
    }

    fn write(&mut self, at: [f32; 2], anchor: Anchor, words: &str, style: Type, tone: Tone) {
        if self.formulas {
            self.pen.formula(at, anchor, words, style, tone);
        } else {
            self.pen.text(at, anchor, words, style, tone);
        }
    }

    /// Three dots around a place, one `step` apart.
    fn dots(&mut self, [x, y]: [f32; 2], step: [f32; 2], tone: Tone) {
        for n in [-1.0, 0.0, 1.0] {
            let at = [x + n * step[0], y + n * step[1]];
            self.pen.circle(at, 1.25, Paint::full(tone));
        }
    }

    /// A line for qubits or for bits.
    fn lead(&mut self, from: [f32; 2], to: [f32; 2], bits: bool, tone: Tone) {
        let stroke = Stroke::new(tone, Weight::Line);
        if !bits {
            self.pen.line([from, to], stroke);
            return;
        }
        let across = if from[0] == to[0] {
            [PAIR, 0.0]
        } else {
            [0.0, PAIR]
        };
        for side in [-1.0, 1.0] {
            let beside = |p: [f32; 2]| [p[0] + side * across[0], p[1] + side * across[1]];
            self.pen.line([beside(from), beside(to)], stroke);
        }
    }
}

fn kind(act: Act) -> &'static str {
    match act {
        Act::Gate => "Quantum gate",
        Act::Not => "NOT gate",
        Act::Phase => "Phase gate",
        Act::Swap => "Swap gate",
        Act::Measure => "Measurement",
        Act::Prepare => "Prepared state",
        Act::Discard => "Discarded qubit",
        Act::Slice => "Dividing line",
        Act::Omitted => "Steps left out",
    }
}

impl QuantumStep {
    /// How much room its texts and its sign take.
    fn reach(&self, hand: &Hand<'_, '_>, placed: &Placed) -> Reach {
        let space = hand.pen.spacing();
        let half = space.node / 2.0;
        let mut reach = match self.act {
            Act::Gate => {
                let [w, h] = hand.size(&self.name, Type::Label);
                let widest = |texts: &[String]| {
                    let widths = texts.iter().map(|text| hand.size(text, Type::Small)[0]);
                    widths.fold(0.0, f32::max)
                };
                // The name stays in the middle, so both sides get the room of the wider one.
                let ports = widest(&self.inputs).max(widest(&self.outputs));
                let beside = if ports > 0.0 {
                    ports + space.related
                } else {
                    0.0
                };
                let w = (w + 2.0 * (space.related + beside)).max(space.node);
                // The rows of a tall name are not known here; it never needs more than its height.
                let own = placed.own();
                let rows = (own[1] - own[0]) as f32 * space.node;
                let h = (h + space.related - rows).max(space.node);
                Reach::even(w / 2.0, h / 2.0)
            }
            Act::Measure => Reach::even(half * 1.25, half),
            Act::Not => Reach::even(RING, RING),
            Act::Phase => {
                let [w, h] = hand.size(&self.name, Type::Small);
                Reach {
                    left: DOT,
                    right: DOT + w,
                    above: DOT + h,
                    below: DOT,
                    own: [DOT + h, DOT],
                }
            }
            Act::Swap => Reach::even(CROSS, CROSS),
            Act::Prepare => {
                let [w, h] = hand.size(&self.name, Type::Label);
                Reach::even(w / 2.0 + space.control, h / 2.0)
            }
            Act::Discard => Reach::even(END, half / 2.0),
            Act::Slice => Reach::default(),
            Act::Omitted => Reach::even(DOTS + space.related, DOTS),
        };
        if placed.rows[0] < placed.own()[0] {
            // Above stands a control, and a dot needs less room.
            reach.above = DOT;
        }
        if placed.rows[1] > placed.own()[1] {
            reach.below = if placed.into.is_some() { 0.0 } else { DOT };
        }
        if !self.act.is_across() && !self.note.is_empty() {
            let [w, h] = hand.size(&self.note, Type::Small);
            reach.left = reach.left.max(w / 2.0);
            reach.right = reach.right.max(w / 2.0);
            reach.above += h + space.control;
        }
        reach
    }
}

impl QuantumCircuit {
    fn places(&self, hand: &Hand<'_, '_>) -> Places {
        let space = hand.pen.spacing();
        let steps = || self.steps.iter().zip(&self.plan.steps);
        let reach: Vec<_> = steps()
            .map(|(step, placed)| step.reach(hand, placed))
            .collect();
        let mut sides = vec![[0.0_f32; 2]; self.plan.columns];
        let least = hand.pen.measure("|", Type::Label)[1] / 2.0;
        let mut ends = vec![[least; 2]; self.wires.len()];
        for ((step, placed), reach) in steps().zip(&reach) {
            let side = &mut sides[placed.column];
            *side = [side[0].max(reach.left), side[1].max(reach.right)];
            if !step.act.is_across() {
                let [first, last] = placed.rows;
                ends[first][0] = ends[first][0].max(reach.above);
                ends[last][1] = ends[last][1].max(reach.below);
                let [first, last] = placed.own();
                ends[first][0] = ends[first][0].max(reach.own[0]);
                ends[last][1] = ends[last][1].max(reach.own[1]);
            }
        }
        for (row, wire) in self.wires.iter().enumerate() {
            for text in [&wire.name, &wire.end] {
                let half = hand.size(text, Type::Label)[1] / 2.0;
                ends[row] = ends[row].map(|end| end.max(half));
            }
            if !wire.many.is_empty() {
                let [_, h] = hand.size(&wire.many, Type::Small);
                ends[row][0] = ends[row][0].max(h + space.related);
            }
        }
        let mut frame_ends = Vec::with_capacity(self.frames.len());
        for (frame, framed) in self.frames.iter().zip(&self.plan.frames) {
            let [first, last] = framed.rows;
            let inside = framed.steps[0]..=framed.steps[1];
            let inside = inside.filter(|at| !self.steps[*at].act.is_across());
            let (mut above, mut below) = (space.node / 2.0, space.node / 2.0);
            for at in inside {
                let [own_first, own_last] = self.plan.steps[at].rows;
                if own_first == first {
                    above = above.max(reach[at].above);
                }
                if own_last == last {
                    below = below.max(reach[at].below);
                }
            }
            let own = [above + space.related, below + space.related];
            let [_, h] = hand.size(&frame.name, Type::Small);
            let name = if h > 0.0 { h + space.control } else { 0.0 };
            ends[first][0] = ends[first][0].max(own[0] + name);
            ends[last][1] = ends[last][1].max(own[1]);
            frame_ends.push(own);
        }
        let mut rows: Vec<f32> = Vec::with_capacity(ends.len());
        for (row, own) in ends.iter().enumerate() {
            let y = match rows.last() {
                Some(y) => y + ends[row - 1][1] + space.group.max(0.0) + own[0],
                None => 0.0,
            };
            // Wires stand at even distances where they can; dots in place of one need less room.
            let dots = self.wires[row].omitted || row > 0 && self.wires[row - 1].omitted;
            let least = space.node + if dots { 0.0 } else { space.group };
            rows.push(rows.last().map_or(y, |last: &f32| y.max(last + least)));
        }
        let start = 0.0;
        let many = self.wires.iter().any(|wire| !wire.many.is_empty());
        let (columns, frames, end) =
            self.across(hand, &sides, if many { space.group } else { 0.0 });
        let first = ends.first().map_or(0.0, |end| end[0]);
        let last = ends.last().map_or(0.0, |end| end[1]);
        Places {
            reach,
            columns,
            frames,
            frame_ends,
            start,
            end,
            top: -first,
            bottom: rows.last().copied().unwrap_or(0.0) + last,
            rows,
        }
    }

    /// The middle of every column, the sides of every frame and the end of the wires.
    fn across(
        &self,
        hand: &Hand<'_, '_>,
        sides: &[[f32; 2]],
        start: f32,
    ) -> (Vec<f32>, Vec<[f32; 2]>, f32) {
        let space = hand.pen.spacing();
        let mut frames = vec![[0.0_f32; 2]; self.frames.len()];
        let mut begins = vec![Vec::new(); self.plan.columns];
        let mut ends = vec![Vec::new(); self.plan.columns];
        for (at, frame) in self.plan.frames.iter().enumerate() {
            begins[frame.columns[0]].push(at);
            ends[frame.columns[1]].push(at);
        }
        // Names of dividing lines stand on one line and must not touch.
        let mut names = vec![0.0_f32; self.plan.columns];
        for (step, placed) in self.steps.iter().zip(&self.plan.steps) {
            if step.act == Act::Slice {
                names[placed.column] = hand.size(&step.name, Type::Small)[0] / 2.0;
            }
        }
        let mut columns = Vec::with_capacity(sides.len());
        let (mut right, mut named) = (start, f32::NEG_INFINITY);
        for (column, [before, after]) in sides.iter().enumerate() {
            let mut left = right + space.group;
            if !begins[column].is_empty() {
                for frame in &begins[column] {
                    frames[*frame][0] = left;
                }
                left += space.related;
            }
            let mut x = left + before;
            if names[column] > 0.0 {
                x = x.max(named + space.related + names[column]);
                named = x + names[column];
            }
            columns.push(x);
            right = x + after;
            if !ends[column].is_empty() {
                right += space.related;
                for frame in &ends[column] {
                    let name = hand.size(&self.frames[*frame].name, Type::Small)[0];
                    right = right.max(frames[*frame][0] + name);
                }
                for frame in &ends[column] {
                    frames[*frame][1] = right;
                }
            }
        }
        (columns, frames, right + space.group)
    }

    fn draw_wires(&self, hand: &mut Hand<'_, '_>, places: &Places) {
        let space = hand.pen.spacing();
        for (row, wire) in self.wires.iter().enumerate() {
            let y = places.rows[row];
            if wire.omitted {
                let first = places.start - space.control - space.related;
                hand.dots([first, y], [0.0, DOTS], Tone::Ink);
                continue;
            }
            let before = [places.start, y];
            hand.write(before, Anchor::Left, &wire.name, Type::Label, Tone::Ink);
            let mut from = places.start;
            let mut carries = self.plan.start(row);
            let mut parts = Vec::new();
            for (column, next) in self.plan.changes(row) {
                let x = places.columns[*column];
                let across = self.prepared(row, *column, places);
                parts.push((carries, [from, x - across]));
                (carries, from) = (*next, x + across);
            }
            parts.push((carries, [from, places.end]));
            for (carries, ends) in parts {
                if carries != Carries::Nothing && ends[1] > ends[0] {
                    let [from, to] = ends.map(|x| [x, y]);
                    hand.lead(from, to, carries == Carries::Bits, Tone::Ink);
                }
            }
            if !wire.many.is_empty() && self.plan.start(row) != Carries::Nothing {
                let x = places.start + space.group / 2.0 + space.control;
                let [w, h] = [space.control, space.related];
                let stroke = Stroke::new(Tone::Ink, Weight::Line);
                hand.pen.line([[x - w, y + h], [x + w, y - h]], stroke);
                let at = [x + w, y - h + space.control];
                hand.write(at, Anchor::Above, &wire.many, Type::Small, Tone::Ink);
            }
            if carries != Carries::Nothing {
                let behind = [places.end, y];
                hand.write(behind, Anchor::Right, &wire.end, Type::Label, Tone::Ink);
            }
        }
    }

    /// How far a state that is prepared in this column covers the wire.
    fn prepared(&self, row: usize, column: usize, places: &Places) -> f32 {
        let steps = self.steps.iter().zip(&self.plan.steps).zip(&places.reach);
        let mut here = steps.filter(|((step, placed), _)| {
            step.act == Act::Prepare && placed.column == column && placed.on.contains(&row)
        });
        here.next().map_or(0.0, |(_, reach)| reach.left)
    }

    /// The line that joins the wires of a step, with two lines from controls that are bits.
    fn draw_joint(&self, hand: &mut Hand<'_, '_>, places: &Places, at: usize) {
        let (step, placed) = (&self.steps[at], &self.plan.steps[at]);
        let x = places.columns[placed.column];
        let [first, last] = placed.own();
        // From the wires outwards at each side; a control with bits needs two lines up to it.
        for below in [false, true] {
            let outer = placed.controls.iter().map(|(row, _)| *row);
            let mut outer: Vec<_> = outer
                .filter(|row| if below { *row > last } else { *row < first })
                .collect();
            outer.sort_unstable();
            if !below {
                outer.reverse();
            }
            let bits = |row: &usize| self.plan.carries(*row, placed.column) == Carries::Bits;
            let mut from = if below { last } else { first };
            for (n, row) in outer.iter().enumerate() {
                let two = outer[n..].iter().all(bits);
                let ends = [from, *row].map(|row| [x, places.rows[row]]);
                hand.lead(ends[0], ends[1], two, step.tone);
                from = *row;
            }
        }
        if first != last && matches!(step.act, Act::Not | Act::Swap) {
            let ends = [first, last].map(|row| [x, places.rows[row]]);
            hand.lead(ends[0], ends[1], false, step.tone);
        }
        if let Some(row) = placed.into {
            // The arrow of the result begins at the box and ends at the wire for it.
            let down = if row > last { 1.0 } else { -1.0 };
            let from = [x, places.rows[if row > last { last } else { first }]];
            let to = [x, places.rows[row] - down * PAIR];
            // One head for both lines, which has to be wider than they are.
            let back = to[1] - down * 2.0 * HEAD;
            hand.lead(from, [x, back], true, step.tone);
            let head = [[x - HEAD, back], to, [x + HEAD, back]];
            hand.pen.shape(head, Paint::full(step.tone));
        }
    }

    fn draw_step(&self, hand: &mut Hand<'_, '_>, places: &Places, at: usize) {
        let (step, placed) = (&self.steps[at], &self.plan.steps[at]);
        let (tone, reach) = (step.tone, places.reach[at]);
        let x = places.columns[placed.column];
        let line = Stroke::new(tone, Weight::Line);
        let outline = Stroke::new(tone, Weight::Outline);
        let [first, last] = placed.own();
        let [top, bottom] = [first, last].map(|row| places.rows[row]);
        match step.act {
            Act::Gate => self.draw_gate(hand, places, at),
            Act::Measure => {
                let half = hand.pen.spacing().node / 2.0;
                let wide = half * 1.25;
                let rect = [x - wide, top - half, 2.0 * wide, bottom - top + 2.0 * half];
                hand.pen.rect(rect, 3.0, boxed(tone));
                let through = self.draw_through(hand, places, placed, wide);
                let y = places.free(placed, &through, 2.0 * half) + half * 0.35;
                let dial = arc([x, y], [half * 0.72; 2], 0.0, 180.0);
                hand.pen.line(dial, outline);
                let far = [x + half * 0.62, y - half * 0.98];
                hand.pen.line([[x, y], far], line.tip(Tip::Arrow));
            }
            Act::Not => {
                for row in &placed.on {
                    let y = places.rows[*row];
                    hand.pen.circle([x, y], RING, Paint::plain(outline));
                    hand.pen.line([[x - RING, y], [x + RING, y]], outline);
                    hand.pen.line([[x, y - RING], [x, y + RING]], outline);
                }
            }
            Act::Phase => {
                hand.pen.circle([x, top], DOT, Paint::full(tone));
                let beside = [x + DOT, top - DOT];
                let gap = hand.pen.spacing().control * 0.6;
                let near = [beside[0] - gap, beside[1] + gap];
                hand.write(near, Anchor::AboveRight, &step.name, Type::Small, tone);
            }
            Act::Swap => {
                for row in &placed.on {
                    let y = places.rows[*row];
                    for up in [-CROSS, CROSS] {
                        let ends = [[x - CROSS, y - up], [x + CROSS, y + up]];
                        hand.pen.line(ends, outline);
                    }
                }
            }
            Act::Prepare => {
                hand.write([x, top], Anchor::Middle, &step.name, Type::Label, tone);
            }
            Act::Discard => {
                for (n, half) in [8.0, 5.0, 2.0].into_iter().enumerate() {
                    let at = x + n as f32 * 4.0;
                    hand.pen.line([[at, top - half], [at, top + half]], outline);
                }
            }
            Act::Slice => {}
            Act::Omitted => {
                for (row, wire) in self.wires.iter().enumerate() {
                    let y = places.rows[row];
                    if wire.omitted {
                        hand.dots([x, y], [DOTS, DOTS], tone);
                    } else if self.plan.carries(row, placed.column) != Carries::Nothing {
                        let half = hand.pen.spacing().related;
                        let rect = [x - reach.left, y - half, 2.0 * reach.left, 2.0 * half];
                        hand.pen.rect(rect, 0.0, Paint::full(Tone::Ground));
                        hand.dots([x, y], [DOTS, 0.0], tone);
                    }
                }
            }
        }
        for (row, one) in &placed.controls {
            let at = [x, places.rows[*row]];
            let paint = if *one {
                Paint::full(tone)
            } else {
                Paint::plain(outline)
            };
            hand.pen.circle(at, DOT, paint);
        }
        if !step.act.is_across() && !step.note.is_empty() {
            let [_, h] = hand.size(&step.note, Type::Small);
            let space = hand.pen.spacing().control;
            let y = places.rows[placed.rows[0]] - reach.above + h + space;
            hand.write([x, y], Anchor::Above, &step.note, Type::Small, tone);
        }
    }

    fn draw_gate(&self, hand: &mut Hand<'_, '_>, places: &Places, at: usize) {
        let (step, placed) = (&self.steps[at], &self.plan.steps[at]);
        let space = hand.pen.spacing();
        let x = places.columns[placed.column];
        let [w, h] = hand.size(&step.name, Type::Label);
        let [first, last] = placed.own();
        let [top, bottom] = [first, last].map(|row| places.rows[row]);
        let half = ((h + space.related - (bottom - top)) / 2.0).max(space.node / 2.0);
        // A long note above makes the column wider, not the box.
        let bare = QuantumStep {
            note: String::new(),
            ..step.clone()
        };
        let wide = bare.reach(hand, placed).left;
        let rect = [x - wide, top - half, 2.0 * wide, bottom - top + 2.0 * half];
        hand.pen.rect(rect, 3.0, boxed(step.tone));
        let through = self.draw_through(hand, places, placed, wide);
        let y = places.free(placed, &through, h);
        debug_assert!(w <= 2.0 * wide);
        hand.write([x, y], Anchor::Middle, &step.name, Type::Label, step.tone);
        for (texts, side, anchor) in [
            (&step.inputs, space.related - wide, Anchor::Start),
            (&step.outputs, wide - space.related, Anchor::End),
        ] {
            for (text, row) in texts.iter().zip(&placed.on) {
                let at = [x + side, places.rows[*row]];
                hand.write(at, anchor, text, Type::Small, step.tone);
            }
        }
    }

    /// Wires between those of a box that it leaves alone run through it. Gives their rows.
    fn draw_through(
        &self,
        hand: &mut Hand<'_, '_>,
        places: &Places,
        placed: &Placed,
        wide: f32,
    ) -> Vec<usize> {
        let x = places.columns[placed.column];
        let [first, last] = placed.own();
        let carries = |row: usize| self.plan.carries(row, placed.column);
        let through: Vec<_> = (first..=last)
            .filter(|row| !placed.on.contains(row) && carries(*row) != Carries::Nothing)
            .collect();
        for row in &through {
            let y = places.rows[*row];
            let bits = carries(*row) == Carries::Bits;
            hand.lead([x - wide, y], [x + wide, y], bits, Tone::Ink);
        }
        through
    }

    fn draw_frames(&self, hand: &mut Hand<'_, '_>, places: &Places) {
        for (at, (frame, framed)) in self.frames.iter().zip(&self.plan.frames).enumerate() {
            let rect = places.frame(at, framed);
            let stroke = Stroke::new(frame.tone, Weight::Line);
            let area = Paint::clear(frame.tone, 0.06).with(stroke);
            hand.pen.rect(rect, 6.0, area);
        }
    }

    fn draw_brackets(&self, hand: &mut Hand<'_, '_>, places: &Places) {
        let space = hand.pen.spacing();
        let line = Stroke::new(Tone::Ink, Weight::Line);
        // Short ones stand next to the wires, and longer ones around them.
        let mut order: Vec<_> = self.brackets.iter().collect();
        order.sort_by_key(|(_, [first, last])| last - first);
        let mut stand: Vec<(bool, [usize; 2], f32)> = Vec::with_capacity(order.len());
        for (bracket, [first, last]) in order {
            // Behind the texts of its own wires only.
            let own = self.wires[*first..=*last].iter();
            let widths = own.map(|wire| {
                let text = if bracket.after { &wire.end } else { &wire.name };
                hand.size(text, Type::Label)[0]
            });
            let widest = widths.fold(0.0, f32::max);
            let away = space.control
                + if widest > 0.0 {
                    widest + space.control
                } else {
                    0.0
                };
            let others = stand.iter().filter(|(after, rows, _)| {
                *after == bracket.after && rows[0] <= *last && *first <= rows[1]
            });
            let away = others.fold(away, |away, (_, _, end)| away.max(*end));
            let [name, _] = hand.size(&bracket.name, Type::Label);
            let end = away + BRACKET + space.control + name + space.related;
            stand.push((bracket.after, [*first, *last], end));
            let (x, out) = if bracket.after {
                (places.end + away, 1.0)
            } else {
                (places.start - away, -1.0)
            };
            let [top, bottom] = [places.rows[*first], places.rows[*last]];
            let (top, bottom) = (top - space.related, bottom + space.related);
            let middle = f32::midpoint(top, bottom);
            let half = out * BRACKET / 2.0;
            for end in [top, bottom] {
                // Each half bends out, runs along and bends into the point in the middle.
                let turn = (BRACKET / 2.0).copysign(middle - end);
                let spine = x + half;
                let mut points = bezier(
                    [x, end],
                    [x + half * 0.9, end],
                    [spine, end + turn * 0.4],
                    [spine, end + turn],
                );
                points.extend(bezier(
                    [spine, middle - turn],
                    [spine, middle - turn * 0.4],
                    [spine + half * 0.2, middle],
                    [spine + half, middle],
                ));
                hand.pen.line(points, line);
            }
            let anchor = if bracket.after {
                Anchor::Right
            } else {
                Anchor::Left
            };
            let at = [x + 2.0 * half, middle];
            hand.write(at, anchor, &bracket.name, Type::Label, Tone::Ink);
        }
    }

    /// The names of wires as a voice reads them, for a sentence.
    fn listed(&self, hand: &Hand<'_, '_>, rows: impl Iterator<Item = usize>) -> String {
        let mut names: Vec<String> = Vec::new();
        let mut more = 0;
        for row in rows {
            if names.len() < MOST_NAMED {
                names.push(self.wire_name(hand, row));
            } else {
                more += 1;
            }
        }
        joined(hand, &names, more)
    }

    fn wire_name(&self, hand: &Hand<'_, '_>, row: usize) -> String {
        let wire = &self.wires[row];
        if wire.omitted {
            return hand.pen.words("Wires left out", &[]);
        }
        let number = hand.pen.number((row + 1) as f64, 0);
        if wire.name.is_empty() {
            return hand.pen.words("Wire {number}", &[("number", &number)]);
        }
        let name = wire.name.clone();
        // Several wires often begin in the same state; then its number tells which one it is.
        let same = |other: &&super::QuantumWire| other.name == wire.name;
        if self.wires.iter().filter(same).count() > 1 {
            let values = [("name", name.as_str()), ("number", number.as_str())];
            return hand.pen.words("{name} on wire {number}", &values);
        }
        name
    }

    fn step_name(&self, hand: &Hand<'_, '_>, step: &QuantumStep) -> String {
        if step.name.is_empty() {
            hand.pen.words(kind(step.act), &[])
        } else {
            step.name.clone()
        }
    }

    fn say_wires(&self, hand: &mut Hand<'_, '_>, places: &Places) {
        let mut acting: Vec<Vec<usize>> = vec![Vec::new(); self.wires.len()];
        for (at, placed) in self.plan.steps.iter().enumerate() {
            let controls = placed.controls.iter().map(|(row, _)| *row);
            for row in placed.on.iter().copied().chain(controls).chain(placed.into) {
                acting[row].push(at);
            }
        }
        for (row, wire) in self.wires.iter().enumerate() {
            let carries = match self.plan.start(row) {
                Carries::Qubits => "carries a qubit",
                Carries::Bits => "carries a classical bit",
                Carries::Nothing => "begins with a prepared state",
            };
            let mut said = Vec::new();
            if !wire.omitted {
                said.push(hand.pen.words(carries, &[]));
            }
            if !wire.many.is_empty() {
                let count = wire.many.clone();
                said.push(hand.pen.words("{count} wires", &[("count", &count)]));
            }
            let steps = acting[row].iter().take(MOST_NAMED);
            let names: Vec<_> = steps
                .map(|at| self.step_name(hand, &self.steps[*at]))
                .collect();
            if !names.is_empty() {
                let names = joined(hand, &names, acting[row].len() - names.len());
                said.push(hand.pen.words("runs through {names}", &[("names", &names)]));
            }
            if !wire.end.is_empty() {
                let state = wire.end.clone();
                said.push(hand.pen.words("ends as {state}", &[("state", &state)]));
            }
            let y = places.rows[row];
            let area = Area::Along(vec![[places.start, y], [places.end, y]]);
            let name = self.wire_name(hand, row);
            hand.pen.part(&wire.id, name, said.join("; "), area);
        }
    }

    fn say_step(&self, hand: &mut Hand<'_, '_>, places: &Places, at: usize) {
        let (step, placed) = (&self.steps[at], &self.plan.steps[at]);
        let mut said = Vec::new();
        if !step.name.is_empty() {
            said.push(hand.pen.words(kind(step.act), &[]));
        }
        let mut names = |words: &str, rows: &mut dyn Iterator<Item = usize>| {
            let names = self.listed(hand, rows);
            if !names.is_empty() {
                said.push(hand.pen.words(words, &[("names", &names)]));
            }
        };
        names("acts on {names}", &mut placed.on.iter().copied());
        for (words, one) in [("where {names} is 1", true), ("where {names} is 0", false)] {
            let rows = placed.controls.iter().filter(|(_, own)| *own == one);
            names(words, &mut rows.map(|(row, _)| *row));
        }
        names("result goes to {names}", &mut placed.into.into_iter());
        if !step.note.is_empty() {
            said.push(step.note.clone());
        }
        if !step.act.is_across() {
            let number = hand.pen.number((placed.column + 1) as f64, 0);
            said.push(hand.pen.words("column {number}", &[("number", &number)]));
        }
        let x = places.columns[placed.column];
        let reach = places.reach[at];
        let area = if step.act == Act::Slice {
            Area::Along(vec![[x, places.top], [x, places.bottom]])
        } else {
            let [first, last] = placed.rows.map(|row| places.rows[row]);
            // A dot alone is small, but its line and its wires are easy to hit.
            let [left, right] = [reach.left, reach.right].map(|side| side.max(RING));
            let [above, below] = [reach.above, reach.below].map(|side| side.max(RING));
            let h = last - first + above + below;
            Area::Rect([x - left, first - above, left + right, h])
        };
        let name = self.step_name(hand, step);
        hand.pen.part(&step.id, name, said.join("; "), area);
    }
}

impl Places {
    /// The middle of a box, or the place nearest to it where no wire runs through what is `high`.
    fn free(&self, placed: &Placed, through: &[usize], high: f32) -> f32 {
        let [first, last] = placed.own();
        let middle = f32::midpoint(self.rows[first], self.rows[last]);
        let crossed = |y: f32| {
            let near = |row: &usize| (self.rows[*row] - y).abs() < high / 2.0 + 2.0;
            through.iter().any(near)
        };
        if !crossed(middle) {
            return middle;
        }
        let between = (first..last).map(|row| f32::midpoint(self.rows[row], self.rows[row + 1]));
        let own = placed.on.iter().map(|row| self.rows[*row]);
        let free = between.chain(own).filter(|y| !crossed(*y));
        let nearer = |a: &f32, b: &f32| (a - middle).abs().total_cmp(&(b - middle).abs());
        free.min_by(nearer).unwrap_or(middle)
    }

    fn frame(&self, at: usize, framed: &Framed) -> [f32; 4] {
        let [left, right] = self.frames[at];
        let [first, last] = framed.rows.map(|row| self.rows[row]);
        let [above, below] = self.frame_ends[at];
        [
            left,
            first - above,
            right - left,
            last - first + above + below,
        ]
    }
}

/// The box of a gate: calm, so that the names and dots come first.
fn boxed(tone: Tone) -> Paint {
    let outline = Stroke::new(tone, Weight::Outline);
    if tone == Tone::Ink {
        Paint::plain(outline)
    } else {
        Paint::node(tone)
    }
}

/// Names for a sentence, and how many more there are.
fn joined(hand: &Hand<'_, '_>, names: &[String], more: usize) -> String {
    let names = names.join(", ");
    if more == 0 {
        return names;
    }
    let count = hand.pen.number(more as f64, 0);
    let values = [("names", names.as_str()), ("count", count.as_str())];
    hand.pen.words("{names} and {count} more", &values)
}

impl Picture for QuantumCircuit {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let hand = &mut Hand {
            pen,
            formulas: self.formulas,
        };
        if self.formulas {
            hand.pen.formulas_in_names();
        }
        let real = || self.wires.iter().filter(|wire| !wire.omitted);
        let bits = real().filter(|wire| wire.start == Carries::Bits).count();
        let steps = self.steps.iter().filter(|step| !step.act.is_across());
        let counts = [real().count() - bits, bits, steps.count()];
        let [qubits, bits, steps] = counts.map(|count| hand.pen.number(count as f64, 0));
        let values = [("qubits", &*qubits), ("bits", &*bits), ("steps", &*steps)];
        let words = "Qubits: {qubits}, bits: {bits}, steps: {steps}";
        let words = hand.pen.words(words, &values);
        hand.pen.summarize(words);

        let places = self.places(hand);
        self.draw_frames(hand, &places);
        for (step, placed) in self.steps.iter().zip(&self.plan.steps) {
            if step.act == Act::Slice {
                let x = places.columns[placed.column];
                let ends = [[x, places.top], [x, places.bottom]];
                let tone = if step.tone == Tone::Ink {
                    Tone::Quiet
                } else {
                    step.tone
                };
                let dashed = Stroke::new(tone, Weight::Line).dash(Dash::Dashed);
                hand.pen.line(ends, dashed);
                hand.write(ends[0], Anchor::Above, &step.name, Type::Small, tone);
            }
        }
        self.draw_wires(hand, &places);
        self.draw_brackets(hand, &places);
        for at in 0..self.steps.len() {
            self.draw_joint(hand, &places, at);
            self.draw_step(hand, &places, at);
        }
        for (at, (frame, framed)) in self.frames.iter().zip(&self.plan.frames).enumerate() {
            let [x, y, w, _] = places.frame(at, framed);
            let middle = [x + w / 2.0, y];
            hand.write(middle, Anchor::Above, &frame.name, Type::Small, frame.tone);
        }

        self.say_wires(hand, &places);
        for (at, (frame, framed)) in self.frames.iter().zip(&self.plan.frames).enumerate() {
            let name = if frame.name.is_empty() {
                hand.pen.words("Frame", &[])
            } else {
                frame.name.clone()
            };
            let inside = framed.steps[0]..=framed.steps[1];
            let count = inside.filter(|at| !self.steps[*at].act.is_across()).count();
            let count = hand.pen.number(count as f64, 0);
            let detail = hand.pen.words("frames {count} steps", &[("count", &count)]);
            let area = Area::Rect(places.frame(at, framed));
            hand.pen.part(&frame.id, name, detail, area);
        }
        for at in 0..self.steps.len() {
            self.say_step(hand, &places, at);
        }
    }
}
