//! Scales: from values to positions and back, and ticks.

use super::types::{Axis, Window};

/// An upper bound of ticks, so that an absurd window or target cannot exhaust the memory
/// (`RKA-026`). No screen has room for this many.
const MOST_TICKS: u32 = 100_000;

const DAY_MS: f64 = 86_400_000.0;

/// The tick steps of a time axis below ten days, in seconds.
const TIME_STEPS_S: [f64; 20] = [
    1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 300.0, 600.0, 900.0, 1800.0, 3600.0, 7200.0,
    10800.0, 21600.0, 43200.0, 86400.0, 172_800.0, 604_800.0,
];

/// Tick values in ascending order and the distance between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Ticks {
    /// The values at which ticks are.
    pub values: Vec<f64>,
    /// The distance between two ticks.
    pub step: f64,
}

/// Maps the values of a window to positions along a length in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    axis: Axis,
    window: Window,
}

fn usable(length: f32) -> bool {
    length.is_finite() && length > 0.0
}

impl Scale {
    /// The scale of an axis that shows `window`.
    pub fn new(axis: Axis, window: Window) -> Scale {
        Scale { axis, window }
    }

    /// The position of `value` along `length`, not clamped; 0 where `length` is not finite or
    /// not positive.
    pub fn position(&self, value: f64, length: f32) -> f32 {
        if !usable(length) {
            return 0.0;
        }
        ((value - self.window.start()) / self.window.width() * f64::from(length)) as f32
    }

    /// The value at `position` along `length`; the window's start where `length` is not finite
    /// or not positive.
    pub fn value_at(&self, position: f32, length: f32) -> f64 {
        if !usable(length) {
            return self.window.start();
        }
        self.window.start() + f64::from(position) / f64::from(length) * self.window.width()
    }

    /// Where the bar of band `index` starts and ends; `None` if the band does not intersect the
    /// window or the axis is not [`Axis::Band`].
    pub fn band_range(&self, index: u32, length: f32) -> Option<(f32, f32)> {
        let i = f64::from(index);
        let visible = i < self.window.end() && i + 1.0 > self.window.start();
        (self.axis == Axis::Band && visible).then(|| {
            (
                self.position(i + 0.1, length),
                self.position(i + 0.9, length),
            )
        })
    }

    /// Ticks about `target` apart at most; a `target` of 0 is read as 1. A band axis has one
    /// tick at the middle of every band from 0 on that intersects the window.
    pub fn ticks(&self, target: u32) -> Ticks {
        let target = target.clamp(1, MOST_TICKS);
        let raw = self.window.width() / f64::from(target);
        match self.axis {
            Axis::Linear => self.multiples(linear_step(raw)),
            Axis::Time => self.multiples(time_step(raw)),
            Axis::Band => self.bands(),
        }
    }

    /// Every `k * step` inside the window, each computed as a product so that errors do not add
    /// up.
    fn multiples(&self, step: f64) -> Ticks {
        let mut values = Vec::new();
        if step.is_finite() && step > 0.0 {
            // One below the first, in case the division rounded up.
            let first = (self.window.start() / step).ceil() - 1.0;
            for i in 0..=MOST_TICKS + 2 {
                // Adding zero turns a negative zero into zero.
                let value = (first + f64::from(i)) * step + 0.0;
                if value > self.window.end() || !value.is_finite() {
                    break;
                }
                let new = values.last().is_none_or(|&last| value > last);
                if value >= self.window.start() && new && values.len() <= MOST_TICKS as usize {
                    values.push(value);
                }
            }
        }
        Ticks { values, step }
    }

    fn bands(&self) -> Ticks {
        let first = self.window.start().floor().max(0.0);
        let values = (0..MOST_TICKS)
            .map(|i| first + f64::from(i))
            .take_while(|&i| i < self.window.end())
            .filter(|&i| i + 1.0 > self.window.start())
            .map(|i| i + 0.5)
            .collect();
        Ticks { values, step: 1.0 }
    }
}

/// The smallest of 1, 2, 5 and 10 times the power of ten below `raw` that is at least `raw`.
fn linear_step(raw: f64) -> f64 {
    let p = 10f64.powf(raw.log10().floor());
    [1.0, 2.0, 5.0]
        .into_iter()
        .map(|c| c * p)
        .find(|&step| step >= raw)
        .unwrap_or(10.0 * p)
}

/// The step of a time axis in milliseconds: from the list, or else 1, 2 or 5 times a power of
/// ten days.
fn time_step(raw: f64) -> f64 {
    if let Some(step) = TIME_STEPS_S.iter().map(|s| s * 1000.0).find(|&s| s >= raw) {
        return step;
    }
    let mut p = 10.0;
    loop {
        for c in [1.0, 2.0, 5.0] {
            let step = c * p * DAY_MS;
            // An infinite step ends the search for a width beyond all of them.
            if step >= raw || !step.is_finite() {
                return step;
            }
        }
        p *= 10.0;
    }
}
