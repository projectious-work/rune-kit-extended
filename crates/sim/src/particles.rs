//! Particles (feature `particles`): sparks, smoke, rain and dust as many small things with a short
//! life. An [`Emitter`] says how they start and change, and [`Particles`] keeps those alive.
//!
//! Each particle moves by a formula over its age. So a view may ask for any moment, a pause costs
//! nothing, and the same seed gives the same picture. They are for the eye only: nothing in a
//! simulation should depend on them, because sines and powers differ a little between machines.
//!
//! ```
//! use std::time::Duration;
//! use rune_kit_extended_sim::particles::{Emitter, Particles};
//!
//! let sparks = Emitter::new([0.0, -1.0], Duration::from_millis(600))?
//!     .spread(0.5)?
//!     .speed(40.0, 90.0)?
//!     .pull([0.0, 200.0])?;
//! let mut all = Particles::new(7);
//! all.burst(&sparks, 30, [10.0, 10.0], Duration::ZERO);
//! assert_eq!(all.at(Duration::from_millis(100)).count(), 30);
//! assert_eq!(all.at(Duration::from_millis(600)).count(), 0);
//! # Ok::<(), rune_kit_extended_sim::SimError>(())
//! ```

mod emitter;
mod space;
mod swarm;

pub use emitter::{Emitter, Shade};
pub use space::Space;
pub use swarm::{MAX_PARTICLES, Particle, Particles};
