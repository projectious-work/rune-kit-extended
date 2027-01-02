//! How particles start and change.

use std::time::Duration;

use super::Space;
use crate::SimError;

/// The largest speed, place or size.
const MAX_NUMBER: f32 = 1.0e6;
/// The most sizes or shades of an emitter.
const MAX_STOPS: usize = 16;

/// A color in sRGB with its opacity, all from 0 to 1.
pub type Shade = [f32; 4];

/// How particles start and change over their life.
#[derive(Clone, Debug, PartialEq)]
pub struct Emitter<S> {
    pub(super) direction: S,
    pub(super) spread: f32,
    pub(super) speed: [f32; 2],
    pub(super) life: [Duration; 2],
    pub(super) area: f32,
    pub(super) pull: S,
    pub(super) drag: f32,
    pub(super) spin: [f32; 2],
    pub(super) grow: [f32; 2],
    pub(super) sizes: Vec<f32>,
    pub(super) shades: Vec<Shade>,
    pub(super) rate: f32,
}

fn bad(what: &'static str) -> SimError {
    SimError::InvalidNumber { what }
}

fn small(numbers: &[f32]) -> bool {
    numbers
        .iter()
        .all(|n| n.is_finite() && n.abs() <= MAX_NUMBER)
}

fn ordered(low: f32, high: f32, what: &'static str) -> Result<[f32; 2], SimError> {
    if small(&[low, high]) && low <= high {
        return Ok([low, high]);
    }
    Err(bad(what))
}

impl<S: Space> Emitter<S> {
    /// White particles of size 1 that start at one place in this direction, stand still and live so
    /// long. The direction may have any length but zero.
    pub fn new(direction: S, life: Duration) -> Result<Emitter<S>, SimError> {
        let long = direction.as_ref().iter().map(|n| n * n).sum::<f32>().sqrt();
        if !small(direction.as_ref()) || !(long > 0.0 && long.is_finite()) {
            return Err(bad("direction of an emitter"));
        }
        let none = direction.with(direction, |_, _| 0.0);
        let emitter = Emitter {
            direction: direction.with(direction, |n, _| n / long),
            spread: 0.0,
            speed: [0.0; 2],
            life: [life; 2],
            area: 0.0,
            pull: none,
            drag: 0.0,
            spin: [0.0; 2],
            grow: [1.0; 2],
            sizes: vec![1.0],
            shades: vec![[1.0; 4]],
            rate: 10.0,
        };
        emitter.life(life, life)
    }

    /// Lives between these two times, each equally likely.
    pub fn life(mut self, shortest: Duration, longest: Duration) -> Result<Emitter<S>, SimError> {
        // A day is long for a spark, and keeps the numbers exact enough.
        let day = Duration::from_secs(86_400);
        if shortest.is_zero() || shortest > longest || longest > day {
            return Err(bad("life of a particle"));
        }
        self.life = [shortest, longest];
        Ok(self)
    }

    /// The largest angle from the direction, in radians. Half a turn is every direction.
    pub fn spread(mut self, angle: f32) -> Result<Emitter<S>, SimError> {
        if !(0.0..=std::f32::consts::PI + 1.0e-3).contains(&angle) {
            return Err(bad("spread of an emitter"));
        }
        self.spread = angle;
        Ok(self)
    }

    /// The speed at the start, in units for each second.
    pub fn speed(mut self, low: f32, high: f32) -> Result<Emitter<S>, SimError> {
        self.speed = ordered(low, high, "speed of a particle")?;
        Ok(self)
    }

    /// Starts anywhere within this radius instead of at one place.
    pub fn area(mut self, radius: f32) -> Result<Emitter<S>, SimError> {
        self.area = ordered(0.0, radius, "area of an emitter")?[1];
        Ok(self)
    }

    /// Accelerates all the time, such as by gravity or the lift of warm air.
    pub fn pull(mut self, acceleration: S) -> Result<Emitter<S>, SimError> {
        if !small(acceleration.as_ref()) {
            return Err(bad("pull on a particle"));
        }
        self.pull = acceleration;
        Ok(self)
    }

    /// How much the air slows it, from 0: after one second the part 1/e of the speed is left at 1.
    pub fn drag(mut self, drag: f32) -> Result<Emitter<S>, SimError> {
        if !(0.0..=1_000.0).contains(&drag) {
            return Err(bad("drag of a particle"));
        }
        self.drag = drag;
        Ok(self)
    }

    /// Turns with a speed between these two, in radians for each second. It starts at any angle.
    pub fn spin(mut self, low: f32, high: f32) -> Result<Emitter<S>, SimError> {
        self.spin = ordered(low, high, "spin of a particle")?;
        Ok(self)
    }

    /// The sizes over its life at equal distances in time, with even changes between them. Each
    /// particle multiplies them by a number between `low` and `high`.
    pub fn sizes(mut self, sizes: &[f32], [low, high]: [f32; 2]) -> Result<Emitter<S>, SimError> {
        let what = "size of a particle";
        let fits = small(sizes) && sizes.iter().all(|n| *n >= 0.0);
        if !fits || sizes.is_empty() || sizes.len() > MAX_STOPS || low < 0.0 {
            return Err(bad(what));
        }
        self.grow = ordered(low, high, what)?;
        self.sizes = sizes.to_vec();
        Ok(self)
    }

    /// The colors over its life, as with [`Emitter::sizes`].
    pub fn shades(mut self, shades: &[Shade]) -> Result<Emitter<S>, SimError> {
        let fits = |n: &f32| (0.0..=1.0).contains(n);
        let all = shades.as_flattened().iter().all(fits);
        if !all || shades.is_empty() || shades.len() > MAX_STOPS {
            return Err(bad("color of a particle"));
        }
        self.shades = shades.to_vec();
        Ok(self)
    }

    /// How many start in each second while the emitter flows.
    pub fn rate(mut self, each_second: f32) -> Result<Emitter<S>, SimError> {
        self.rate = ordered(0.0, each_second, "rate of an emitter")?[1];
        Ok(self)
    }
}

/// The value at `part` from 0 to 1 of stops at equal distances.
pub(super) fn over<T: Copy>(stops: &[T], part: f32, mix: impl Fn(T, T, f32) -> T) -> Option<T> {
    let last = stops.len().checked_sub(1)?;
    let at = part.clamp(0.0, 1.0) * last as f32;
    let first = (at as usize).min(last);
    let (from, to) = (stops.get(first)?, stops.get(first + 1));
    Some(to.map_or(*from, |to| mix(*from, *to, at - first as f32)))
}
