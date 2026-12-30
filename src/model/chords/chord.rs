//! A chord by its name.

use std::fmt;
use std::str::FromStr;

use super::note::Way;
use super::quality::{ChordPart, read, tones, write};
use super::{ChordError, Naming, Note};

/// The most bytes of the name of a chord.
const MOST: usize = 40;

/// A chord by its name, such as `F♯m7/C♯`: its root, what is built on it and the lowest note.
///
/// ```
/// use rune_kit_extended::model::chords::{Chord, Naming};
/// let chord: Chord = "Bbmaj7/D".parse()?;
/// assert_eq!(chord.to_string(), "B♭maj7/D");
/// assert_eq!(chord.transposed(2).to_string(), "Cmaj7/E");
/// assert_eq!(Chord::parse("Hm", Naming::German)?.to_string(), "Bm");
/// # Ok::<(), rune_kit_extended::model::chords::ChordError>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Chord {
    root: Note,
    parts: Vec<ChordPart>,
    bass: Option<Note>,
}

impl Chord {
    /// Reads the name of a chord with `#` or `♯` and `b` or `♭`.
    ///
    /// # Errors
    ///
    /// It is no chord that this library knows.
    pub fn parse(text: &str, naming: Naming) -> Result<Chord, ChordError> {
        let text = text.trim();
        if text.len() > MOST {
            return Err(ChordError::NoChord);
        }
        Chord::read(text, naming).ok_or(ChordError::NoChord)
    }

    fn read(text: &str, naming: Naming) -> Option<Chord> {
        let (root, small, rest) = Note::read(text, naming)?;
        // What stands behind the last slash is a note, or it belongs to 6/9.
        let bass = rest.rsplit_once('/').and_then(|(before, after)| {
            let (note, _, rest) = Note::read(after, naming)?;
            rest.is_empty().then_some((before, note))
        });
        let (rest, bass) = bass.map_or((rest, None), |(rest, note)| (rest, Some(note)));
        let mut parts = read(rest)?;
        if small && parts.first() != Some(&ChordPart::Minor) {
            parts.insert(0, ChordPart::Minor);
        }
        Some(Chord { root, parts, bass })
    }

    /// The note that it is built on.
    pub fn root(&self) -> Note {
        self.root
    }

    /// What its name says behind the root.
    pub fn parts(&self) -> &[ChordPart] {
        &self.parts
    }

    /// The lowest note, if the name says one.
    pub fn bass(&self) -> Option<Note> {
        self.bass
    }

    /// Whether its third is a minor one.
    pub fn is_minor(&self) -> bool {
        self.tones() & 0b1_1000 == 0b1000
    }

    /// The half steps above the root that belong to it, one bit for each: bit 0 is the root itself. The
    /// lowest note is not among them if it is another one.
    pub fn tones(&self) -> u16 {
        tones(&self.parts)
    }

    /// Whether a note belongs to it.
    pub fn holds(&self, note: Note) -> bool {
        let above = (note.place() + 12 - self.root.place()) % 12;
        self.tones() >> above & 1 == 1 || self.bass.is_some_and(|b| b.place() == note.place())
    }

    /// Its name with `♯` and `♭`.
    pub fn name(&self, naming: Naming) -> String {
        let bass = self.bass.map(|b| format!("/{}", b.name(naming)));
        let rest = write(&self.parts);
        format!(
            "{}{rest}{}",
            self.root.name(naming),
            bass.unwrap_or_default()
        )
    }

    /// The same chord so many half steps higher, or lower if negative. Its root gets the name that is
    /// written most often there.
    #[must_use]
    pub fn transposed(&self, steps: i32) -> Chord {
        self.moved(self.way(steps))
    }

    /// The way that its root takes when it moves by half steps.
    pub(super) fn way(&self, steps: i32) -> Way {
        if steps % 12 == 0 {
            return Note::way(self.root, self.root);
        }
        let place = i32::from(self.root.place()) + steps % 12;
        Note::way(self.root, Note::usual(place, self.is_minor()))
    }

    pub(super) fn moved(&self, way: Way) -> Chord {
        Chord {
            root: self.root.moved(way),
            parts: self.parts.clone(),
            bass: self.bass.map(|b| b.moved(way)),
        }
    }
}

impl fmt::Display for Chord {
    /// The name in English.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name(Naming::English))
    }
}

impl FromStr for Chord {
    type Err = ChordError;

    /// Reads an English name.
    fn from_str(text: &str) -> Result<Chord, ChordError> {
        Chord::parse(text, Naming::English)
    }
}
