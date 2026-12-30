//! Curves through values with the least squares of the distances (`SPR-020` to `SPR-023`).

use super::trend::{LinearFit, Trend};
use crate::model::plot::{Sample, Samples};

/// The pieces of a curve over all its places.
const PIECES: usize = 120;
/// The orders of a polynomial.
const ORDERS: std::ops::RangeInclusive<u8> = 2..=6;

/// The curve through values with the least squares of the distances. That of a power and of an
/// exponential curve is the line through the logarithms, as spreadsheets compute it.
#[derive(Clone, Debug, PartialEq)]
pub struct CurveFit {
    curve: Curve,
    r2: f64,
}

#[derive(Clone, Debug, PartialEq)]
enum Curve {
    /// A line, with whether x and y are logarithms.
    Line(LinearFit, [bool; 2]),
    Polynomial(Polynomial),
}

/// A polynomial as a sum of others that do not depend on each other at the places of the values
/// (Forsythe): so a high order keeps its digits.
#[derive(Clone, Debug, PartialEq)]
struct Polynomial {
    /// The middle of the places and half their width.
    middle: f64,
    half: f64,
    /// For each part its share and the two numbers that make the next one.
    parts: Vec<[f64; 3]>,
}

impl Polynomial {
    fn at(&self, x: f64) -> f64 {
        let u = (x - self.middle) / self.half;
        let (mut before, mut part) = (0.0, 1.0);
        let mut sum = 0.0;
        for &[share, shift, back] in &self.parts {
            sum += share * part;
            (before, part) = (part, (u - shift) * part - back * before);
        }
        sum
    }

    fn of(values: &[(f64, f64)], order: u8) -> Option<Polynomial> {
        let (low, high) = (values.first()?.0, values.last()?.0);
        let half = high / 2.0 - low / 2.0;
        let middle = low / 2.0 + high / 2.0;
        let mut places = 1;
        places += values.windows(2).filter(|p| p[0].0 < p[1].0).count();
        if places <= usize::from(order) || half <= 0.0 {
            return None;
        }
        let us: Vec<f64> = values.iter().map(|v| (v.0 - middle) / half).collect();
        let (mut before, mut part) = (vec![0.0; us.len()], vec![1.0; us.len()]);
        let (mut parts, mut size_before) = (Vec::new(), 1.0);
        for n in 0..=order {
            let size: f64 = part.iter().map(|p| p * p).sum();
            let share = part.iter().zip(values).map(|(p, v)| p * v.1).sum::<f64>() / size;
            let shift = part.iter().zip(&us).map(|(p, u)| u * p * p).sum::<f64>() / size;
            let back = if n == 0 { 0.0 } else { size / size_before };
            parts.push([share, shift, back]);
            let next = (0..us.len()).map(|i| (us[i] - shift) * part[i] - back * before[i]);
            let next = next.collect();
            before = std::mem::replace(&mut part, next);
            size_before = size;
        }
        let fits = parts.iter().flatten().all(|v| v.is_finite());
        fits.then_some(Polynomial {
            middle,
            half,
            parts,
        })
    }
}

/// The part of the spread of the values that a curve explains.
fn explained(values: &[(f64, f64)], at: impl Fn(f64) -> f64) -> f64 {
    let mean = values
        .iter()
        .map(|v| v.1 / values.len() as f64)
        .sum::<f64>();
    let all: f64 = values.iter().map(|v| (v.1 - mean).powi(2)).sum();
    let left: f64 = values.iter().map(|v| (v.1 - at(v.0)).powi(2)).sum();
    if all == 0.0 {
        1.0
    } else {
        (1.0 - left / all).clamp(0.0, 1.0)
    }
}

impl CurveFit {
    /// The curve of this kind through the present values, whose places need no order. `None` where
    /// there is none: too few different places, a logarithm of zero or less, an order outside 2 to
    /// 6, and for a mean, which is no curve.
    pub fn of(samples: &[Sample], trend: Trend) -> Option<CurveFit> {
        let mut values: Vec<(f64, f64)> = samples
            .iter()
            .filter_map(|s| Some((s.x, s.y?)))
            .filter(|(x, y)| x.is_finite() && y.is_finite())
            .collect();
        values.sort_by(|a, b| a.0.total_cmp(&b.0));
        let logs = match trend {
            Trend::Linear => [false, false],
            Trend::Logarithmic => [true, false],
            Trend::Power => [true, true],
            Trend::Exponential => [false, true],
            Trend::Polynomial(order) if ORDERS.contains(&order) => {
                let polynomial = Polynomial::of(&values, order)?;
                let r2 = explained(&values, |x| polynomial.at(x));
                let curve = Curve::Polynomial(polynomial);
                return Some(CurveFit { curve, r2 });
            }
            _ => return None,
        };
        let log = |v: f64, on: bool| match on {
            true => (v > 0.0).then(|| v.ln()),
            false => Some(v),
        };
        let line = values.iter().map(|&(x, y)| {
            let (x, y) = (log(x, logs[0])?, log(y, logs[1])?);
            Some(Sample { x, y: Some(y) })
        });
        let line = LinearFit::of(&line.collect::<Option<Vec<_>>>()?)?;
        let r2 = line.r2;
        let curve = Curve::Line(line, logs);
        Some(CurveFit { curve, r2 })
    }

    /// The value of the curve at `x`; not finite where it has none.
    pub fn at(&self, x: f64) -> f64 {
        match &self.curve {
            Curve::Line(line, [x_log, y_log]) => {
                let y = line.at(if *x_log { x.ln() } else { x });
                if *y_log { y.exp() } else { y }
            }
            Curve::Polynomial(polynomial) => polynomial.at(x),
        }
    }

    /// The part of the spread of the values that the curve explains, from 0 to 1. For a power and
    /// an exponential curve it is that of the logarithms.
    pub fn r2(&self) -> f64 {
        self.r2
    }
}

/// The curve from the first to the last place, with each of the places on it.
pub(super) fn curve_between(sorted: &[Sample], at: impl Fn(f64) -> Sample) -> Samples {
    let (Some(first), Some(last)) = (sorted.first(), sorted.last()) else {
        return Samples::from(Vec::new());
    };
    let step = (last.x - first.x) / PIECES as f64;
    let between = (1..PIECES).map(|i| first.x + step * i as f64);
    let mut places: Vec<f64> = sorted.iter().map(|s| s.x).chain(between).collect();
    places.sort_by(f64::total_cmp);
    places.dedup();
    places.into_iter().map(at).collect::<Vec<_>>().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples(xs: impl Iterator<Item = f64>, f: impl Fn(f64) -> f64) -> Vec<Sample> {
        xs.map(|x| Sample { x, y: Some(f(x)) }).collect()
    }

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() <= 1e-6 * b.abs().max(1.0), "{a} is not {b}");
    }

    #[test]
    fn spr020_each_curve_finds_itself() {
        type Rule = fn(f64) -> f64;
        let all: [(Trend, Rule); 5] = [
            (Trend::Linear, |x| 2.0 - 0.5 * x),
            (Trend::Logarithmic, |x| 3.0 * x.ln() + 1.0),
            (Trend::Power, |x| 0.5 * x.powf(1.7)),
            (Trend::Exponential, |x| 4.0 * (-0.3 * x).exp()),
            (Trend::Polynomial(3), |x| x.powi(3) - 4.0 * x * x + 2.0),
        ];
        for (trend, rule) in all {
            let of = samples((1..=20).map(f64::from), rule);
            let fit = CurveFit::of(&of, trend).unwrap_or_else(|| panic!("{trend:?}"));
            for x in [1.0, 7.5, 20.0, 24.0] {
                near(fit.at(x), rule(x));
            }
            near(fit.r2(), 1.0);
        }
    }

    #[test]
    fn spr021_a_high_order_keeps_its_digits_at_instants() {
        let start = 1.77e12;
        let rule = |x: f64| {
            let u = (x - start) / 1e9;
            u.powi(6) - 3.0 * u.powi(4) + u
        };
        let of = samples((0..40).map(|i| start + f64::from(i) * 5e7), rule);
        let fit = CurveFit::of(&of, Trend::Polynomial(6)).unwrap_or_else(|| panic!());
        for s in &of {
            assert!((fit.at(s.x) - rule(s.x)).abs() < 1e-5);
        }
    }

    #[test]
    fn spr022_what_has_no_curve_is_refused() {
        let of = |values: &[(f64, f64)]| {
            let sample = |&(x, y): &(f64, f64)| Sample { x, y: Some(y) };
            values.iter().map(sample).collect::<Vec<_>>()
        };
        let zero = of(&[(0.0, 1.0), (1.0, 2.0), (2.0, 0.0)]);
        for trend in [Trend::Logarithmic, Trend::Power, Trend::Exponential] {
            assert_eq!(CurveFit::of(&zero, trend), None, "{trend:?}");
        }
        for order in [0, 1, 3, 7] {
            assert_eq!(CurveFit::of(&zero, Trend::Polynomial(order)), None);
        }
        assert!(CurveFit::of(&zero, Trend::Polynomial(2)).is_some());
        assert_eq!(CurveFit::of(&zero, Trend::Average(2)), None);
        assert_eq!(CurveFit::of(&[], Trend::Linear), None);
    }
}
