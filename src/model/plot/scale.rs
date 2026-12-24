//! Scales: from values to positions and back, and ticks.

use super::types::{Axis, Window};

/// An upper bound of ticks, so that an absurd window or target cannot exhaust the memory
/// (`RKA-026`). No screen has room for this many.
pub(super) const MOST_TICKS: u32 = 100_000;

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
    pub(super) fn axis(&self) -> Axis {
        self.axis
    }

    /// Whether the axis has a place for `value`.
    pub(super) fn shows(&self, value: f64) -> bool {
        self.axis.shows(value)
    }

    pub(super) fn is_log(&self) -> bool {
        self.axis == Axis::Log
    }

    /// The scale of an axis that shows `window`.
    pub fn new(axis: Axis, window: Window) -> Scale {
        Scale { axis, window }
    }

    /// Where a value is in the units in which the axis is even: its decimal logarithm on a
    /// logarithmic axis, itself elsewhere. Zero and below lie infinitely far down a logarithm.
    pub(super) fn transform(&self, value: f64) -> f64 {
        match self.axis {
            Axis::Log if value <= 0.0 => f64::NEG_INFINITY,
            Axis::Log => value.log10(),
            _ => value,
        }
    }

    /// The value at a place in the units of [`Scale::transform`].
    pub(super) fn inverse(&self, at: f64) -> f64 {
        match self.axis {
            Axis::Log => 10f64.powf(at),
            _ => at,
        }
    }

    /// The width of the window in the units of [`Scale::transform`].
    pub(super) fn span(&self) -> f64 {
        self.transform(self.window.end()) - self.transform(self.window.start())
    }

    /// How far along the window a value is: 0 at its start, 1 at its end.
    pub(super) fn fraction(&self, value: f64) -> f64 {
        (self.transform(value) - self.transform(self.window.start())) / self.span()
    }

    /// The window moved by a distance in the units of [`Scale::transform`].
    pub(super) fn moved(&self, by: f64) -> Option<Window> {
        let edge = |value| self.inverse(self.transform(value) + by);
        Window::new(edge(self.window.start()), edge(self.window.end())).ok()
    }

    /// The position of `value` along `length`, not clamped; 0 where `length` is not finite or
    /// not positive. On a logarithmic axis a value of zero or below is at negative infinity.
    pub fn position(&self, value: f64, length: f32) -> f32 {
        if !usable(length) {
            return 0.0;
        }
        (self.fraction(value) * f64::from(length)) as f32
    }

    /// The value at `position` along `length`; the window's start where `length` is not finite
    /// or not positive.
    pub fn value_at(&self, position: f32, length: f32) -> f64 {
        if !usable(length) {
            return self.window.start();
        }
        let along = f64::from(position) / f64::from(length) * self.span();
        self.inverse(self.transform(self.window.start()) + along)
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
    /// tick at the middle of every band from 0 on that intersects the window. A logarithmic axis
    /// has ticks at powers of ten, with 2 and 5 times each power where those fit; it has none if
    /// its window does not start above zero.
    pub fn ticks(&self, target: u32) -> Ticks {
        let target = target.clamp(1, MOST_TICKS);
        let raw = self.window.width() / f64::from(target);
        match self.axis {
            Axis::Linear => self.multiples(linear_step(raw)),
            Axis::Time => self.multiples(time_step(raw)),
            Axis::Band => self.bands(),
            Axis::Log => self.log_ticks(target),
        }
    }

    /// A tick at every power of ten, or every 2nd, 5th, 10th and so on where there are more than
    /// `target`; with 2 and 5 times each power where all of those fit. A window that holds fewer
    /// than two such values gets the ticks of a linear axis. The step is the smallest distance
    /// between two ticks.
    fn log_ticks(&self, target: u32) -> Ticks {
        let (start, end) = (self.window.start(), self.window.end());
        if start <= 0.0 {
            return Ticks {
                values: Vec::new(),
                step: 0.0,
            };
        }
        // A window of 64-bit numbers has at most some 630 powers of ten.
        let (low, high) = (start.log10().floor() as i32, end.log10().ceil() as i32);
        let inside = |v: &f64| self.window.contains(*v);
        let all: Vec<f64> = (low..=high)
            .flat_map(|e| [1.0, 2.0, 5.0].map(|c| c * 10f64.powi(e)))
            .filter(inside)
            .collect();
        let powers: Vec<i32> = (low..=high).filter(|&e| inside(&10f64.powi(e))).collect();
        let target = target as usize;
        let values: Vec<f64> = if all.len() < 2 {
            Vec::new()
        } else if all.len() <= target {
            all
        } else {
            let every = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000]
                .into_iter()
                .find(|k| powers.iter().filter(|&&e| e % k == 0).count() <= target)
                .unwrap_or(1000);
            powers
                .iter()
                .filter(|&&e| e % every == 0)
                .map(|&e| 10f64.powi(e))
                .collect()
        };
        if values.is_empty() || (values.len() < 2 && powers.len() < 2) {
            return self.multiples(linear_step(self.window.width() / target as f64));
        }
        let step = values
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .fold(f64::INFINITY, f64::min);
        Ticks {
            step: if step.is_finite() { step } else { values[0] },
            values,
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
