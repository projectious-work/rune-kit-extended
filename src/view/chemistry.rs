//! Module `view.chemistry` (`chemical-notation`): chemical formulas, reactions, structures and
//! reaction schemes, set as mhchem and chemfig set them in LaTeX.
//!
//! [`ChemicalNotation`] is a drawing for a line of text or a cell. [`ChemistryView`] is a drawing of
//! its own, with a title, buttons and export; the host keeps its [`ChemistryState`].

mod drawing;
#[cfg(feature = "file-export")]
mod export;
mod notation;
#[cfg(feature = "stories")]
mod story;
mod view;

pub use drawing::ChemicalDrawing;
pub use notation::ChemicalNotation;
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_chemistry;
pub use view::{ChemistryEvent, ChemistryState, ChemistryView};
