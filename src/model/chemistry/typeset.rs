//! The setting of formulas and reactions in lines, and their plain text.

use super::equation::{ArrowKind, Part};
use super::letters::{Level, Run, set};
use super::place::Point;
use super::sketch::{CAPITAL, Ink, Line, MIDDLE, Measure, Patch, SMALL, Sketch};
use super::structure::Order;

/// The room of a plus sign and of an arrow on each side, between substances, and behind an
/// amount, in sizes of the letters.
const PLUS: f32 = 0.28;
const ARROW: f32 = 0.4;
const WIDE: f32 = 0.5;
const THIN: f32 = 0.16;
/// The least length of an arrow.
const LEAST: f32 = 2.2;
/// The width of lines, as in structures.
const WIDTH: f32 = 0.085;

/// The height of the axis on which arrows, bonds and plus signs stand, above the baseline.
fn axis(size: f32) -> f32 {
    CAPITAL * size / 2.0
}

/// A size of letters that can be drawn.
pub(super) fn sound(size: f32) -> f32 {
    if size.is_finite() {
        size.clamp(1.0, 400.0)
    } else {
        14.0
    }
}

struct Row<'a> {
    out: Sketch,
    x: f32,
    size: f32,
    measure: Measure<'a>,
}

pub(super) fn draw(parts: &[Part], size: f32, measure: Measure<'_>) -> Sketch {
    let mut row = Row::new(size, measure);
    parts.iter().for_each(|part| row.part(part));
    row.done()
}

pub(super) fn draw_within(parts: &[Part], width: f32, size: f32, measure: Measure<'_>) -> Sketch {
    let whole = draw(parts, size, measure);
    if whole.size[0] <= width {
        return whole;
    }
    // Pieces that stay together: each begins with a plus sign or an arrow.
    let starts = |p: &Part| matches!(p, Part::Plus | Part::Arrow { .. });
    let mut pieces: Vec<Vec<Part>> = vec![Vec::new()];
    for part in parts {
        if starts(part) && pieces.last().is_some_and(|p| !p.is_empty()) {
            pieces.push(Vec::new());
        }
        if let Some(last) = pieces.last_mut() {
            last.push(part.clone());
        }
    }
    let mut lines: Vec<Vec<Part>> = Vec::new();
    for piece in pieces {
        if let Some(last) = lines.last_mut() {
            let mut longer = last.clone();
            longer.extend(piece.iter().cloned());
            if draw(&longer, size, measure).size[0] <= width {
                *last = longer;
                continue;
            }
        }
        lines.push(piece);
    }
    let mut out = Sketch::default();
    let mut below = 0.0;
    for (number, line) in lines.iter().enumerate() {
        let mut row = draw(line, size, measure);
        let top = if number == 0 {
            0.0
        } else {
            // Labels on arrows need room above the line.
            (below + 0.55 * size).max(out.size[1] + 0.35 * size)
        };
        if number == 0 {
            out.baseline = row.baseline;
        }
        let shift = top;
        row.shift([0.0, shift]);
        below = shift + row.size[1];
        out.size = [out.size[0].max(row.size[0]), below];
        out.lines.extend(row.lines);
        out.patches.extend(row.patches);
        out.words.extend(row.words);
    }
    out
}

impl<'a> Row<'a> {
    fn new(size: f32, measure: Measure<'a>) -> Row<'a> {
        let size = sound(size);
        Row {
            out: Sketch::default(),
            x: 0.0,
            size,
            measure,
        }
    }

    /// The row with the place of its letters: at least as high as a line of text.
    fn done(mut self) -> Sketch {
        let [_, top, right, bottom] = self.out.bounds();
        let size = self.size;
        // The middle of a line of text and its half height, so that rows of plain letters are alike.
        let top = top.min(-(MIDDLE + 0.6) * size);
        let bottom = bottom.max((0.6 - MIDDLE) * size);
        self.out.shift([0.0, -top]);
        self.out.baseline = -top;
        self.out.size = [self.x.max(right), bottom - top];
        self.out
    }

    fn run(&mut self, run: &Run) {
        let (words, width) = set(
            std::slice::from_ref(run),
            self.size,
            Ink::Text,
            self.measure,
        );
        for mut word in words {
            word.at[0] += self.x;
            self.out.words.push(word);
        }
        self.x += width;
    }

    fn line(&mut self, points: Vec<Point>, dashed: bool) {
        let width = WIDTH * self.size;
        self.out.lines.push(Line {
            points,
            width,
            dashed,
        });
    }

    fn part(&mut self, part: &Part) {
        let size = self.size;
        match part {
            Part::Text(run) => self.run(run),
            Part::Thin => self.x += THIN * size,
            Part::Wide => self.x += WIDE * size,
            Part::Plus => {
                self.x += PLUS * size;
                self.run(&Run::new("+", Level::Line));
                self.x += PLUS * size;
            }
            Part::Before { above, below } => self.before(above, below),
            Part::Bond(order, weak) => self.bond(*order, *weak),
            Part::Share([above, below]) => self.share(above, below),
            Part::Arrow { kind, above, below } => self.arrow(*kind, above, below),
        }
    }

    /// Mass and number of protons above each other, close to the element.
    fn before(&mut self, above: &[Run], below: &[Run]) {
        let raised = |runs: &[Run], level: Level| {
            let runs = runs.iter().map(|r| Run { level, ..r.clone() });
            set(
                &runs.collect::<Vec<_>>(),
                self.size,
                Ink::Text,
                self.measure,
            )
        };
        let parts = [raised(above, Level::Above), raised(below, Level::Below)];
        let wide = parts[0].1.max(parts[1].1);
        for (words, width) in parts {
            for mut word in words {
                word.at[0] += self.x + wide - width;
                self.out.words.push(word);
            }
        }
        self.x += wide + 0.04 * self.size;
    }

    fn bond(&mut self, order: Order, weak: bool) {
        let size = self.size;
        let (from, to) = (self.x + 0.1 * size, self.x + 0.72 * size);
        let gap = 0.17 * size;
        let offsets: &[f32] = match order {
            Order::Double => &[-0.5, 0.5],
            Order::Triple => &[-1.0, 0.0, 1.0],
            _ => &[0.0],
        };
        for off in offsets {
            let y = off * gap - axis(size);
            self.line(vec![[from, y], [to, y]], weak);
        }
        self.x += 0.82 * size;
    }

    fn share(&mut self, above: &str, below: &str) {
        let small = SMALL * self.size;
        let widths = [above, below].map(|t| (self.measure)(t, small, false));
        let wide = widths[0].max(widths[1]);
        let y = -axis(self.size);
        // The numbers keep the same distance to the line between them.
        let places = [y - 0.16 * self.size, y + 0.16 * self.size + CAPITAL * small];
        for ((text, width), y) in [above, below].iter().zip(widths).zip(places) {
            self.out.words.push(super::Word {
                text: (*text).to_owned(),
                at: [self.x + (wide - width) / 2.0, y],
                width,
                size: small,
                italic: false,
                ink: Ink::Text,
            });
        }
        self.line(vec![[self.x, y], [self.x + wide, y]], false);
        self.x += wide;
    }

    fn arrow(&mut self, kind: ArrowKind, above: &[Part], below: &[Part]) {
        let size = self.size;
        let labels = [above, below].map(|parts| draw(parts, SMALL * size, self.measure));
        let need = labels[0].size[0].max(labels[1].size[0]);
        let long = (need + 0.9 * size).max(LEAST * size);
        if self.x > 0.0 {
            self.x += ARROW * size;
        }
        let y = -axis(size);
        let (from, to) = (self.x, self.x + long);
        shaft(&mut self.out, kind, [from, to], y, size);
        let half = match kind {
            ArrowKind::Forward | ArrowKind::Back | ArrowKind::Resonance => 0.12,
            _ => 0.3,
        };
        let [mut over, mut under] = labels;
        let places = [
            y - half * size - over.size[1] - 0.06 * size,
            y + half * size - 0.02 * size,
        ];
        for (label, y) in [&mut over, &mut under].into_iter().zip(places) {
            // Letters without a drawing would only add room.
            if label.size[0] > 0.0 {
                label.shift([from + (long - label.size[0]) / 2.0, y]);
                self.out.words.append(&mut label.words);
                self.out.lines.append(&mut label.lines);
                self.out.patches.append(&mut label.patches);
            }
        }
        self.x = to + ARROW * size;
    }
}

/// The lines and tips of an arrow from `from` to `to` at the height `y`.
pub(super) fn shaft(out: &mut Sketch, kind: ArrowKind, [from, to]: [f32; 2], y: f32, size: f32) {
    let width = WIDTH * size;
    // The tips that all diagrams of this library have.
    let long = 3.0 / 14.0 * size + 4.0 * width;
    let mut line = |from: f32, to: f32, y: f32| {
        out.lines.push(Line {
            points: vec![[from, y], [to, y]],
            width,
            dashed: false,
        });
    };
    let mut tips: Vec<Patch> = Vec::new();
    // `side` is 0 for a whole tip, -1 for its upper half and 1 for its lower one.
    let mut tip = |x: f32, way: f32, y: f32, side: f32| {
        let back = x - way * long;
        let notch = x - way * long * 0.675;
        let half = 0.375 * long;
        if side == 0.0 {
            tips.push(Patch(vec![[x, y], [back, y - half], [notch, y]]));
            tips.push(Patch(vec![[x, y], [back, y + half], [notch, y]]));
        } else {
            let edge = y - side * width / 2.0;
            tips.push(Patch(vec![
                [x, edge],
                [back, y + side * half * 1.15],
                [notch, edge],
            ]));
        }
    };
    let inset = long * 0.6;
    let apart = 0.13 * size;
    match kind {
        ArrowKind::Forward => {
            line(from, to - inset, y);
            tip(to, 1.0, y, 0.0);
        }
        ArrowKind::Back => {
            line(from + inset, to, y);
            tip(from, -1.0, y, 0.0);
        }
        ArrowKind::Resonance => {
            line(from + inset, to - inset, y);
            tip(to, 1.0, y, 0.0);
            tip(from, -1.0, y, 0.0);
        }
        ArrowKind::Both => {
            line(from, to - inset, y - 1.3 * apart);
            line(from + inset, to, y + 1.3 * apart);
            tip(to, 1.0, y - 1.3 * apart, 0.0);
            tip(from, -1.0, y + 1.3 * apart, 0.0);
        }
        ArrowKind::Balance | ArrowKind::MostlyForward | ArrowKind::MostlyBack => {
            let short = 0.2 * (to - from);
            let (right, left) = match kind {
                ArrowKind::MostlyForward => (0.0, short),
                ArrowKind::MostlyBack => (short, 0.0),
                _ => (0.0, 0.0),
            };
            let (above, below) = (y - apart, y + apart);
            line(from + right, to - right - width / 2.0, above);
            line(from + left + width / 2.0, to - left, below);
            tip(to - right, 1.0, above, -1.0);
            tip(from + left, -1.0, below, 1.0);
        }
    }
    out.patches.append(&mut tips);
}

/// Digits and signs that Unicode has raised or lowered.
fn moved(text: &str, level: Level) -> String {
    let (from, to) = match level {
        Level::Line => return text.to_owned(),
        Level::Below => ("0123456789+\u{2212}()nx", "₀₁₂₃₄₅₆₇₈₉₊₋₍₎ₙₓ"),
        Level::Above => ("0123456789+\u{2212}()n•", "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁽⁾ⁿ•"),
    };
    let sign = |c: char| {
        from.chars()
            .position(|f| f == c)
            .and_then(|at| to.chars().nth(at))
    };
    let all: Option<String> = text.chars().map(sign).collect();
    all.unwrap_or_else(|| {
        let mark = if level == Level::Below { '_' } else { '^' };
        // Brackets keep the end of several letters apart from what follows them.
        if text.chars().nth(1).is_some() {
            format!("{mark}({text})")
        } else {
            format!("{mark}{text}")
        }
    })
}

pub(super) fn text(parts: &[Part]) -> String {
    let mut out = String::new();
    let joined = |runs: &[Run], level| {
        runs.iter()
            .map(|r| moved(&r.text, level))
            .collect::<String>()
    };
    for part in parts {
        match part {
            Part::Text(run) => out.push_str(&moved(&run.text, run.level)),
            Part::Before { above, below } => {
                out.push_str(&joined(above, Level::Above));
                out.push_str(&joined(below, Level::Below));
            }
            Part::Bond(order, _) => out.push(match order {
                Order::Double => '=',
                Order::Triple => '≡',
                _ => '–',
            }),
            Part::Share([above, below]) => {
                out.push_str(above);
                out.push('/');
                out.push_str(below);
            }
            Part::Plus => out.push_str(" + "),
            Part::Thin | Part::Wide => out.push(' '),
            Part::Arrow { kind, above, below } => {
                out.push(' ');
                out.push(match kind {
                    ArrowKind::Forward => '→',
                    ArrowKind::Back => '←',
                    ArrowKind::Resonance => '↔',
                    ArrowKind::Both => '⇄',
                    _ => '⇌',
                });
                let labels = [above, below].map(|l| text(l));
                let labels: Vec<String> = labels.into_iter().filter(|l| !l.is_empty()).collect();
                if !labels.is_empty() {
                    out.push_str(&format!(" ({})", labels.join(", ")));
                }
                out.push(' ');
            }
        }
    }
    out.split(' ')
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
