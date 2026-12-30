//! Tablature: which fret of which string sounds after which.

use std::fmt;

use super::tab_text;
use super::{ChordError, MOST_FRET, MOST_NOTES, Note, Tuning};

/// The most beats and bars of a tablature.
pub(super) const MOST_BEATS: usize = MOST_NOTES;
/// The most bytes of the words over one beat.
const MOST_OVER: usize = 80;

/// How a note is played.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Touch {
    /// A finger hammers on the next note of the string.
    Hammer,
    /// The finger pulls off to the next note of the string.
    Pull,
    /// It slides on to the next note of the string, or away if there is none.
    Slide {
        /// Towards higher notes.
        up: bool,
    },
    /// It slides into the note from nowhere.
    SlideIn {
        /// From lower notes.
        up: bool,
    },
    /// The string is bent by so many quarter tones: 4 are a whole tone.
    Bend(u8),
    /// The bent string comes back.
    Release,
    /// The note trembles.
    Vibrato,
    /// Only the overtone sounds.
    Harmonic,
    /// The other hand taps it.
    Tap,
    /// It is hardly heard, or may be left out.
    Ghost,
}

/// One note of a tablature.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TabNote {
    pub(super) string: usize,
    pub(super) fret: Option<u8>,
    pub(super) touches: Vec<Touch>,
}

impl TabNote {
    /// A note on a string, counted from 1 at the highest one as players do, at a fret; 0 is the open
    /// string.
    pub fn new(string: usize, fret: u8) -> TabNote {
        TabNote {
            string,
            fret: Some(fret),
            touches: Vec::new(),
        }
    }

    /// A string that is struck while a finger keeps it from sounding.
    pub fn dead(string: usize) -> TabNote {
        TabNote {
            string,
            fret: None,
            touches: Vec::new(),
        }
    }

    /// Adds how it is played.
    #[must_use]
    pub fn touch(mut self, touch: Touch) -> TabNote {
        if !self.touches.contains(&touch) {
            self.touches.push(touch);
        }
        self
    }

    /// The string, from 1 at the highest one.
    pub fn string(&self) -> usize {
        self.string
    }

    /// The fret, or none for a dead note.
    pub fn fret(&self) -> Option<u8> {
        self.fret
    }

    /// How it is played.
    pub fn touches(&self) -> &[Touch] {
        &self.touches
    }

    pub(super) fn has(&self, touch: Touch) -> bool {
        self.touches.contains(&touch)
    }
}

/// Notes that sound together. Its debug output does not contain its words.
#[derive(Clone, PartialEq)]
pub struct Beat {
    pub(super) notes: Vec<TabNote>,
    pub(super) length: f32,
    pub(super) over: String,
}

impl fmt::Debug for Beat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Beat")
            .field("notes", &self.notes)
            .field("length", &self.length)
            .finish_non_exhaustive()
    }
}

impl Beat {
    /// Notes that sound together; none are a rest.
    pub fn new(notes: impl IntoIterator<Item = TabNote>) -> Beat {
        Beat {
            notes: notes.into_iter().collect(),
            length: 1.0,
            over: String::new(),
        }
    }

    /// How long it lasts beside the others, from 0.25 to 16; 1 without this. Longer ones get more room.
    #[must_use]
    pub fn length(mut self, length: f32) -> Beat {
        self.length = if length.is_finite() {
            length.clamp(0.25, 16.0)
        } else {
            1.0
        };
        self
    }

    /// Words over it, such as the name of a chord.
    #[must_use]
    pub fn over(mut self, words: impl Into<String>) -> Beat {
        self.over = words.into();
        self
    }

    /// Its notes.
    pub fn notes(&self) -> &[TabNote] {
        &self.notes
    }

    /// The words over it.
    pub fn words(&self) -> &str {
        &self.over
    }
}

/// What stands between two lines. Its debug output does not contain its heading.
#[derive(Clone, Default, PartialEq)]
pub(crate) struct Bar {
    pub(super) beats: Vec<Beat>,
    /// It is played again from here, and up to its end.
    pub(super) repeat: [bool; 2],
    /// Words that begin a part, such as "Solo".
    pub(super) heading: String,
}

impl fmt::Debug for Bar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bar")
            .field("beats", &self.beats)
            .field("repeat", &self.repeat)
            .finish_non_exhaustive()
    }
}

/// A tablature: a line for each string, with the frets on them.
///
/// ```
/// use rune_kit_extended::model::chords::{Beat, Tab, TabNote, Touch, Tuning};
/// let read = Tab::parse(
///     "e|-----0-|
///      B|---1---|
///      G|-0h2---|",
/// )?;
/// assert_eq!((read.strings().len(), read.bars()), (3, 1));
/// let bar = [
///     Beat::new([TabNote::new(3, 0).touch(Touch::Hammer)]).over("Am"),
///     Beat::new([TabNote::new(3, 2)]).length(2.0),
/// ];
/// assert_eq!(Tab::new(&Tuning::guitar()).bar(bar)?.beats().count(), 2);
/// # Ok::<(), rune_kit_extended::model::chords::ChordError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    /// The names of the strings, from the highest one.
    pub(super) strings: Vec<String>,
    pub(super) bars: Vec<Bar>,
    /// What stood below the last lines.
    pub(super) remarks: Vec<String>,
}

/// The names of the strings as they stand before the lines: a small letter for the highest one if a
/// lower one has the same name.
fn names(tuning: &Tuning) -> Vec<String> {
    let notes: Vec<Note> = tuning.notes().collect();
    let last = notes.len() - 1;
    let named = notes.iter().enumerate().rev().map(|(at, note)| {
        let name = note.to_string();
        if at == last && notes[..last].contains(note) {
            name.to_ascii_lowercase()
        } else {
            name
        }
    });
    named.collect()
}

impl Tab {
    /// A tablature without notes.
    pub fn new(tuning: &Tuning) -> Tab {
        Tab {
            strings: names(tuning),
            bars: Vec::new(),
            remarks: Vec::new(),
        }
    }

    /// Adds a bar.
    ///
    /// # Errors
    ///
    /// A note stands on a string or a fret that is not there, or it is all too much.
    pub fn bar(mut self, beats: impl IntoIterator<Item = Beat>) -> Result<Tab, ChordError> {
        // One more than is allowed is enough to see that it is too much.
        let beats: Vec<Beat> = beats.into_iter().take(MOST_BEATS + 1).collect();
        let fits = |note: &TabNote| {
            (1..=self.strings.len()).contains(&note.string)
                && note.fret.is_none_or(|fret| fret <= MOST_FRET)
        };
        if !beats.iter().flat_map(|beat| &beat.notes).all(fits) {
            return Err(ChordError::NoPlace);
        }
        if beats.iter().any(|beat| beat.over.len() > MOST_OVER) {
            return Err(ChordError::TooLong);
        }
        self.bars.push(Bar {
            beats,
            ..Bar::default()
        });
        self.checked()
    }

    /// Marks the last bar: whether a part that is played again begins with it, and whether it ends there.
    #[must_use]
    pub fn repeat(mut self, begins: bool, ends: bool) -> Tab {
        if let Some(bar) = self.bars.last_mut() {
            bar.repeat = [begins, ends];
        }
        self
    }

    /// Reads the lines that players write: a line for each string, from the highest one, with frets
    /// between hyphens and `|` between bars.
    ///
    /// Known are `h` and `p`, `/`, `\` and `s`, `b` with or without the fret that is reached, `r`,
    /// `~` and `v`, `x`, `<12>`, `(5)`, `t`, and `:`, `o` or `*` beside a line for a part that is
    /// played again. Words over the lines go to the beats below them.
    ///
    /// # Errors
    ///
    /// There are no such lines, a sign is not known, or it is all too much.
    pub fn parse(text: &str) -> Result<Tab, ChordError> {
        tab_text::read(text)?.checked()
    }

    fn checked(self) -> Result<Tab, ChordError> {
        let all = self.beats().count() + self.bars.len();
        if all > MOST_BEATS || self.count() > MOST_NOTES {
            return Err(ChordError::TooLong);
        }
        Ok(self)
    }

    /// The names of the strings, from the highest one.
    pub fn strings(&self) -> &[String] {
        &self.strings
    }

    /// How many bars there are.
    pub fn bars(&self) -> usize {
        self.bars.len()
    }

    /// The beats of all bars, each with the place of its bar.
    pub fn beats(&self) -> impl Iterator<Item = (usize, &Beat)> {
        let bars = self.bars.iter().enumerate();
        bars.flat_map(|(at, bar)| bar.beats.iter().map(move |beat| (at, beat)))
    }

    /// What stood below the last lines of the text.
    pub fn remarks(&self) -> &[String] {
        &self.remarks
    }

    /// Whether a part that is played again begins with a bar, and whether it ends there.
    pub fn repeats(&self, bar: usize) -> [bool; 2] {
        self.bars.get(bar).map_or([false; 2], |bar| bar.repeat)
    }

    /// The same tablature with other words over its beats.
    pub(crate) fn with_words(&self, words: impl Fn(&str) -> String) -> Tab {
        let mut tab = self.clone();
        for beat in tab.bars.iter_mut().flat_map(|bar| &mut bar.beats) {
            if !beat.over.is_empty() {
                beat.over = words(&beat.over);
            }
        }
        tab
    }

    /// How many notes there are.
    pub(super) fn count(&self) -> usize {
        self.beats().map(|(_, beat)| beat.notes.len()).sum()
    }
}
