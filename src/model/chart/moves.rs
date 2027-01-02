//! How a drag changes a value (`DRV-010` to `DRV-014`): in steps that read well and that a pointer can
//! hit, with no more digits than such a step has.

/// The most decimals of the data that a step keeps.
const DECIMALS: u32 = 6;
/// How many points of a plot one press of a key goes, at least about.
const KEY_POINTS: f64 = 4.0;
/// The nearest that the share of a part comes to the whole by a drag, as a part of one: the others
/// would have to vanish beside it.
const MOST_SHARE: f64 = 0.95;

/// The decimals that it takes to write each of the values, at most six.
pub(crate) fn decimals(values: impl IntoIterator<Item = f64>) -> u32 {
    let mut most = 0;
    for value in values {
        while most < DECIMALS {
            let scaled = value * 10f64.powi(most as i32);
            if (scaled - scaled.round()).abs() <= scaled.abs().max(1.0) * 1e-9 {
                break;
            }
            most += 1;
        }
        if most == DECIMALS {
            break;
        }
    }
    most
}

/// The step of a pointer where a point of the plot is worth `per_point`: 1, 2 or 5 and zeros, never
/// finer than the decimals of the data.
pub(crate) fn step(per_point: f64, decimals: u32) -> f64 {
    let least = per_point.abs();
    let finest = 10f64.powi(-(decimals as i32));
    if !least.is_finite() || least <= finest {
        return finest;
    }
    let unit = 10f64.powf(least.log10().floor());
    let steps = [1.0, 2.0, 5.0, 10.0].map(|n| n * unit);
    let found = steps.into_iter().find(|s| *s >= least * (1.0 - 1e-9));
    found.unwrap_or(10.0 * unit).max(finest)
}

/// The step of a key.
pub(crate) fn key_step(per_point: f64, decimals: u32) -> f64 {
    step(per_point * KEY_POINTS, decimals)
}

/// Lengths of time that read well, in milliseconds.
#[cfg(feature = "charts-special-base")]
const TIMES: [f64; 18] = [
    1.0, 10.0, 100.0, 1e3, 5e3, 15e3, 30e3, 6e4, 3e5, 9e5, 18e5, 36e5, 108e5, 216e5, 432e5, 864e5,
    6048e5, 24192e5,
];

/// The step of a pointer along a time axis, in milliseconds: a length that reads well and that is no
/// finer than what the data count in.
#[cfg(feature = "charts-special-base")]
pub(crate) fn time_step(per_point: f64, values: impl Iterator<Item = f64> + Clone) -> f64 {
    let whole = |unit: f64| values.clone().all(|v| v % unit == 0.0);
    let finest = [864e5, 36e5, 6e4, 1e3].into_iter().find(|&u| whole(u));
    let least = finest.unwrap_or(1.0).max(per_point.abs());
    TIMES.into_iter().find(|&t| t >= least).unwrap_or(864e5)
}

/// Without the digits behind a step, which a computer adds where it counts in halves.
fn written(value: f64, step: f64) -> f64 {
    let digits = (-step.log10() - 1e-9).ceil().clamp(0.0, 15.0);
    let scale = 10f64.powf(digits);
    let clean = (value * scale).round() / scale;
    if clean.is_finite() {
        clean + 0.0
    } else {
        value
    }
}

/// The multiple of a step that is nearest to a value.
pub(crate) fn snapped(value: f64, step: f64) -> f64 {
    written((value / step).round() * step, step)
}

/// The next multiple of a step above or below a value.
pub(crate) fn nudged(value: f64, step: f64, up: bool) -> f64 {
    let at = value / step;
    let near = at.round();
    // A value that stands on a step, as far as a computer counts.
    let on = (at - near).abs() < 1e-6;
    let next = match (on, up) {
        (true, true) => near + 1.0,
        (true, false) => near - 1.0,
        (false, true) => at.ceil(),
        (false, false) => at.floor(),
    };
    written(next * step, step)
}

/// The value whose share ends at `top`, both as parts of one, where `below` is the sum of what lies
/// below it and `rest` that of all others.
pub(crate) fn of_share(top: f64, below: f64, rest: f64) -> f64 {
    let top = top.min(MOST_SHARE);
    ((top * rest - below) / (1.0 - top)).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drv010_a_step_reads_well_and_is_no_finer_than_the_data() {
        assert_eq!(step(1.7, 0), 2.0);
        assert_eq!(step(0.3, 0), 1.0);
        assert_eq!(step(0.3, 1), 0.5);
        assert_eq!(step(0.03, 1), 0.1);
        assert_eq!(step(2300.0, 0), 5000.0);
        assert_eq!(step(7.0, 2), 10.0);
        assert_eq!(step(0.0, 2), 0.01);
        assert_eq!(key_step(1.7, 0), 10.0);
    }

    #[test]
    fn drv010_the_data_say_how_many_decimals_there_are() {
        assert_eq!(decimals([420.0, 310.0]), 0);
        assert_eq!(decimals([1.5, 2.25, 3.0]), 2);
        assert_eq!(decimals([1.0 / 3.0]), 6);
        assert_eq!(decimals([0.1 + 0.2]), 1);
        assert_eq!(decimals([]), 0);
    }

    #[cfg(feature = "charts-special-base")]
    #[test]
    fn drv014_a_time_goes_in_minutes_where_the_data_have_no_seconds() {
        let clock = [6e4 * 65.0, 6e4 * 90.0];
        assert_eq!(time_step(1_000.0, clock.into_iter()), 6e4);
        assert_eq!(time_step(1e5, clock.into_iter()), 3e5);
        assert_eq!(time_step(10.0, [1_500.0].into_iter()), 10.0);
        assert_eq!(time_step(0.1, [864e5].into_iter()), 864e5);
    }

    #[test]
    fn drv011_a_snapped_value_has_no_digits_of_the_computer() {
        assert_eq!(snapped(0.304, 0.1).to_string(), "0.3");
        assert_eq!(snapped(-0.04, 0.1).to_string(), "0");
        assert_eq!(snapped(12_345.0, 500.0).to_string(), "12500");
        assert_eq!(snapped(1.07, 0.05).to_string(), "1.05");
    }

    #[test]
    fn drv012_a_key_goes_to_the_next_step_in_its_direction() {
        assert_eq!(nudged(420.0, 10.0, true), 430.0);
        assert_eq!(nudged(423.0, 10.0, true), 430.0);
        assert_eq!(nudged(423.0, 10.0, false), 420.0);
        assert_eq!(nudged(0.3, 0.1, true), 0.4);
        assert_eq!(nudged(0.0, 0.1, false), -0.1);
    }

    #[test]
    fn drv013_a_share_is_the_value_that_makes_it() {
        // 30 below, 20 own, 50 above: the part ends at half of the whole.
        assert!((of_share(0.5, 30.0, 80.0) - 20.0).abs() < 1e-9);
        // 60 of 140 more, where it ends at 90 of 140.
        assert!((of_share(90.0 / 140.0, 30.0, 80.0) - 60.0).abs() < 1e-9);
        assert_eq!(of_share(0.1, 30.0, 80.0), 0.0);
        assert!(of_share(1.0, 30.0, 80.0).is_finite());
    }
}
