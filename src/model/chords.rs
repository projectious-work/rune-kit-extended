//! Module `model.chords`: chords, how a hand plays them on strings, tablature and songs with chords
//! over their words (`chords`).
//!
//! A [`Song`] is read from the notation of `ChordPro`, a [`Tab`] from the lines that players write
//! with hyphens and numbers. Neither is a score: there are no notes on five lines and no rhythm.

mod aid;
mod arrange;
mod chord;
mod fingering;
mod grid;
mod known;
mod note;
mod quality;
mod song;
mod source;
mod tab;
mod tab_text;
#[cfg(test)]
mod tests;

#[cfg(feature = "patterns-base")]
pub(crate) use arrange::{Metrics, Part, Role, Sheet, diagram, systems};
pub use chord::Chord;
pub use fingering::{Barre, Fingering, Stop, Tuning};
pub use grid::GridCell;
pub use note::{Naming, Note};
pub use quality::ChordPart;
pub use song::{
    ChordMark, Detail, Hint, HintKind, LyricPiece, Section, SectionKind, Song, SongLine,
};
pub use tab::{Beat, Tab, TabNote, Touch};

/// The most bytes of a text that is read.
pub const MOST_BYTES: usize = 32_768;
/// The most lines of a song.
pub const MOST_LINES: usize = 600;
/// The most chords and words over the lines of a song.
pub const MOST_CHORDS: usize = 1_500;
/// The most notes of a tablature, and of all in a song together.
pub const MOST_NOTES: usize = 3_000;
/// The most strings of an instrument.
pub const MOST_STRINGS: usize = 12;
/// The highest fret.
pub const MOST_FRET: u8 = 36;

/// Why a text cannot be read.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ChordError {
    /// There is nothing in it.
    #[error("there is nothing to read")]
    Empty,
    /// It is longer than a limit of this module.
    #[error("the text is too long")]
    TooLong,
    /// It is no chord.
    #[error("this is no chord")]
    NoChord,
    /// It says for each string neither a fret, `0` nor `x`, or the frets lie too far apart.
    #[error("this is no fingering")]
    NoFingering,
    /// It is no tuning.
    #[error("this is no tuning")]
    NoTuning,
    /// The lines of strings on this line, from 1, are not as many as those before.
    #[error("line {0} belongs to another number of strings")]
    Uneven(usize),
    /// A sign in the lines of strings is not known.
    #[error("line {line}: the sign is not known")]
    UnknownSign {
        /// The line, from 1.
        line: usize,
        /// The sign.
        sign: char,
    },
    /// A note stands on a string or a fret that is not there.
    #[error("there is no such string or fret")]
    NoPlace,
}
