//! `SimClock`: how much simulated time a piece of real time is.

use std::ops::RangeInclusive;
use std::time::Duration;

use crate::SimError;

/// How long a step may last.
pub const STEPS: RangeInclusive<Duration> =
    Duration::from_micros(1)..=Duration::from_secs(24 * 60 * 60);
/// How fast simulated time may pass, as a multiple of real time.
pub const SPEEDS: RangeInclusive<f64> = 0.01..=1_000_000.0;
/// The most real time that one call of [`SimClock::advance`] counts, so that a slow frame does not
/// cause ever more steps.
pub const MAX_FRAME: Duration = Duration::from_millis(250);

/// A point in simulated time, counted from the start in nanoseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SimTime(u64);

impl SimTime {
    /// The time after `ticks` steps of `step`. It stops at the largest time, after 584 years.
    pub fn after(ticks: u64, step: Duration) -> SimTime {
        let nanos = step.as_nanos().saturating_mul(u128::from(ticks));
        SimTime(u64::try_from(nanos).unwrap_or(u64::MAX))
    }

    /// Since the start.
    pub fn elapsed(self) -> Duration {
        Duration::from_nanos(self.0)
    }

    /// Seconds since the start.
    pub fn seconds(self) -> f64 {
        self.elapsed().as_secs_f64()
    }
}

/// What a piece of real time brought.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Advance {
    /// Steps to make now.
    pub steps: u32,
    /// Simulated time that was given up, because the frame took too long or the speed asks for more
    /// steps than allowed.
    pub dropped: Duration,
}

/// Turns real time into steps of one fixed length. It runs or is paused; it never reads a clock.
#[derive(Clone, Debug)]
pub struct SimClock {
    step: Duration,
    max_steps: u32,
    speed: f64,
    running: bool,
    /// Simulated time that does not fill a step yet.
    rest: Duration,
    /// Single steps asked for.
    asked: u32,
}

impl SimClock {
    /// A paused clock with steps of `step`, at real time, with at most 240 steps at a time.
    pub fn new(step: Duration) -> Result<SimClock, SimError> {
        if !STEPS.contains(&step) {
            return Err(SimError::InvalidStep);
        }
        Ok(SimClock {
            step,
            max_steps: 240,
            speed: 1.0,
            running: false,
            rest: Duration::ZERO,
            asked: 0,
        })
    }

    /// Sets the most steps that one [`advance`](Self::advance) gives, at least 1. The rest is dropped
    /// and counted.
    pub fn max_steps(mut self, steps: u32) -> SimClock {
        self.max_steps = steps.max(1);
        self
    }

    /// The length of a step.
    pub fn step_length(&self) -> Duration {
        self.step
    }

    /// Whether time passes.
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Lets time pass.
    pub fn run(&mut self) {
        self.running = true;
    }

    /// Stops time. Steps asked for with [`step_once`](Self::step_once) still come.
    pub fn pause(&mut self) {
        self.running = false;
    }

    /// Pauses, and asks for one more step.
    pub fn step_once(&mut self) {
        self.running = false;
        self.asked = self.asked.saturating_add(1);
    }

    /// How fast time passes, as a multiple of real time.
    pub fn speed(&self) -> f64 {
        self.speed
    }

    /// Changes the speed. The length of a step stays the same.
    pub fn set_speed(&mut self, speed: f64) -> Result<(), SimError> {
        if !SPEEDS.contains(&speed) {
            return Err(SimError::InvalidSpeed);
        }
        self.speed = speed;
        Ok(())
    }

    /// Counts `real` time and says how many steps are due.
    pub fn advance(&mut self, real: Duration) -> Advance {
        let asked = std::mem::take(&mut self.asked);
        if !self.running {
            let steps = asked.min(self.max_steps);
            self.asked = asked - steps;
            return Advance {
                steps,
                dropped: Duration::ZERO,
            };
        }
        let counted = real.min(MAX_FRAME);
        let late = (real - counted).as_secs_f64() * self.speed;
        // At most a quarter of a second times a million: far below the largest duration.
        self.rest += Duration::from_secs_f64(counted.as_secs_f64() * self.speed);
        let step = self.step.as_nanos();
        let due = self.rest.as_nanos() / step;
        let steps = u32::try_from(due).unwrap_or(u32::MAX).min(self.max_steps);
        let left = self.rest.as_nanos() - u128::from(steps) * step;
        let kept = left % step;
        let nanos = |n: u128| Duration::from_nanos(u64::try_from(n).unwrap_or(u64::MAX));
        self.rest = nanos(kept);
        let late = Duration::try_from_secs_f64(late).unwrap_or(Duration::MAX);
        Advance {
            steps,
            dropped: nanos(left - kept).saturating_add(late),
        }
    }

    /// How far time is between the last step and the next, from 0 up to 1. A view draws objects this
    /// far between the previous and the latest snapshot.
    pub fn blend(&self) -> f64 {
        self.rest.as_secs_f64() / self.step.as_secs_f64()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn running() -> SimClock {
        let mut clock = SimClock::new(ms(10)).unwrap();
        clock.run();
        clock
    }

    #[test]
    fn hds001_the_rest_of_a_frame_counts_for_the_next() {
        let mut clock = running();
        assert_eq!(clock.advance(ms(16)).steps, 1);
        assert!((clock.blend() - 0.6).abs() < 1e-9);
        assert_eq!(clock.advance(ms(16)).steps, 2);
        // One second in uneven frames is one hundred steps.
        let mut clock = running();
        let total: u32 = [7, 13, 41, 39, 100, 200, 250, 250, 100]
            .into_iter()
            .map(|n| clock.advance(ms(n)).steps)
            .sum();
        assert_eq!(total, 100);
    }

    #[test]
    fn hds003_too_much_time_is_dropped_and_counted() {
        let mut clock = running();
        let slow = clock.advance(ms(1_000));
        assert_eq!((slow.steps, slow.dropped), (25, ms(750)));
        let mut clock = running().max_steps(4);
        let much = clock.advance(ms(105));
        assert_eq!((much.steps, much.dropped), (4, ms(60)));
        assert!(
            (clock.blend() - 0.5).abs() < 1e-9,
            "the part of a step stays"
        );
        let mut clock = running();
        clock.set_speed(1_000_000.0).unwrap();
        assert_eq!(clock.advance(Duration::MAX).steps, 240);
    }

    #[test]
    fn hds004_paused_time_stands_still_but_single_steps_come() {
        let mut clock = running();
        clock.pause();
        assert_eq!(clock.advance(ms(200)), Advance::default());
        clock.step_once();
        clock.step_once();
        assert_eq!(clock.advance(ms(0)).steps, 2);
        assert_eq!(clock.advance(ms(0)).steps, 0);
        clock.run();
        clock.step_once();
        assert!(!clock.is_running(), "a single step pauses");
    }

    #[test]
    fn hds005_speed_changes_how_many_steps_not_how_long() {
        let mut clock = running();
        clock.set_speed(3.0).unwrap();
        assert_eq!(clock.advance(ms(20)).steps, 6);
        assert_eq!(clock.step_length(), ms(10));
        for bad in [0.0, -1.0, 2e6, f64::NAN, f64::INFINITY] {
            assert_eq!(clock.set_speed(bad), Err(SimError::InvalidSpeed));
        }
        assert_eq!(clock.speed(), 3.0, "a refused speed changes nothing");
        for bad in [Duration::ZERO, Duration::from_secs(90_000)] {
            assert_eq!(SimClock::new(bad).unwrap_err().code(), "invalid_step");
        }
    }

    #[test]
    fn hds006_the_time_never_overflows() {
        assert_eq!(SimTime::after(3, ms(10)).elapsed(), ms(30));
        let day = Duration::from_secs(86_400);
        assert_eq!(SimTime::after(u64::MAX, day), SimTime(u64::MAX));
    }
}
