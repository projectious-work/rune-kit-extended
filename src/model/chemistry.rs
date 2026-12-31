//! Module `model.chemistry`: formulas, reactions and structures of molecules (`chemical-notation`).
//!
//! [`Equation`] reads formulas and reactions as mhchem writes them, [`Structure`] reads molecules
//! as SMILES or in the notation of chemfig and gives each atom its place. Both become a [`Sketch`]:
//! lines, areas and words in points, which any view can draw.

use thiserror::Error;

mod aid;
mod arrange;
mod chemfig;
mod elements;
mod equation;
mod kekule;
mod letters;
mod place;
mod rings;
mod scheme;
mod settle;
mod sketch;
mod smiles;
mod stereo;
mod strokes;
mod structure;
mod typeset;

pub use equation::{ArrowKind, Equation};
pub use scheme::Scheme;
pub(crate) use sketch::MIDDLE;
pub use sketch::{Ink, Line, Measure, Patch, Sketch, Word};
pub use structure::{Aromatic, Carbons, Structure, StructureLook};

/// The most characters of a source text.
pub const MAX_SOURCE: usize = 4_000;
/// The most atoms of a structure.
pub const MAX_ATOMS: usize = 300;
/// The most rings of a structure that do not follow from others.
pub(crate) const MAX_RINGS: usize = 60;
/// The deepest nesting of brackets, branches and rings.
pub(crate) const MAX_DEPTH: usize = 24;

/// Why a text is no formula or structure. `index` counts the characters of the text from 0. The
/// text itself is not part of the error (`RKA-060`).
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum ChemistryError {
    /// There is nothing to draw.
    #[error("the text is empty")]
    Empty,
    /// The text, its nesting or the molecule is larger than the limit.
    #[error("the input exceeds the limit of {limit}")]
    TooLarge {
        /// What there is too much of: `characters`, `atoms`, `rings` or `levels`.
        limit: &'static str,
    },
    /// A character that cannot stand at this place.
    #[error("the character at index {index} cannot stand there")]
    Character {
        /// Its place in the text.
        index: usize,
    },
    /// A bracket that is not closed, or closed without having been opened.
    #[error("the bracket at index {index} has no partner")]
    Bracket {
        /// Its place in the text.
        index: usize,
    },
    /// A name that is no chemical element.
    #[error("there is no element with the name at index {index}")]
    Element {
        /// Where the name begins.
        index: usize,
    },
    /// A ring that is opened and never closed.
    #[error("the ring opened at index {index} is not closed")]
    OpenRing {
        /// Where the ring is opened.
        index: usize,
    },
    /// A command or notation that this reader does not know.
    #[error("the notation at index {index} is not supported")]
    Unsupported {
        /// Where it begins.
        index: usize,
    },
    /// Aromatic atoms among which the double bonds cannot be shared out.
    #[error("the double bonds of an aromatic ring cannot be placed")]
    Aromatic,
}

impl ChemistryError {
    /// The stable code of the error (`RKA-026`).
    pub fn code(&self) -> &'static str {
        match self {
            ChemistryError::Empty => "empty",
            ChemistryError::TooLarge { .. } => "limit_exceeded",
            ChemistryError::Character { .. } => "character",
            ChemistryError::Bracket { .. } => "bracket",
            ChemistryError::Element { .. } => "element",
            ChemistryError::OpenRing { .. } => "open_ring",
            ChemistryError::Unsupported { .. } => "unsupported",
            ChemistryError::Aromatic => "aromatic",
        }
    }

    /// The same error in a text in which the read one begins at this character.
    fn moved(self, by: usize) -> ChemistryError {
        match self {
            ChemistryError::Character { index } => ChemistryError::Character { index: index + by },
            ChemistryError::Bracket { index } => ChemistryError::Bracket { index: index + by },
            ChemistryError::Element { index } => ChemistryError::Element { index: index + by },
            ChemistryError::OpenRing { index } => ChemistryError::OpenRing { index: index + by },
            ChemistryError::Unsupported { index } => {
                ChemistryError::Unsupported { index: index + by }
            }
            error => error,
        }
    }

    /// The character of the text that the error points to.
    pub fn index(&self) -> Option<usize> {
        match *self {
            ChemistryError::Character { index }
            | ChemistryError::Bracket { index }
            | ChemistryError::Element { index }
            | ChemistryError::OpenRing { index }
            | ChemistryError::Unsupported { index } => Some(index),
            _ => None,
        }
    }
}

/// The characters of a source, within its limit.
fn characters(source: &str) -> Result<Vec<char>, ChemistryError> {
    let letters: Vec<char> = source.chars().take(MAX_SOURCE + 1).collect();
    if letters.len() > MAX_SOURCE {
        return Err(ChemistryError::TooLarge {
            limit: "characters",
        });
    }
    if letters.iter().all(|c| c.is_whitespace()) {
        return Err(ChemistryError::Empty);
    }
    Ok(letters)
}

#[cfg(test)]
#[path = "chemistry/tests.rs"]
// A test may stop at a value that is not there.
#[allow(clippy::unwrap_used)]
mod tests;
