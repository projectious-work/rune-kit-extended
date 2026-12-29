//! Building blocks for games (feature `game`): input actions, sprite animation, sound cues and saved
//! games. All of them are plain data; the host reads the keyboard, plays sounds and stores files.

mod animation;
mod cues;
mod input;
mod save;

pub use animation::{Clip, Repeat, SpriteSheet};
pub use cues::{Cue, CueList, MAX_CUES};
pub use input::{ActionEvent, Controls, Input, InputMap, MAX_BINDINGS};
pub use save::SavedGame;
