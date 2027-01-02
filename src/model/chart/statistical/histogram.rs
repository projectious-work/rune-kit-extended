//! Bins and counts of a histogram (`STA-010`).

use std::sync::Arc;

use super::{BINS, Reading, bin_of, check_edges, limit};
use crate::model::base::ModelError;
use crate::model::plot::Window;

/// How the bins of a histogram or of a binned axis are made.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Binning {
    /// This many bins of equal width, from the smallest to the largest finite value. Where all
    /// values are one, or too close to be divided, the range reaches 0.5 to each side of their
    /// middle, and further beside a very large value.
    Count(usize),
    /// Bins of this width with edges at `origin + k * width`, around all finite values.
    Width {
        /// The width of each bin.
        width: f64,
        /// A value on which an edge lies.
        origin: f64,
    },
    /// The edges themselves, strictly increasing.
    Edges(Arc<[f64]>),
}

impl Binning {
    /// The edges for finite values from `range`; none for no values, unless given.
    pub(super) fn edges(&self, range: Option<(f64, f64)>) -> Result<Vec<f64>, ModelError> {
        let edges = match self {
            Binning::Edges(edges) => {
                check_edges(edges)?;
                return Ok(edges.to_vec());
            }
            Binning::Count(count) => {
                if *count == 0 {
                    return Err(ModelError::InvalidDomain);
                }
                limit(*count, BINS, "statistical.bins")?;
                let Some((low, high)) = range else {
                    return Ok(Vec::new());
                };
                let mut edges = equal_bins((low, high), *count);
                // Values that are one, or too close to be told apart by so many bins.
                let close = Window::new(low, high).is_err() || check_edges(&edges).is_err();
                if close && (high - low).is_finite() {
                    edges = equal_bins(widened((low, high), *count), *count);
                }
                edges
            }
            Binning::Width { width, origin } => {
                if !(width.is_finite() && *width > 0.0 && origin.is_finite()) {
                    return Err(ModelError::InvalidDomain);
                }
                let Some(range) = range else {
                    return Ok(Vec::new());
                };
                wide_edges(*width, *origin, range)?
            }
        };
        check_edges(&edges)?;
        Ok(edges)
    }
}

/// `count` bins of equal width from `low` to `high`.
fn equal_bins((low, high): (f64, f64), count: usize) -> Vec<f64> {
    let width = (high - low) / count as f64;
    let mut edges: Vec<f64> = (0..count).map(|i| low + i as f64 * width).collect();
    // The largest value itself, so that rounding cannot leave it outside.
    edges.push(high);
    edges
}

/// A range around the middle of `low` and `high` that `count` bins can divide: 0.5 to each
/// side, and more where that is too little beside the value for so many edges.
fn widened((low, high): (f64, f64), count: usize) -> (f64, f64) {
    let middle = low / 2.0 + high / 2.0;
    let part = (count as f64 * 4.0 * f64::EPSILON).max(1e-12);
    let half = (middle.abs() * part).max(0.5);
    let within = |v: f64| v.clamp(-f64::MAX, f64::MAX);
    (within(middle - half), within(middle + half))
}

/// The edges at `origin + k * width` that hold `low` to `high`.
fn wide_edges(width: f64, origin: f64, (low, high): (f64, f64)) -> Result<Vec<f64>, ModelError> {
    // Each edge is a product, so that errors do not add up.
    let edge = |k: f64| origin + k * width;
    let mut first = ((low - origin) / width).floor();
    if edge(first) > low {
        first -= 1.0;
    }
    let mut last = ((high - origin) / width).ceil().max(first + 1.0);
    if edge(last) < high {
        last += 1.0;
    }
    let count = last - first;
    if !count.is_finite() || count > BINS as f64 {
        return Err(ModelError::LimitExceeded {
            limit: "statistical.bins",
        });
    }
    Ok((0..=count as usize)
        .map(|i| edge(first + i as f64))
        .collect())
}

/// The bins of a histogram and what was left out of them.
#[derive(Clone, Debug, PartialEq)]
pub struct HistogramFigures {
    /// The edges of the bins, one more than there are bins; empty without bins.
    pub edges: Vec<f64>,
    /// The number of values in each bin.
    pub counts: Vec<usize>,
    /// Values that are missing.
    pub missing: usize,
    /// Values that are not finite.
    pub not_finite: usize,
    /// Values below the first edge.
    pub below: usize,
    /// Values above the last edge.
    pub above: usize,
}

/// The smallest and largest of the finite values.
pub(super) fn range_of(values: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    values.fold(None, |range, v| {
        let (low, high) = range.unwrap_or((v, v));
        Some((low.min(v), high.max(v)))
    })
}

pub(super) fn figures(
    values: &[Option<f64>],
    binning: &Binning,
) -> Result<HistogramFigures, ModelError> {
    let finite = values.iter().filter_map(|&v| Reading::of(v).value());
    let edges = binning.edges(range_of(finite))?;
    let mut figures = HistogramFigures {
        counts: vec![0; edges.len().saturating_sub(1)],
        edges,
        missing: 0,
        not_finite: 0,
        below: 0,
        above: 0,
    };
    for &value in values {
        match Reading::of(value) {
            Reading::Missing => figures.missing += 1,
            Reading::NotFinite => figures.not_finite += 1,
            Reading::Value(v) => match bin_of(&figures.edges, v) {
                Some(bin) => figures.counts[bin] += 1,
                None if figures.edges.first().is_some_and(|&e| v < e) => figures.below += 1,
                None => figures.above += 1,
            },
        }
    }
    Ok(figures)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn sta010_counted_bins_of_nearly_equal_values_of_any_size() {
        let cases = [
            vec![0.3, 0.300_000_000_000_000_04],
            vec![1e17],
            vec![-1e300, -1e300],
            vec![f64::MAX],
            vec![0.0, 5e-324],
            vec![1e12, 1e12 + 0.000_2],
        ];
        for values in cases {
            for count in [1, 10, 1000] {
                let given: Vec<Option<f64>> = values.iter().copied().map(Some).collect();
                let made = figures(&given, &Binning::Count(count));
                let made = made.unwrap_or_else(|e| panic!("{values:?} {count}: {e:?}"));
                assert_eq!(
                    made.counts.iter().sum::<usize>(),
                    values.len(),
                    "{values:?}"
                );
            }
        }
    }
}
