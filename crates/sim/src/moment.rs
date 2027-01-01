//! `Moment` and `Moments`: the way back to an earlier state of a run.

use std::collections::VecDeque;

use crate::{Model, SimError, Simulation, Streams};

/// A run at one step: a copy of its model with everything that later steps depend on. Made by
/// [`Simulation::moment`].
#[derive(Clone, Debug)]
pub struct Moment<M: Model> {
    pub(crate) model: M,
    pub(crate) random: Streams,
    pub(crate) tick: u64,
    pub(crate) digest: u64,
    pub(crate) waiting: Vec<M::Command>,
    /// The way of the run on which it was made.
    pub(crate) way: u64,
}

impl<M: Model> Moment<M> {
    /// How many steps were made.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// The model as it was.
    pub fn model(&self) -> &M {
        &self.model
    }
}

/// Keeps moments of a run while it goes on, so that it can go back to any step since the oldest one: for a
/// player who wants another try, or a viewer who wants to look again.
#[derive(Clone)]
pub struct Moments<M: Model> {
    every: u64,
    most: usize,
    kept: VecDeque<Moment<M>>,
}

impl<M: Model> std::fmt::Debug for Moments<M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ticks: Vec<u64> = self.kept.iter().map(Moment::tick).collect();
        f.debug_struct("Moments")
            .field("ticks", &ticks)
            .finish_non_exhaustive()
    }
}

impl<M: Model + Clone> Moments<M> {
    /// Keeps one moment for each `every` steps, and the last `most` of them; both at least 1. Each holds a
    /// whole copy of the model. Going back makes up to `every` steps again.
    pub fn new(every: u64, most: usize) -> Moments<M> {
        Moments {
            every: every.max(1),
            most: most.max(1),
            kept: VecDeque::new(),
        }
    }

    /// Keeps the present moment if it is time for one. The host calls it after each
    /// [`Simulation::advance`].
    pub fn note(&mut self, run: &Simulation<M>) {
        let tick = run.latest().tick;
        // After a return the later ones belong to a future that did not come, even if the run is at
        // their step again.
        self.kept
            .retain(|moment| moment.tick <= tick && run.check_moment(moment).is_ok());
        let due = |last: &Moment<M>| tick - last.tick >= self.every;
        if self.kept.back().is_none_or(due) {
            if self.kept.len() >= self.most {
                self.kept.pop_front();
            }
            self.kept.push_back(run.moment());
        }
    }

    /// The earliest step that the run can go back to.
    pub fn earliest(&self) -> Option<u64> {
        self.kept.front().map(|moment| moment.tick)
    }

    /// Takes a run back to the state after the step `tick`. It starts from the last moment before it and
    /// makes the steps since then again, with their recorded commands. What came after `tick` is forgotten,
    /// except when the run repeats a recording: that one can also go forward again.
    pub fn go_to(&self, run: &mut Simulation<M>, tick: u64) -> Result<(), SimError> {
        let mut before = self.kept.iter().rev();
        let before = before.find(|moment| moment.tick <= tick && run.check_moment(moment).is_ok());
        run.return_and_repeat(before.ok_or(SimError::UnknownMoment)?, tick)
    }
}
