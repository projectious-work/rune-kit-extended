//! Module `view.biology`: notations of biology as LaTeX packages set them, to look at and to work with
//! (`biological-notation`).
//!
//! [`NotationView`] shows one of four states: an [`AlignmentState`] with sequences below each other, a
//! [`MembraneState`] with a protein that crosses a membrane, a [`PhylogenyState`] with a tree of descent
//! and a [`PedigreeState`] with a family. The data comes from [`crate::model::biology`].

#[cfg(feature = "alignments")]
mod alignment;
mod letters;
#[cfg(feature = "membrane-proteins")]
mod membrane;
mod parts;
#[cfg(feature = "pedigrees")]
mod pedigree;
#[cfg(feature = "phylogenies")]
mod phylogeny;
#[cfg(feature = "phylogenies")]
mod round;
mod view;

#[cfg(feature = "file-export")]
mod export;

#[cfg(all(feature = "biology", feature = "stories"))]
mod story;

#[cfg(feature = "alignments")]
pub use alignment::{AlignmentPlace, AlignmentState};
#[cfg(feature = "membrane-proteins")]
pub use membrane::MembraneState;
#[cfg(feature = "pedigrees")]
pub use pedigree::PedigreeState;
#[cfg(feature = "phylogenies")]
pub use phylogeny::PhylogenyState;
#[cfg(all(feature = "biology", feature = "stories"))]
pub(super) use story::{story_alignment, story_pedigree, story_phylogeny, story_wheel};
pub use view::{NotationEvent, NotationView};
