//! The names of the notes and how they move.

use std::fmt;

/// How the notes are called.
///
/// Where German is spoken, `H` is the note below C, and `B` the one that others call B flat. The two
/// cannot be told apart by looking at a text, so the host says which it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Naming {
    /// `B` below C, and `B♭` below that.
    #[default]
    English,
    /// `H` below C, and `B` below that. A small letter is a minor chord, and `Fis` or `Es` are read too.
    German,
}

/// The steps from C to each letter, in half steps.
const STEPS: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const LETTERS: [char; 7] = ['C', 'D', 'E', 'F', 'G', 'A', 'B'];

/// A note without its octave: a letter, and by how many half steps it is raised or lowered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Note {
    /// From 0 for C to 6 for B.
    letter: u8,
    /// From -2 to 2.
    raised: i8,
}

impl Note {
    /// The note of a letter from A to G, raised by half steps from -2 to 2.
    pub fn new(letter: char, raised: i8) -> Option<Note> {
        let at = LETTERS.iter().position(|l| *l == letter)?;
        let letter = u8::try_from(at).ok()?;
        (-2..=2)
            .contains(&raised)
            .then_some(Note { letter, raised })
    }

    /// Its letter from A to G, in English.
    pub fn letter(self) -> char {
        LETTERS[usize::from(self.letter)]
    }

    /// By how many half steps it is raised, or lowered if negative.
    pub fn raised(self) -> i8 {
        self.raised
    }

    /// The half steps from C upwards, 0 to 11. Notes that sound the same have the same number.
    pub fn place(self) -> u8 {
        let place = STEPS[usize::from(self.letter)] + i32::from(self.raised);
        u8::try_from(place.rem_euclid(12)).unwrap_or(0)
    }

    /// The note with this place that is written most often: with a flat, but F sharp, and C sharp and
    /// G sharp in minor.
    pub(super) fn usual(place: i32, minor: bool) -> Note {
        let names: [(u8, i8); 12] = [
            (0, 0),
            if minor { (0, 1) } else { (1, -1) },
            (1, 0),
            (2, -1),
            (2, 0),
            (3, 0),
            (3, 1),
            (4, 0),
            if minor { (4, 1) } else { (5, -1) },
            (5, 0),
            (6, -1),
            (6, 0),
        ];
        let at = usize::try_from(place.rem_euclid(12)).unwrap_or(0);
        let (letter, raised) = names[at];
        Note { letter, raised }
    }

    /// The way from one note up to another.
    pub(super) fn way(from: Note, to: Note) -> Way {
        Way {
            letters: i32::from(to.letter) - i32::from(from.letter),
            steps: i32::from(to.place()) - i32::from(from.place()),
        }
    }

    /// The note at the end of a way. Where it would need two signs, its usual name is taken.
    pub(super) fn moved(self, way: Way) -> Note {
        let letter = (i32::from(self.letter) + way.letters).rem_euclid(7);
        let place = (i32::from(self.place()) + way.steps).rem_euclid(12);
        let at = usize::try_from(letter).unwrap_or(0);
        let raised = (place - STEPS[at] + 6).rem_euclid(12) - 6;
        match (u8::try_from(letter), i8::try_from(raised)) {
            (Ok(letter), Ok(raised)) if (-1..=1).contains(&raised) => Note { letter, raised },
            _ => Note::usual(place, false),
        }
    }

    /// Reads the name at the start of a text; the rest, and whether the letter was a small one.
    pub(super) fn read(text: &str, naming: Naming) -> Option<(Note, bool, &str)> {
        let first = text.chars().next()?;
        let small = first.is_ascii_lowercase();
        if small && naming == Naming::English {
            return None;
        }
        let rest = &text[first.len_utf8()..];
        let first = first.to_ascii_uppercase();
        let (letter, natural) = match (first, naming) {
            ('H', Naming::German) => ('B', 0),
            ('B', Naming::German) => ('B', -1),
            ('A'..='G', _) => (first, 0),
            _ => return None,
        };
        let (mut raised, after) = signs(rest, first, naming);
        // "Bb" in a German song is B flat all the same: nobody means the note below it.
        if naming == Naming::German && first == 'B' && raised == -1 && !rest.starts_with("es") {
            raised = 0;
        }
        let rest = after;
        Note::new(letter, natural + raised).map(|note| (note, small, rest))
    }

    /// Its name with `♯` and `♭`.
    pub fn name(self, naming: Naming) -> String {
        let (letter, raised) = match (naming, self.letter, self.raised) {
            (Naming::German, 6, -1) => ('B', 0),
            (Naming::German, 6, raised) => ('H', raised),
            (_, _, raised) => (self.letter(), raised),
        };
        let sign = if raised > 0 { "♯" } else { "♭" };
        format!("{letter}{}", sign.repeat(raised.unsigned_abs().into()))
    }
}

/// The signs after the letter of a note.
fn signs(rest: &str, letter: char, naming: Naming) -> (i8, &str) {
    let sharp = rest.trim_start_matches(['#', '♯']);
    if sharp.len() < rest.len() {
        let count = rest[..rest.len() - sharp.len()].chars().count();
        return (i8::try_from(count).unwrap_or(i8::MAX), sharp);
    }
    let flat = rest.trim_start_matches(['b', '♭']);
    if flat.len() < rest.len() {
        let count = rest[..rest.len() - flat.len()].chars().count();
        return (-i8::try_from(count).unwrap_or(i8::MAX), flat);
    }
    if naming == Naming::German {
        if let Some(rest) = rest.strip_prefix("is") {
            return (1, rest);
        }
        if let Some(rest) = rest.strip_prefix("es") {
            return (-1, rest);
        }
        // As and Es, but not Asus4.
        if matches!(letter, 'A' | 'E')
            && let Some(rest) = rest.strip_prefix('s')
            && !rest.starts_with("us")
        {
            return (-1, rest);
        }
    }
    (0, rest)
}

/// How far a note moves: in letters and in half steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Way {
    letters: i32,
    steps: i32,
}

impl fmt::Display for Note {
    /// The English name.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name(Naming::English))
    }
}
