//! Speakers and gamepads for the packages of scenes and simulation (ADR-0008, ADR-0010).
//!
//! A simulation opens no device. It says which sounds are due and takes commands. This package
//! plays the sounds (feature `sound`) and reads gamepads (feature `gamepad`) for the host. It opens a
//! device only when the host asks for it, and works on without one.
//!
//! ```
//! # #[cfg(feature = "sound")] {
//! use rune_kit_extended_devices::{Mix, Sound, Speaker};
//!
//! // A tone of 440 Hz for a tenth of a second.
//! let tone = (0..4_800).map(|n| (n as f32 * 440.0 / 48_000.0 * 6.2832).sin() * 0.5);
//! let tone = Sound::mono(48_000, tone.collect())?;
//! // `Speaker::open` uses the speakers of the computer. This one plays into memory.
//! let mut speaker = Speaker::to_memory(48_000)?;
//! speaker.play(&tone, 0, Mix::default())?;
//! let heard = speaker.render(4_800);
//! assert!(heard.iter().any(|[left, _]| *left > 0.2));
//! # }
//! # Ok::<(), rune_kit_extended_devices::DeviceError>(())
//! ```

#![forbid(unsafe_code)]

mod error;
#[cfg(feature = "gamepad")]
mod gamepad;
#[cfg(feature = "sound")]
mod sound;
#[cfg(feature = "sound")]
mod speaker;

pub use error::DeviceError;
#[cfg(feature = "gamepad")]
pub use gamepad::Gamepads;
#[cfg(feature = "sound")]
pub use sound::{MAX_SAMPLES, Sound};
#[cfg(feature = "sound")]
pub use speaker::{GROUPS, MAX_PLAYING, Mix, Playing, Speaker};
