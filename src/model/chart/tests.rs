use std::collections::BTreeSet;
use std::sync::Arc;

use super::*;
use crate::model::base::{Id, ModelError};
use crate::model::plot::{Along, PaintRole, Primitive, Sample};

fn samples(values: &[(f64, Option<f64>)]) -> Arc<[Sample]> {
    values.iter().map(|&(x, y)| Sample { x, y }).collect()
}

fn series(id: &str, mark: Mark, values: &[(f64, Option<f64>)]) -> Series {
    Series::new(Id::new(id), id.to_uppercase(), mark, samples(values))
}

fn linear(title: &str) -> AxisSpec {
    AxisSpec::new(title, AxisKind::Linear)
}

fn chart() -> ChartSpec {
    ChartSpec::new("c", linear("x"), linear("y"))
}

fn categories(names: &[&str]) -> AxisSpec {
    let names = names.iter().map(|n| (*n).to_string()).collect::<Vec<_>>();
    AxisSpec::new("", AxisKind::Categories(names.into()))
}

#[test]
fn cht001_the_errors_in_their_order() {
    let nan = [(f64::NAN, Some(1.0))];
    let twice = chart()
        .series(series("a", Mark::Line, &nan))
        .series(series("a", Mark::Line, &[]));
    assert_eq!(
        twice.check(),
        Err(ModelError::DuplicateId { id: Id::new("a") })
    );
    let y = ChartSpec::new("c", linear(""), categories(&["a"]));
    assert_eq!(y.check(), Err(ModelError::InvalidDomain));
    for bad in [3.0, 0.5, -1.0] {
        let spec = ChartSpec::new("c", categories(&["a", "b", "c"]), linear("")).series(series(
            "s",
            Mark::Bars,
            &[(bad, Some(1.0))],
        ));
        assert_eq!(
            spec.check(),
            Err(ModelError::UnknownId { id: Id::new("s") })
        );
    }
    let order = chart().series(series("a", Mark::Line, &[(1.0, None), (0.0, None)]));
    assert_eq!(order.check(), Err(ModelError::OutOfOrder { index: 1 }));
    let points = chart().series(series("a", Mark::Points, &[(1.0, None), (0.0, None)]));
    assert_eq!(points.check(), Ok(()));
    let reference = chart().reference(Reference {
        id: Id::new("r"),
        label: String::new(),
        along: Along::Y,
        from: 2.0,
        to: 1.0,
    });
    assert_eq!(reference.check(), Err(ModelError::InvalidDomain));
}

#[test]
fn cht004_zero_headroom_and_no_data() {
    let none = BTreeSet::new();
    let window = |spec: &ChartSpec| {
        let v = home(spec, &none).unwrap();
        [v.x.start(), v.x.end(), v.y.start(), v.y.end()]
    };
    let line = chart().series(series(
        "a",
        Mark::Line,
        &[(0.0, Some(10.0)), (4.0, Some(30.0))],
    ));
    assert_eq!(window(&line), [-0.2, 4.2, 9.0, 31.0]);
    let area = chart().series(series(
        "a",
        Mark::Area,
        &[(0.0, Some(10.0)), (4.0, Some(20.0))],
    ));
    assert_eq!(window(&area), [-0.2, 4.2, 0.0, 21.0]);
    let below = chart().series(series(
        "a",
        Mark::Bars,
        &[(0.0, Some(-20.0)), (2.0, Some(-1.0))],
    ));
    let around = window(&below);
    assert!((around[0] + 0.98).abs() < 1e-9 && (around[1] - 2.98).abs() < 1e-9);
    assert_eq!(around[2..], [-21.0, 0.0]);
    let across = chart().series(series(
        "a",
        Mark::Area,
        &[(0.0, Some(-10.0)), (1.0, Some(10.0))],
    ));
    assert_eq!(window(&across)[2..], [-11.0, 11.0]);
    assert_eq!(window(&chart()), [0.0, 1.0, 0.0, 1.0]);
    let log = ChartSpec::new("c", linear(""), AxisSpec::new("", AxisKind::Log)).series(series(
        "a",
        Mark::Bars,
        &[(0.0, Some(1.0)), (1.0, Some(1000.0)), (2.0, Some(-1.0))],
    ));
    let y = home(&log, &none).unwrap().y;
    assert!((y.start().log10() + 0.15).abs() < 1e-9 && (y.end().log10() - 3.15).abs() < 1e-9);
}

#[test]
fn cht061_extreme_data_do_not_panic() {
    let big = [(-f64::MAX, Some(f64::MAX)), (f64::MAX, Some(-f64::MAX))];
    for mark in [Mark::Line, Mark::Step, Mark::Area, Mark::Bars, Mark::Points] {
        let spec = chart().series(series("a", mark, &big));
        assert_eq!(spec.check(), Ok(()));
        let hidden = BTreeSet::new();
        let _ = home(&spec, &hidden);
        let _ = layers(&spec, &hidden);
        let orders = Orders::of(&spec);
        let _ = ChartSummary::of(&spec, &orders, &hidden);
        let _ = ChartTable::of(&spec, &orders, &hidden);
        let _ = sparkline_primitives(
            &samples(&big),
            mark,
            true,
            PaintRole::Series(0),
            [50.0, 20.0],
        );
    }
}

#[test]
fn cht050_a_sparkline_fills_its_size_and_leaves_gaps() {
    let data = samples(&[
        (0.0, Some(1.0)),
        (1.0, Some(2.0)),
        (2.0, None),
        (3.0, Some(3.0)),
    ]);
    let drawn = sparkline_primitives(&data, Mark::Line, true, PaintRole::Series(0), [100.0, 20.0]);
    let lines = drawn
        .iter()
        .filter(|p| matches!(p, Primitive::Polyline { .. }))
        .count();
    assert_eq!(lines, 1, "{drawn:?}");
    assert!(matches!(drawn.last(), Some(Primitive::Marker { at, .. }) if *at == [97.5, 2.5]));
    let bad = samples(&[(1.0, Some(1.0)), (0.0, Some(2.0))]);
    assert!(
        sparkline_primitives(&bad, Mark::Line, true, PaintRole::Series(0), [100.0, 20.0])
            .is_empty()
    );
}

#[test]
fn cht027_data_have_room_beside_them() {
    let points = |kind| {
        let axis = |kind| AxisSpec::new("", kind);
        let data = samples(&[(1.0, Some(1.0)), (100.0, Some(2.0))]);
        ChartSpec::new("c", axis(kind), axis(AxisKind::Linear)).series(Series::new(
            Id::new("p"),
            "P",
            Mark::Points,
            data,
        ))
    };
    let none = BTreeSet::new();
    let x = home(&points(AxisKind::Linear), &none).unwrap().x;
    assert!((x.start() + 3.95).abs() < 1e-9 && (x.end() - 104.95).abs() < 1e-9);
    // On a logarithmic axis the room is a part of the decades, so it never reaches zero.
    let x = home(&points(AxisKind::Log), &none).unwrap().x;
    assert!((x.start().log10() + 0.1).abs() < 1e-9 && (x.end().log10() - 2.1).abs() < 1e-9);
}

/// Values from the smallest to the largest, with a neighbour that differs only by rounding.
fn near_pairs() -> impl Iterator<Item = (f64, f64)> {
    let sizes = (-300..=300).step_by(7).map(|e| 1.234_1 * 10f64.powi(e));
    let special = [
        0.0,
        0.3,
        100.1,
        1234.1,
        1e17,
        9e15,
        f64::MIN_POSITIVE,
        f64::MAX,
    ];
    sizes
        .chain(special)
        .flat_map(|v| [v, -v])
        .flat_map(|v| {
            [0_u64, 1, 8, 300]
                .map(|steps| (v, f64::from_bits(v.to_bits() - steps.min(v.to_bits()))))
        })
        .map(|(a, b)| (a.min(b), a.max(b)))
}

#[test]
fn cht004_nearly_equal_values_of_any_size_are_in_view() {
    let none = BTreeSet::new();
    for (low, high) in near_pairs() {
        let line = chart().series(series(
            "a",
            Mark::Line,
            &[(0.0, Some(low)), (1.0, Some(high))],
        ));
        let y = home(&line, &none).unwrap().y;
        assert!(
            y.start() <= low && high <= y.end(),
            "{low:e} {high:e}: {y:?}"
        );
    }
}

#[test]
fn cht027_data_at_the_end_of_the_numbers_stay_in_view() {
    let home_of = |axis: AxisKind, ends: [f64; 2]| {
        let axis = AxisSpec {
            title: "x".into(),
            kind: axis,
        };
        let spec = ChartSpec::new("c", axis, linear("y"));
        let samples = [(ends[0], Some(1.0)), (ends[1], Some(2.0))];
        let spec = spec.series(series("a", Mark::Line, &samples));
        home(&spec, &BTreeSet::new()).unwrap().x
    };
    for ends in [[0.0, 1.75e308], [-8.0e307, 9.0e307], [-1.75e308, 0.0]] {
        let x = home_of(AxisKind::Linear, ends);
        assert!(x.start() <= ends[0] && x.end() >= ends[1], "{ends:?} {x:?}");
    }
    let x = home_of(AxisKind::Log, [3.0e-308, 1.0e300]);
    assert!(x.start() <= 3.0e-308 && x.end() >= 1.0e300, "{x:?}");
}
