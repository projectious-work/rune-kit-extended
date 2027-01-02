//! Simulation in fixed steps, without a window, a GPU or Rune (ADR-0008).
//!
//! This package is not stable yet: until its version 1.0, any new version can change the interface.
//!
//! A host writes its rules as a [`Model`] and lets a [`Simulation`] run it: with pause, single steps
//! and speed, read-only [`Snapshot`]s, and a [`Recording`] of seed and commands from which the same
//! run can be repeated and checked step by step.
//!
//! A run can go back to an earlier [`Moment`] and take another way from there. Options add a scene
//! tree, physics and building blocks for games.
//!
//! The crate reads no clock and opens no file. The host says how much real time has passed. Only the
//! option `physics-threads` starts threads.
//!
//! ```
//! use std::time::Duration;
//! use rune_kit_extended_sim::{Digest, Model, Settings, Simulation, Step};
//!
//! /// Parcels arrive by chance; a command sends some away.
//! struct Depot { parcels: u64 }
//!
//! impl Model for Depot {
//!     type Command = u64;
//!     type State = u64;
//!     fn step(&mut self, step: &mut Step<'_, u64>) {
//!         for sent in step.commands {
//!             self.parcels = self.parcels.saturating_sub(*sent);
//!         }
//!         if step.random.stream("arrivals").chance(0.1) {
//!             self.parcels += 1;
//!         }
//!     }
//!     fn state(&self) -> u64 { self.parcels }
//!     fn digest(&self, digest: &mut Digest) { digest.u64(self.parcels); }
//! }
//!
//! let settings = Settings::new(Duration::from_millis(10))?.seed(7);
//! let mut depot = Simulation::new(Depot { parcels: 0 }, settings);
//! depot.run(500);
//! depot.send(3)?;
//! depot.run(500);
//!
//! let mut again = Simulation::replay(Depot { parcels: 0 }, depot.recording().clone())?;
//! again.run(1000);
//! assert_eq!(again.latest().state, depot.latest().state);
//! assert_eq!(again.diverged(), None);
//! # Ok::<(), rune_kit_extended_sim::SimError>(())
//! ```

#![forbid(unsafe_code)]

mod clock;
mod digest;
mod error;
mod moment;
mod random;
mod recording;
mod simulation;

#[cfg(feature = "game")]
pub mod game;
#[cfg(feature = "navigation")]
pub mod navigation;
#[cfg(feature = "particles")]
pub mod particles;
#[cfg(any(feature = "physics-2d", feature = "physics-3d"))]
pub mod physics;
#[cfg(feature = "regions")]
pub mod regions;
#[cfg(feature = "tiles")]
pub mod tiles;
#[cfg(feature = "together")]
pub mod together;
#[cfg(feature = "tree")]
pub mod tree;

pub use clock::{Advance, MAX_FRAME, SPEEDS, STEPS, SimClock, SimTime};
pub use digest::Digest;
pub use error::SimError;
pub use moment::{Moment, Moments};
pub use random::{Random, Streams};
pub use recording::{Limits, Recorded, Recording};
pub use simulation::{Model, Settings, Simulation, Snapshot, Step};
