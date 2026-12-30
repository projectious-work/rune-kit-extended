//! Windows, scales and ticks (J1).

use super::support::{DAY, HOUR, window};
use crate::model::base::ModelError;
use crate::model::plot::{Axis, Scale, Window};

fn ticks(axis: Axis, start: f64, end: f64, target: u32) -> (f64, Vec<f64>) {
    let t = Scale::new(axis, window(start, end)).ticks(target);
    (t.step, t.values)
}

#[test]
fn window_errors() {
    assert_eq!(
        Window::new(0.0, f64::INFINITY),
        Err(ModelError::NonFinite { index: 1 })
    );
    assert_eq!(
        Window::new(f64::NAN, 1.0),
        Err(ModelError::NonFinite { index: 0 })
    );
    assert_eq!(Window::new(1.0, 1.0), Err(ModelError::InvalidDomain));
    assert_eq!(Window::new(2.0, 1.0), Err(ModelError::InvalidDomain));
    assert_eq!(
        Window::new(-f64::MAX, f64::MAX),
        Err(ModelError::InvalidDomain)
    );
    assert_eq!(
        Window::new(1e14, 1e14 + 1.0),
        Err(ModelError::InvalidDomain)
    );
    let w = Window::new(1e12, 1e12 + 1.0).unwrap();
    assert_eq!((w.start(), w.end()), (1e12, 1e12 + 1.0));
}

#[test]
fn linear_positions_and_values() {
    let s = Scale::new(Axis::Linear, window(-10.0, 30.0));
    assert_eq!(s.position(-10.0, 400.0), 0.0);
    assert_eq!(s.position(30.0, 400.0), 400.0);
    assert_eq!(s.position(50.0, 400.0), 600.0);
    let mut v = -10.0;
    while v <= 30.0 {
        assert!((s.value_at(s.position(v, 400.0), 400.0) - v).abs() <= 40.0 * 1e-6);
        v += 0.037;
    }
    for length in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(s.position(7.0, length), 0.0);
        assert_eq!(s.value_at(7.0, length), -10.0);
    }
}

#[test]
fn band_ranges() {
    let s = Scale::new(Axis::Band, window(0.0, 4.0));
    assert_eq!(s.band_range(1, 400.0), Some((110.0, 190.0)));
    assert_eq!(s.band_range(4, 400.0), None);
    assert_eq!(s.band_range(7, 400.0), None);
    let linear = Scale::new(Axis::Linear, window(0.0, 4.0));
    assert_eq!(linear.band_range(1, 400.0), None);
}

#[test]
fn linear_ticks() {
    let (step, values) = ticks(Axis::Linear, 0.0, 97.0, 10);
    assert_eq!(step, 10.0);
    assert_eq!(
        values,
        (0..10).map(|k| f64::from(k) * 10.0).collect::<Vec<_>>()
    );
    assert_eq!(ticks(Axis::Linear, -0.3, 0.71, 4), (0.5, vec![0.0, 0.5]));
    // No tick is a negative zero.
    assert!(ticks(Axis::Linear, -0.3, 0.71, 4).1[0].is_sign_positive());
    // A target of 0 is read as 1.
    assert_eq!(ticks(Axis::Linear, 0.0, 10.0, 0), (10.0, vec![0.0, 10.0]));
}

#[test]
fn time_ticks() {
    let (step, values) = ticks(Axis::Time, 0.0, (3 * HOUR) as f64, 8);
    assert_eq!(step, 1_800_000.0);
    assert_eq!(values.len(), 7);
    assert_eq!(values[1], 1_800_000.0);
    assert_eq!(
        ticks(Axis::Time, 0.0, (200 * DAY) as f64, 5).0,
        (60 * DAY) as f64
    );
    assert_eq!(ticks(Axis::Time, 0.0, 9_000.0, 9).0, 1000.0);
}

#[test]
fn band_ticks() {
    assert_eq!(
        ticks(Axis::Band, 1.5, 4.2, 3),
        (1.0, vec![1.5, 2.5, 3.5, 4.5])
    );
    assert_eq!(ticks(Axis::Band, -3.0, 2.0, 3).1, vec![0.5, 1.5]);
}

#[test]
fn absurd_windows_and_targets_stay_bounded() {
    for axis in [Axis::Linear, Axis::Time, Axis::Band] {
        for (a, b) in [(0.0, 1e-320), (0.0, 1e300), (-1e307, 1e307), (0.0, 1e15)] {
            for target in [1, 100, u32::MAX] {
                let t = Scale::new(axis, window(a, b)).ticks(target);
                assert!(t.values.len() <= 100_001, "{axis:?} {a} {b}");
                assert!(t.values.iter().all(|v| v.is_finite()));
            }
        }
    }
}

#[test]
fn a_span_of_time_has_three_ticks_where_they_fit() {
    // 45 days from the eleventh of December 2026.
    let from = 1_796_947_200_000.0;
    let scale = Scale::new(Axis::Time, window(from, from + (45 * DAY) as f64));
    assert!(scale.ticks(2).values.len() < 3);
    assert!(scale.readable_ticks(2, 5).values.len() >= 3);
    assert_eq!(scale.readable_ticks(2, 2), scale.ticks(2), "no room");
}
