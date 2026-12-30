//! Lines that the library computes from the values of a series (`NOT-001` to `NOT-005`).

use super::fit::{CurveFit, curve_between};
use super::spec::{BandSample, Mark, Series};
use crate::model::base::{Id, ModelError};
use crate::model::plot::{Sample, Samples};

/// What a trend line shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Trend {
    /// The straight line with the least squares of the distances to the values.
    Linear,
    /// The mean of each value and those before it, of this many samples together. It begins
    /// where there are that many, and has a gap where one of them is missing.
    Average(usize),
    /// `a * ln x + b`, for places above zero: fast changes that slow down.
    Logarithmic,
    /// A polynomial of this order, from 2 to 6: values that rise and fall.
    Polynomial(u8),
    /// `b * x ^ a`, for places and values above zero.
    Power,
    /// `b * e ^ (a * x)`, for values above zero: changes in proportion to the value.
    Exponential,
}

/// The straight line through values with the least squares of the distances.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearFit {
    /// By how much the line rises for one unit of x.
    pub slope: f64,
    /// The part of the spread of the values that the line explains, from 0 to 1; 1 for values
    /// that are all the same.
    pub r2: f64,
    /// The point in the middle of the values, through which the line goes.
    middle: (f64, f64),
}

impl LinearFit {
    /// The line through the present values; none with less than two different places, or with
    /// values too far apart to compute with.
    pub fn of(samples: &[Sample]) -> Option<LinearFit> {
        let present = || samples.iter().filter_map(|s| s.y.map(|y| (s.x, y)));
        let count = present().count() as f64;
        if count < 2.0 {
            return None;
        }
        // Around the middle, so that instants in milliseconds keep their digits.
        let (mx, my) = present().fold((0.0, 0.0), |(x, y), s| (x + s.0 / count, y + s.1 / count));
        let (sxx, sxy, syy) = present().fold((0.0, 0.0, 0.0), |(xx, xy, yy), (x, y)| {
            let (dx, dy) = (x - mx, y - my);
            (xx + dx * dx, xy + dx * dy, yy + dy * dy)
        });
        let slope = sxy / sxx;
        let r2 = if syy == 0.0 {
            1.0
        } else {
            (sxy / sxx.sqrt() / syy.sqrt()).powi(2).min(1.0)
        };
        let fit = LinearFit {
            slope,
            r2,
            middle: (mx, my),
        };
        (sxx > 0.0 && slope.is_finite() && r2.is_finite()).then_some(fit)
    }

    /// The value of the line at `x`.
    pub fn at(&self, x: f64) -> f64 {
        self.middle.1 + self.slope * (x - self.middle.0)
    }
}

/// The mean and the standard deviation of each `count` samples together, at the last of them.
fn windows(samples: &[Sample], count: usize) -> Vec<Option<(f64, f64)>> {
    let of = |end: usize| {
        let window = samples.get((end + 1).checked_sub(count)?..=end)?;
        let part = |s: &Sample| s.y.map(|v| v / count as f64);
        let mean = window.iter().map(part).sum::<Option<f64>>()?;
        let away = |s: &Sample| s.y.map(|v| (v - mean).powi(2) / count as f64);
        let deviation = window.iter().map(away).sum::<Option<f64>>()?.sqrt();
        (mean.is_finite() && deviation.is_finite()).then_some((mean, deviation))
    };
    (0..samples.len()).map(of).collect()
}

/// The most samples that a mean takes together.
const MOST: usize = 1000;

fn check(of: &Series, count: usize) -> Result<(), ModelError> {
    let fits = !matches!(of.mark, Mark::Band) && (1..=MOST).contains(&count);
    fits.then_some(()).ok_or(ModelError::InvalidDomain)
}

impl Series {
    /// A line that shows the trend of another series in its color, with a value at each of its
    /// places (`NOT-001`). It is a snapshot: new values of the other series need a new trend.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a straight line through less than two different places,
    /// a mean of no sample or more than 1000, a polynomial of another order than 2 to 6 or without
    /// more different places than its order, a logarithm of zero or less, and the trend of a band.
    pub fn trend(
        id: Id,
        title: impl Into<String>,
        of: &Series,
        trend: Trend,
    ) -> Result<Series, ModelError> {
        // Points need no order, a line does.
        let mut sorted: Vec<Sample> = of.samples.to_vec();
        sorted.sort_by(|a, b| a.x.total_cmp(&b.x));
        let mut course = None;
        let samples: Samples = match trend {
            Trend::Linear => {
                check(of, 1)?;
                let fit = LinearFit::of(&sorted).ok_or(ModelError::InvalidDomain)?;
                let at = |s: &Sample| Sample {
                    x: s.x,
                    y: Some(fit.at(s.x)).filter(|y| y.is_finite()),
                };
                sorted.iter().map(at).collect()
            }
            Trend::Logarithmic | Trend::Polynomial(_) | Trend::Power | Trend::Exponential => {
                check(of, 1)?;
                let curve = CurveFit::of(&sorted, trend).ok_or(ModelError::InvalidDomain)?;
                let at = |x: f64| Sample {
                    x,
                    y: Some(curve.at(x)).filter(|y| y.is_finite()),
                };
                course = Some(curve_between(&sorted, at));
                sorted.iter().map(|s| at(s.x)).collect()
            }
            Trend::Average(count) => {
                check(of, count)?;
                let means = windows(&sorted, count);
                let at = |(s, mean): (&Sample, Option<(f64, f64)>)| Sample {
                    x: s.x,
                    y: mean.map(|(mean, _)| mean),
                };
                sorted.iter().zip(means).map(at).collect()
            }
        };
        let mut series = Series::new(id, title, Mark::Line, samples).colored_like(of.id.clone());
        series.computed = true;
        series.course = course;
        series.second = of.second;
        Ok(series)
    }

    /// The band around the mean of each `count` samples, `times` their standard deviation wide
    /// on each side, as in Bollinger bands (`BND-005`).
    ///
    /// # Errors
    ///
    /// As [`Series::trend`] for a mean; also for `times` that is not a positive number.
    pub fn deviation(
        id: Id,
        title: impl Into<String>,
        of: &Series,
        count: usize,
        times: f64,
    ) -> Result<Series, ModelError> {
        check(of, count)?;
        if !(times.is_finite() && times > 0.0) {
            return Err(ModelError::InvalidDomain);
        }
        let mut sorted: Vec<Sample> = of.samples.to_vec();
        sorted.sort_by(|a, b| a.x.total_cmp(&b.x));
        let band = |(s, window): (&Sample, Option<(f64, f64)>)| BandSample {
            x: s.x,
            range: window
                .map(|(mean, wide)| (mean - times * wide, mean + times * wide))
                .filter(|(low, high)| low.is_finite() && high.is_finite()),
        };
        let bands: Vec<BandSample> = sorted
            .iter()
            .zip(windows(&sorted, count))
            .map(band)
            .collect();
        let mut series = Series::band(id, title, &bands).colored_like(of.id.clone());
        series.computed = true;
        Ok(series)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples(values: &[(f64, Option<f64>)]) -> Vec<Sample> {
        values.iter().map(|&(x, y)| Sample { x, y }).collect()
    }

    fn of(values: &[(f64, Option<f64>)]) -> Series {
        Series::new(Id::new("a"), "A", Mark::Points, samples(values))
    }

    #[test]
    fn a_straight_line_fits_itself_also_at_instants() {
        let start = 1.77e12;
        let line: Vec<_> = (0..10)
            .map(|i| f64::from(i) * 86.4e6)
            .map(|d| (start + d, Some(3.0 + d / 86.4e6)))
            .collect();
        let fit = LinearFit::of(&samples(&line)).unwrap();
        assert!((fit.at(start) - 3.0).abs() < 1e-6);
        assert!((fit.at(start + 9.0 * 86.4e6) - 12.0).abs() < 1e-6);
        assert!((fit.r2 - 1.0).abs() < 1e-9);
    }

    #[test]
    fn a_fit_needs_two_places_and_skips_missing_values() {
        assert_eq!(LinearFit::of(&samples(&[(1.0, Some(2.0))])), None);
        assert_eq!(
            LinearFit::of(&samples(&[(1.0, Some(2.0)), (1.0, Some(4.0))])),
            None
        );
        assert_eq!(
            LinearFit::of(&samples(&[(1.0, None), (2.0, Some(4.0))])),
            None
        );
        let far = [(-1e200, Some(-1e200)), (1e200, Some(1e200))];
        assert_eq!(LinearFit::of(&samples(&far)), None);
    }

    #[test]
    fn a_mean_begins_with_enough_samples_and_breaks_at_a_missing_one() {
        let all = of(&[
            (0.0, Some(2.0)),
            (1.0, Some(4.0)),
            (2.0, None),
            (3.0, Some(6.0)),
            (4.0, Some(10.0)),
        ]);
        let mean = Series::trend(Id::new("t"), "T", &all, Trend::Average(2)).unwrap();
        let y: Vec<_> = mean.samples.iter().map(|s| s.y).collect();
        assert_eq!(y, [None, Some(3.0), None, None, Some(8.0)]);
        assert!(mean.computed);
        for count in [0, 1001] {
            assert!(Series::trend(Id::new("t"), "T", &all, Trend::Average(count)).is_err());
        }
    }

    #[test]
    fn the_places_of_points_are_sorted_for_the_line() {
        let all = of(&[(5.0, Some(5.0)), (1.0, Some(1.0)), (3.0, Some(3.0))]);
        let line = Series::trend(Id::new("t"), "T", &all, Trend::Linear).unwrap();
        let x: Vec<_> = line.samples.iter().map(|s| s.x).collect();
        assert_eq!(x, [1.0, 3.0, 5.0]);
    }

    #[test]
    fn a_deviation_band_is_as_wide_as_the_values_spread() {
        let all = of(&[(0.0, Some(2.0)), (1.0, Some(4.0))]);
        let band = Series::deviation(Id::new("b"), "B", &all, 2, 2.0).unwrap();
        assert_eq!(band.range(0), None);
        assert_eq!(band.range(1), Some((1.0, 5.0)));
        assert!(Series::deviation(Id::new("b"), "B", &all, 2, f64::NAN).is_err());
    }
}
