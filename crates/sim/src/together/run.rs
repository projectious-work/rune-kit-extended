//! A model with what it needs to make a step: the same on the server and with each player.

use std::time::Duration;

use crate::simulation::digest;
use crate::{Model, SimTime, Snapshot, Step, Streams};

#[derive(Clone, Debug)]
pub(super) struct Run<M> {
    pub model: M,
    pub streams: Streams,
    pub tick: u64,
    pub length: Duration,
}

impl<M: Model> Run<M> {
    pub fn step(&mut self, commands: &[M::Command]) -> u64 {
        self.tick += 1;
        self.model.step(&mut Step {
            tick: self.tick,
            time: SimTime::after(self.tick, self.length),
            seconds: self.length.as_secs_f64(),
            commands,
            random: &mut self.streams,
        });
        digest(&self.model)
    }

    pub fn snapshot(&self, digest: u64) -> Snapshot<M::State> {
        Snapshot {
            tick: self.tick,
            time: SimTime::after(self.tick, self.length),
            digest,
            state: self.model.state(),
        }
    }
}
