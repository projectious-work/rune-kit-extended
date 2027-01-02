//! `Recording`: what is needed to repeat a run.

use std::time::Duration;

use crate::{STEPS, SimError};

/// The version of the stored form of a [`Recording`].
const VERSION: u32 = 1;

/// How much a run may keep. A run that reaches the limit of steps goes on, but its recording ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Commands in a recording.
    pub commands: usize,
    /// Steps in a recording, each with its digest of 8 bytes.
    pub steps: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            commands: 1_000_000,
            steps: 10_000_000,
        }
    }
}

/// A command with the step that it took part in.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Recorded<C> {
    /// The number of the step, the first being 1.
    pub tick: u64,
    /// The command.
    pub command: C,
}

/// The seed, the commands and a digest of the state after each step. With the same model at the start
/// it gives the same run. The host stores it; its form is versioned.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Recording<C> {
    version: u32,
    seed: u64,
    step_nanos: u64,
    commands: Vec<Recorded<C>>,
    digests: Vec<u64>,
    complete: bool,
}

impl<C> Recording<C> {
    pub(crate) fn new(seed: u64, step: Duration) -> Recording<C> {
        Recording {
            version: VERSION,
            seed,
            // A day at most, by `STEPS`.
            step_nanos: u64::try_from(step.as_nanos()).unwrap_or(u64::MAX),
            commands: Vec::new(),
            digests: Vec::new(),
            complete: true,
        }
    }

    /// The seed of the run.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The length of a step.
    pub fn step_length(&self) -> Duration {
        Duration::from_nanos(self.step_nanos)
    }

    /// How many steps are recorded.
    pub fn steps(&self) -> u64 {
        self.digests.len() as u64
    }

    /// The commands in the order in which they took part.
    pub fn commands(&self) -> &[Recorded<C>] {
        &self.commands
    }

    /// The digest of the state after the step `tick`, the first being 1.
    pub fn digest(&self, tick: u64) -> Option<u64> {
        let at = usize::try_from(tick.checked_sub(1)?).ok()?;
        self.digests.get(at).copied()
    }

    /// Whether the whole run is recorded: false once it went on beyond [`Limits::steps`].
    pub fn is_complete(&self) -> bool {
        self.complete
    }

    /// Checks a recording that comes from outside.
    pub fn check(&self, limits: &Limits) -> Result<(), SimError> {
        if self.version != VERSION {
            return Err(SimError::UnsupportedVersion {
                found: self.version,
            });
        }
        if !STEPS.contains(&self.step_length()) {
            return Err(SimError::InvalidStep);
        }
        let within = |what, have: usize, limit: usize| {
            let limit = limit as u64;
            (have as u64 <= limit)
                .then_some(())
                .ok_or(SimError::LimitExceeded { what, limit })
        };
        within("commands", self.commands.len(), limits.commands)?;
        within("steps", self.digests.len(), limits.steps)?;
        if !self.commands.is_sorted_by_key(|c| c.tick) {
            return Err(SimError::InvalidRecording {
                reason: "the commands are not in order",
            });
        }
        let inside = |c: &Recorded<C>| (1..=self.steps()).contains(&c.tick);
        if !self.commands.iter().all(inside) {
            return Err(SimError::InvalidRecording {
                reason: "a command lies outside the recorded steps",
            });
        }
        Ok(())
    }

    /// Forgets everything after the step `tick`.
    pub(crate) fn cut(&mut self, tick: u64) {
        let steps = usize::try_from(tick).unwrap_or(usize::MAX);
        self.complete = steps <= self.digests.len();
        self.digests.truncate(steps);
        let kept = self.commands.partition_point(|c| c.tick <= tick);
        self.commands.truncate(kept);
    }

    /// Adds a step. Beyond the limit nothing is kept, neither its commands nor its digest.
    pub(crate) fn push(&mut self, commands: Vec<Recorded<C>>, digest: u64, limits: &Limits) {
        if !self.complete || self.digests.len() >= limits.steps {
            self.complete = false;
            return;
        }
        self.commands.extend(commands);
        self.digests.push(digest);
    }
}
