//! Module `model.biology`: the notations of biology as data (`biological-notation`).
//!
//! An [`Alignment`] puts sequences under each other, a [`Membrane`] says where a protein crosses a
//! membrane, a [`Phylogeny`] is a tree of descent with branch lengths, and a [`Pedigree`] is a family
//! with the persons who have a condition. Each reads the usual text format and says where a text is
//! wrong. All input counts as foreign: it is limited, and no function calls itself.

mod aid;
#[cfg(feature = "alignments")]
mod alignment;
#[cfg(feature = "alignments")]
mod columns;
#[cfg(feature = "pedigrees")]
mod family;
#[cfg(feature = "pedigrees")]
mod family_text;
#[cfg(feature = "membrane-proteins")]
mod membrane;
mod motif;
#[cfg(feature = "pedigrees")]
mod pedigree;
#[cfg(feature = "phylogenies")]
mod phylogeny;
mod residue;
#[cfg(feature = "membrane-proteins")]
mod snake;
#[cfg(test)]
mod tests;
#[cfg(feature = "pedigrees")]
mod ways;
#[cfg(feature = "membrane-proteins")]
mod wheel;

#[cfg(feature = "alignments")]
pub use alignment::{Alignment, Sequence};
#[cfg(feature = "alignments")]
pub use columns::{Column, Shade, Shading};
#[cfg(feature = "pedigrees")]
pub use family::FamilyPlaces;
#[cfg(feature = "pedigrees")]
pub use family_text::FamilyError;
#[cfg(feature = "membrane-proteins")]
pub use membrane::{Membrane, Side};
#[cfg(feature = "pedigrees")]
pub use pedigree::{Affection, Pedigree, Person, Sex, Twins, Union};
#[cfg(feature = "phylogenies")]
pub use phylogeny::{Branches, CladePlaces, Phylogeny, Taxon};
pub use residue::{Molecule, ResidueClass};
#[cfg(feature = "membrane-proteins")]
pub use snake::{Bead, SnakePlaces};
#[cfg(feature = "pedigrees")]
pub(crate) use ways::{Level, Point};
#[cfg(feature = "membrane-proteins")]
pub use wheel::{Wheel, WheelPlace};

/// Why a notation was refused. No text of the input is part of it.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum NotationError {
    /// Something in a text is not as its format says.
    #[error("the text is not as expected in line {line}, character {column}")]
    Syntax {
        /// The line, from 1.
        line: usize,
        /// The character in it, from 1.
        column: usize,
    },
    /// There is nothing to show.
    #[error("there is no data")]
    Empty,
    /// A letter that is no residue.
    #[error("the residue at place {place} of sequence {index} is unknown")]
    UnknownResidue {
        /// Which sequence, from 0.
        index: usize,
        /// Which place in it, from 1.
        place: usize,
    },
    /// The sequences of an alignment have different lengths.
    #[error("sequence {index} is not as long as the first one")]
    UnequalLength {
        /// Which sequence, from 0.
        index: usize,
    },
    /// A stretch outside of its sequence, or one that meets the one before.
    #[error("the stretch at index {index} does not fit the sequence")]
    InvalidStretch {
        /// Which stretch, from 0.
        index: usize,
    },
    /// A name that occurs twice.
    #[error("the entry at index {index} has the name of another one")]
    Duplicate {
        /// The later one, from 0.
        index: usize,
    },
    /// An entry names one that does not exist.
    #[error("the entry at index {index} names an unknown one")]
    Unknown {
        /// Which entry, from 0.
        index: usize,
    },
    /// Somebody who would be their own ancestor.
    #[error("the entry at index {index} would be its own ancestor")]
    Cycle {
        /// Which entry, from 0.
        index: usize,
    },
    /// A number that is not finite or, as a length, below zero.
    #[error("the number at index {index} is not possible")]
    InvalidNumber {
        /// Which entry, from 0.
        index: usize,
    },
    /// More data than a view can show.
    #[error("the input exceeds the limit {limit}")]
    LimitExceeded {
        /// The name of the limit.
        limit: &'static str,
    },
}

impl NotationError {
    /// The stable code of the error (`RKA-026`).
    pub fn code(&self) -> &'static str {
        match self {
            NotationError::Syntax { .. } => "syntax",
            NotationError::Empty => "empty",
            NotationError::UnknownResidue { .. } => "unknown_residue",
            NotationError::UnequalLength { .. } => "unequal_length",
            NotationError::InvalidStretch { .. } => "invalid_stretch",
            NotationError::Duplicate { .. } => "duplicate_id",
            NotationError::Unknown { .. } => "unknown_id",
            NotationError::Cycle { .. } => "cycle",
            NotationError::InvalidNumber { .. } => "invalid_number",
            NotationError::LimitExceeded { .. } => "limit_exceeded",
        }
    }
}

/// The most bytes of a text that is read.
const TEXT_BYTES: usize = 8 * 1024 * 1024;
/// The most characters of a name.
const NAME: usize = 200;

/// Refuses a text that is too long to read.
fn readable(text: &str) -> Result<(), NotationError> {
    if text.len() > TEXT_BYTES {
        return Err(NotationError::LimitExceeded {
            limit: "text_bytes",
        });
    }
    Ok(())
}

/// A name in one line without control characters, cut where it gets too long.
fn name_of(text: &str) -> String {
    let plain = text.chars().map(|c| if c.is_control() { ' ' } else { c });
    let name: String = plain.take(NAME).collect();
    name.trim().to_owned()
}
