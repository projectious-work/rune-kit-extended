//! Runs, pauses and repeats simulations along the journeys of `headless-simulation@v1`.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::time::Duration;

use rune_kit_extended_sim::{
    Digest, Limits, Model, Recording, Settings, SimError, Simulation, Step,
};

/// Lorries that drive to a gate and wait there, by chance.
#[derive(Clone, Debug, Default)]
struct Yard {
    lorries: Vec<f64>,
    faulty: bool,
}

impl Model for Yard {
    type Command = u8;
    type State = Vec<f64>;

    fn step(&mut self, step: &mut Step<'_, u8>) {
        for _ in 0..step.commands.iter().map(|n| u32::from(*n)).sum::<u32>() {
            self.lorries.push(0.0);
        }
        for lorry in &mut self.lorries {
            let speed = step.random.stream("speed").range(5.0, 15.0);
            *lorry = (*lorry + speed * step.seconds).min(100.0);
        }
        if self.faulty && step.tick == 40 {
            self.lorries[0] += 1.0e-9;
        }
    }

    fn state(&self) -> Vec<f64> {
        self.lorries.clone()
    }

    fn digest(&self, digest: &mut Digest) {
        digest.u64(self.lorries.len() as u64);
        for lorry in &self.lorries {
            digest.f64(*lorry);
        }
    }
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn settings() -> Settings {
    Settings::new(ms(20)).unwrap().seed(42)
}

fn day() -> Simulation<Yard> {
    let mut yard = Simulation::new(Yard::default(), settings());
    yard.send(3).unwrap();
    yard.run(30);
    yard.send(1).unwrap();
    yard.send(1).unwrap();
    yard.run(70);
    yard
}

#[test]
fn hds010_the_same_seed_and_commands_give_the_same_run() {
    let (one, other) = (day(), day());
    assert_eq!(one.latest(), other.latest());
    assert_eq!(one.recording(), other.recording());
    let mut third = Simulation::new(Yard::default(), settings().seed(43));
    third.send(3).unwrap();
    third.run(1);
    assert_ne!(third.recording().digest(1), one.recording().digest(1));
}

#[test]
fn hds011_uneven_frames_change_nothing() {
    let by_steps = day();
    let mut by_frames = Simulation::new(Yard::default(), settings());
    by_frames.send(3).unwrap();
    by_frames.clock_mut().run();
    let mut frame = 1;
    while by_frames.latest().tick < 30 {
        // From 1 to 19 milliseconds, never two steps at once.
        frame = frame * 7 % 20;
        by_frames.advance(ms(frame));
    }
    by_frames.send(1).unwrap();
    by_frames.send(1).unwrap();
    by_frames.clock_mut().set_speed(4.0).unwrap();
    while by_frames.latest().tick < 100 {
        by_frames.advance(ms(5));
    }
    assert_eq!(by_frames.latest(), by_steps.latest());
}

#[test]
fn hds012_views_read_one_unchangeable_moment() {
    let mut yard = day();
    let (seen, before) = (Arc::clone(yard.latest()), Arc::clone(yard.previous()));
    assert_eq!((before.tick, seen.tick), (99, 100));
    assert_eq!(seen.time.elapsed(), ms(2_000));
    yard.run(1);
    assert_eq!(seen.tick, 100);
    assert_eq!(yard.previous(), &seen);
    // Many steps at once still leave two neighbours.
    yard.run(50);
    assert_eq!((yard.previous().tick, yard.latest().tick), (150, 151));
}

#[test]
fn hds013_pause_single_step_and_speed() {
    let mut yard = day();
    assert_eq!(yard.advance(ms(500)).steps, 0, "it starts paused");
    yard.clock_mut().step_once();
    assert_eq!(yard.advance(ms(500)).steps, 1);
    assert_eq!(yard.latest().tick, 101);
    yard.clock_mut().run();
    assert_eq!(yard.advance(ms(100)).steps, 5);
}

#[test]
fn hds020_a_replay_is_equal_at_every_step() {
    let first = day();
    let mut again = Simulation::replay(Yard::default(), first.recording().clone()).unwrap();
    for tick in 1..=100 {
        assert_eq!(again.run(1), 1);
        assert_eq!(Some(again.latest().digest), first.recording().digest(tick));
    }
    assert_eq!(again.latest(), first.latest());
    assert_eq!(again.diverged(), None);
    assert!(again.is_finished());
    assert_eq!(again.run(5), 0, "it ends with the recording");
    assert_eq!(again.send(1), Err(SimError::Replaying));
}

#[test]
fn hds021_the_first_step_that_differs_is_named() {
    let faulty = Yard {
        faulty: true,
        ..Yard::default()
    };
    let mut again = Simulation::replay(faulty, day().recording().clone()).unwrap();
    again.clock_mut().run();
    let mut steps = 0;
    while !again.is_finished() {
        steps += again.advance(ms(200)).steps;
    }
    assert_eq!((steps, again.diverged()), (100, Some(40)));
    assert!(!again.clock().is_running(), "it pauses at the end");
}

#[test]
fn hds023_limits_hold() {
    let few = Limits {
        commands: 2,
        steps: 10,
    };
    let mut yard = Simulation::new(Yard::default(), settings().limits(few));
    yard.send(1).unwrap();
    yard.run(1);
    yard.send(1).unwrap();
    assert_eq!(yard.send(1).unwrap_err().code(), "limit_exceeded");
    yard.run(20);
    assert_eq!(yard.latest().tick, 21, "the run goes on");
    assert_eq!(yard.recording().steps(), 10);
    assert!(!yard.recording().is_complete());
    let full = day().recording().clone();
    let refused = Simulation::replay_within(Yard::default(), full, few);
    assert_eq!(refused.unwrap_err().code(), "limit_exceeded");
}

#[cfg(feature = "serde")]
#[test]
fn hds024_a_stored_recording_is_checked() {
    let recording = day().recording().clone();
    let text = serde_json::to_string(&recording).unwrap();
    let back: Recording<u8> = serde_json::from_str(&text).unwrap();
    assert_eq!(back, recording);
    let code = |change: &dyn Fn(&mut serde_json::Value)| {
        let mut json: serde_json::Value = serde_json::from_str(&text).unwrap();
        change(&mut json);
        let bad: Recording<u8> = serde_json::from_value(json).unwrap();
        let refused = Simulation::replay(Yard::default(), bad);
        refused.unwrap_err().code()
    };
    assert_eq!(code(&|j| j["version"] = 9.into()), "unsupported_version");
    assert_eq!(code(&|j| j["step_nanos"] = 0.into()), "invalid_step");
    let tick = |n: u64| move |j: &mut serde_json::Value| j["commands"][0]["tick"] = n.into();
    assert_eq!(code(&tick(0)), "invalid_recording");
    assert_eq!(code(&tick(99)), "invalid_recording", "out of order");
    let last = |j: &mut serde_json::Value| j["commands"][2]["tick"] = 101.into();
    assert_eq!(code(&last), "invalid_recording");
}

#[test]
fn hds040_a_run_moves_to_another_thread() {
    fn moves<T: Send>(_: &T) {}
    moves(&day());
    let _: fn(&Recording<u8>) = |r| moves(r);
}
