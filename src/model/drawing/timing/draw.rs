//! Puts a [`TimingDiagram`] on the sheet.

use std::cmp::Ordering;
use std::collections::HashMap;

use super::super::lines::{bezier, bow, corners, middle};
use super::super::sketch::{
    Anchor, Area, Dash, Ink, Paint, Picture, Sketch, Stroke, Tip, Tone, Type, Weight,
};
use super::{Lead, Level, Piece, TimingDiagram, TimingLink, TimingRow, TimingSignal};

/// The most levels of a signal that its words name.
const SAID: usize = 12;
/// How much of its color the area of an unknown level has.
const UNKNOWN: f32 = 0.22;
/// The widest slope of an edge, in points.
const SLOPE: f32 = 5.0;

/// All lines of signals are alike, so that one is not taken for more important than another.
fn wire() -> Stroke {
    Stroke::new(Tone::Ink, Weight::Outline)
}

/// The sizes of one drawing, in points.
#[derive(Clone, Copy)]
struct Sizes {
    /// The width of a step.
    step: f32,
    /// The height of a signal, and the room below it.
    tall: f32,
    apart: f32,
    /// Where time 0 is.
    left: f32,
    control: f32,
    related: f32,
}

impl Sizes {
    fn x(&self, time: f32) -> f32 {
        self.left + time * self.step
    }

    /// The upper and the lower line of a level whose signal begins at `top`.
    fn lines(&self, level: &Level, top: f32) -> [f32; 2] {
        let low = top + self.tall;
        match level {
            Level::High | Level::PulledUp => [top; 2],
            Level::Low | Level::PulledDown => [low; 2],
            Level::Floating => [(top + low) / 2.0; 2],
            Level::Value(..) | Level::Unknown => [top, low],
        }
    }

    /// How wide the edge between two pieces is.
    fn slope(&self, before: &Piece, after: &Piece) -> f32 {
        if after.clock || (before.level == after.level && !before.level.is_double()) {
            return 0.0;
        }
        let short = (before.to - before.from).min(after.to - after.from);
        SLOPE.min(short * self.step * 0.3)
    }

    /// How wide the edge before a piece is; 0 at the first one and after the last one.
    fn slope_at(&self, pieces: &[Piece], at: usize) -> f32 {
        let before = at.checked_sub(1).and_then(|at| pieces.get(at));
        before
            .zip(pieces.get(at))
            .map_or(0.0, |(a, b)| self.slope(a, b))
    }

    /// The middle of the edge at a time of a signal.
    fn edge(&self, signal: &TimingSignal, at: f32) -> f32 {
        let pairs = signal.pieces.windows(2);
        let met = pairs.into_iter().find(|p| (p[1].from - at).abs() < 1.0e-3);
        self.x(at) + met.map_or(0.0, |p| self.slope(&p[0], &p[1]) / 2.0)
    }
}

/// Things that would lie over each other in one strip get strips below each other.
#[derive(Default)]
struct Strips(Vec<Vec<[f32; 2]>>);

impl Strips {
    /// The strip in which this range is free.
    fn put(&mut self, [from, to]: [f32; 2]) -> usize {
        let free = |strip: &Vec<[f32; 2]>| strip.iter().all(|[a, b]| to <= *a || from >= *b);
        let at = self.0.iter().position(free).unwrap_or(self.0.len());
        if at == self.0.len() {
            self.0.push(Vec::new());
        }
        self.0[at].push([from, to]);
        at
    }
}

/// A measure with its place, below the signals that it belongs to.
struct Measured<'a> {
    link: &'a TimingLink,
    words: String,
    /// The ends, the earlier one first.
    ends: [f32; 2],
    /// The rows of the ends in the same order.
    rows: [usize; 2],
    strip: usize,
}

/// Where a row stands.
#[derive(Clone, Copy, Default)]
struct Place {
    top: f32,
    /// Where the measures below it begin.
    below: f32,
    indent: f32,
}

/// `words` shortened until they fit.
fn fit(words: &str, wide: f32, pen: &Sketch<'_>) -> String {
    if pen.measure(words, Type::Small)[0] <= wide {
        return words.to_owned();
    }
    let letters: Vec<char> = words.chars().take(200).collect();
    let short = |count: usize| {
        let kept: String = letters[..count].iter().collect();
        format!("{}…", kept.trim_end())
    };
    let (mut fits, mut over) = (0, letters.len());
    while over - fits > 1 {
        let half = usize::midpoint(fits, over);
        if pen.measure(&short(half), Type::Small)[0] <= wide {
            fits = half;
        } else {
            over = half;
        }
    }
    if fits == 0 {
        String::new()
    } else {
        short(fits)
    }
}

/// Two lines that say that something between them is left out.
pub(in crate::model::drawing) fn torn(at: [f32; 2], half: f32, pen: &mut Sketch<'_>) {
    let [x, y] = at;
    let wave = |x: f32| {
        bezier(
            [x + 2.0, y - half],
            [x - 5.0, y - half * 0.3],
            [x + 5.0, y + half * 0.3],
            [x - 2.0, y + half],
        )
    };
    let (left, right) = (wave(x - 2.5), wave(x + 2.5));
    let area: Vec<_> = left.iter().chain(right.iter().rev()).copied().collect();
    pen.shape(area, Paint::full(Tone::Ground));
    let stroke = Stroke::new(Tone::Ink, Weight::Line);
    pen.line(left, stroke);
    pen.line(right, stroke);
}

/// How many cells lie beside and below each other at the most.
const CELLS: [f32; 2] = [200.0, 1_000.0];
/// The least size of a cell, in points.
const CELL: f32 = 64.0;
/// Where more than this lies in one cell, nothing keeps clear of anything any more.
const CROWDED: usize = 200;

/// What texts have to keep clear of, in cells, so that only what is near is looked at.
struct Taken {
    cell: [f32; 2],
    /// The boxes, and which of them are texts.
    all: Vec<([f32; 4], bool)>,
    cells: HashMap<[u16; 2], Vec<usize>>,
}

impl Taken {
    /// For a drawing that is so large.
    fn new(size: [f32; 2]) -> Taken {
        let cell = [0, 1].map(|i| (size[i] / CELLS[i]).max(CELL));
        Taken {
            cell,
            all: Vec::new(),
            cells: HashMap::new(),
        }
    }

    /// The cells that a box touches; what lies outside of the drawing belongs to those at its edge.
    fn touched(&self, [x, y, w, h]: [f32; 4]) -> impl Iterator<Item = [u16; 2]> + use<> {
        let at = |i: usize, value: f32| (value / self.cell[i]).clamp(0.0, CELLS[i]) as u16;
        let (left, right) = (at(0, x), at(0, x + w));
        let (top, foot) = (at(1, y), at(1, y + h));
        (left..=right).flat_map(move |x| (top..=foot).map(move |y| [x, y]))
    }

    fn put(&mut self, rect: [f32; 4], text: bool) {
        for cell in self.touched(rect) {
            let own = self.cells.entry(cell).or_default();
            if own.len() < CROWDED {
                own.push(self.all.len());
            }
        }
        self.all.push((rect, text));
    }

    fn text(&mut self, rect: [f32; 4]) {
        if rect[2] > 0.0 {
            self.put(rect, true);
        }
    }

    fn line(&mut self, points: &[[f32; 2]]) {
        for rect in boxes(points) {
            self.put(rect, false);
        }
    }

    /// The boxes in the cells of another one, each once.
    fn near(&self, rect: [f32; 4]) -> impl Iterator<Item = ([f32; 4], bool)> {
        let cells = self.touched(rect).filter_map(|cell| self.cells.get(&cell));
        let mut near: Vec<usize> = cells.flatten().copied().collect();
        near.sort_unstable();
        near.dedup();
        near.into_iter().map(|at| self.all[at])
    }

    /// Whether a point lies in a text or close to it.
    fn holds(&self, [x, y]: [f32; 2]) -> bool {
        let near = 2.0;
        let mut found = self.near([x - near, y, 2.0 * near, 0.0]);
        found.any(|([a, b, w, h], text)| {
            text && (a - near..a + w + near).contains(&x) && (b..b + h).contains(&y)
        })
    }

    /// How much of a box is taken.
    fn share(&self, rect: [f32; 4]) -> f32 {
        self.near(rect).map(|(own, _)| shared(rect, own)).sum()
    }
}

/// How much two boxes share.
fn shared([x, y, w, h]: [f32; 4], [a, b, c, d]: [f32; 4]) -> f32 {
    let wide = (x + w).min(a + c) - x.max(a);
    let high = (y + h).min(b + d) - y.max(b);
    wide.max(0.0) * high.max(0.0)
}

/// The boxes around the pieces of a line. A long slanted piece has many small ones, because the box
/// around all of it holds mostly what is free.
fn boxes(points: &[[f32; 2]]) -> Vec<[f32; 4]> {
    let mut out = Vec::new();
    for pair in points.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let far = [b[0] - a[0], b[1] - a[1]];
        let count = (far[0].abs().min(far[1].abs()) / 16.0)
            .ceil()
            .clamp(1.0, 64.0);
        for part in 0..count as u16 {
            let at = |part: u16| {
                let share = f32::from(part) / count;
                [a[0] + far[0] * share, a[1] + far[1] * share]
            };
            let (a, b) = (at(part), at(part + 1));
            let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
            let size = [(a[0] - b[0]).abs(), (a[1] - b[1]).abs()];
            out.push([x - 1.5, y - 1.5, size[0] + 3.0, size[1] + 3.0]);
        }
    }
    out
}

impl TimingDiagram {
    /// A time without its unit, and the unit with a space before it.
    fn time(&self, steps: f32, pen: &Sketch<'_>) -> [String; 2] {
        match &self.unit {
            // A time in steps is no more exact than this, and the rest would be noise.
            Some((long, unit)) => {
                let time = (f64::from(steps) * 1.0e4).round() / 1.0e4 * long;
                [pen.number(time, 3), format!(" {unit}")]
            }
            None => [pen.number(f64::from(steps), 2), String::new()],
        }
    }

    fn when(&self, english: &str, name: &str, from: f32, to: f32, pen: &Sketch<'_>) -> String {
        let [from, _] = self.time(from, pen);
        let to = self.time(to, pen).concat();
        pen.words(english, &[("name", name), ("from", &from), ("to", &to)])
    }

    fn say(&self, signal: &TimingSignal, pen: &Sketch<'_>) -> String {
        let mut said = Vec::new();
        if signal.active_low {
            said.push(pen.words("active low", &[]));
        }
        let (mut at, mut left) = (0, 0_usize);
        while let Some(piece) = signal.pieces.get(at) {
            let own = signal.pieces[at..].iter();
            // A clock is one thing, however many edges it has.
            let long = piece.to - piece.from;
            let same = |p: &&Piece| p.clock && piece.clock && (p.to - p.from - long).abs() < 1.0e-3;
            let count = own.take_while(same).count().max(1);
            let last = &signal.pieces[at + count - 1];
            at += count;
            if said.len() >= SAID {
                left += 1;
                continue;
            }
            let name = if count > 1 {
                let periods = count.div_ceil(2).to_string();
                pen.words("clock with {count} periods", &[("count", &periods)])
            } else {
                match &piece.level {
                    Level::High => pen.words("high", &[]),
                    Level::Low => pen.words("low", &[]),
                    Level::Floating => pen.words("not driven", &[]),
                    Level::Unknown => pen.words("unknown", &[]),
                    Level::PulledUp => pen.words("pulled up", &[]),
                    Level::PulledDown => pen.words("pulled down", &[]),
                    Level::Value(words, _) if words.is_empty() => pen.words("a value", &[]),
                    Level::Value(words, _) => words.clone(),
                }
            };
            let words = "{name} from {from} to {to}";
            said.push(self.when(words, &name, piece.from, last.to, pen));
        }
        if left > 0 {
            let left = left.to_string();
            said.push(pen.words("and {count} more", &[("count", &left)]));
        }
        said.join("; ")
    }

    /// The width of a step in which the words of most values have room.
    fn step_wide(&self, pen: &Sketch<'_>) -> f32 {
        let space = pen.spacing();
        let least = space.node * self.wide.max(1.0);
        let values = self.signals().flat_map(TimingSignal::values);
        let needs = values.map(|(_, piece)| match &piece.level {
            Level::Value(words, _) if !words.is_empty() => {
                let wide = pen.measure(words, Type::Small)[0] + SLOPE + 2.0 * space.control;
                wide / (piece.to - piece.from)
            }
            _ => 0.0,
        });
        needs
            .fold(least, f32::max)
            .min((space.node * 3.0).max(least))
    }

    /// The width of the names, and where time 0 is.
    fn sizes(&self, pen: &Sketch<'_>) -> Sizes {
        let space = pen.spacing();
        let (mut depth, mut widest) = (0.0, 0.0_f32);
        for row in &self.rows {
            match row {
                TimingRow::Group(_) => depth += 1.0,
                TimingRow::End => depth -= 1.0,
                TimingRow::Signal(signal) => {
                    let name = pen.measure(&signal.name, Type::Label)[0];
                    widest = widest.max(depth * space.group + name);
                }
                TimingRow::Space => {}
            }
        }
        Sizes {
            step: self.step_wide(pen),
            tall: space.node * 0.7,
            apart: space.group + space.control,
            left: widest + space.group,
            control: space.control,
            related: space.related,
        }
    }

    /// The measures with their strips, and how many strips there are below each row.
    fn measures(&self, sizes: &Sizes, pen: &Sketch<'_>) -> (Vec<Measured<'_>>, Vec<usize>) {
        let mut strips: Vec<Strips> = self.rows.iter().map(|_| Strips::default()).collect();
        let mut out = Vec::new();
        let own = self.links.iter().filter(|l| l.lead == Lead::Measure);
        let mut own: Vec<_> = own.collect();
        // Short ones stand above long ones, so that few of their lines cross.
        let long = |link: &TimingLink| {
            let ends = self.ends(link);
            ends.map_or(0.0, |[a, b]| (a.1 - b.1).abs())
        };
        own.sort_by(|a, b| long(a).total_cmp(&long(b)));
        for link in own {
            let Some([from, to]) = self.ends(link) else {
                continue;
            };
            let mut ends = [self.at(from, sizes)[0], self.at(to, sizes)[0]];
            let mut rows = [from.0, to.0];
            if ends[0] > ends[1] {
                ends.reverse();
                rows.reverse();
            }
            let words = if link.words.is_empty() {
                self.time((to.1 - from.1).abs(), pen).concat()
            } else {
                link.words.clone()
            };
            let half = pen.measure(&words, Type::Small)[0] / 2.0 + sizes.control;
            let middle = f32::midpoint(ends[0], ends[1]);
            // Short measures have their arrows outside.
            let edge = if ends[1] - ends[0] < SHORT { 16.0 } else { 0.0 };
            let range = [
                (middle - half).min(ends[0] - edge),
                (middle + half).max(ends[1] + edge),
            ];
            let strip = strips[rows[0].max(rows[1])].put(range);
            out.push(Measured {
                link,
                words,
                ends,
                rows,
                strip,
            });
        }
        (out, strips.into_iter().map(|s| s.0.len()).collect())
    }

    /// The rows and times of the marks of a link.
    fn ends(&self, link: &TimingLink) -> Option<[(usize, f32); 2]> {
        let mark = |name: &String| self.marks.get(name).copied();
        Some([mark(&link.ends[0])?, mark(&link.ends[1])?])
    }

    /// The place of the edge at a mark; its height is within its row.
    fn at(&self, (row, time): (usize, f32), sizes: &Sizes) -> [f32; 2] {
        let x = match &self.rows[row] {
            TimingRow::Signal(signal) => sizes.edge(signal, time),
            _ => sizes.x(time),
        };
        [x, sizes.tall / 2.0]
    }

    /// Puts the rows below each other; the last height is the end of them all.
    fn places(&self, sizes: &Sizes, strips: &[usize], pen: &Sketch<'_>) -> (Vec<Place>, f32) {
        let group = pen.spacing().group;
        let line = pen.measure("0", Type::Label)[1];
        let (mut y, mut indent) = (0.0, 0.0);
        let mut out = Vec::with_capacity(self.rows.len());
        for (row, strips) in self.rows.iter().zip(strips) {
            let mut place = Place {
                top: y,
                below: y,
                indent,
            };
            match row {
                TimingRow::Signal(_) => {
                    y += sizes.tall;
                    place.below = y;
                    y += *strips as f32 * strip_tall(pen) + sizes.apart;
                }
                TimingRow::Space => y += sizes.apart,
                TimingRow::Group(name) => {
                    if !name.is_empty() {
                        y += line + sizes.related;
                    }
                    indent += group;
                }
                TimingRow::End => {
                    indent -= group;
                    place.indent = indent;
                }
            }
            out.push(place);
        }
        (out, (y - sizes.apart).max(0.0))
    }

    /// The lines between the steps with their numbers.
    fn grid(&self, sizes: &Sizes, bottom: f32, pen: &mut Sketch<'_>) {
        let steps = self.steps().ceil() as u16;
        if steps == 0 {
            return;
        }
        let faint = Stroke::new(Tone::Faint, Weight::Help);
        let head = -sizes.related;
        for at in 0..=steps {
            let x = sizes.x(f32::from(at));
            pen.line([[x, head], [x, bottom + sizes.related]], faint);
        }
        let Some(ticks) = self.ticks else {
            return;
        };
        let number = |at: u16| ticks.first + f64::from(at) * ticks.each;
        let widest = [0, steps].map(|at| pen.measure(&pen.number(number(at), 3), Type::Small)[0]);
        let need = (widest[0].max(widest[1]) + sizes.related) / sizes.step;
        // Round numbers of steps, so that the numbers are easy to count on.
        let rounds = [1_u16, 2, 5, 10, 20, 50, 100, 200, 500, 1_000];
        let every = rounds.into_iter().find(|n| f32::from(*n) >= need);
        let every = every.unwrap_or(1_000);
        let last = if ticks.between { steps - 1 } else { steps };
        for at in (0..=last).step_by(usize::from(every)) {
            let aside = if ticks.between { 0.5 } else { 0.0 };
            let x = sizes.x(f32::from(at) + aside);
            let mut words = pen.number(number(at), 3);
            if at == 0
                && let Some((_, unit)) = &self.unit
            {
                words = format!("{words} {unit}");
            }
            pen.text([x, head], Anchor::Above, &words, Type::Small, Tone::Quiet);
        }
    }

    /// The lines through all signals, with their words below them; gives back where they end.
    fn lines_through(&self, sizes: &Sizes, bottom: f32, pen: &mut Sketch<'_>) -> f32 {
        let mut strips = Strips::default();
        let tall = pen.measure("0", Type::Small)[1];
        let mut end = bottom;
        for (at, words) in self.guides.iter().filter(|(at, _)| *at <= self.steps()) {
            let x = sizes.x(*at);
            let stroke = Stroke::new(Tone::Series(1), Weight::Line).dash(Dash::Dashed);
            let foot = bottom + sizes.related;
            pen.line([[x, -sizes.related], [x, foot]], stroke);
            if !words.is_empty() {
                let half = pen.measure(words, Type::Small)[0] / 2.0 + sizes.control;
                let strip = strips.put([x - half, x + half]) as f32;
                let y = foot + strip * tall;
                pen.text([x, y], Anchor::Below, words, Type::Small, Tone::Ink);
                end = end.max(y + tall + sizes.control);
            }
        }
        end
    }
}

/// Below this length a measure has its arrows outside.
const SHORT: f32 = 26.0;

fn strip_tall(pen: &Sketch<'_>) -> f32 {
    pen.measure("0", Type::Small)[1] + pen.spacing().related
}

/// Draws the areas, the lines and the words of a signal.
fn trace(
    signal: &TimingSignal,
    top: f32,
    crossed: &[f32],
    sizes: &Sizes,
    taken: &mut Taken,
    pen: &mut Sketch<'_>,
) {
    // The areas first, so that all lines lie above them.
    areas(signal, top, sizes, pen);
    lines(signal, top, sizes, taken, pen);
    let mid = top + sizes.tall / 2.0;
    words(signal, mid, crossed, sizes, taken, pen);
    for gap in &signal.gaps {
        torn([sizes.x(*gap), mid], sizes.tall / 2.0 + 3.0, pen);
    }
}

/// Fills where a signal has a value or is unknown.
fn areas(signal: &TimingSignal, top: f32, sizes: &Sizes, pen: &mut Sketch<'_>) {
    let mid = top + sizes.tall / 2.0;
    let pieces = &signal.pieces;
    for (at, piece) in pieces.iter().enumerate() {
        let paint = match &piece.level {
            Level::Value(_, Some(tone)) => Paint {
                outline: None,
                ..Paint::node(*tone)
            },
            Level::Value(_, None) => Paint::full(Tone::Ground),
            Level::Unknown => Paint {
                fill: Some(Ink {
                    tone: Tone::Quiet,
                    share: UNKNOWN,
                    clear: false,
                }),
                outline: None,
            },
            _ => continue,
        };
        let (x, end) = (sizes.x(piece.from), sizes.x(piece.to));
        let [up, low] = sizes.lines(&piece.level, top);
        let (before, after) = (sizes.slope_at(pieces, at), sizes.slope_at(pieces, at + 1));
        let mut upper = Vec::new();
        let mut lower = Vec::new();
        match at.checked_sub(1).map(|b| &pieces[b].level) {
            Some(level) if level.is_double() => upper.push([x + before / 2.0, mid]),
            Some(level) => {
                let [a, b] = sizes.lines(level, top);
                upper.push([x, a]);
                lower.push([x, b]);
            }
            None => {}
        }
        upper.extend([[x + before, up], [end, up]]);
        lower.extend([[x + before, low], [end, low]]);
        match pieces.get(at + 1).map(|p| &p.level) {
            Some(level) if level.is_double() => upper.push([end + after / 2.0, mid]),
            Some(level) => {
                let [a, b] = sizes.lines(level, top);
                upper.push([end + after, a]);
                lower.push([end + after, b]);
            }
            None => {}
        }
        upper.extend(lower.into_iter().rev());
        pen.shape(upper, paint);
    }
}

/// Draws the lines of a signal, with the arrows of its clock.
fn lines(signal: &TimingSignal, top: f32, sizes: &Sizes, taken: &mut Taken, pen: &mut Sketch<'_>) {
    let pieces = &signal.pieces;
    // One line goes through; a second one shows where the signal can be high as well as low.
    let mut first: Vec<[f32; 2]> = Vec::new();
    let mut second: Vec<[f32; 2]> = Vec::new();
    let mut turned = false;
    let mut end_line = |line: &mut Vec<[f32; 2]>, pen: &mut Sketch<'_>| {
        let mut own = std::mem::take(line);
        own.dedup();
        taken.line(&own);
        pen.line(own, wire());
    };
    for (at, piece) in pieces.iter().enumerate() {
        let (x, end) = (sizes.x(piece.from), sizes.x(piece.to));
        let begin = x + sizes.slope_at(pieces, at);
        let double = piece.level.is_double();
        let before = at.checked_sub(1).map(|b| &pieces[b].level);
        if double && before.is_some_and(Level::is_double) {
            turned = !turned;
        }
        let mut lines = sizes.lines(&piece.level, top);
        if turned {
            lines.reverse();
        }
        first.push([begin, lines[0]]);
        if double {
            if second.is_empty()
                && let Some(level) = before
            {
                second.push([x, sizes.lines(level, top)[0]]);
            }
            second.extend([[begin, lines[1]], [end, lines[1]]]);
        } else if !second.is_empty() {
            second.push([begin, lines[1]]);
            end_line(&mut second, pen);
        }
        // Lines that nobody drives, or only weakly, look like it.
        let weak = match piece.level {
            Level::Floating => Some(Stroke::new(Tone::Quiet, Weight::Outline)),
            Level::PulledUp | Level::PulledDown => Some(wire().dash(Dash::Dashed)),
            _ => None,
        };
        if let Some(stroke) = weak {
            end_line(&mut first, pen);
            pen.line([[begin, lines[0]], [end, lines[0]]], stroke);
        }
        first.push([end, lines[0]]);
    }
    end_line(&mut second, pen);
    end_line(&mut first, pen);
    let mid = top + sizes.tall / 2.0;
    for (at, piece) in pieces.iter().enumerate().filter(|(_, p)| p.arrow) {
        let x = sizes.x(piece.from);
        let up = matches!(piece.level, Level::High);
        if at == 0 {
            // Before the first piece there is no edge yet.
            pen.line([[x, top], [x, top + sizes.tall]], wire());
        }
        let (from, tip) = if up {
            (top + sizes.tall, mid - 5.0)
        } else {
            (top, mid + 5.0)
        };
        pen.line([[x, from], [x, tip]], wire().tip(Tip::Arrow));
    }
}

/// The widest part of a range between some places that are not free.
fn widest([from, to]: [f32; 2], holes: impl Iterator<Item = f32>, apart: f32) -> [f32; 2] {
    let mut holes: Vec<f32> = holes.filter(|x| (from..to).contains(x)).collect();
    holes.sort_by(f32::total_cmp);
    let (mut start, mut best) = (from, [from; 2]);
    for hole in holes.into_iter().chain([to + apart]) {
        if hole - apart - start > best[1] - best[0] {
            best = [start, hole - apart];
        }
        start = hole + apart;
    }
    best
}

/// Writes the values of a signal, which keep clear of the lines of measures that cross it.
fn words(
    signal: &TimingSignal,
    mid: f32,
    crossed: &[f32],
    sizes: &Sizes,
    taken: &mut Taken,
    pen: &mut Sketch<'_>,
) {
    let pieces = &signal.pieces;
    for (at, piece) in pieces.iter().enumerate() {
        let Level::Value(words, _) = &piece.level else {
            continue;
        };
        let range = [
            sizes.x(piece.from) + sizes.slope_at(pieces, at),
            sizes.x(piece.to),
        ];
        // They are in their order, so that only those within the value are looked at.
        let first = signal.gaps.partition_point(|gap| *gap < piece.from);
        let last = signal.gaps.partition_point(|gap| *gap < piece.to);
        let gaps = || signal.gaps[first..last].iter().map(|gap| sizes.x(*gap));
        let clear = widest(range, gaps().chain(crossed.iter().copied()), sizes.control);
        let wide = pen.measure(words, Type::Small)[0];
        // A line may cross the words before they are shortened, but not a break.
        let best = if wide <= clear[1] - clear[0] {
            clear
        } else {
            widest(range, gaps(), sizes.control)
        };
        let words = fit(words, best[1] - best[0] - sizes.control, pen);
        let at = [f32::midpoint(best[0], best[1]), mid];
        taken.text(pen.text(at, Anchor::Middle, &words, Type::Small, Tone::Ink));
    }
}

/// Draws an arrow between two edges and gives back its line.
fn arrow(
    link: &TimingLink,
    [from, to]: [[f32; 2]; 2],
    taken: &mut Taken,
    pen: &mut Sketch<'_>,
) -> Vec<[f32; 2]> {
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    let points = match link.lead {
        Lead::Straight | Lead::Measure => vec![from, to],
        Lead::Steps(share) => {
            let x = from[0] + dx * f32::from(share) / 100.0;
            corners(&[from, [x, from[1]], [x, to[1]], to], 4.0)
        }
        // It leaves level and arrives from above or below, so that it crosses no value.
        Lead::Curve if dx.abs() >= 8.0 && dy.abs() > 1.0 => {
            let curve = |[lead, trail]: [f32; 2]| {
                let pull = [to[0], to[1] - dy * trail];
                bezier(from, [from[0] + dx * lead, from[1]], pull, to)
            };
            // Rounder or steeper, whichever keeps clear of the values between its ends.
            let shapes = [[0.8, 0.6], [0.3, 0.4], [0.8, 0.2], [0.1, 0.15]].map(curve);
            let hits = |line: &Vec<[f32; 2]>| line.iter().filter(|p| taken.holds(**p)).count();
            let best = shapes.into_iter().min_by_key(hits);
            best.unwrap_or_else(|| vec![from, to])
        }
        Lead::Curve => bow(from, to, 35.0),
    };
    let tone = Tone::Series(0);
    let tips = link.heads.map(|h| if h { Tip::Arrow } else { Tip::None });
    let mut stroke = Stroke::new(tone, Weight::Outline).tip(tips[1]);
    stroke = stroke.tail(if link.heads[0] { Tip::Arrow } else { Tip::Dot });
    pen.line(points.clone(), stroke);
    if !link.words.is_empty() {
        let gap = pen.spacing().control;
        let size = pen.measure(&link.words, Type::Small);
        let own = boxes(&points);
        let mut best: Option<(f32, [f32; 2], Anchor)> = None;
        for share in [0.5, 0.4, 0.6, 0.3, 0.7, 0.2, 0.8] {
            let at = ((points.len() - 1) as f32 * share) as usize;
            let (at, along) = if points.len() == 2 {
                ([from[0] + dx * share, from[1] + dy * share], [dx, dy])
            } else {
                let pair = &points[at..at + 2];
                let along = [pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]];
                (middle(pair).0, along)
            };
            for left in [true, false] {
                let anchor = Anchor::beside(along, left);
                let rect = anchor.rect(at, size, gap);
                let own: f32 = own.iter().map(|own| shared(rect, *own)).sum();
                let over = taken.share(rect) + own;
                if best.is_none_or(|(least, ..)| over < least) {
                    best = Some((over, at, anchor));
                }
            }
        }
        if let Some((_, at, anchor)) = best {
            taken.text(pen.text(at, anchor, &link.words, Type::Small, Tone::Ink));
        }
    }
    taken.line(&points);
    points
}

/// Where the line of a measure is.
fn height(measured: &Measured<'_>, places: &[Place], pen: &Sketch<'_>) -> f32 {
    let below = places[measured.rows[0].max(measured.rows[1])].below;
    below + strip_tall(pen) * (measured.strip as f32 + 1.0)
}

/// Draws the lines that lead from the edges down to a measure.
fn leads(measured: &Measured<'_>, places: &[Place], sizes: &Sizes, pen: &mut Sketch<'_>) {
    let y = height(measured, places, pen);
    for (x, row) in measured.ends.into_iter().zip(measured.rows) {
        let top = places[row].top + sizes.tall / 2.0;
        let line = [[x, top], [x, y + sizes.control]];
        pen.line(line, Stroke::new(Tone::Quiet, Weight::Help));
    }
}

/// Draws a measure in its strip and gives back the box that it takes.
fn measure(
    measured: &Measured<'_>,
    places: &[Place],
    sizes: &Sizes,
    pen: &mut Sketch<'_>,
) -> [f32; 4] {
    let [from, to] = measured.ends;
    let y = height(measured, places, pen);
    let stroke = Stroke::new(Tone::Ink, Weight::Line).tip(Tip::Arrow);
    if to - from < SHORT {
        pen.line([[from - 16.0, y], [from, y]], stroke);
        pen.line([[to + 16.0, y], [to, y]], stroke);
        pen.line([[from, y], [to, y]], Stroke::new(Tone::Ink, Weight::Line));
    } else {
        pen.line([[from, y], [to, y]], stroke.tail(Tip::Arrow));
    }
    let middle = [f32::midpoint(from, to), y + sizes.control - 1.0];
    let words = &measured.words;
    // The lines of the grid stop before the words.
    let size = pen.measure(words, Type::Small);
    let [x, top, w, h] = Anchor::Above.rect(middle, size, sizes.control);
    let clear = [x - 2.0, top, w + 4.0, h - 1.5];
    pen.rect(clear, 0.0, Paint::full(Tone::Ground));
    pen.text(middle, Anchor::Above, words, Type::Small, Tone::Ink);
    let (left, right) = (x.min(from), (x + w).max(to));
    [left, top, right - left, y + sizes.control - top]
}

impl Picture for TimingDiagram {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let sizes = self.sizes(pen);
        let (measured, strips) = self.measures(&sizes, pen);
        let (places, bottom) = self.places(&sizes, &strips, pen);
        self.grid(&sizes, bottom, pen);
        let end = self.lines_through(&sizes, bottom, pen);
        let right = sizes.x(self.steps());
        let mut taken = Taken::new([right, bottom]);
        let mut open = Vec::new();
        for (index, (row, place)) in self.rows.iter().zip(&places).enumerate() {
            let top = place.top;
            match row {
                TimingRow::Space => {}
                TimingRow::Group(name) => {
                    open.push(top);
                    let half = pen.measure("0", Type::Label)[1] / 2.0;
                    let at = [place.indent, top + half];
                    pen.text(at, Anchor::Start, name, Type::Label, Tone::Quiet);
                }
                TimingRow::End => {
                    if let Some(from) = open.pop() {
                        // The line beside the names of what belongs together.
                        let head = pen.measure("0", Type::Label)[1] + sizes.related / 2.0;
                        let x = place.indent + 1.0;
                        let line = [[x, from + head], [x, top - sizes.apart]];
                        if line[1][1] > line[0][1] {
                            pen.line(line, Stroke::new(Tone::Quiet, Weight::Line));
                        }
                    }
                }
                TimingRow::Signal(signal) => {
                    let mid = top + sizes.tall / 2.0;
                    let at = [sizes.left - sizes.related, mid];
                    let name = &signal.name;
                    let rect = pen.text(at, Anchor::End, name, Type::Label, Tone::Ink);
                    if signal.active_low && !name.is_empty() {
                        let y = rect[1] + 1.0;
                        let over = [[rect[0], y], [rect[0] + rect[2], y]];
                        pen.line(over, Stroke::new(Tone::Ink, Weight::Line));
                    }
                    let crossed: Vec<f32> = measured
                        .iter()
                        .flat_map(|m| {
                            let last = m.rows[0].max(m.rows[1]);
                            let ends = m.ends.into_iter().zip(m.rows);
                            ends.filter(move |(_, row)| *row < index && index <= last)
                        })
                        .map(|(x, _)| x)
                        .collect();
                    trace(signal, top, &crossed, &sizes, &mut taken, pen);
                    let left = rect[0].min(sizes.left);
                    let area = Area::Rect([left, top, right - left, sizes.tall]);
                    let detail = self.say(signal, pen);
                    pen.part(&signal.id, name.clone(), detail, area);
                    for (id, piece) in signal.values() {
                        let Level::Value(words, _) = &piece.level else {
                            continue;
                        };
                        let from = sizes.x(piece.from);
                        let wide = sizes.x(piece.to) - from;
                        let area = Area::Rect([from, top, wide, sizes.tall]);
                        let said = "{name} from {from} to {to}";
                        let detail = self.when(said, name, piece.from, piece.to, pen);
                        pen.part(&id, words.clone(), detail, area);
                    }
                }
            }
        }
        for one in &measured {
            leads(one, &places, &sizes, pen);
        }
        for one in &measured {
            let area = Area::Rect(measure(one, &places, &sizes, pen));
            let detail = self.joins(one.link, pen);
            pen.part(&one.link.id, one.words.clone(), detail, area);
        }
        for link in self.links.iter().filter(|l| l.lead != Lead::Measure) {
            let Some(ends) = self.ends(link) else {
                continue;
            };
            // A curve ends at the near side of its row, and stays above the signal within one.
            let half = sizes.tall / 2.0;
            let rows = ends.map(|(row, _)| row);
            let aside = match (link.lead, rows[0].cmp(&rows[1])) {
                (Lead::Curve, Ordering::Less) => [0.0, -half],
                (Lead::Curve, Ordering::Equal) => [-half; 2],
                (Lead::Curve, Ordering::Greater) => [0.0, half],
                _ => [0.0; 2],
            };
            let mut ends = ends.map(|end| {
                let [x, y] = self.at(end, &sizes);
                [x, places[end.0].top + y]
            });
            ends[0][1] += aside[0];
            ends[1][1] += aside[1];
            let line = arrow(link, ends, &mut taken, pen);
            let detail = self.joins(link, pen);
            pen.part(&link.id, link.words.clone(), detail, Area::Along(line));
        }
        self.frame(&sizes, end, pen);
    }
}

impl TimingDiagram {
    /// The title, the note and the summary.
    fn frame(&self, sizes: &Sizes, end: f32, pen: &mut Sketch<'_>) {
        if !self.title.is_empty() {
            let ticks = pen.measure("0", Type::Small)[1] + sizes.control;
            let up = if self.ticks.is_some() { ticks } else { 0.0 };
            let half = pen.measure("0", Type::Strong)[1] / 2.0;
            let y = -sizes.related * 2.0 - up - half;
            let at = [0.0, y];
            pen.text(at, Anchor::Start, &self.title, Type::Strong, Tone::Ink);
        }
        if !self.note.is_empty() {
            let half = pen.measure("0", Type::Small)[1] / 2.0;
            let at = [0.0, end + sizes.related * 2.0 + half];
            pen.text(at, Anchor::Start, &self.note, Type::Small, Tone::Quiet);
        }
        let signals = self.signals().count().to_string();
        let long = self.time(self.steps(), pen).concat();
        let values = [("signals", signals.as_str()), ("length", long.as_str())];
        let mut said = pen.words("Signals: {signals}, length: {length}", &values);
        if !self.title.is_empty() {
            said = format!("{}. {said}", self.title);
        }
        pen.summarize(said);
    }

    /// What a link joins, in words.
    fn joins(&self, link: &TimingLink, pen: &Sketch<'_>) -> String {
        let Some([from, to]) = self.ends(link) else {
            return String::new();
        };
        let name = |row: usize| match &self.rows[row] {
            TimingRow::Signal(signal) => signal.name.as_str(),
            _ => "",
        };
        let [a, b] = [from.1, to.1].map(|at| self.time(at, pen).concat());
        let values = [
            ("from", name(from.0)),
            ("a", &a),
            ("to", name(to.0)),
            ("b", &b),
        ];
        let said = if link.lead == Lead::Measure {
            "from {from} at {a} to {to} at {b}"
        } else {
            "{from} at {a} leads to {to} at {b}"
        };
        pen.words(said, &values)
    }
}
