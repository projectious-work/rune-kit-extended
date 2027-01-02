//! Data grids, charts, planning views, documents, diagrams and workbench layouts for
//! [Rune](https://github.com/anomalyco/rune).
//!
//! Each capability area is a Cargo feature; none is on by default. Models and algorithms are in
//! [`model`] and use no Rune item. Components are in [`view`].
//!
//! The crate re-exports the pinned revisions of [`rune`] and [`rune_kit`], so that a host uses the
//! same ones.

#![forbid(unsafe_code)]
// The parts share helpers, and a build with a few parts leaves some of them unused. A build with
// every part finds what nothing uses.
#![cfg_attr(
    not(feature = "full"),
    allow(
        dead_code,
        irrefutable_let_patterns,
        unreachable_patterns,
        unused_imports,
        unused_macros,
        unused_mut,
        unused_variables
    )
)]

pub mod model;
pub mod view;

pub use rune;
pub use rune_kit;
