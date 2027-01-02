//! Module `model.latex`: what an editor for LaTeX needs around the program that sets the pages
//! (`latex-workbench`). That program runs at the host; this module reads what it left.
//!
//! - [`read_latex_log`] finds errors and warnings with their files and lines in a log.
//! - [`PageSync`] knows which line made which place on a page, from a SyncTeX file.
//! - [`check_latex`] finds brackets, environments and formulas that stay open, without any program.
//! - [`latex_piece`] gives the formula or drawing at the caret, for a quick look at it.
//! - [`suggest_latex`] gives what can stand at the caret.
//!
//! ```
//! use rune_kit_extended::model::latex::{LatexNoteKind, read_latex_log};
//!
//! let log = "(./letter.tex\n! Undefined control sequence.\nl.12 Dear \\clent\n                , thank you\n)";
//! let notes = read_latex_log(log);
//! assert_eq!(notes[0].kind, LatexNoteKind::Error);
//! assert_eq!((notes[0].file.as_deref(), notes[0].line), (Some("letter.tex"), Some(12)));
//! assert_eq!(notes[0].near.as_deref(), Some("\\clent"));
//! ```

mod aid;
mod log;
mod scan;
mod sync;
#[cfg(test)]
mod tests;

pub use aid::{latex_hints, suggest_latex};
pub use log::{LatexNote, LatexNoteKind, read_latex_log};
#[cfg(feature = "drawings")]
pub(crate) use scan::definitions;
pub use scan::{LatexFault, LatexFaultKind, LatexPiece, LatexPieceKind, check_latex, latex_piece};
pub use sync::{PagePlace, PageSync, SourceLine};

/// The most bytes of a log that are read; of a longer one the end.
pub const LATEX_LOG: usize = 8_000_000;
/// The most notes of a log. Errors count first.
pub const LATEX_NOTES: usize = 1_000;
/// The most bytes of a source text that is checked.
pub const LATEX_SOURCE: usize = 2_000_000;
/// The most bytes of a SyncTeX file.
pub const LATEX_SYNC: usize = 200_000_000;
/// The most places of a SyncTeX file.
pub const LATEX_PLACES: usize = 5_000_000;

/// A name of a file without what says that it is here.
pub(crate) fn plain(name: &str) -> &str {
    let name = name.trim().trim_matches('"');
    name.strip_prefix("./").unwrap_or(name)
}
