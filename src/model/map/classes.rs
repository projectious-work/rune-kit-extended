//! Classes of values: every region of a class has one color, so that a color can be read back.

use super::MapError;

/// The most classes of a scale. More colors than that cannot be told apart.
pub(super) const MOST_CLASSES: usize = 9;

/// How the values of regions become classes, each with a color of its own.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum MapScale {
    /// At most this many classes of the same width, with round limits.
    Even(usize),
    /// At most this many classes with about as many regions each, for values that differ widely.
    Quantiles(usize),
    /// The limits that the host names, in increasing order. A value on a limit is in the class above.
    Breaks(Vec<f64>),
    /// Classes of the same width below and above a middle, such as zero, in two colors.
    Diverging {
        /// The value between the two colors.
        middle: f64,
        /// The most classes on each side.
        steps: usize,
    },
}

impl Default for MapScale {
    fn default() -> MapScale {
        MapScale::Even(5)
    }
}

impl MapScale {
    pub(super) fn check(&self) -> Result<(), MapError> {
        let valid = match self {
            MapScale::Even(n) | MapScale::Quantiles(n) => (1..=MOST_CLASSES).contains(n),
            MapScale::Breaks(breaks) => {
                breaks.len() < MOST_CLASSES
                    && breaks.iter().all(|b| b.is_finite())
                    && breaks.windows(2).all(|pair| pair[0] < pair[1])
            }
            MapScale::Diverging { middle, steps } => {
                middle.is_finite() && (1..=MOST_CLASSES / 2).contains(steps)
            }
        };
        valid.then_some(()).ok_or(MapError::InvalidScale)
    }
}

/// The limits between the classes of the values of one map.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Classes {
    pub(crate) breaks: Vec<f64>,
    pub(crate) diverging: bool,
}

/// The next round number: 1, 2, 2.5, 5 or 10 times a power of ten.
fn round_up(value: f64) -> f64 {
    let power = 10f64.powf(value.log10().floor());
    let steps = [1.0, 2.0, 2.5, 5.0, 10.0];
    let found = steps.iter().find(|&&s| s * power >= value * (1.0 - 1e-9));
    found.map_or(10.0 * power, |s| s * power)
}

/// Round limits strictly between two values, for at most `most` classes.
fn even(low: f64, high: f64, most: usize) -> Vec<f64> {
    let mut step = round_up((high / most as f64 - low / most as f64).abs());
    // Each round makes the step wider, so it ends; the bound is for numbers without room between.
    for _ in 0..8 {
        if !step.is_normal() {
            break;
        }
        let first = (low / step).floor() + 1.0;
        let breaks: Vec<f64> = (0..=most + 1)
            .map(|i| (first + i as f64) * step)
            .take_while(|&b| b < high)
            .collect();
        if breaks.len() < most {
            let mut breaks = breaks;
            breaks.retain(|&b| b > low);
            breaks.dedup();
            return breaks;
        }
        step = round_up(step * 1.01);
    }
    Vec::new()
}

impl Classes {
    /// The classes of finite values under a scale that is valid.
    pub(crate) fn of(scale: &MapScale, values: impl Iterator<Item = f64>) -> Classes {
        let mut sorted: Vec<f64> = values.collect();
        sorted.sort_by(f64::total_cmp);
        let ends = sorted.first().copied().zip(sorted.last().copied());
        let (breaks, diverging) = match (scale, ends) {
            (MapScale::Breaks(breaks), _) => (breaks.clone(), false),
            (MapScale::Diverging { middle, steps }, ends) => {
                let (low, high) = ends.unwrap_or((*middle, *middle));
                let far = (high - middle).abs().max((middle - low).abs());
                // From the middle out, the same on both sides.
                let above = even(0.0, far, *steps);
                let below = above.iter().rev().map(|b| middle - b);
                let breaks = below
                    .chain([*middle])
                    .chain(above.iter().map(|b| middle + b));
                (breaks.collect(), true)
            }
            (_, None) => (Vec::new(), false),
            (MapScale::Even(n), Some((low, high))) => (even(low, high, *n), false),
            (MapScale::Quantiles(n), Some((low, _))) => {
                let mut breaks: Vec<f64> = (1..*n).map(|i| sorted[i * sorted.len() / n]).collect();
                breaks.dedup();
                breaks.retain(|&b| b > low);
                (breaks, false)
            }
        };
        Classes { breaks, diverging }
    }

    pub(crate) fn count(&self) -> usize {
        self.breaks.len() + 1
    }

    pub(crate) fn class(&self, value: f64) -> usize {
        self.breaks.partition_point(|&b| b <= value)
    }

    /// The limits of a class; the first and the last one are open.
    pub(crate) fn limits(&self, class: usize) -> (Option<f64>, Option<f64>) {
        let below = class.checked_sub(1).and_then(|i| self.breaks.get(i));
        (below.copied(), self.breaks.get(class).copied())
    }

    /// Where the color of a class stands between the ends of its scale, from 0 to 1.
    pub(crate) fn share(&self, class: usize) -> f64 {
        match self.count() - 1 {
            // One class says no more than that there is a value: a color in the middle.
            0 => 0.5,
            last => class as f64 / last as f64,
        }
    }
}

/// `a` to `b` by a share.
pub(crate) fn between(a: f32, b: f32, share: f32) -> f32 {
    a + (b - a) * share
}
