//! The signs for how a note is played: arcs, slides, bent strings and waves.

use super::super::tab::{TabNote, Touch};
use super::systems::sign;
use super::{Metrics, Part, Pen, Role};

/// A note in its place on a line.
pub(super) struct Seen<'a> {
    pub(super) note: &'a TabNote,
    /// The middle of its number.
    pub(super) x: f32,
    pub(super) y: f32,
    /// Half the width of its number.
    pub(super) half: f32,
    /// The room between its number and the next beat.
    pub(super) room: f32,
}

pub(super) struct Marks<'p> {
    pub(super) pen: &'p mut Pen,
    pub(super) m: Metrics,
    /// The highest string.
    pub(super) top: f32,
    /// Where the line ends.
    pub(super) end: f32,
    /// Where something stands on each string.
    pub(super) cuts: Vec<Vec<[f32; 2]>>,
}

/// Points on a curve that leaves `from` toward `by` and ends at `to`.
fn curve(from: [f32; 2], by: [f32; 2], to: [f32; 2]) -> Vec<[f32; 2]> {
    let at = |n: u8| {
        let t = f32::from(n) / 16.0;
        let mix =
            |i: usize| (1.0 - t).powi(2) * from[i] + 2.0 * t * (1.0 - t) * by[i] + t * t * to[i];
        [mix(0), mix(1)]
    };
    (0..=16).map(at).collect()
}

/// Quarter tones as players write them: `full` for a whole tone would need a language.
fn bend(quarters: u8) -> String {
    let (whole, rest) = (quarters / 4, quarters % 4);
    let rest = ["", "¼", "½", "¾"][usize::from(rest)];
    if whole == 0 {
        rest.to_owned()
    } else {
        format!("{whole}{rest}")
    }
}

impl Marks<'_> {
    /// Whether a sign of the note stands over the lines.
    pub(super) fn above(note: &TabNote) -> bool {
        let over = |touch: &Touch| {
            matches!(
                touch,
                Touch::Hammer | Touch::Pull | Touch::Bend(_) | Touch::Release | Touch::Tap
            )
        };
        note.touches.iter().any(over)
    }

    pub(super) fn notes(&mut self, seen: &[Seen<'_>]) {
        let mut letters: Vec<(f32, String)> = Vec::new();
        for (at, own) in seen.iter().enumerate() {
            let place = [own.x, own.y];
            let words = sign(own.note);
            self.pen.words(place, words, self.m.size, Role::Note);
            let half = own.half + 0.15 * self.m.size;
            self.cut(own, [own.x - half, own.x + half]);
            let later = seen[at + 1..].iter();
            let next = later
                .take_while(|next| next.x < own.x + 40.0 * self.m.size)
                .find(|next| next.note.string == own.note.string);
            self.touches(own, next, &mut letters);
        }
        // Notes on several strings that are played the same way share one letter.
        letters.sort_by(|a, b| a.0.total_cmp(&b.0));
        letters.dedup_by(|a, b| a.1 == b.1 && (a.0 - b.0).abs() < 0.5 * self.m.size);
        let y = self.top - 0.7 * self.m.size - 0.7 * self.m.small;
        // Where the letter before it ends: two of different strings may want the same place.
        let mut ended = f32::NEG_INFINITY;
        for (x, words) in letters {
            let half =
                0.35 * self.m.small * f32::from(u8::try_from(words.chars().count()).unwrap_or(1));
            let x = x.max(ended + half + 0.3 * self.m.small);
            ended = x + half;
            self.pen.words([x, y], words, self.m.small, Role::Quiet);
        }
    }

    fn cut(&mut self, own: &Seen<'_>, place: [f32; 2]) {
        if let Some(cuts) = self.cuts.get_mut(own.note.string - 1) {
            cuts.push(place);
        }
    }

    fn touches(
        &mut self,
        own: &Seen<'_>,
        next: Option<&Seen<'_>>,
        letters: &mut Vec<(f32, String)>,
    ) {
        let size = self.m.size;
        let gap = 0.25 * size;
        // Where the next sign on the string begins.
        let mut x = own.x + own.half + gap;
        for touch in &own.note.touches {
            match *touch {
                Touch::Hammer | Touch::Pull => {
                    let to = next.map_or(self.end, |next| next.x);
                    let (from, y) = ([own.x, own.y - 0.55 * size], own.y - 0.55 * size);
                    let middle = f32::midpoint(own.x, to);
                    let arc = curve(from, [middle, y - 0.7 * size], [to, y]);
                    self.pen.line(arc, self.m.line, Role::Note);
                    let letter = if *touch == Touch::Hammer { "H" } else { "P" };
                    letters.push((middle, letter.to_owned()));
                }
                Touch::Slide { up } => {
                    let to = next.map_or(x + 1.2 * size, |n| n.x - n.half - gap);
                    self.slide(own, [x, to.max(x + 0.5 * size)], up);
                    x = to;
                }
                Touch::SlideIn { up } => {
                    let to = own.x - own.half - gap;
                    self.slide(own, [to - 0.8 * size, to], up);
                }
                Touch::Bend(quarters) => {
                    letters.push((x + 0.9 * size, bend(quarters)));
                    x = self.bent(own.y, x, true);
                }
                Touch::Release => {
                    if !own.note.touches.iter().any(|t| matches!(t, Touch::Bend(_))) {
                        letters.push((x, "R".to_owned()));
                    }
                    x = self.bent(own.y, x, false);
                }
                Touch::Vibrato => {
                    let room = own.x + own.half + own.room - 2.0 * gap - x;
                    let to = x + room.clamp(1.2 * size, 3.0 * size);
                    self.wave(own, [x, to]);
                    x = to;
                }
                Touch::Tap => letters.push((own.x, "T".to_owned())),
                Touch::Harmonic | Touch::Ghost => {}
            }
        }
    }

    fn slide(&mut self, own: &Seen<'_>, [from, to]: [f32; 2], up: bool) {
        let rise = 0.28 * self.m.size * if up { 1.0 } else { -1.0 };
        let ends = [[from, own.y + rise], [to, own.y - rise]];
        self.pen.line(ends, self.m.line, Role::Note);
        self.cut(own, [from - 1.0, to + 1.0]);
    }

    /// The way of a bent string up to above the lines, or back down. Gives where it ends.
    fn bent(&mut self, y: f32, x: f32, up: bool) -> f32 {
        let size = self.m.size;
        let high = self.top - 0.6 * size;
        let to = x + 0.9 * size;
        let (long, half) = (0.5 * size, 0.2 * size);
        let (from, by, tip, back) = if up {
            ([x, y], [to, y], [to, high], high + long)
        } else {
            let low = y - 0.35 * size;
            ([x, high], [to, high], [to, low], low - long)
        };
        let way = curve(from, by, [to, f32::midpoint(tip[1], back)]);
        self.pen.line(way, self.m.line, Role::Note);
        let head = vec![tip, [to + half, back], [to - half, back]];
        self.pen.parts.push(Part::Area(head, Role::Note));
        to + if up { 0.0 } else { 0.4 * size }
    }

    fn wave(&mut self, own: &Seen<'_>, [from, to]: [f32; 2]) {
        let size = self.m.size;
        let long = 0.55 * size;
        let count = ((to - from) / long).round().max(1.0);
        let steps = 12.0 * count;
        let points = std::iter::successors(Some(0.0_f32), |n| Some(n + 1.0));
        let points = points.take_while(|n| *n <= steps).map(|n| {
            let turn = n / 12.0 * std::f32::consts::TAU;
            [
                from + (to - from) * n / steps,
                own.y - 0.17 * size * turn.sin(),
            ]
        });
        let points: Vec<_> = points.collect();
        self.pen.line(points, self.m.line, Role::Note);
        self.cut(own, [from - 1.0, to + 1.0]);
    }
}
