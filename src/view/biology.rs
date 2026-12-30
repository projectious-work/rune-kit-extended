//! Module `view.biology`: notations of biology as LaTeX packages set them, to look at and to work with
//! (`biological-notation`).
//!
//! [`NotationView`] shows one of four states: an [`AlignmentState`] with sequences below each other, a
//! [`MembraneState`] with a protein that crosses a membrane, a [`PhylogenyState`] with a tree of descent
//! and a [`PedigreeState`] with a family. The data comes from [`crate::model::biology`].

mod alignment;
mod letters;
mod membrane;
mod parts;
mod pedigree;
mod phylogeny;
mod round;
mod view;

#[cfg(feature = "export")]
mod export;

#[cfg(feature = "stories")]
mod story;

pub use alignment::{AlignmentPlace, AlignmentState};
pub use membrane::MembraneState;
pub use pedigree::PedigreeState;
pub use phylogeny::PhylogenyState;
#[cfg(feature = "stories")]
pub(super) use story::{story_alignment, story_pedigree, story_phylogeny, story_wheel};
pub use view::{NotationEvent, NotationView};
