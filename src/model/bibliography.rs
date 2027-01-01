//! Module `model.bibliography`: works that a text refers to (`bibliography`).
//!
//! [`Bibliography`] reads a file in the notation of BibTeX or takes entries from data. [`Cited`] reads
//! a Markdown text with citations and gives the same text with their labels, and the list of the works
//! that it cites.

mod accents;
mod aid;
mod cited;
mod compose;
mod date;
mod entry;
mod format;
mod latex;
mod names;
mod read;
mod scan;
mod style;
#[cfg(test)]
mod tests;
mod write;

pub use cited::{Cited, CitedPlace, Reference};
pub use date::EntryDate;
pub use entry::{Bibliography, Entry, EntryKind};
pub use format::Piece;
pub use names::Person;
pub use read::{BibliographyFault, BibliographyLimits, BibliographyProblem, BibliographyReading};
pub use style::{CitationLabel, CitationStyle, CitationWords, ReferenceOrder};
