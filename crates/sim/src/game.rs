//! Building blocks for games (feature `game`): input actions, gamepads, sprite animation, sound cues,
//! how a sound is heard from where it is, and saved games. All of them are plain data; the host reads
//! the keyboard, plays sounds and stores files. The package `rune-kit-extended-devices` opens
//! speakers and gamepads for it.

mod animation;
mod cues;
mod hearing;
mod input;
mod pad;
mod save;

pub use animation::{Clip, Repeat, SpriteSheet};
pub use cues::{Cue, CueList, MAX_CUES};
pub use hearing::{Ears, Heard, Source};
pub use input::{ActionEvent, Controls, Input, InputMap, MAX_BINDINGS};
pub use pad::{DeadZone, PadButton, PadEvent, PadId, Stick, Tilts, Trigger, Way};
pub use save::SavedGame;
