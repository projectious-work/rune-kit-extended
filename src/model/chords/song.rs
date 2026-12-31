//! A song: its words with the chords over them, in sections.

use std::fmt;

use super::note::Way;
use super::source;
use super::{Chord, ChordError, Fingering, GridCell, Naming, Tab, Tuning};

/// What is known about a song.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Detail {
    /// Its title.
    Title,
    /// A second title.
    Subtitle,
    /// Who plays it.
    Artist,
    /// Who wrote the music.
    Composer,
    /// Who wrote the words.
    Lyricist,
    /// Who arranged it.
    Arranger,
    /// Who holds the rights.
    Copyright,
    /// The album.
    Album,
    /// The year.
    Year,
    /// The key.
    Key,
    /// The time, such as 3/4.
    Time,
    /// The beats in a minute.
    Tempo,
    /// How long it takes.
    Duration,
    /// The fret on which a capo sits.
    Capo,
}

/// What a section is.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SectionKind {
    /// Lines without a name.
    Plain,
    /// A verse.
    Verse,
    /// The chorus.
    Chorus,
    /// A bridge.
    Bridge,
    /// Tablature.
    Tab,
    /// Chords by their bars.
    Grid,
    /// The chorus is sung again here.
    Recall,
    /// A section with this name.
    Other(String),
}

/// What stands over a syllable.
#[derive(Clone, PartialEq, Eq)]
pub enum ChordMark {
    /// A chord.
    Chord(Chord),
    /// A remark, or the name of a chord that this library does not know. It does not move with the key.
    Words(String),
}

/// A piece of a line with what stands over its beginning. Its debug output does not contain its words.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct LyricPiece {
    /// The chord over it.
    pub over: Option<ChordMark>,
    /// The words.
    pub words: String,
}

/// A line of a song. Its debug output does not contain its words.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub enum SongLine {
    /// Words with chords over them; empty for a line that is left free.
    Lyrics(Vec<LyricPiece>),
    /// A remark for who plays.
    Comment(String),
    /// Tablature.
    Tab(Tab),
    /// Chords by their bars.
    Grid(Vec<GridCell>),
    /// A line that is shown as it is written.
    AsWritten(String),
}

/// A part of a song. Its debug output does not contain its words.
#[derive(Clone, PartialEq)]
pub struct Section {
    /// What it is.
    pub kind: SectionKind,
    /// The name that the author gave it; may be empty.
    pub label: String,
    /// Its lines.
    pub lines: Vec<SongLine>,
}

macro_rules! silent {
    ($($name:ident: $text:literal)+) => {
        $(impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str($text)
            }
        })+
    };
}

silent! {
    ChordMark: "ChordMark(..)"
    LyricPiece: "LyricPiece(..)"
    SongLine: "SongLine(..)"
    Section: "Section(..)"
    Song: "Song(..)"
}

/// What the reader of a text wants its author to know.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HintKind {
    /// This directive is not known and was left out.
    Directive(String),
    /// This is no chord that the library knows; it stands there as it is written.
    Chord(String),
    /// This section has no end.
    NotClosed,
    /// The fingers of this chord cannot be read.
    Fingering(String),
    /// These lines are no tablature; they stand there as they are written.
    Tab(ChordError),
}

/// A hint and the line that it is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hint {
    /// The line, from 1.
    pub line: usize,
    /// What it says.
    pub kind: HintKind,
}

/// The most hints of one song.
pub(super) const MOST_HINTS: usize = 50;

/// A song: what is known about it, and its sections. Its debug output does not contain its words.
///
/// ```
/// use rune_kit_extended::model::chords::{Detail, Naming, Song};
/// let song = Song::parse(
///     "{title: Shenandoah}\n{key: C}\nOh Shenandoah, I [F]long to [C]hear you",
///     Naming::English,
/// )?;
/// assert_eq!(song.detail(Detail::Title), Some("Shenandoah"));
/// let higher = song.transposed(2);
/// let chords: Vec<_> = higher.chords().iter().map(ToString::to_string).collect();
/// assert_eq!(chords, ["G", "D"]);
/// # Ok::<(), rune_kit_extended::model::chords::ChordError>(())
/// ```
#[derive(Clone, Default, PartialEq)]
pub struct Song {
    pub(super) details: Vec<(Detail, String)>,
    pub(super) key: Option<Chord>,
    pub(super) sections: Vec<Section>,
    pub(super) fingerings: Vec<(Chord, Fingering)>,
    pub(super) hints: Vec<Hint>,
}

impl Song {
    /// Reads the notation of `ChordPro`: chords in brackets before the syllable where they begin, and
    /// directives in braces. `naming` says how the chords of the text are called.
    ///
    /// The reader takes what it can: what it does not know stands there as it is written or is left out,
    /// and [`Song::hints`] says so.
    ///
    /// # Errors
    ///
    /// There is no line in the text, or it is too long.
    pub fn parse(text: &str, naming: Naming) -> Result<Song, ChordError> {
        source::read(text, naming)
    }

    /// The first thing that is known of this kind.
    pub fn detail(&self, detail: Detail) -> Option<&str> {
        self.all(detail).next()
    }

    /// All that is known of this kind, such as two composers.
    pub fn all(&self, detail: Detail) -> impl Iterator<Item = &str> {
        let same = self.details.iter().filter(move |(d, _)| *d == detail);
        same.map(|(_, text)| text.as_str())
    }

    /// The key, if the text says one.
    pub fn key(&self) -> Option<&Chord> {
        self.key.as_ref()
    }

    /// The sections in their order.
    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// What the reader wants the author to know.
    pub fn hints(&self) -> &[Hint] {
        &self.hints
    }

    /// The chords of the song, each once, in the order in which they come first.
    pub fn chords(&self) -> Vec<&Chord> {
        let mut seen = std::collections::HashSet::new();
        self.each().filter(|chord| seen.insert(*chord)).collect()
    }

    fn each(&self) -> impl Iterator<Item = &Chord> {
        let lines = self.sections.iter().flat_map(|section| &section.lines);
        lines.flat_map(|line| {
            let (pieces, cells): (&[LyricPiece], &[GridCell]) = match line {
                SongLine::Lyrics(pieces) => (pieces, &[]),
                SongLine::Grid(cells) => (&[], cells),
                _ => (&[], &[]),
            };
            let over = pieces.iter().filter_map(|piece| match &piece.over {
                Some(ChordMark::Chord(chord)) => Some(chord),
                _ => None,
            });
            over.chain(cells.iter().filter_map(|cell| match cell {
                GridCell::Chord(chord) => Some(chord),
                _ => None,
            }))
        })
    }

    /// How the fingers stand for a chord: as the song defines it, or as players often do.
    pub fn fingering(&self, chord: &Chord, tuning: &Tuning) -> Option<Fingering> {
        let bass = |c: &Chord| c.bass().map(super::Note::place);
        let defined = self.fingerings.iter().rev().find(|(known, fingering)| {
            known.root().place() == chord.root().place()
                && known.tones() == chord.tones()
                && bass(known) == bass(chord)
                && fingering.stops().len() == tuning.count()
        });
        let defined = defined.map(|(_, fingering)| fingering.clone());
        defined.or_else(|| Fingering::known(chord, tuning))
    }

    /// The same song so many half steps higher, or lower if negative.
    ///
    /// Every chord moves the same way as the key, so that a chord keeps its place in it; without a key,
    /// the first chord counts as one. Tablature does not move.
    #[must_use]
    pub fn transposed(&self, steps: i32) -> Song {
        let mut song = self.clone();
        if steps % 12 == 0 {
            return song;
        }
        let Some(way) = self
            .key
            .as_ref()
            .or(self.each().next())
            .map(|k| k.way(steps))
        else {
            return song;
        };
        song.key = self.key.as_ref().map(|key| key.moved(way));
        let lines = song.sections.iter_mut().flat_map(|s| &mut s.lines);
        lines.for_each(|line| line.shift(way));
        song
    }

    /// Whether it has tablature, which keeps its place when the chords move.
    pub fn has_tab(&self) -> bool {
        let mut lines = self.sections.iter().flat_map(|section| &section.lines);
        lines.any(|line| matches!(line, SongLine::Tab(_)))
    }
}

impl SongLine {
    fn shift(&mut self, way: Way) {
        match self {
            SongLine::Lyrics(pieces) => {
                for piece in pieces {
                    if let Some(ChordMark::Chord(chord)) = &mut piece.over {
                        *chord = chord.moved(way);
                    }
                }
            }
            SongLine::Grid(cells) => {
                for cell in cells {
                    if let GridCell::Chord(chord) = cell {
                        *chord = chord.moved(way);
                    }
                }
            }
            _ => {}
        }
    }
}
