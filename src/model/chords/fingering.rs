//! Where the fingers stand on the strings.

use super::known;
use super::{Chord, ChordError, MOST_FRET, MOST_STRINGS, Naming, Note};

/// What happens on one string.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stop {
    /// It is not played.
    Muted,
    /// It sounds as it is tuned.
    Open,
    /// It is pressed down at this fret, from 1.
    Fret(u8),
}

/// A finger that lies across several strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Barre {
    /// The fret.
    pub fret: u8,
    /// The first and the last string, counted from 0 at the lowest one.
    pub strings: [usize; 2],
}

/// The strings of an instrument, from the one that a player calls the lowest.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Tuning {
    /// Each note and its half steps above the lowest C.
    strings: Vec<(Note, i32)>,
}

impl Tuning {
    /// A guitar: E A D G B E.
    pub fn guitar() -> Tuning {
        Tuning::known(&["E2", "A2", "D3", "G3", "B3", "E4"])
    }

    /// A bass guitar with four strings: E A D G.
    pub fn bass() -> Tuning {
        Tuning::known(&["E1", "A1", "D2", "G2"])
    }

    /// A ukulele: G C E A, with a high G.
    pub fn ukulele() -> Tuning {
        Tuning::known(&["G4", "C4", "E4", "A4"])
    }

    /// A mandolin: G D A E, each string for a pair.
    pub fn mandolin() -> Tuning {
        Tuning::known(&["G3", "D4", "A4", "E5"])
    }

    fn known(notes: &[&str]) -> Tuning {
        Tuning::new(notes).unwrap_or_else(|_| Tuning {
            strings: Vec::new(),
        })
    }

    /// Strings by their notes with the octave, such as `E2` or `F#3`, in English names.
    ///
    /// # Errors
    ///
    /// A note cannot be read, there is no string, or there are more than
    /// [`MOST_STRINGS`].
    pub fn new(notes: &[&str]) -> Result<Tuning, ChordError> {
        if notes.is_empty() || notes.len() > MOST_STRINGS {
            return Err(ChordError::NoTuning);
        }
        let read = |text: &&str| {
            let (note, _, octave) = Note::read(text, Naming::English)?;
            let octave: i32 = octave.parse().ok().filter(|o| (0..=9).contains(o))?;
            // The place alone would lose the octave of a C flat.
            let natural = Note::new(note.letter(), 0)?;
            let steps = i32::from(natural.place()) + i32::from(note.raised());
            Some((note, octave * 12 + steps))
        };
        let strings: Option<Vec<_>> = notes.iter().map(read).collect();
        let strings = strings.ok_or(ChordError::NoTuning)?;
        Ok(Tuning { strings })
    }

    /// The notes of the open strings.
    pub fn notes(&self) -> impl ExactSizeIterator<Item = Note> {
        self.strings.iter().map(|(note, _)| *note)
    }

    /// How many strings there are.
    pub fn count(&self) -> usize {
        self.strings.len()
    }

    /// The half steps above the lowest C that a string sounds at a fret.
    pub(super) fn height(&self, string: usize, fret: u8) -> Option<i32> {
        let (_, open) = self.strings.get(string)?;
        Some(open + i32::from(fret))
    }

    /// The half steps from C, 0 to 11, that each string sounds with these fingers.
    pub fn sounding(&self, fingering: &Fingering) -> Vec<Option<u8>> {
        let stops = fingering.stops.iter().enumerate();
        let sound = stops.map(|(string, stop)| {
            let fret = match stop {
                Stop::Muted => return None,
                Stop::Open => 0,
                Stop::Fret(fret) => *fret,
            };
            let height = self.height(string, fret)?;
            u8::try_from(height.rem_euclid(12)).ok()
        });
        sound.collect()
    }
}

/// How many frets one picture can show.
pub(super) const SPAN: u8 = 7;

/// Where the fingers stand for one chord, from the lowest string on.
///
/// ```
/// use rune_kit_extended::model::chords::{Fingering, Stop};
/// let a_minor = Fingering::parse("x02210")?.fingers("--231-");
/// assert_eq!(a_minor.stops()[2], Stop::Fret(2));
/// assert_eq!(a_minor.finger(4), Some('1'));
/// # Ok::<(), rune_kit_extended::model::chords::ChordError>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Fingering {
    stops: Vec<Stop>,
    fingers: Vec<Option<char>>,
}

impl Fingering {
    /// Fingers from what happens on each string.
    ///
    /// # Errors
    ///
    /// There is no string or too many, a fret is above [`MOST_FRET`], or the frets
    /// lie further apart than any hand reaches.
    pub fn new(stops: &[Stop]) -> Result<Fingering, ChordError> {
        let frets = stops.iter().filter_map(|stop| match stop {
            Stop::Fret(fret) => Some(*fret),
            _ => None,
        });
        let (low, high) = frets.fold((u8::MAX, 0), |(l, h), f| (l.min(f), h.max(f)));
        let reach = high == 0 || (low > 0 && high - low < SPAN && high <= MOST_FRET);
        if stops.is_empty() || stops.len() > MOST_STRINGS || !reach {
            return Err(ChordError::NoFingering);
        }
        Ok(Fingering {
            stops: stops.to_vec(),
            fingers: vec![None; stops.len()],
        })
    }

    /// Reads a sign for each string, such as `x32010`, or with spaces or hyphens between them where a
    /// fret has two digits, such as `x-10-12-12-12-10`.
    ///
    /// # Errors
    ///
    /// Like [`Fingering::new`], or a sign is not known.
    pub fn parse(text: &str) -> Result<Fingering, ChordError> {
        let text = text.trim();
        if text.len() > 4 * MOST_STRINGS {
            return Err(ChordError::NoFingering);
        }
        let apart = |c: char| c == ' ' || c == '-' || c == ',';
        let stops: Option<Vec<Stop>> = if text.contains(apart) {
            let parts = text.split(apart).filter(|part| !part.is_empty());
            parts.map(Stop::read).collect()
        } else {
            let signs = text.char_indices();
            signs
                .map(|(at, c)| Stop::read(&text[at..at + c.len_utf8()]))
                .collect()
        };
        Fingering::new(&stops.ok_or(ChordError::NoFingering)?)
    }

    /// Which finger stands on each string, one sign for each: `1` to `4`, `T` for the thumb, and
    /// anything else for none. Signs beyond the strings are left out.
    #[must_use]
    pub fn fingers(mut self, fingers: &str) -> Fingering {
        let signs = fingers.chars().map(|c| c.to_ascii_uppercase());
        let signs = signs.map(|c| matches!(c, '1'..='4' | 'T').then_some(c));
        let signs = signs.chain(std::iter::repeat(None));
        self.fingers = signs.take(self.stops.len()).collect();
        self
    }

    /// A fingering that players use often for this chord, for a guitar or a ukulele in their usual
    /// tuning. `None` for another tuning, and for a chord that this library knows none for.
    pub fn known(chord: &Chord, tuning: &Tuning) -> Option<Fingering> {
        known::fingering(chord, tuning)
    }

    /// What happens on each string.
    pub fn stops(&self) -> &[Stop] {
        &self.stops
    }

    /// The finger on a string: `1` to `4`, or `T` for the thumb.
    pub fn finger(&self, string: usize) -> Option<char> {
        self.fingers.get(string).copied().flatten()
    }

    /// The lowest and the highest fret that is pressed.
    pub fn frets(&self) -> Option<[u8; 2]> {
        let frets = self.stops.iter().filter_map(|stop| match stop {
            Stop::Fret(fret) => Some(*fret),
            _ => None,
        });
        frets.fold(None, |found, fret| match found {
            None => Some([fret, fret]),
            Some([low, high]) => Some([low.min(fret), high.max(fret)]),
        })
    }

    /// The fingers that lie across several strings: where one finger is said for several strings at a
    /// fret, or, without any finger, across the lowest fret if more strings are pressed than a hand has
    /// fingers.
    pub fn barres(&self) -> Vec<Barre> {
        let on = |fret: u8, finger: Option<char>| {
            let strings = (0..self.stops.len()).filter(move |&at| {
                self.stops[at] == Stop::Fret(fret)
                    && (finger.is_none() || self.fingers[at] == finger)
            });
            let strings: Vec<_> = strings.collect();
            match (strings.first(), strings.last()) {
                (Some(&first), Some(&last)) if first < last => Some(Barre {
                    fret,
                    strings: [first, last],
                }),
                _ => None,
            }
        };
        let Some([low, high]) = self.frets() else {
            return Vec::new();
        };
        if self.fingers.iter().all(Option::is_none) {
            let pressed = self.stops.iter().filter(|s| matches!(s, Stop::Fret(_)));
            let barre = (pressed.count() > 4).then(|| on(low, None)).flatten();
            return barre.into_iter().collect();
        }
        let mut found = Vec::new();
        for fret in low..=high {
            let fingers = ['1', '2', '3', '4', 'T'];
            found.extend(fingers.iter().filter_map(|f| on(fret, Some(*f))));
        }
        found
    }
}

impl Stop {
    /// `x`, `X` or `N` for a string that is not played, else the number of the fret.
    pub(super) fn read(text: &str) -> Option<Stop> {
        match text {
            "x" | "X" | "N" | "n" => Some(Stop::Muted),
            _ => match text.parse().ok()? {
                0 => Some(Stop::Open),
                fret => Some(Stop::Fret(fret)),
            },
        }
    }
}
