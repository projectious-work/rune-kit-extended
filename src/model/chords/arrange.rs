//! Where the lines, dots and numbers of a fingering and of a tablature stand.

mod marks;
mod systems;

pub(crate) use systems::systems;

use super::fingering::SPAN;
use super::{Fingering, Stop};

/// What a part of a drawing is, from which the view takes its color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    /// The ground below the beat that sounds now.
    Current,
    /// A string.
    Strand,
    /// A fret, the line between two bars, or the way of a slide.
    Edge,
    /// A note or a finger.
    Note,
    /// On a finger.
    OnNote,
    /// Quiet words, such as the name of a string.
    Quiet,
    /// The words over a beat.
    Over,
}

/// One part of a drawing, in points from its upper left corner.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Part {
    /// A line through points, and its width.
    Line(Vec<[f32; 2]>, f32, Role),
    /// An area between corners.
    Area(Vec<[f32; 2]>, Role),
    /// A rectangle `[left, top, width, height]` with round corners of this radius.
    Round([f32; 4], f32, Role),
    /// Words around their middle, and their size.
    Words([f32; 2], String, f32, Role),
}

/// Lines, areas and words, and how large all of it is.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Sheet {
    pub(crate) size: [f32; 2],
    pub(crate) parts: Vec<Part>,
}

/// Gives the width of words of a size.
pub(crate) type Letters<'a> = &'a dyn Fn(&str, f32) -> f32;

/// The sizes that a drawing is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Metrics {
    /// The size of running text, from which all distances follow.
    pub(crate) size: f32,
    /// The size of quiet words.
    pub(crate) small: f32,
    /// The width of a string.
    pub(crate) fine: f32,
    /// The width of a line that is read, such as an arc.
    pub(crate) line: f32,
    /// The width of a line that ends something.
    pub(crate) strong: f32,
}

/// Adds parts to a sheet.
pub(crate) struct Pen {
    pub(crate) parts: Vec<Part>,
}

impl Pen {
    fn line(&mut self, points: impl Into<Vec<[f32; 2]>>, width: f32, role: Role) {
        self.parts.push(Part::Line(points.into(), width, role));
    }

    fn words(&mut self, at: [f32; 2], words: impl Into<String>, size: f32, role: Role) {
        self.parts.push(Part::Words(at, words.into(), size, role));
    }

    /// A round dot.
    fn dot(&mut self, [x, y]: [f32; 2], radius: f32, role: Role) {
        let rect = [x - radius, y - radius, 2.0 * radius, 2.0 * radius];
        self.parts.push(Part::Round(rect, radius, role));
    }
}

/// The least number of frets that a picture shows, so that all have the same height.
const FRETS: u8 = 4;

#[allow(clippy::cast_precision_loss)] // A few strings and beats.
fn float(count: usize) -> f32 {
    count as f32
}

/// Points on a circle.
fn circle([x, y]: [f32; 2], radius: f32) -> Vec<[f32; 2]> {
    let turns = (0..=24_u8).map(|n| f32::from(n) / 24.0 * std::f32::consts::TAU);
    turns
        .map(|turn| [x + radius * turn.cos(), y + radius * turn.sin()])
        .collect()
}

/// A picture of the strings from above, the lowest one at the left, with the fingers as dots.
///
/// `names` stand below the strings. For left hands the lowest string stands at the right.
pub(crate) fn diagram(
    fingering: &Fingering,
    names: &[String],
    left_handed: bool,
    metrics: Metrics,
) -> Sheet {
    let count = fingering.stops().len();
    let (across, down) = (metrics.size * 1.2, metrics.size * 1.5);
    let side = metrics.size * 1.7;
    let radius = metrics.size * 0.52;
    let sign = metrics.size * 0.28;
    let top = metrics.size * 1.2;
    let [low, high] = fingering.frets().unwrap_or([1, 1]);
    let first = if high <= FRETS { 1 } else { low };
    let rows = (high - first + 1).clamp(FRETS, SPAN.max(FRETS));
    let wide = float(count - 1) * across;
    let bottom = top + f32::from(rows) * down;
    let x = |string: usize| {
        let place = if left_handed {
            count - 1 - string
        } else {
            string
        };
        side + float(place) * across
    };
    let y = |fret: u8| top + (f32::from(fret - first) + 0.5) * down;
    let mut pen = Pen { parts: Vec::new() };
    for row in 0..=rows {
        let y = top + f32::from(row) * down;
        // Lines meet in the corners without a gap.
        let ends = [[side, y], [side + wide, y]];
        // The nut, where the strings begin, is a strong line.
        if row == 0 && first == 1 {
            pen.line(ends, metrics.strong, Role::Note);
        } else {
            pen.line(ends, metrics.fine, Role::Edge);
        }
    }
    for string in 0..count {
        let x = x(string);
        pen.line([[x, top], [x, bottom]], metrics.fine, Role::Edge);
    }
    if first > 1 {
        // At the outer side of the lowest string, where the hand comes from.
        let x = if left_handed {
            side + wide + side * 0.62
        } else {
            side * 0.38
        };
        pen.words([x, y(first)], first.to_string(), metrics.small, Role::Quiet);
    }
    let barres = fingering.barres();
    for barre in &barres {
        let [a, b] = barre.strings.map(x);
        let (left, right) = (a.min(b), a.max(b));
        let rect = [
            left - radius,
            y(barre.fret) - radius,
            right - left + 2.0 * radius,
            2.0 * radius,
        ];
        pen.parts.push(Part::Round(rect, radius, Role::Note));
    }
    for (string, stop) in fingering.stops().iter().enumerate() {
        let x = x(string);
        let above = top - metrics.size * 0.62;
        match *stop {
            Stop::Open => pen.line(circle([x, above], sign), metrics.line, Role::Edge),
            Stop::Muted => {
                for turn in [1.0, -1.0] {
                    let ends = [
                        [x - sign, above - turn * sign],
                        [x + sign, above + turn * sign],
                    ];
                    pen.line(ends, metrics.line, Role::Edge);
                }
            }
            Stop::Fret(fret) => {
                let place = [x, y(fret)];
                let within = barres
                    .iter()
                    .find(|b| b.fret == fret && (b.strings[0]..=b.strings[1]).contains(&string));
                if within.is_none() {
                    pen.dot(place, radius, Role::Note);
                }
                let says = within.is_none_or(|b| b.strings[0] == string);
                if let Some(finger) = fingering.finger(string).filter(|_| says) {
                    let size = metrics.size * 0.78;
                    pen.words(place, finger, size, Role::OnNote);
                }
            }
        }
    }
    let mut height = bottom + metrics.strong;
    if !names.is_empty() {
        let line = metrics.small * 1.4;
        for (string, name) in names.iter().enumerate().take(count) {
            let place = [x(string), bottom + line * 0.75];
            pen.words(place, name.clone(), metrics.small, Role::Quiet);
        }
        height = bottom + line * 1.4;
    }
    Sheet {
        size: [2.0 * side + wide, height],
        parts: pen.parts,
    }
}
