//! `Simulation`: runs a [`Model`] step by step.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::{
    Advance, Digest, Limits, Moment, Recorded, Recording, SimClock, SimError, SimTime, Streams,
};

/// Tells the ways of runs apart. It never touches a result.
static WAY: AtomicU64 = AtomicU64::new(1);

/// The rules of a simulation. A model takes time, chance and commands from its [`Step`] only: a clock,
/// a random number or a hash map with an order by chance would make two runs differ.
pub trait Model {
    /// What a user or a host can tell the model to do.
    type Command: Clone;
    /// What views read: plain data, without the model.
    type State;

    /// Advances by one step.
    fn step(&mut self, step: &mut Step<'_, Self::Command>);

    /// The present state for views.
    fn state(&self) -> Self::State;

    /// Adds everything that later steps depend on, so that a run that goes another way is noticed.
    fn digest(&self, digest: &mut Digest);
}

/// What a model gets for one step.
#[derive(Debug)]
pub struct Step<'a, C> {
    /// The number of this step, the first being 1.
    pub tick: u64,
    /// The simulated time at the end of this step.
    pub time: SimTime,
    /// How long the step lasts, in seconds.
    pub seconds: f64,
    /// The commands sent since the last step, in their order.
    pub commands: &'a [C],
    /// Chance.
    pub random: &'a mut Streams,
}

/// The state after a step. Nobody can change it, so all views that read one show the same moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot<T> {
    /// How many steps were made.
    pub tick: u64,
    /// The simulated time.
    pub time: SimTime,
    /// The digest of the model.
    pub digest: u64,
    /// The state.
    pub state: T,
}

/// How a run is set up.
#[derive(Clone, Debug)]
pub struct Settings {
    clock: SimClock,
    seed: u64,
    limits: Limits,
}

impl Settings {
    /// Steps of `step`, seed 0, and the default limits. The run starts paused.
    pub fn new(step: Duration) -> Result<Settings, SimError> {
        Ok(Settings {
            clock: SimClock::new(step)?,
            seed: 0,
            limits: Limits::default(),
        })
    }

    /// Sets the seed of all chance.
    pub fn seed(mut self, seed: u64) -> Settings {
        self.seed = seed;
        self
    }

    /// Sets how much the recording keeps.
    pub fn limits(mut self, limits: Limits) -> Settings {
        self.limits = limits;
        self
    }

    /// Sets the most steps of one [`Simulation::advance`].
    pub fn max_steps(mut self, steps: u32) -> Settings {
        self.clock = self.clock.max_steps(steps);
        self
    }
}

/// Where a repeated run is in its recording.
#[derive(Clone, Copy, Debug, Default)]
struct Repeat {
    next_command: usize,
    diverged: Option<u64>,
}

/// A model with its clock, its snapshots and the recording of its run.
#[derive(Clone, Debug)]
pub struct Simulation<M: Model> {
    model: M,
    clock: SimClock,
    random: Streams,
    limits: Limits,
    tick: u64,
    waiting: Vec<M::Command>,
    previous: Arc<Snapshot<M::State>>,
    latest: Arc<Snapshot<M::State>>,
    recording: Recording<M::Command>,
    repeat: Option<Repeat>,
    /// Where the run went back: after which step it took which new way, in rising order.
    ways: Vec<(u64, u64)>,
}

impl<M: Model> Simulation<M> {
    /// A new run of `model`, paused at the start.
    pub fn new(model: M, settings: Settings) -> Simulation<M> {
        let recording = Recording::new(settings.seed, settings.clock.step_length());
        Simulation::start(model, settings, recording, None)
    }

    /// Repeats a recorded run. `model` has to be as it was at the start of that run. It takes the
    /// commands from the recording and ends with it; [`diverged`](Self::diverged) tells whether a step
    /// gave another state.
    pub fn replay(model: M, recording: Recording<M::Command>) -> Result<Simulation<M>, SimError> {
        Simulation::replay_within(model, recording, Limits::default())
    }

    /// [`replay`](Self::replay) of a recording that may be larger or smaller.
    pub fn replay_within(
        model: M,
        recording: Recording<M::Command>,
        limits: Limits,
    ) -> Result<Simulation<M>, SimError> {
        recording.check(&limits)?;
        let settings = Settings::new(recording.step_length())?
            .seed(recording.seed())
            .limits(limits);
        let repeat = Some(Repeat::default());
        Ok(Simulation::start(model, settings, recording, repeat))
    }

    fn start(
        model: M,
        settings: Settings,
        recording: Recording<M::Command>,
        repeat: Option<Repeat>,
    ) -> Simulation<M> {
        let first = Arc::new(snapshot(
            &model,
            0,
            settings.clock.step_length(),
            digest(&model),
        ));
        Simulation {
            model,
            random: Streams::new(settings.seed),
            clock: settings.clock,
            limits: settings.limits,
            tick: 0,
            waiting: Vec::new(),
            previous: first.clone(),
            latest: first,
            recording,
            repeat,
            ways: Vec::new(),
        }
    }

    /// The model, to read what its state does not show.
    pub fn model(&self) -> &M {
        &self.model
    }

    /// The clock.
    pub fn clock(&self) -> &SimClock {
        &self.clock
    }

    /// The clock, to run, pause and change the speed.
    pub fn clock_mut(&mut self) -> &mut SimClock {
        &mut self.clock
    }

    /// The state after the last step.
    pub fn latest(&self) -> &Arc<Snapshot<M::State>> {
        &self.latest
    }

    /// The state one step before [`latest`](Self::latest), for drawing between the two by
    /// [`SimClock::blend`].
    pub fn previous(&self) -> &Arc<Snapshot<M::State>> {
        &self.previous
    }

    /// What is needed to repeat this run.
    pub fn recording(&self) -> &Recording<M::Command> {
        &self.recording
    }

    /// Whether this run repeats a recording.
    pub fn is_replay(&self) -> bool {
        self.repeat.is_some()
    }

    /// Whether a repeated run has reached the end of its recording.
    pub fn is_finished(&self) -> bool {
        self.is_replay() && self.tick >= self.recording.steps()
    }

    /// The first step of a repeated run whose state differs from the recorded one.
    pub fn diverged(&self) -> Option<u64> {
        self.repeat.and_then(|r| r.diverged)
    }

    /// Sends a command to the next step.
    pub fn send(&mut self, command: M::Command) -> Result<(), SimError> {
        if self.is_replay() {
            return Err(SimError::Replaying);
        }
        let limit = self.limits.commands;
        if self.recording.commands().len() + self.waiting.len() >= limit {
            return Err(SimError::LimitExceeded {
                what: "commands",
                limit: limit as u64,
            });
        }
        self.waiting.push(command);
        Ok(())
    }

    /// Counts `real` time and makes the steps that are due.
    pub fn advance(&mut self, real: Duration) -> Advance {
        let mut advance = self.clock.advance(real);
        advance.steps = u32::try_from(self.run(u64::from(advance.steps))).unwrap_or(u32::MAX);
        if self.is_finished() {
            self.clock.pause();
        }
        advance
    }

    /// Makes `steps` steps at once, whether paused or not, and returns how many it made: fewer at the
    /// end of a recording.
    pub fn run(&mut self, steps: u64) -> u64 {
        let steps = match self.repeat {
            Some(_) => steps.min(self.recording.steps().saturating_sub(self.tick)),
            None => steps,
        };
        for left in (0..steps).rev() {
            let digest = self.step();
            // Only the last two snapshots are ever read.
            if left < 2 {
                let length = self.clock.step_length();
                let next = snapshot(&self.model, self.tick, length, digest);
                self.previous = std::mem::replace(&mut self.latest, Arc::new(next));
            }
        }
        steps
    }

    /// The present moment, to come back to it with [`return_to`](Self::return_to).
    pub fn moment(&self) -> Moment<M>
    where
        M: Clone,
    {
        Moment {
            model: self.model.clone(),
            random: self.random.clone(),
            tick: self.tick,
            digest: self.latest.digest,
            waiting: self.waiting.clone(),
            way: self.way(self.tick),
        }
    }

    /// Goes back to an earlier moment of this run. The steps and commands since then are forgotten, so that
    /// the recording tells the run as it goes on from there. A run that repeats a recording keeps it, and
    /// can go to later moments too. The clock keeps its speed and goes on if it went.
    ///
    /// Views hear of it by [`Snapshot::tick`], which is smaller than before.
    pub fn return_to(&mut self, moment: &Moment<M>) -> Result<(), SimError>
    where
        M: Clone,
    {
        self.check_moment(moment)?;
        self.model = moment.model.clone();
        self.random = moment.random.clone();
        self.tick = moment.tick;
        self.waiting.clone_from(&moment.waiting);
        if let Some(repeat) = &mut self.repeat {
            let earlier = |c: &Recorded<M::Command>| c.tick <= moment.tick;
            repeat.next_command = self.recording.commands().partition_point(earlier);
            repeat.diverged = repeat.diverged.filter(|tick| *tick <= moment.tick);
        } else {
            self.recording.cut(moment.tick);
            self.ways.retain(|(after, _)| *after < moment.tick);
            let new = WAY.fetch_add(1, Ordering::Relaxed);
            self.ways.push((moment.tick, new));
        }
        let length = self.clock.step_length();
        self.latest = Arc::new(snapshot(&self.model, self.tick, length, moment.digest));
        self.previous = Arc::clone(&self.latest);
        Ok(())
    }

    /// The way on which a step was made; 0 before the run ever went back.
    fn way(&self, tick: u64) -> u64 {
        let later = self.ways.partition_point(|(after, _)| *after < tick);
        let last = later.checked_sub(1).and_then(|n| self.ways.get(n));
        last.map_or(0, |(_, way)| *way)
    }

    /// Whether a moment lies on the way of this run.
    pub(crate) fn check_moment(&self, moment: &Moment<M>) -> Result<(), SimError> {
        let left = !self.is_replay() && moment.way != self.way(moment.tick);
        let fits = if left || moment.random.seed() != self.random.seed() {
            false
        } else if moment.tick == 0 {
            true
        } else if moment.tick <= self.recording.steps() {
            // A model that is not repeatable differs from its recording, and still goes back.
            let diverged = self.diverged().is_some_and(|tick| tick <= moment.tick);
            diverged || self.recording.digest(moment.tick) == Some(moment.digest)
        } else {
            // Beyond its limit the recording cannot tell.
            !self.recording.is_complete() && moment.tick <= self.tick
        };
        fits.then_some(()).ok_or(SimError::UnknownMoment)
    }

    /// Goes back to a moment and makes the steps up to `tick` again.
    pub(crate) fn return_and_repeat(
        &mut self,
        moment: &Moment<M>,
        tick: u64,
    ) -> Result<(), SimError>
    where
        M: Clone,
    {
        if tick < moment.tick || (tick > moment.tick && tick > self.recording.steps()) {
            return Err(SimError::UnknownMoment);
        }
        if self.is_replay() {
            self.return_to(moment)?;
            self.run(tick - moment.tick);
            return Ok(());
        }
        let later = moment.tick + 1..=tick;
        let commands = self.recording.commands();
        let commands: Vec<_> = commands
            .iter()
            .filter(|c| later.contains(&c.tick))
            .cloned()
            .collect();
        let digests: Vec<_> = later
            .clone()
            .map(|tick| self.recording.digest(tick))
            .collect();
        let ways = self.ways.clone();
        self.return_to(moment)?;
        let mut commands = commands.into_iter().peekable();
        let mut diverged = None;
        for (tick, digest) in later.zip(digests) {
            self.waiting.clear();
            while let Some(due) = commands.next_if(|c| c.tick == tick) {
                self.waiting.push(due.command);
            }
            self.run(1);
            if Some(self.latest.digest) != digest {
                diverged = diverged.or(Some(tick));
            }
        }
        self.waiting.clear();
        match diverged {
            Some(tick) => Err(SimError::Diverged { tick }),
            None => {
                // The steps were the same again, so moments between them still hold.
                let new = self.ways.pop().map_or(0, |(_, way)| way);
                self.ways = ways;
                self.ways.retain(|(after, _)| *after < tick);
                self.ways.push((tick, new));
                Ok(())
            }
        }
    }

    fn step(&mut self) -> u64 {
        self.tick += 1;
        let commands = self.due_commands();
        let length = self.clock.step_length();
        self.model.step(&mut Step {
            tick: self.tick,
            time: SimTime::after(self.tick, length),
            seconds: length.as_secs_f64(),
            commands: &commands,
            random: &mut self.random,
        });
        let digest = digest(&self.model);
        let tick = self.tick;
        if let Some(repeat) = &mut self.repeat {
            if repeat.diverged.is_none() && self.recording.digest(tick) != Some(digest) {
                repeat.diverged = Some(tick);
            }
        } else {
            let commands = commands
                .into_iter()
                .map(|command| Recorded { tick, command })
                .collect();
            self.recording.push(commands, digest, &self.limits);
        }
        digest
    }

    /// The commands of the step that begins: those sent, or those recorded for it.
    fn due_commands(&mut self) -> Vec<M::Command> {
        let Some(repeat) = &mut self.repeat else {
            return std::mem::take(&mut self.waiting);
        };
        let rest = self
            .recording
            .commands()
            .get(repeat.next_command..)
            .unwrap_or_default();
        let due: Vec<_> = rest
            .iter()
            .take_while(|c| c.tick == self.tick)
            .map(|c| c.command.clone())
            .collect();
        repeat.next_command += due.len();
        due
    }
}

pub(crate) fn digest<M: Model>(model: &M) -> u64 {
    let mut digest = Digest::default();
    model.digest(&mut digest);
    digest.value()
}

fn snapshot<M: Model>(model: &M, tick: u64, step: Duration, digest: u64) -> Snapshot<M::State> {
    Snapshot {
        tick,
        time: SimTime::after(tick, step),
        digest,
        state: model.state(),
    }
}
