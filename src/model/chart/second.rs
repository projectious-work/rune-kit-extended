//! Where the values of a chart are drawn on its value axis (`SPR-005`, `SPR-010` to `SPR-013`):
//! from right to left, or those of a second axis on the scale of the first.

use super::spec::{ChartSpec, Mark, Series};
use super::stack::Places;

/// About so many steps an axis has.
const STEPS: f64 = 5.0;
/// The steps that read well.
const NICE: [f64; 5] = [1.0, 2.0, 2.5, 5.0, 10.0];

/// `value * factor + shift`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scaled {
    factor: f64,
    shift: f64,
}

impl Scaled {
    const SAME: Scaled = Scaled {
        factor: 1.0,
        shift: 0.0,
    };

    fn drawn(self, value: f64) -> f64 {
        if self == Scaled::SAME {
            return value;
        }
        // Zero turned around stays the plain zero.
        value * self.factor + self.shift + 0.0
    }

    /// The value that is drawn at this place.
    fn value(self, drawn: f64) -> f64 {
        if self == Scaled::SAME {
            return drawn;
        }
        (drawn - self.shift) / self.factor + 0.0
    }
}

/// The scales of the first and of the second value axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placing([Scaled; 2]);

impl Default for Placing {
    fn default() -> Placing {
        Placing([Scaled::SAME; 2])
    }
}

/// The least number with one of the nice first digits that is not below `least`.
fn nice(least: f64) -> f64 {
    let unit = 10f64.powf(least.log10().floor());
    let step = NICE
        .iter()
        .map(|n| n * unit)
        .find(|s| *s >= least * (1.0 - 1e-9));
    step.filter(|s| s.is_finite() && *s > 0.0).unwrap_or(least)
}

/// The least and the greatest value of the series at one of the axes.
fn range(spec: &ChartSpec, places: &Places, second: bool) -> Option<(f64, f64)> {
    let of = |(number, series): (usize, &Series)| {
        let samples = places.get(number).map_or(&series.samples, |p| &p.tops);
        let ends = samples.iter().filter_map(|s| s.y).map(|y| (y, y));
        let ranges = series
            .ranges
            .iter()
            .flat_map(|r| r.iter().flatten().copied());
        ends.chain(ranges).collect::<Vec<_>>()
    };
    let all = spec.all_series().iter().enumerate();
    let all = all.filter(|(_, s)| s.second == second).flat_map(of);
    all.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

/// Whether a series shows its values as lengths from zero.
pub(super) fn from_zero(spec: &ChartSpec, series: &Series) -> bool {
    matches!(series.mark, Mark::Bars | Mark::Area) || spec.stacks(series.mark)
}

impl Placing {
    /// The values run from right to left.
    pub(crate) fn turned() -> Placing {
        Placing(
            [Scaled {
                factor: -1.0,
                shift: 0.0,
            }; 2],
        )
    }

    /// The second axis on the scale of the first: a step of one is a step of the other, both of
    /// numbers that read well, so that both have their labels at the same lines. Where a series
    /// has bars or areas, both zeros are at the same height.
    pub(crate) fn of(spec: &ChartSpec, places: &Places) -> Placing {
        let ranges = [false, true].map(|second| range(spec, places, second));
        let [Some(first), Some(second)] = ranges else {
            return Placing::default();
        };
        let scaled = if spec.all_series().iter().any(|s| from_zero(spec, s)) {
            at_zero(first, second)
        } else {
            beside(first, second)
        };
        let fits = scaled.factor.is_finite() && scaled.factor > 0.0 && scaled.shift.is_finite();
        Placing([Scaled::SAME, if fits { scaled } else { Scaled::SAME }])
    }

    pub(crate) fn drawn(self, second: bool, value: f64) -> f64 {
        self.0[usize::from(second)].drawn(value)
    }

    /// The value of one of the axes at a drawn place.
    pub(crate) fn value(self, second: bool, drawn: f64) -> f64 {
        self.0[usize::from(second)].value(drawn)
    }

    /// The distance between two values of the second axis that are `step` apart as drawn.
    pub(crate) fn second_step(self, step: f64) -> f64 {
        step / self.0[1].factor
    }
}

/// Both zeros at one height.
fn at_zero(first: (f64, f64), second: (f64, f64)) -> Scaled {
    let wide = |(low, high): (f64, f64)| high.max(0.0) - low.min(0.0);
    let or_one = |v: f64| if v > 0.0 { v } else { 1.0 };
    let step = nice(or_one(wide(first)) / STEPS);
    // How many steps the first axis has above and below zero.
    let above = (first.1.max(0.0) / step).ceil();
    let below = (-first.0.min(0.0) / step).ceil();
    let most = above.max(below).max(1.0);
    let steps = |count: f64| if count > 0.0 { count } else { most };
    let least = (second.1.max(0.0) / steps(above)).max(-second.0.min(0.0) / steps(below));
    Scaled {
        factor: step / nice(or_one(least)),
        shift: 0.0,
    }
}

/// Both ranges over the same height.
fn beside(first: (f64, f64), second: (f64, f64)) -> Scaled {
    let or_one = |v: f64| if v > 0.0 { v } else { 1.0 };
    let step = nice(or_one(first.1 - first.0) / STEPS);
    let start = (first.0 / step).floor();
    let steps = ((first.1 / step).ceil() - start).max(1.0);
    let mut other = nice(or_one(second.1 - second.0) / steps);
    // The range may begin between two steps and then needs a larger one.
    for _ in 0..NICE.len() {
        if (second.0 / other).floor() + steps >= second.1 / other - 1e-9 {
            break;
        }
        other = nice(other * 1.01);
    }
    let factor = step / other;
    Scaled {
        factor,
        shift: start * step - (second.0 / other).floor() * other * factor,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spr011_both_axes_have_steps_that_read_well() {
        // Up to 420 in steps of 100, and up to 0.13 in steps of 0.05.
        let scaled = at_zero((0.0, 420.0), (0.0, 0.13));
        let placing = Placing([Scaled::SAME, scaled]);
        assert!((placing.second_step(100.0) - 0.05).abs() < 1e-12);
        assert_eq!(placing.value(true, 0.0), 0.0);
        assert!(placing.drawn(true, 0.13) <= 500.0);
    }

    #[test]
    fn spr012_lines_have_their_ranges_over_the_same_height() {
        for second in [(1012.0, 1024.0), (-3.0, 12.5), (7.0, 7.0)] {
            let scaled = beside((18.0, 27.0), second);
            let ends = [second.0, second.1].map(|v| scaled.drawn(v));
            assert!(ends[0] >= 18.0 - 1e-6 && ends[1] <= 28.0 + 1e-6, "{ends:?}");
        }
    }

    #[test]
    fn spr005_turned_values_keep_a_plain_zero() {
        let turned = Placing::turned();
        assert_eq!(turned.drawn(false, 4.0), -4.0);
        assert!(turned.drawn(false, 0.0).is_sign_positive());
        assert!(turned.value(false, 0.0).is_sign_positive());
    }
}
