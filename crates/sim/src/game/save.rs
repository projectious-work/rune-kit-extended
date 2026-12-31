//! Saved games.

use crate::{SimError, SimTime};

/// The version of the envelope.
const ENVELOPE: u32 = 1;

/// A state with what a list of saved games shows. The host stores it, and asks
/// [`open`](Self::open) before it uses one.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SavedGame<T> {
    envelope: u32,
    game: String,
    game_version: u32,
    /// The name that the player gave it.
    pub name: String,
    /// The step at which it was saved.
    pub tick: u64,
    /// The simulated time at which it was saved, in nanoseconds.
    pub played_nanos: u64,
    state: T,
}

impl<T> SavedGame<T> {
    /// Saves `state`. `game` and `version` name the program that can read it; raise the version when
    /// the type of the state changes.
    pub fn new(
        game: impl Into<String>,
        version: u32,
        name: impl Into<String>,
        (tick, time): (u64, SimTime),
        state: T,
    ) -> SavedGame<T> {
        SavedGame {
            envelope: ENVELOPE,
            game: game.into(),
            game_version: version,
            name: name.into(),
            tick,
            played_nanos: u64::try_from(time.elapsed().as_nanos()).unwrap_or(u64::MAX),
            state,
        }
    }

    /// The state, if it is from this game and version.
    pub fn open(self, game: &str, version: u32) -> Result<T, SimError> {
        if self.envelope != ENVELOPE {
            return Err(SimError::UnsupportedVersion {
                found: self.envelope,
            });
        }
        if self.game != game {
            return Err(SimError::InvalidRecording {
                reason: "it was saved by another game",
            });
        }
        if self.game_version != version {
            return Err(SimError::UnsupportedVersion {
                found: self.game_version,
            });
        }
        Ok(self.state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gbl030_only_its_own_game_opens_it() {
        let saved = SavedGame::new("golf", 2, "Hole 3", (90, SimTime::default()), 17_u8);
        assert_eq!(saved.clone().open("golf", 2), Ok(17));
        let other = saved.clone().open("chess", 2).unwrap_err();
        assert_eq!(other.code(), "invalid_recording");
        let old = saved.open("golf", 3).unwrap_err();
        assert_eq!(old, SimError::UnsupportedVersion { found: 2 });
    }
}
