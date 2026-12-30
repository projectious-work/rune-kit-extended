//! What stands behind the root of a chord, and which notes it means.

/// One part of the name of a chord behind its root.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChordPart {
    /// `m`: a minor third.
    Minor,
    /// `maj`: the seventh is a major one.
    Major,
    /// `dim`: minor third and flat fifth.
    Diminished,
    /// `ø`: the same with a minor seventh.
    HalfDiminished,
    /// `aug`: a sharp fifth.
    Augmented,
    /// `sus2` or `sus4`: this step instead of the third.
    Suspended(u8),
    /// `add9`: this step without the seventh.
    Added(u8),
    /// `5`, `6`, `7`, `9`, `11` or `13`.
    Number(u8),
    /// `♯9`: this step, raised.
    Sharp(u8),
    /// `♭5`: this step, lowered.
    Flat(u8),
    /// `alt`: fifth and ninth, both raised or lowered.
    Altered,
    /// `no3`: without this step.
    Without(u8),
}

use ChordPart::{
    Added, Altered, Augmented, Diminished, Flat, HalfDiminished, Major, Minor, Number, Sharp,
    Suspended, Without,
};

/// The most parts of one chord.
const MOST: usize = 8;

/// The words of the parts, longer ones before those that they begin with.
const WORDS: [(&str, ChordPart); 25] = [
    ("major", Major),
    ("maj", Major),
    ("Maj", Major),
    ("MAJ", Major),
    ("ma", Major),
    ("M", Major),
    ("Δ", Major),
    ("△", Major),
    ("minor", Minor),
    ("min", Minor),
    ("mi", Minor),
    ("m", Minor),
    ("-", Minor),
    ("dim", Diminished),
    ("°", Diminished),
    ("o", Diminished),
    ("ø", HalfDiminished),
    ("aug", Augmented),
    ("+", Augmented),
    ("sus2", Suspended(2)),
    ("sus4", Suspended(4)),
    ("sus", Suspended(4)),
    ("alt", Altered),
    ("add", Added(0)),
    ("no", Without(0)),
];

/// The steps that a number can mean, longer ones first.
const NUMBERS: [u8; 9] = [13, 11, 10, 9, 7, 6, 5, 4, 2];

fn number(text: &str) -> Option<(u8, &str)> {
    let found = NUMBERS.iter().chain(&[3]).find_map(|n| {
        let rest = text.strip_prefix(n.to_string().as_str())?;
        Some((*n, rest))
    });
    found.filter(|(_, rest)| !rest.starts_with(|c: char| c.is_ascii_digit()))
}

/// The parts of what stands behind a root, or none if a sign of it is not known.
pub(super) fn read(mut text: &str) -> Option<Vec<ChordPart>> {
    let mut parts: Vec<ChordPart> = Vec::new();
    loop {
        text = text.trim_start_matches(['(', ')', ',', ' ']);
        // The stroke of 6/9, which stands before no other number.
        if parts.last() == Some(&Number(6)) && text.starts_with("/9") {
            text = &text[1..];
        }
        if text.is_empty() {
            return Some(parts);
        }
        if parts.len() == MOST {
            return None;
        }
        // "69" is six and nine.
        if let Some(rest) = text.strip_prefix("69") {
            parts.extend([Number(6), Added(9)]);
            text = rest;
            continue;
        }
        let first = text.chars().next()?;
        let after = &text[first.len_utf8()..];
        let after_number = matches!(parts.last(), Some(Number(_) | Sharp(_) | Flat(_)));
        let step = number(after).filter(|(n, _)| matches!(n, 5 | 9 | 11 | 13));
        let altered = match (first, step) {
            ('#' | '♯', Some((n, rest))) => Some((Sharp(n), rest)),
            ('b' | '♭', Some((n, rest))) => Some((Flat(n), rest)),
            ('+', Some((n, rest))) if after_number => Some((Sharp(n), rest)),
            ('-', Some((n, rest))) if after_number => Some((Flat(n), rest)),
            _ => None,
        };
        let (part, rest) = match altered.or_else(|| {
            let (n, rest) = number(text)?;
            let part = match n {
                2 => Suspended(2),
                4 => Suspended(4),
                3 | 10 => return None,
                // C6/9: a ninth without the seventh.
                9 if parts.contains(&Number(6)) => Added(9),
                _ => Number(n),
            };
            Some((part, rest))
        }) {
            Some(found) => found,
            None => word(text)?,
        };
        parts.push(part);
        text = rest;
    }
}

fn word(text: &str) -> Option<(ChordPart, &str)> {
    let (part, rest) = WORDS.iter().find_map(|(word, part)| {
        let rest = text.strip_prefix(word)?;
        // "madd9", "maug" and "malt" are minor chords.
        let other = *word == "ma" && ["dd", "ug", "lt"].iter().any(|r| rest.starts_with(r));
        (!other).then_some((*part, rest))
    })?;
    let numbered = |make: fn(u8) -> ChordPart| {
        let (n, rest) = number(rest)?;
        Some((make(n), rest))
    };
    match part {
        Added(_) => numbered(Added),
        Without(_) => numbered(Without),
        part => Some((part, rest)),
    }
}

/// The parts as they are written most often.
pub(super) fn write(parts: &[ChordPart]) -> String {
    let mut out = String::new();
    for (at, part) in parts.iter().enumerate() {
        let words = match *part {
            Minor => "m".to_owned(),
            Major => "maj".to_owned(),
            Diminished => "dim".to_owned(),
            HalfDiminished => "ø".to_owned(),
            Augmented => "aug".to_owned(),
            Suspended(n) => format!("sus{n}"),
            Added(9) if at > 0 && parts[at - 1] == Number(6) => "/9".to_owned(),
            Added(n) => format!("add{n}"),
            // Two numbers beside each other would be one.
            Number(n) if out.ends_with(|c: char| c.is_ascii_digit()) => format!("({n})"),
            Number(n) => n.to_string(),
            // Next to the root the sign would belong to the root.
            Sharp(n) if at == 0 => format!("(♯{n})"),
            Flat(n) if at == 0 => format!("(♭{n})"),
            Sharp(n) => format!("♯{n}"),
            Flat(n) => format!("♭{n}"),
            Altered => "alt".to_owned(),
            Without(n) => format!("(no{n})"),
        };
        out.push_str(&words);
    }
    out
}

/// Where a step above the root lies, in half steps within an octave.
fn step(n: u8) -> u8 {
    match n {
        2 | 9 => 2,
        3 | 10 => 4,
        4 | 11 => 5,
        6 | 13 => 9,
        7 => 10,
        _ => 7,
    }
}

/// The half steps above the root that belong to the chord, one bit for each from the lowest on.
pub(super) fn tones(parts: &[ChordPart]) -> u16 {
    let has = |part: ChordPart| parts.contains(&part);
    let mut tones = 1u16;
    let mut set = |place: u8, on: bool| {
        let bit = 1 << (place % 12);
        tones = if on { tones | bit } else { tones & !bit };
    };
    let suspended = parts.iter().any(|p| matches!(p, Suspended(_)));
    let low = has(Minor) || has(Diminished) || has(HalfDiminished);
    if !suspended && !has(Number(5)) {
        set(if low { 3 } else { 4 }, true);
    }
    let flat = has(Diminished) || has(HalfDiminished);
    set(
        match (flat, has(Augmented)) {
            (true, _) => 6,
            (_, true) => 8,
            _ => 7,
        },
        true,
    );
    let seventh = match (has(Major), has(Diminished)) {
        (true, _) => 11,
        (_, true) => 9,
        _ => 10,
    };
    if has(HalfDiminished) {
        set(10, true);
    }
    for part in parts {
        match *part {
            Suspended(n) | Added(n) => set(step(n), true),
            Number(6) => set(9, true),
            Number(n) if n >= 7 => {
                set(seventh, true);
                for above in [9, 11, 13] {
                    if above <= n && (above != 11 || n == 11) {
                        set(step(above), true);
                    }
                }
            }
            _ => {}
        }
    }
    if has(Altered) {
        set(10, true);
        set(7, false);
        for place in [1, 3, 6, 8] {
            set(place, true);
        }
    }
    for part in parts {
        let (n, place) = match *part {
            Sharp(n) => (n, step(n) + 1),
            Flat(n) => (n, step(n) + 11),
            Without(n) => {
                if n == 3 {
                    set(3, false);
                }
                set(step(n), false);
                continue;
            }
            _ => continue,
        };
        set(step(n), false);
        set(place, true);
    }
    tones
}
