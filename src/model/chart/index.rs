//! Courses from a common start: what has become of each value since a place that the user chooses
//! (`NOT-020` to `NOT-022`).

use super::spec::{AxisKind, ChartSpec, Mark, Reference, Series};
use crate::model::base::{Id, ModelError};
use crate::model::plot::{Along, Sample, Samples};

/// The value of a series that its others are compared with: the last present one at or before
/// `at`, or else the first one after.
fn start_value(series: &Series, at: f64) -> Option<f64> {
    let present = || series.samples.iter().filter(|s| s.y.is_some());
    let before = present().take_while(|s| s.x <= at).last();
    before.or_else(|| present().next()).and_then(|s| s.y)
}

/// The identity of the line at the start.
pub(crate) const START: &str = "index-start";

/// The chart whose values are the change since the start at `at` in percent, with a line there
/// that says `label`.
///
/// # Errors
///
/// [`ModelError::InvalidDomain`] for anything but lines on a linear axis, for a start that is not
/// finite and for one where a series is zero or negative, because no change can be told from
/// there; and the errors of the description.
pub(crate) fn indexed(spec: &ChartSpec, at: f64, label: &str) -> Result<ChartSpec, ModelError> {
    spec.check()?;
    let lines = spec.all_series().iter().all(|s| s.mark == Mark::Line);
    if !lines || !spec.is_plain() || spec.y().kind != AxisKind::Linear || !at.is_finite() {
        return Err(ModelError::InvalidDomain);
    }
    let mut out = spec.clone();
    for series in out.series_mut() {
        let start = start_value(series, at);
        if start.is_some_and(|v| v <= 0.0) {
            return Err(ModelError::InvalidDomain);
        }
        let start = start.unwrap_or(1.0);
        let change = |s: &Sample| Sample {
            x: s.x,
            y: s.y
                .map(|y| (y / start - 1.0) * 100.0)
                .filter(|y| y.is_finite()),
        };
        series.samples = series.samples.iter().map(change).collect::<Samples>();
        series.computed = true;
    }
    Ok(out.reference(Reference {
        id: Id::new(START),
        label: label.to_owned(),
        along: Along::X,
        from: at,
        to: at,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::chart::AxisSpec;

    fn spec(values: &[Option<f64>]) -> ChartSpec {
        let samples: Vec<Sample> = (0..)
            .zip(values)
            .map(|(i, &y)| Sample { x: f64::from(i), y })
            .collect();
        ChartSpec::new(
            "c",
            AxisSpec::new("", AxisKind::Linear),
            AxisSpec::new("", AxisKind::Linear),
        )
        .series(Series::new(Id::new("a"), "A", Mark::Line, samples))
    }

    fn changes(spec: &ChartSpec) -> Vec<Option<f64>> {
        spec.all_series()[0].samples.iter().map(|s| s.y).collect()
    }

    #[test]
    fn values_become_the_change_since_the_start() {
        let source = spec(&[Some(50.0), Some(100.0), Some(150.0)]);
        let of = |at| changes(&indexed(&source, at, "Start").unwrap());
        assert_eq!(of(0.0), [Some(0.0), Some(100.0), Some(200.0)]);
        assert_eq!(of(1.0), [Some(-50.0), Some(0.0), Some(50.0)]);
    }

    #[test]
    fn a_start_without_a_value_takes_the_one_before_or_the_first() {
        let source = spec(&[None, Some(10.0), None, Some(20.0)]);
        let of = |at| changes(&indexed(&source, at, "Start").unwrap());
        assert_eq!(of(2.0), [None, Some(0.0), None, Some(100.0)]);
        assert_eq!(of(0.0), [None, Some(0.0), None, Some(100.0)]);
    }

    #[test]
    fn no_change_is_told_from_zero_or_below() {
        for start in [0.0, -3.0] {
            let source = spec(&[Some(start), Some(4.0)]);
            assert_eq!(
                indexed(&source, 0.0, "").unwrap_err(),
                ModelError::InvalidDomain
            );
            assert!(indexed(&source, 1.0, "").is_ok());
        }
        assert!(indexed(&spec(&[Some(1.0)]), f64::NAN, "").is_err());
    }
}
