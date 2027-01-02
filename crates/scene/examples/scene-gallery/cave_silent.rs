//! What the cave has on Linux instead of speakers and gamepads, because there they need two system
//! packages that not every computer has (CONTRIBUTING.md).

use rune_kit_extended_sim::game::PadEvent;

use super::rules::{Cave, Moment};

/// There is none.
pub struct Nothing;

pub struct Sounds;

impl Sounds {
    pub fn open(_: u64) -> Result<Sounds, Nothing> {
        Err(Nothing)
    }

    pub fn restart(&mut self) {}

    pub fn rest(&mut self) {}

    pub fn follow(&mut self, _: &Cave, _: &Moment) {}
}

pub struct Gamepads;

impl Gamepads {
    pub fn open() -> Result<Gamepads, Nothing> {
        Err(Nothing)
    }

    pub fn read(&mut self) -> Vec<PadEvent> {
        Vec::new()
    }
}
