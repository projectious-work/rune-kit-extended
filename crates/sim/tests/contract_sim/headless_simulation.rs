//! `headless-simulation@v1`.

use std::time::Duration;

use rune_kit_extended_sim::{
    Digest, Limits, MAX_FRAME, Model, Random, Recording, STEPS, Settings, SimClock, SimError,
    SimTime, Simulation, Step,
};
use serde_json::Value;

const STEP: Duration = Duration::from_millis(10);

/// Adds its commands and a random number in each step and keeps what it was told.
#[derive(Clone, Default)]
struct Adder {
    sum: i64,
    chance: u64,
    /// Every command with the step that carried it out.
    seen: Vec<(u64, i64)>,
    seconds: Vec<f64>,
    /// From this step on the model behaves in another way.
    twist: Option<u64>,
}

impl Model for Adder {
    type Command = i64;
    type State = i64;

    fn step(&mut self, step: &mut Step<'_, i64>) {
        for command in step.commands {
            self.sum += command;
            self.seen.push((step.tick, *command));
        }
        self.sum += 1;
        if self.twist.is_some_and(|from| step.tick >= from) {
            self.sum += 1;
        }
        self.chance = step.random.stream("chance").next_u64();
        self.seconds.push(step.seconds);
    }

    fn state(&self) -> i64 {
        self.sum
    }

    fn digest(&self, digest: &mut Digest) {
        digest.u64(self.sum.cast_unsigned());
        digest.u64(self.chance);
    }
}

fn settings() -> Settings {
    Settings::new(STEP).unwrap().seed(7)
}

fn running(settings: Settings) -> Simulation<Adder> {
    let mut simulation = Simulation::new(Adder::default(), settings);
    simulation.clock_mut().run();
    simulation
}

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

fn clock(step: Duration) -> SimClock {
    let mut clock = SimClock::new(step).unwrap();
    clock.run();
    clock
}

/// Steps one by one and gives the fingerprint of each.
fn fingerprints(simulation: &mut Simulation<Adder>, steps: u64) -> Vec<u64> {
    (0..steps)
        .map(|_| {
            assert_eq!(simulation.run(1), 1);
            simulation.latest().digest
        })
        .collect()
}

/// A run of 30 steps with commands before the steps 1, 11 and 21.
fn recorded() -> Simulation<Adder> {
    let mut simulation = Simulation::new(Adder::default(), settings());
    for command in [777_771, 777_772, 777_773] {
        simulation.send(command).unwrap();
        simulation.run(10);
    }
    simulation
}

/// `HDS-001`: 25 ms are two steps of 10 ms, and the rest of 5 ms counts with the next 5 ms.
#[test]
fn hds001_real_time_is_divided_into_steps_and_the_rest_is_kept() {
    let mut clock = clock(STEP);
    assert_eq!(clock.step_length(), STEP);
    assert_eq!(clock.advance(ms(25)).steps, 2);
    assert_eq!(clock.advance(ms(4)).steps, 0);
    assert_eq!(clock.advance(ms(1)).steps, 1);
    assert_eq!(clock.advance(ms(9)).steps, 0);
}

/// `HDS-001`, `[limits]`: a step lasts from 1 microsecond to 24 hours.
#[test]
fn hds001_a_step_outside_its_limits_is_refused() {
    let (shortest, longest) = (Duration::from_micros(1), Duration::from_secs(24 * 3600));
    assert_eq!((*STEPS.start(), *STEPS.end()), (shortest, longest));
    let nano = Duration::from_nanos(1);
    for step in [shortest, longest] {
        assert!(SimClock::new(step).is_ok(), "{step:?}");
        assert!(Settings::new(step).is_ok(), "{step:?}");
    }
    for step in [Duration::ZERO, shortest - nano, longest + nano] {
        assert_eq!(SimClock::new(step).err().unwrap().code(), "invalid_step");
        assert_eq!(Settings::new(step).err().unwrap().code(), "invalid_step");
    }
}

/// `HDS-003`, J2.1: of ten seconds only 250 ms count, which are 25 steps; 9.75 s are named as lost.
#[test]
fn hds003_one_call_counts_at_most_the_longest_frame() {
    assert_eq!(MAX_FRAME, ms(250));
    let mut clock = clock(STEP);
    let advance = clock.advance(Duration::from_secs(10));
    assert_eq!((advance.steps, advance.dropped), (25, ms(9_750)));
    let advance = clock.advance(Duration::ZERO);
    assert_eq!((advance.steps, advance.dropped), (0, Duration::ZERO));
    let advance = clock.advance(MAX_FRAME);
    assert_eq!((advance.steps, advance.dropped), (25, Duration::ZERO));
}

/// `HDS-003`, `[limits]`: 240 steps for each call, unless the host sets another number.
#[test]
fn hds003_one_call_asks_for_at_most_the_steps_of_the_host() {
    let mut usual = clock(ms(1));
    let advance = usual.advance(ms(240));
    assert_eq!((advance.steps, advance.dropped), (240, Duration::ZERO));
    // 250 steps are due, 240 are allowed: 10 ms are lost.
    let advance = usual.advance(ms(250));
    assert_eq!((advance.steps, advance.dropped), (240, ms(10)));

    let mut few = SimClock::new(ms(1)).unwrap().max_steps(10);
    few.run();
    let advance = few.advance(ms(100));
    assert_eq!((advance.steps, advance.dropped), (10, ms(90)));
    assert_eq!(few.advance(Duration::ZERO).steps, 0, "lost time came back");
}

/// `HDS-004`, J1.1: time that passes in a pause is not made up for later.
#[test]
fn hds004_time_stands_still_in_a_pause() {
    let mut clock = clock(STEP);
    clock.advance(ms(5));
    clock.pause();
    assert!(!clock.is_running());
    assert_eq!(clock.advance(ms(200)).steps, 0);
    clock.run();
    assert!(clock.is_running());
    assert_eq!(clock.advance(ms(4)).steps, 0);
}

/// `HDS-004`, J1.1: a single step comes with the next call, once.
#[test]
fn hds004_a_single_step_is_computed_at_the_next_call() {
    let mut clock = clock(STEP);
    clock.pause();
    clock.step_once();
    assert!(!clock.is_running());
    assert_eq!(clock.advance(Duration::ZERO).steps, 1);
    assert_eq!(clock.advance(ms(100)).steps, 0);
}

/// `HDS-004`: a new simulation does not run by itself.
#[test]
fn hds004_a_new_simulation_is_paused() {
    let mut simulation = Simulation::new(Adder::default(), settings());
    assert!(!simulation.clock().is_running());
    assert_eq!(simulation.advance(ms(200)).steps, 0);
    assert_eq!(simulation.model().sum, 0);
}

/// `HDS-005`, J1.1: at double speed 50 ms are 100 ms of the model, so ten steps of 10 ms.
#[test]
fn hds005_the_speed_changes_the_number_of_steps_only() {
    let mut simulation = running(settings());
    simulation.clock_mut().set_speed(2.0).unwrap();
    assert_eq!(simulation.advance(ms(50)).steps, 10);
    simulation.clock_mut().set_speed(0.5).unwrap();
    assert_eq!(simulation.advance(ms(40)).steps, 2);
    assert_eq!(simulation.clock().step_length(), STEP);
    let seconds = &simulation.model().seconds;
    assert_eq!(seconds.len(), 12);
    assert!(seconds.iter().all(|s| (s - 0.01).abs() < 1e-12));
}

/// `HDS-005`, `[limits]`: a speed from 0.01 to 1,000,000; another is refused and changes nothing.
#[test]
fn hds005_a_speed_outside_its_limits_is_refused() {
    let mut clock = clock(STEP);
    for speed in [0.01, 1_000_000.0] {
        clock.set_speed(speed).unwrap();
        assert!((clock.speed() - speed).abs() < f64::EPSILON);
    }
    for speed in [0.0, -1.0, 0.009, 1_000_001.0, f64::INFINITY, f64::NAN] {
        assert_eq!(clock.set_speed(speed).unwrap_err().code(), "invalid_speed");
        assert!((clock.speed() - 1_000_000.0).abs() < f64::EPSILON);
    }
}

/// `HDS-006`: 2^64 days and half of them are both beyond every duration, so both stop at one value.
#[test]
fn hds006_simulated_time_stops_at_its_largest_value() {
    let day = Duration::from_secs(24 * 3600);
    let most = SimTime::after(u64::MAX, day).elapsed();
    assert_eq!(SimTime::after(u64::MAX / 2, day).elapsed(), most);
    assert!(most >= SimTime::after(36_500, day).elapsed());
    assert!(SimTime::after(u64::MAX, day).seconds().is_finite());
    assert_eq!(SimTime::after(250, STEP).elapsed(), ms(2_500));
    assert!((SimTime::after(250, STEP).seconds() - 2.5).abs() < 1e-9);
}

/// `HDS-010`: the same seed, step and commands give the same fingerprint at each of 1,000 steps.
#[test]
fn hds010_equal_runs_have_equal_fingerprints() {
    let run = |seed: u64, command: i64| {
        let mut simulation = Simulation::new(Adder::default(), settings().seed(seed));
        let mut all = fingerprints(&mut simulation, 500);
        simulation.send(command).unwrap();
        all.extend(fingerprints(&mut simulation, 500));
        all
    };
    let first = run(7, 40);
    assert_eq!(first, run(7, 40));
    assert_ne!(first, run(8, 40), "the seed has no effect");
    let other = run(7, 41);
    assert_eq!(first[..500], other[..500]);
    assert_ne!(first[500], other[500], "the command has no effect");
}

/// `HDS-011`, J2.1: one second in frames of 10, 50 or uneven milliseconds gives the same 100 steps.
#[test]
fn hds011_the_frames_change_no_step() {
    let run = |frames: &[u64]| {
        assert_eq!(frames.iter().sum::<u64>(), 1_000);
        let mut simulation = running(settings());
        simulation.send(5).unwrap();
        let steps: u32 = frames
            .iter()
            .map(|f| simulation.advance(ms(*f)).steps)
            .sum();
        assert_eq!(steps, 100);
        let recording = simulation.recording().clone();
        let latest = simulation.latest().clone();
        let first = latest.tick - 99;
        (first..=latest.tick)
            .map(|tick| recording.digest(tick).unwrap())
            .collect::<Vec<_>>()
    };
    let even = run(&[10; 100]);
    assert_eq!(even, run(&[50; 20]));
    assert_eq!(even, run(&[3, 27, 1, 249, 120, 7, 93, 250, 150, 99, 1]));
}

/// `HDS-011`, J2.1: after a frame of ten seconds each step is the one of a calm run.
#[test]
fn hds011_a_lost_time_changes_no_step() {
    let mut calm = Simulation::new(Adder::default(), settings());
    let expected = fingerprints(&mut calm, 25);
    let mut slow = running(settings());
    let advance = slow.advance(Duration::from_secs(10));
    assert_eq!((advance.steps, advance.dropped), (25, ms(9_750)));
    assert_eq!(slow.latest().digest, expected[24]);
    assert_eq!(slow.previous().digest, expected[23]);
}

/// `HDS-012`: number, time, fingerprint and state of each step; an old snapshot stays as it was.
#[test]
fn hds012_a_snapshot_after_each_step_never_changes() {
    let mut simulation = Simulation::new(Adder::default(), settings());
    simulation.run(3);
    let third = simulation.latest().clone();
    // Each step adds 1.
    assert_eq!(third.state, 3);
    assert_eq!(third.time.elapsed(), ms(30));
    let mut digest = Digest::default();
    simulation.model().digest(&mut digest);
    assert_eq!(third.digest, digest.value());
    assert_eq!(simulation.previous().state, 2);
    let (tick, fingerprint) = (third.tick, third.digest);

    simulation.run(1);
    let (latest, previous) = (simulation.latest(), simulation.previous());
    assert_eq!((latest.tick, latest.state), (tick + 1, 4));
    assert_eq!(
        (previous.tick, previous.state, previous.digest),
        (tick, 3, fingerprint)
    );

    simulation.run(5);
    assert_eq!(
        (third.tick, third.state, third.digest),
        (tick, 3, fingerprint)
    );
}

/// `HDS-013`, J1.1: pause, single step and speed of the clock hold for the simulation.
#[test]
fn hds013_the_simulation_follows_its_clock() {
    let mut simulation = running(settings());
    assert_eq!(simulation.advance(ms(30)).steps, 3);
    assert_eq!(simulation.latest().state, 3);
    simulation.clock_mut().pause();
    assert_eq!(simulation.advance(ms(30)).steps, 0);
    assert_eq!(simulation.latest().state, 3);
    simulation.clock_mut().step_once();
    assert_eq!(simulation.advance(Duration::ZERO).steps, 1);
    assert_eq!(simulation.latest().state, 4);
    simulation.clock_mut().run();
    simulation.clock_mut().set_speed(2.0).unwrap();
    assert_eq!(simulation.advance(ms(30)).steps, 6);
    assert_eq!(simulation.latest().state, 10);
}

/// `HDS-013`: `run` needs no real time and no running clock.
#[test]
fn hds013_run_computes_steps_without_real_time() {
    let mut simulation = Simulation::new(Adder::default(), settings());
    assert_eq!(simulation.run(1_000), 1_000);
    assert_eq!(simulation.latest().state, 1_000);
    assert!(!simulation.clock().is_running());
}

/// `HDS-020`: the recording holds seed, step, every command with its step and each fingerprint.
#[test]
fn hds020_a_recording_holds_what_a_replay_needs() {
    let mut simulation = Simulation::new(Adder::default(), settings());
    simulation.run(4);
    simulation.send(50).unwrap();
    simulation.send(60).unwrap();
    let mut digests = Vec::new();
    for _ in 0..6 {
        simulation.run(1);
        digests.push((simulation.latest().tick, simulation.latest().digest));
    }
    let recording = simulation.recording();
    assert_eq!(recording.seed(), 7);
    assert_eq!(recording.step_length(), STEP);
    assert_eq!(recording.steps(), 10);
    let commands: Vec<_> = recording
        .commands()
        .iter()
        .map(|c| (c.tick, c.command))
        .collect();
    assert_eq!(commands, simulation.model().seen);
    assert_eq!(commands.len(), 2);
    for (tick, digest) in digests {
        assert_eq!(recording.digest(tick), Some(digest));
    }
    assert!(!simulation.is_replay());
}

/// `HDS-020`, J1.2: a replay makes the same 30 steps with the recorded commands and then ends.
#[test]
fn hds020_a_replay_repeats_the_run_and_ends_with_it() {
    let original = recorded();
    let mut replay = Simulation::replay(Adder::default(), original.recording().clone()).unwrap();
    assert!(replay.is_replay());
    assert!(!replay.is_finished());
    assert_eq!(replay.run(29), 29);
    assert!(!replay.is_finished());
    assert_eq!(replay.run(100), 1);
    assert!(replay.is_finished());
    assert_eq!(replay.run(5), 0);
    assert_eq!(replay.diverged(), None);
    assert_eq!(replay.model().seen, original.model().seen);
    assert_eq!(replay.latest().digest, original.latest().digest);
    assert_eq!(replay.latest().tick, original.latest().tick);
}

/// `HDS-021`: the model behaves in another way from one step on; that step is named, no later one.
#[test]
fn hds021_the_first_other_step_is_named() {
    let original = recorded();
    let last = original.latest().tick;
    let other = last - 12;
    let model = Adder {
        twist: Some(other),
        ..Adder::default()
    };
    let mut replay = Simulation::replay(model, original.recording().clone()).unwrap();
    replay.run(17);
    assert_eq!(replay.diverged(), None);
    replay.run(100);
    assert_eq!(replay.diverged(), Some(other));
}

/// `HDS-021`, J1.2: one command of the stored recording is changed; its step is named.
#[test]
fn hds021_a_changed_command_is_found() {
    let original = recorded();
    let changed_at = original.model().seen[1].0;
    let text = serde_json::to_string(original.recording()).unwrap();
    assert_eq!(text.matches("777772").count(), 1);
    let recording: Recording<i64> =
        serde_json::from_str(&text.replace("777772", "777779")).unwrap();
    let mut replay = Simulation::replay(Adder::default(), recording).unwrap();
    replay.run(100);
    assert_eq!(replay.diverged(), Some(changed_at));
}

/// `HDS-022`: one bit more or less, another sign of zero and another division of texts are seen.
#[test]
fn hds022_the_fingerprint_sees_one_bit_and_the_ends_of_texts() {
    let of = |with: &dyn Fn(&mut Digest)| {
        let mut digest = Digest::default();
        with(&mut digest);
        digest.value()
    };
    let one = 1.0_f64;
    let next = f64::from_bits(one.to_bits() + 1);
    assert_ne!(of(&|d| d.f64(one)), of(&|d| d.f64(next)));
    assert_ne!(of(&|d| d.f64(0.0)), of(&|d| d.f64(-0.0)));
    for bit in 0..64 {
        assert_ne!(of(&|d| d.u64(0)), of(&|d| d.u64(1 << bit)), "bit {bit}");
    }
    let texts = |parts: &[&str]| {
        of(&|d| {
            for part in parts {
                d.text(part);
            }
        })
    };
    assert_ne!(texts(&["ab", "c"]), texts(&["a", "bc"]));
    assert_ne!(texts(&["abc"]), texts(&["abc", ""]));
    assert_eq!(texts(&["ab", "c"]), texts(&["ab", "c"]));
}

/// `HDS-023`: with two commands allowed the third is refused and not recorded.
#[test]
fn hds023_more_commands_than_allowed_are_refused() {
    let limits = Limits {
        commands: 2,
        steps: 100,
    };
    let mut simulation = Simulation::new(Adder::default(), settings().limits(limits));
    simulation.send(1).unwrap();
    simulation.send(2).unwrap();
    simulation.run(1);
    assert_eq!(simulation.send(3).unwrap_err().code(), "limit_exceeded");
    simulation.run(1);
    assert_eq!(simulation.recording().commands().len(), 2);
    assert_eq!(simulation.model().seen.len(), 2);
}

/// `HDS-023`: after more steps than allowed no command is taken and nothing more is recorded.
#[test]
fn hds023_more_steps_than_allowed_are_not_recorded() {
    let limits = Limits {
        commands: 100,
        steps: 5,
    };
    let mut simulation = Simulation::new(Adder::default(), settings().limits(limits));
    simulation.run(10);
    assert!(simulation.recording().steps() <= 5);
    assert_eq!(simulation.send(3).unwrap_err().code(), "limit_exceeded");
    simulation.run(1);
    assert!(simulation.recording().steps() <= 5);
    assert!(simulation.recording().commands().is_empty());
}

/// `[limits]`: a million commands and ten million steps, unless the host sets others.
#[test]
fn hds023_the_usual_limits_are_those_of_the_contract() {
    let limits = Limits::default();
    assert_eq!((limits.commands, limits.steps), (1_000_000, 10_000_000));
}

/// `HDS-023`: a replay takes its commands from the recording only.
#[test]
fn hds023_a_replay_refuses_commands() {
    let recording = recorded().recording().clone();
    let mut replay = Simulation::replay(Adder::default(), recording).unwrap();
    replay.run(3);
    assert!(matches!(replay.send(1), Err(SimError::Replaying)));
    assert_eq!(replay.send(1).unwrap_err().code(), "replaying");
}

/// What checking and replaying say about a recording in JSON, `None` if it is taken.
///
/// Reading may refuse it already, because the contract does not say which of them does.
fn refusal(value: &Value) -> Option<String> {
    let recording: Recording<i64> = match serde_json::from_value(value.clone()) {
        Ok(recording) => recording,
        Err(error) => return Some(error.to_string()),
    };
    let checked = recording.check(&Limits::default()).err();
    let replayed = Simulation::replay(Adder::default(), recording).err();
    assert_eq!(
        checked.as_ref().map(SimError::code),
        replayed.as_ref().map(SimError::code)
    );
    checked.map(|error| error.code().to_owned())
}

/// Changes every value for which `with` gives another one and counts them.
fn change(value: &mut Value, name: &str, with: &dyn Fn(&str, &Value) -> Option<Value>) -> usize {
    if let Some(other) = with(name, value) {
        *value = other;
        return 1;
    }
    match value {
        Value::Object(map) => map.iter_mut().map(|(k, v)| change(v, k, with)).sum(),
        Value::Array(all) => all.iter_mut().map(|v| change(v, name, with)).sum(),
        _ => 0,
    }
}

/// `HDS-024`, J3.1: a stored recording is read and repeated.
#[test]
fn hds024_a_stored_recording_is_taken() {
    let original = recorded();
    let value = serde_json::to_value(original.recording()).unwrap();
    assert_eq!(refusal(&value), None);
    let recording: Recording<i64> = serde_json::from_value(value).unwrap();
    let mut replay = Simulation::replay(Adder::default(), recording).unwrap();
    assert_eq!(replay.run(100), 30);
    assert_eq!(replay.diverged(), None);
}

/// `HDS-024`, J3.1: a version that does not exist is refused.
///
/// The contract does not name the key of the version, so the test takes the one with that word.
#[test]
fn hds024_another_version_is_refused() {
    let mut value = serde_json::to_value(recorded().recording()).unwrap();
    let changed = change(&mut value, "", &|name, old| {
        (name.contains("version") && old.is_u64()).then(|| Value::from(4_000_000_000_u32))
    });
    assert_eq!(changed, 1, "one version in {value}");
    let refused = refusal(&value).expect("the version is taken");
    assert!(refused.contains("version"), "{refused}");
}

/// `HDS-024`, J3.1: commands whose steps go backwards are refused.
#[test]
fn hds024_commands_out_of_order_are_refused() {
    let mut value = serde_json::to_value(recorded().recording()).unwrap();
    let changed = change(&mut value, "", &|_, old| {
        let all = old.as_array()?;
        let commands = all.len() == 3 && all.iter().all(|c| c.to_string().contains("77777"));
        commands.then(|| all.iter().rev().cloned().collect())
    });
    assert_eq!(changed, 1, "one list of commands in {value}");
    assert!(refusal(&value).is_some());
}

/// `HDS-024`: a step of no length is refused, in whichever unit the recording stores it.
#[test]
fn hds024_a_step_without_length_is_refused() {
    let step = Duration::from_micros(12_345);
    let mut simulation = Simulation::new(Adder::default(), Settings::new(step).unwrap());
    simulation.run(3);
    let mut value = serde_json::to_value(simulation.recording()).unwrap();
    let changed = change(&mut value, "", &|_, old| {
        let number = old.as_f64()?;
        let stored = [12_345_000.0, 12_345.0, 12.345, 0.012_345];
        stored
            .iter()
            .any(|s| (s - number).abs() < 1e-9)
            .then(|| Value::from(0))
    });
    assert_eq!(changed, 1, "one length of a step in {value}");
    assert!(refusal(&value).is_some());
}

/// `HDS-024`, J3.1: 3 commands and 30 steps fit exactly; one less is refused.
#[test]
fn hds024_a_recording_above_the_limits_is_refused() {
    let recording = recorded().recording().clone();
    let exact = Limits {
        commands: 3,
        steps: 30,
    };
    assert!(recording.check(&exact).is_ok());
    assert!(Simulation::replay_within(Adder::default(), recording.clone(), exact).is_ok());
    for (commands, steps) in [(2, 30), (3, 29)] {
        let limits = Limits { commands, steps };
        assert_eq!(
            recording.check(&limits).unwrap_err().code(),
            "limit_exceeded"
        );
        let limits = Limits { commands, steps };
        let replay = Simulation::replay_within(Adder::default(), recording.clone(), limits);
        assert_eq!(replay.err().unwrap().code(), "limit_exceeded");
    }
}

/// Draws three numbers for each purpose in every step.
struct Dice {
    purposes: &'static [&'static str],
    drawn: Vec<(&'static str, u64)>,
}

impl Model for Dice {
    type Command = ();
    type State = ();

    fn step(&mut self, step: &mut Step<'_, ()>) {
        for purpose in self.purposes {
            for _ in 0..3 {
                let number = step.random.stream(purpose).next_u64();
                self.drawn.push((purpose, number));
            }
        }
    }

    fn state(&self) {}

    fn digest(&self, _: &mut Digest) {}
}

fn drawn(seed: u64, purposes: &'static [&'static str], of: &str) -> Vec<u64> {
    let dice = Dice {
        purposes,
        drawn: Vec::new(),
    };
    let mut simulation = Simulation::new(dice, settings().seed(seed));
    simulation.run(5);
    let all = simulation.model().drawn.iter();
    all.filter(|(purpose, _)| *purpose == of)
        .map(|(_, number)| *number)
        .collect()
}

/// `HDS-030`: what is drawn for one purpose does not depend on the others; name and seed decide.
#[test]
fn hds030_each_purpose_has_a_stream_of_its_own() {
    let alone = drawn(7, &["weather"], "weather");
    assert_eq!(alone.len(), 15);
    assert_eq!(alone, drawn(7, &["loot", "weather", "crowd"], "weather"));
    assert_ne!(alone, drawn(7, &["loot"], "loot"));
    assert_ne!(alone, drawn(8, &["weather"], "weather"));
}

/// `HDS-031`: 10,000 numbers of each kind lie in their range and do not stay at one value.
#[test]
fn hds031_numbers_lie_in_their_range() {
    let mut random = Random::new(3);
    let (mut low, mut high) = (f64::MAX, f64::MIN);
    for _ in 0..10_000 {
        let number = random.range(-2.0, 5.0);
        assert!((-2.0..=5.0).contains(&number), "{number}");
        (low, high) = (low.min(number), high.max(number));
        assert!(random.below(6) < 6);
        assert!((0.0..=1.0).contains(&random.unit()));
        assert!(!random.chance(0.0));
        assert!(random.chance(1.0));
        assert!([4, 5, 6].contains(random.pick(&[4, 5, 6]).unwrap()));
    }
    // In 10,000 even draws the outer tenths stay empty with a chance below 1e-400.
    assert!(low < -1.3 && high > 4.3, "{low} to {high}");
    let wide = random.range(-f64::MAX, f64::MAX);
    assert!(wide.is_finite());
}

/// `HDS-031`: an empty or impossible range gives its start and no panic.
#[test]
fn hds031_an_impossible_range_gives_its_start() {
    let mut random = Random::new(3);
    let start = |number: f64, start: f64| assert!((number - start).abs() < f64::EPSILON);
    start(random.range(3.0, 3.0), 3.0);
    start(random.range(5.0, 2.0), 5.0);
    start(random.range(1.0, f64::NAN), 1.0);
    assert!(random.range(f64::NAN, 1.0).is_nan());
    assert_eq!(random.below(0), 0);
    assert_eq!(random.pick::<u8>(&[]), None);
    let _ = random.chance(f64::NAN);
}

/// `HDS-040`: a simulation goes on in another thread as if it had stayed.
#[test]
#[allow(clippy::disallowed_methods)]
fn hds040_a_simulation_moves_to_another_thread() {
    fn movable<T: Send>(_: &T) {}
    let mut stays = Simulation::new(Adder::default(), settings());
    stays.run(20);
    let mut moves = Simulation::new(Adder::default(), settings());
    movable(&moves);
    moves.run(10);
    let moved = std::thread::spawn(move || {
        moves.run(10);
        moves.latest().digest
    });
    assert_eq!(moved.join().unwrap(), stays.latest().digest);
}
