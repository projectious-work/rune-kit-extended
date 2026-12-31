//! Bars beside each other in lines that are as wide as the room.

use super::super::Tab;
use super::super::tab::{Bar, Beat, TabNote, Touch};
use super::marks::{Marks, Seen};
use super::{Letters, Metrics, Part, Pen, Role, Sheet, float};

/// The least share of the room that the last line has to fill before it is stretched to all of it.
const FULL: f32 = 0.7;

/// One line of a tablature.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct System {
    pub(crate) sheet: Sheet,
    /// The bars that begin in it: their place in the tablature, where they begin and how wide they are.
    pub(crate) bars: Vec<(usize, [f32; 2])>,
    /// Words that begin a part.
    pub(crate) heading: String,
}

/// What stands on a string at a note.
pub(super) fn sign(note: &TabNote) -> String {
    let Some(fret) = note.fret else {
        return "×".to_owned();
    };
    if note.has(Touch::Harmonic) {
        format!("⟨{fret}⟩")
    } else if note.has(Touch::Ghost) {
        format!("({fret})")
    } else {
        fret.to_string()
    }
}

/// Beats of one bar that stand in one line, with how much room each takes.
struct Piece<'a> {
    bar: usize,
    of: &'a Bar,
    beats: Vec<(usize, &'a Beat, f32)>,
    begins: bool,
    ends: bool,
}

impl Piece<'_> {
    fn width(&self, m: &Metrics) -> f32 {
        let beats: f32 = self.beats.iter().map(|(.., room)| room).sum();
        self.lead(m) + beats
    }

    /// The room before the first beat.
    fn lead(&self, m: &Metrics) -> f32 {
        m.size * if self.repeats(0) { 1.6 } else { 0.8 }
    }

    /// Whether it has the dots of a part that is played again at its beginning or its end.
    fn repeats(&self, side: usize) -> bool {
        self.of.repeat[side] && [self.begins, self.ends][side]
    }
}

/// The most letters of the words over a beat. More have no room in any line.
const WORDS: usize = 200;

fn first_words(words: &str) -> &str {
    let end = words.char_indices().nth(WORDS).map(|(at, _)| at);
    end.map_or(words, |end| &words[..end])
}

/// The words, or as much of them as has room.
fn fitting(all: &str, width: f32, size: f32, letters: Letters<'_>) -> String {
    let words = first_words(all);
    if words.len() == all.len() && letters(words, size) <= width {
        return words.to_owned();
    }
    let ends: Vec<usize> = words.char_indices().map(|(at, _)| at).collect();
    let cut = |count: usize| format!("{}…", words[..ends[count]].trim_end());
    // The most letters that still fit.
    let (mut fits, mut over) = (0, ends.len());
    while over - fits > 1 {
        let middle = usize::midpoint(fits, over);
        if letters(&cut(middle), size) <= width {
            fits = middle;
        } else {
            over = middle;
        }
    }
    if fits == 0 && (ends.is_empty() || letters("…", size) > width) {
        return String::new();
    }
    cut(fits)
}

/// How much room a beat needs up to the next one, and how much it gets if there is enough.
fn room(beat: &Beat, m: &Metrics, letters: Letters<'_>) -> f32 {
    let size = m.size;
    let widest = beat.notes.iter().map(|note| {
        let own = letters(&sign(note), size);
        let marks = note.touches.iter().map(|touch| match touch {
            Touch::Hammer | Touch::Pull => 0.9 * size,
            Touch::Slide { .. } => 1.4 * size,
            Touch::Bend(_) => 1.8 * size,
            Touch::Release => 1.3 * size,
            Touch::Vibrato => 1.8 * size,
            _ => 0.0,
        });
        own + marks.sum::<f32>()
    });
    let widest = widest.fold(0.0, f32::max) + 0.6 * size;
    let over = if beat.over.is_empty() {
        0.0
    } else {
        letters(first_words(&beat.over), size) + 0.6 * size
    };
    // Four times the length gets twice the room: long notes would leave holes else.
    (1.6 * size * beat.length.sqrt()).max(widest).max(over)
}

fn pieces<'a>(tab: &'a Tab, width: f32, m: &Metrics, letters: Letters<'_>) -> Vec<Piece<'a>> {
    let mut out = Vec::new();
    let mut count = 0;
    for (at, bar) in tab.bars.iter().enumerate() {
        let new = |begins| Piece {
            bar: at,
            of: bar,
            beats: Vec::new(),
            begins,
            ends: false,
        };
        let mut piece = new(true);
        for (n, beat) in bar.beats.iter().enumerate() {
            let end = if n + 1 == bar.beats.len() && bar.repeat[1] {
                m.size
            } else {
                0.0
            };
            let room = (room(beat, m, letters) + end).min(width - piece.lead(m));
            // A bar that is wider than the room goes on in the next line.
            if !piece.beats.is_empty() && piece.width(m) + room > width {
                out.push(std::mem::replace(&mut piece, new(false)));
            }
            piece.beats.push((count, beat, room));
            count += 1;
        }
        piece.ends = true;
        out.push(piece);
    }
    out
}

/// The pieces of each line.
fn lines<'a>(pieces: Vec<Piece<'a>>, width: f32, m: &Metrics) -> Vec<Vec<Piece<'a>>> {
    let mut out: Vec<Vec<Piece<'a>>> = Vec::new();
    let mut filled = 0.0;
    for piece in pieces {
        let own = piece.width(m);
        let new = piece.begins && !piece.of.heading.is_empty();
        match out.last_mut() {
            Some(line) if !new && filled + own <= width => {
                line.push(piece);
                filled += own;
            }
            _ => {
                out.push(vec![piece]);
                filled = own;
            }
        }
    }
    out
}

/// The lines of a tablature, none wider than `width` if a beat has room there. `current` is the beat
/// that sounds now, counted over all bars.
pub(crate) fn systems(
    tab: &Tab,
    width: f32,
    m: Metrics,
    letters: Letters<'_>,
    current: Option<usize>,
) -> Vec<System> {
    let names = tab.strings.iter().map(|name| letters(name, m.small));
    let left = names.fold(0.0, f32::max);
    let left = if left > 0.0 {
        left + 0.5 * m.size
    } else {
        m.strong
    };
    let room = (width - left - m.strong).max(4.0 * m.size);
    let lines = lines(pieces(tab, room, &m, letters), room, &m);
    let last = tab.bars.len().saturating_sub(1);
    let count = lines.len();
    let mut starts: Vec<bool> = lines
        .iter()
        .map(|line| line[0].begins && !line[0].of.heading.is_empty())
        .collect();
    starts.push(true);
    let draw = |(at, line): (usize, Vec<Piece<'_>>)| {
        let own: f32 = line.iter().map(|piece| piece.width(&m)).sum();
        let ends = at + 1 == count || starts[at + 1];
        let beats: f32 = own - line.iter().map(|piece| piece.lead(&m)).sum::<f32>();
        let stretch = if (ends && own < FULL * room) || beats <= 0.0 {
            1.0
        } else {
            ((beats + room - own) / beats).max(1.0)
        };
        system(tab, &line, left, stretch, last, m, letters, current)
    };
    lines.into_iter().enumerate().map(draw).collect()
}

#[allow(clippy::too_many_arguments)] // One line with all that it depends on.
fn system(
    tab: &Tab,
    line: &[Piece<'_>],
    left: f32,
    stretch: f32,
    last: usize,
    m: Metrics,
    letters: Letters<'_>,
    current: Option<usize>,
) -> System {
    let strings = tab.strings.len();
    let gap = m.size * 1.15;
    let beats = || line.iter().flat_map(|piece| &piece.beats);
    let has_over = beats().any(|(_, beat, _)| !beat.over.is_empty());
    let has_marks = beats().any(|(_, beat, _)| beat.notes.iter().any(Marks::above));
    let over = if has_over { m.size * 1.6 } else { 0.0 };
    let marks = if has_marks { m.small * 1.5 } else { 0.0 };
    // Half a number stands above the highest string.
    let top = over + marks + m.size * 0.7;
    let bottom = top + float(strings - 1) * gap;
    let mut pen = Pen { parts: Vec::new() };
    let mut seen: Vec<Seen<'_>> = Vec::new();
    let mut bars = Vec::new();
    let mut edges: Vec<(f32, bool, bool, bool)> = Vec::new();
    let mut x = left;
    for piece in line {
        let from = x;
        if piece.repeats(0) {
            edges.push((x, true, true, false));
        }
        x += piece.lead(&m);
        for (at, beat, room) in &piece.beats {
            let widest = beat.notes.iter().map(|note| letters(&sign(note), m.size));
            let widest = widest.fold(0.0, f32::max);
            let middle = x + widest / 2.0;
            if current == Some(*at) {
                let half = widest.max(m.size) / 2.0 + 0.25 * m.size;
                let rect = [
                    middle - half,
                    top - 0.7 * m.size,
                    2.0 * half,
                    bottom - top + 1.4 * m.size,
                ];
                pen.parts
                    .push(Part::Round(rect, 0.3 * m.size, Role::Current));
            }
            if !beat.over.is_empty() {
                // Words that alone are wider than a line end early.
                let words = fitting(&beat.over, room * stretch, m.size, letters);
                let wide = letters(&words, m.size);
                // It begins where its beat begins, as over the words of a song.
                let place = [x + wide / 2.0, over * 0.45];
                pen.words(place, words, m.size, Role::Over);
            }
            for note in &beat.notes {
                seen.push(Seen {
                    note,
                    x: middle,
                    y: top + float(note.string - 1) * gap,
                    half: letters(&sign(note), m.size) / 2.0,
                    room: room * stretch - widest,
                });
            }
            x += room * stretch;
        }
        if piece.begins {
            bars.push((piece.bar, [from, x - from]));
        }
        if piece.ends {
            edges.push((x, false, piece.repeats(1), piece.bar == last));
        }
    }
    let end = x;
    let mut marks = Marks {
        pen: &mut pen,
        m,
        top,
        end,
        cuts: vec![Vec::new(); strings],
    };
    marks.notes(&seen);
    let cuts = marks.cuts;
    for (string, cuts) in cuts.into_iter().enumerate() {
        let y = top + float(string) * gap;
        let name = &tab.strings[string];
        if !name.is_empty() {
            let half = letters(name, m.small) / 2.0;
            let place = [left - 0.5 * m.size - half, y];
            pen.words(place, name.clone(), m.small, Role::Quiet);
        }
        strand(&mut pen, y, [left, end], cuts, m.fine);
    }
    pen.line([[left, top], [left, bottom]], m.fine, Role::Edge);
    for (x, begins, repeats, closes) in edges {
        edge(&mut pen, x, [top, bottom], [begins, repeats, closes], &m);
    }
    System {
        sheet: Sheet {
            size: [end + m.strong, bottom + m.size * 0.7],
            parts: pen.parts,
        },
        bars,
        heading: line[0].of.heading.clone(),
    }
}

/// A string from end to end without the places where something stands on it.
fn strand(pen: &mut Pen, y: f32, [from, to]: [f32; 2], mut cuts: Vec<[f32; 2]>, width: f32) {
    cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut x = from;
    for [start, end] in cuts {
        if start > x {
            pen.line([[x, y], [start, y]], width, Role::Strand);
        }
        x = x.max(end);
    }
    if to > x {
        pen.line([[x, y], [to, y]], width, Role::Strand);
    }
}

/// The line between two bars. A strong one ends the piece or a part that is played again, which has
/// two dots on its inner side.
fn edge(
    pen: &mut Pen,
    x: f32,
    [top, bottom]: [f32; 2],
    [begins, repeats, closes]: [bool; 3],
    m: &Metrics,
) {
    let mut line = |x: f32, width: f32| {
        pen.line([[x, top], [x, bottom]], width, Role::Edge);
    };
    if !repeats && !closes {
        return line(x, m.fine);
    }
    let inner = if begins { 1.0 } else { -1.0 };
    line(x, m.strong);
    line(x + inner * (0.35 * m.size), m.fine);
    if repeats {
        let middle = f32::midpoint(top, bottom);
        for side in [-1.0, 1.0] {
            let place = [x + inner * 0.75 * m.size, middle + side * 0.575 * m.size];
            pen.dot(place, 0.16 * m.size, Role::Edge);
        }
    }
}
