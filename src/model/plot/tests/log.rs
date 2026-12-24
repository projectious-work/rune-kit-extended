//! Logarithmic axes and bridged reduction (`plot-engine`).

use crate::model::plot::reduce::reduce;
use crate::model::plot::{Axis, Sample, Scale, Window};

#[test]
fn ple001_a_value_without_a_logarithm_is_at_negative_infinity() {
    let scale = Scale::new(Axis::Log, Window::new(1.0, 100.0).unwrap());
    assert_eq!(scale.position(0.0, 200.0), f32::NEG_INFINITY);
    assert_eq!(scale.position(-1.0, 200.0), f32::NEG_INFINITY);
    assert!((scale.value_at(100.0, 200.0) - 10.0).abs() < 1e-9);
}

#[test]
fn ple002_a_window_that_does_not_start_above_zero_has_no_ticks() {
    let scale = Scale::new(Axis::Log, Window::new(0.0, 100.0).unwrap());
    assert!(scale.ticks(5).values.is_empty());
    let widest = Scale::new(Axis::Log, Window::new(5e-324, 1e307).unwrap());
    let ticks = widest.ticks(5);
    assert!((1..=5).contains(&ticks.values.len()), "{ticks:?}");
}

#[test]
fn ple011_without_gaps_the_reduction_keeps_only_present_samples() {
    let samples: Vec<Sample> = [Some(1.0), None, Some(2.0)]
        .into_iter()
        .zip(0..)
        .map(|(y, x)| Sample { x: f64::from(x), y })
        .collect();
    let place = |s: &Sample| s.y.map(|y| (s.x / 2.0, y));
    assert_eq!(reduce(&samples, 10, place, |_| false), [0, 2]);
    assert_eq!(reduce(&samples, 10, place, |s| s.y.is_none()), [0, 1, 2]);
}
