//! The lines with hyphens and frets that players write as plain text.

use super::tab::{Bar, Beat, Tab, TabNote, Touch};
use super::{Chord, ChordError, MOST_BYTES, MOST_STRINGS, Tuning};

/// How many columns of text one unit of length has.
const UNIT: f32 = 2.0;

/// A line of one string: its name, and its signs from the column where they begin.
struct Strand<'a> {
    name: &'a str,
    from: usize,
    signs: Vec<char>,
    /// What follows the last line between bars.
    after: String,
}

/// Whether a line is one of a string, and what stands on it.
fn strand(line: &str) -> Option<Strand<'_>> {
    let body = line.trim_start();
    let blank = line.chars().count() - body.chars().count();
    let named = body
        .find(['|', '-'])
        .filter(|at| *at <= 4)
        .map(|at| body.split_at(at));
    let (name, rest) = named?;
    let name = name.trim().trim_end_matches(':');
    let mut letters = name.chars();
    let is_name = match letters.next() {
        None => true,
        Some(first) => {
            matches!(first.to_ascii_uppercase(), 'A'..='H')
                && letters.all(|c| matches!(c, '#' | 'b' | '♯' | '♭' | '0'..='9'))
        }
    };
    // A list begins with a hyphen, too, but with a space after it.
    let hyphens = rest.starts_with('-') && !rest.starts_with("- ") && rest.matches('-').count() > 1;
    if !is_name || !(hyphens || rest.contains("--") || rest.contains("|-")) {
        return None;
    }
    if !rest.contains('|') && !plays(name, rest) {
        return None;
    }
    let from = blank + body[..body.len() - rest.len()].chars().count();
    let last = rest.rfind(['|', '-']).unwrap_or(0);
    let (signs, after) = rest.split_at(last + 1);
    // A note may stand at the very end, without a hyphen after it.
    let (signs, after) = if after.starts_with(' ') {
        (signs, after.trim())
    } else {
        (rest, "")
    };
    Some(Strand {
        name,
        from,
        signs: signs.trim_end().chars().collect(),
        after: after.to_owned(),
    })
}

/// Whether hyphens without a line between bars are a string, and not the frame of a heading or a
/// rhythm such as "D--D--U".
fn plays(name: &str, rest: &str) -> bool {
    let known = |c: char| c.is_ascii_digit() || "-=.: _xXhHpPbBrRsStTvV~/\\()<>[]*oO".contains(c);
    let mut before = '-';
    let mut words = false;
    for c in rest.chars() {
        words |= before == ' ' && c.is_alphabetic();
        before = c;
    }
    rest.chars().all(known) && !(name.is_empty() && words)
}

impl Strand<'_> {
    /// Whether it may be a line that parts two pieces of text: hyphens and nothing else.
    fn is_rule(&self) -> bool {
        self.name.is_empty() && self.after.is_empty() && self.signs.iter().all(|c| *c == '-')
    }
}

/// A note, the column it begins in and how many columns its fret takes.
struct Found {
    column: usize,
    width: usize,
    note: TabNote,
}

/// What the signs of one string mean.
#[derive(Default)]
struct Signs {
    notes: Vec<Found>,
    bars: Vec<usize>,
    dots: Vec<usize>,
}

/// What stands before a note and belongs to it.
#[derive(Default)]
struct Before(Vec<Touch>);

/// The number at a place, of one or two digits, and how many digits it has.
fn number(signs: &[char], at: usize) -> Option<(u8, usize)> {
    let digit = |at: usize| {
        signs
            .get(at)?
            .to_digit(10)
            .and_then(|d| u8::try_from(d).ok())
    };
    let first = digit(at)?;
    let both = digit(at + 1).map(|second| first * 10 + second);
    // "57" are two notes: no neck has so many frets.
    match both.filter(|n| first > 0 && *n <= super::MOST_FRET) {
        Some(both) => Some((both, 2)),
        None => Some((first, 1)),
    }
}

impl Signs {
    fn read(strand: &Strand<'_>, string: usize, line: usize) -> Result<Signs, ChordError> {
        let mut out = Signs::default();
        let signs = &strand.signs;
        let mut before = Before::default();
        let mut at = 0;
        while let Some(&sign) = signs.get(at) {
            let column = strand.from + at;
            at += 1;
            if let Some((fret, width)) = number(signs, at - 1) {
                out.add(column, width, TabNote::new(string, fret), &mut before);
                at += width - 1;
                continue;
            }
            let unknown = ChordError::UnknownSign { line, sign };
            match sign {
                '-' | '=' | ' ' | '.' | '_' | ')' | '>' | ']' => {}
                '|' => out.bars.push(column),
                ':' | 'o' | 'O' | '*' => out.dots.push(column),
                'x' | 'X' => out.add(column, 1, TabNote::dead(string), &mut before),
                '<' | '[' => before.0.push(Touch::Harmonic),
                '(' => before.0.push(Touch::Ghost),
                't' | 'T' => before.0.push(Touch::Tap),
                '/' | '\\' | 's' | 'S' => {
                    let up = sign != '\\';
                    // A slide begins at the note right before it, else it comes from nowhere.
                    if !out.touch(Touch::Slide { up }) {
                        before.0.push(Touch::SlideIn { up });
                    }
                }
                'h' | 'H' if out.touch(Touch::Hammer) => {}
                'p' | 'P' if out.touch(Touch::Pull) => {}
                '~' | 'v' | 'V' if out.touch(Touch::Vibrato) => {}
                'b' | 'B' => {
                    let from = usize::from(signs.get(at) == Some(&'('));
                    let to = number(signs, at + from);
                    at += to.map_or(0, |(_, width)| width + from);
                    let last = out.notes.last().ok_or(unknown)?;
                    let fret = last.note.fret.unwrap_or(0);
                    // A half step is two quarter tones; without a fret it is a whole tone.
                    let by = to.map_or(4, |(to, _)| to.saturating_sub(fret).saturating_mul(2));
                    out.touch(Touch::Bend(by.clamp(1, 12)));
                }
                'r' | 'R' if out.touch(Touch::Release) => {
                    at += number(signs, at).map_or(0, |(_, width)| width);
                }
                _ => return Err(unknown),
            }
        }
        Ok(out)
    }

    fn add(&mut self, column: usize, width: usize, mut note: TabNote, before: &mut Before) {
        if let Some(last) = self.notes.last_mut() {
            // Where a slide leads says its direction better than its sign.
            for touch in &mut last.note.touches {
                if let (Touch::Slide { up }, Some(from), Some(to)) =
                    (touch, last.note.fret, note.fret)
                {
                    *up = to >= from;
                }
            }
        }
        for touch in before.0.drain(..) {
            note = note.touch(touch);
        }
        self.notes.push(Found {
            column,
            width,
            note,
        });
    }

    /// Adds to the last note how it is played. Whether there is one in this bar.
    fn touch(&mut self, touch: Touch) -> bool {
        let bar = self.bars.last().copied();
        let last = self.notes.last_mut();
        let Some(last) = last.filter(|last| bar.is_none_or(|bar| bar < last.column)) else {
            return false;
        };
        if !last.note.has(touch) {
            last.note.touches.push(touch);
        }
        true
    }
}

/// Words over the lines and the column that they begin in.
fn over(line: &str) -> Vec<(usize, String)> {
    let chords = line.split_whitespace().all(|w| w.parse::<Chord>().is_ok());
    // Two words with one space between them belong together, unless they are chords.
    let apart = if chords { 1 } else { 2 };
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut spaces = usize::MAX;
    for (at, c) in line.chars().enumerate() {
        if c.is_whitespace() {
            spaces = spaces.saturating_add(1);
            continue;
        }
        match found.last_mut() {
            Some((_, words)) if spaces < apart => {
                words.extend(std::iter::repeat_n(' ', spaces));
                words.push(c);
            }
            _ => found.push((at, c.to_string())),
        }
        spaces = 0;
    }
    found
}

/// A beat and the column where it begins.
type Placed = (usize, Beat);

/// The notes of all strings, those at one place together.
fn beats(mut notes: Vec<Found>) -> Vec<Placed> {
    notes.sort_by_key(|found| (found.column, found.note.string));
    let mut out: Vec<(usize, usize, Beat)> = Vec::new();
    for found in notes {
        if let Some((column, width, beat)) = out.last_mut() {
            let free = beat.notes.iter().all(|n| n.string != found.note.string);
            // Beside a fret of two digits, one of a single digit stands at its first or its second.
            let wide = (*width).max(found.width);
            if free && found.column < *column + wide {
                *width = wide;
                beat.notes.push(found.note);
                continue;
            }
        }
        out.push((found.column, found.width, Beat::new([found.note])));
    }
    out.into_iter().map(|(at, _, beat)| (at, beat)).collect()
}

/// The lines of all strings that stand below each other, as bars.
fn bars(
    strands: &[(usize, Strand<'_>)],
    words: Vec<(usize, String)>,
) -> Result<Vec<Bar>, ChordError> {
    let mut notes = Vec::new();
    let mut edges: Vec<usize> = Vec::new();
    let mut dots = Vec::new();
    let mut end = 0;
    for (at, (line, strand)) in strands.iter().enumerate() {
        let signs = Signs::read(strand, at + 1, *line)?;
        notes.extend(signs.notes);
        edges.extend(signs.bars);
        dots.extend(signs.dots);
        end = end.max(strand.from + strand.signs.len());
    }
    edges.sort_unstable();
    // Lines that most of the strings share are those between bars.
    let shared = |edges: &[usize]| {
        let same = edges.chunk_by(|a, b| a == b);
        let shared = same.filter(|same| 2 * same.len() > strands.len());
        shared.map(|same| same[0]).collect::<Vec<usize>>()
    };
    let mut edges = shared(&edges);
    edges.push(end);
    let mut placed = beats(notes);
    for (column, words) in words {
        // Words stand over the beginning of what they belong to, or a little before it.
        let far = |at: usize| at.abs_diff(column) * if at < column { 5 } else { 2 };
        let near = placed.iter_mut().min_by_key(|(at, _)| far(*at));
        if let Some((_, beat)) = near {
            let gap = if beat.over.is_empty() { "" } else { " " };
            beat.over = format!("{}{gap}{words}", beat.over);
        }
    }
    let mut placed = placed.into_iter().peekable();
    let mut out: Vec<Bar> = Vec::new();
    let mut from = strands.iter().map(|(_, s)| s.from).min().unwrap_or(0);
    let mut begins = false;
    for edge in edges {
        let mut found: Vec<Placed> = Vec::new();
        while let Some(next) = placed.next_if(|(at, _)| *at < edge) {
            found.push(next);
        }
        let near = |place: usize| dots.iter().any(|dot| dot.abs_diff(place) <= 2);
        // Two lines beside each other are one end, and the text begins with a line.
        if found.is_empty() && edge <= from + 2 {
            begins |= near(edge) && dots.iter().any(|dot| *dot > edge && *dot <= edge + 2);
            from = edge + 1;
            continue;
        }
        let ends = dots.iter().any(|dot| *dot < edge && *dot + 2 >= edge);
        let next: Vec<usize> = found
            .iter()
            .skip(1)
            .map(|(at, _)| *at)
            .chain([edge])
            .collect();
        #[allow(clippy::cast_precision_loss)] // A few columns.
        let beats = found
            .into_iter()
            .zip(next)
            .map(|((at, beat), next)| beat.length((next - at) as f32 / UNIT));
        out.push(Bar {
            beats: beats.collect(),
            repeat: [begins, ends],
            heading: String::new(),
        });
        begins = dots.iter().any(|dot| *dot > edge && *dot <= edge + 2);
        from = edge + 1;
    }
    Ok(out)
}

/// The names of the strings, or those of a guitar where six lines have none.
fn names(strands: &[(usize, Strand<'_>)]) -> Vec<String> {
    let names: Vec<String> = strands.iter().map(|(_, s)| s.name.to_owned()).collect();
    if names.iter().all(String::is_empty) && names.len() == 6 {
        return Tab::new(&Tuning::guitar()).strings;
    }
    names
}

/// How many lines stand below each other before their names begin again, where no free line parts them.
fn period(strands: &[(usize, Strand<'_>)]) -> usize {
    let count = strands.len();
    let again = |by: usize| {
        let later = strands.iter().skip(by).zip(strands);
        later
            .map(|((_, a), (_, b))| (a.name, b.name))
            .all(|(a, b)| !a.is_empty() && a == b)
    };
    let found = (2..count).find(|by| count.is_multiple_of(*by) && again(*by));
    found.unwrap_or(count)
}

/// Lets strings that all begin with a line begin at the same column: a name can be longer than others,
/// and the first line of a text has often lost the spaces before it.
fn line_up(strands: &mut [(usize, Strand<'_>)]) {
    if strands.iter().all(|(_, s)| s.signs.first() == Some(&'|')) {
        let from = strands.iter().map(|(_, s)| s.from).max().unwrap_or(0);
        for (_, strand) in strands {
            strand.from = from;
        }
    }
}

/// Whether words over the lines begin a part instead of standing over a beat.
fn is_heading(line: &str, column: usize) -> bool {
    let words = over(line);
    words.len() == 1 && words[0].0 <= column && words[0].1.parse::<Chord>().is_err()
}

pub(super) fn read(text: &str) -> Result<Tab, ChordError> {
    if text.len() > MOST_BYTES {
        return Err(ChordError::TooLong);
    }
    let mut tab: Option<Tab> = None;
    let mut waiting: Vec<&str> = Vec::new();
    let mut lines = text.lines().enumerate().peekable();
    while let Some((at, line)) = lines.next() {
        let Some(first) = strand(line) else {
            if !line.trim().is_empty() {
                waiting.push(line);
            }
            continue;
        };
        let mut strands = vec![(at + 1, first)];
        while let Some((at, next)) = lines.peek().and_then(|(at, l)| Some((*at, strand(l)?))) {
            lines.next();
            strands.push((at + 1, next));
        }
        // Beside strings with names or lines between bars, hyphens alone are none.
        let marked = |s: &Strand<'_>| !s.name.is_empty() || s.signs.contains(&'|');
        if strands.len() == 1 || strands.iter().any(|(_, s)| marked(s)) {
            strands.retain(|(_, s)| !s.is_rule());
        }
        if strands.is_empty() {
            continue;
        }
        let count = period(&strands);
        if count > MOST_STRINGS {
            return Err(ChordError::TooLong);
        }
        let known = tab.get_or_insert_with(|| Tab {
            strings: names(&strands[..count]),
            bars: Vec::new(),
            remarks: Vec::new(),
        });
        if known.strings.len() != count {
            return Err(ChordError::Uneven(at + 1));
        }
        let from = strands[0].1.from;
        let words = waiting.pop_if(|line| !is_heading(line, from));
        let mut words = words.map(over).unwrap_or_default();
        let mut found = Vec::new();
        for strands in strands.chunks_mut(count) {
            line_up(strands);
            found.append(&mut bars(strands, std::mem::take(&mut words))?);
        }
        let heading: Vec<&str> = waiting.drain(..).map(str::trim).collect();
        if let Some(bar) = found.first_mut() {
            bar.heading = heading.join("\n");
        }
        known.bars.append(&mut found);
        let after = strands.into_iter().map(|(_, strand)| strand.after);
        known
            .remarks
            .extend(after.filter(|after| !after.is_empty()));
    }
    let mut tab = tab.ok_or(ChordError::Empty)?;
    let below = waiting.into_iter().map(|line| line.trim().to_owned());
    tab.remarks.extend(below);
    if tab.count() == 0 {
        return Err(ChordError::Empty);
    }
    Ok(tab)
}
