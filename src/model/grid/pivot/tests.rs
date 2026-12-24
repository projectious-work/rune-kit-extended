//! Hand-computed pivots, invariants over generated rows and a naive comparison.

use std::collections::BTreeSet;
use std::time::Instant;

use super::{
    Measure, Pivot, PivotAggregate, PivotAxis, PivotField, PivotLayout, PivotLimits, PivotOrder,
    PivotPlace, PivotWords,
};
use crate::model::base::{Id, ModelError};
use crate::model::grid::{
    CellValue, ColumnSpec, Decimal, Filter, FilterSpec, Finite, GroupPath, RowSource, WriteOptions,
};

use PivotAggregate::{Count, Distinct, Max, Mean, Min, Sum};

struct Rows(Vec<(Id, Vec<CellValue>)>);

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn id(&self, row: usize) -> &Id {
        &self.0[row].0
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        let at: usize = column.as_str()[1..].parse().unwrap();
        self.0[row].1[at].clone()
    }
}

fn columns(count: usize) -> Vec<ColumnSpec> {
    (0..count)
        .map(|at| ColumnSpec {
            id: Id::new(format!("c{at}")),
            title: format!("C{at}"),
            width: 100.0,
            editor: None,
            aggregate: None,
        })
        .collect()
}

fn rows(values: Vec<Vec<CellValue>>) -> Rows {
    let with_id = |(at, v)| (Id::new(format!("r{at}")), v);
    Rows(values.into_iter().enumerate().map(with_id).collect())
}

fn t(text: &str) -> CellValue {
    CellValue::Text(text.into())
}

fn i(value: i64) -> CellValue {
    CellValue::Integer(value)
}

fn d(text: &str) -> CellValue {
    CellValue::Decimal(Decimal::parse(text).unwrap())
}

const M: CellValue = CellValue::Missing;

fn measure(column: &str, aggregate: PivotAggregate) -> Measure {
    Measure {
        column: Id::new(column),
        aggregate,
    }
}

fn layout(rows: &[&str], cols: &[&str], measures: &[(&str, PivotAggregate)]) -> PivotLayout {
    PivotLayout {
        rows: rows.iter().map(|c| PivotField::new(*c)).collect(),
        columns: cols.iter().map(|c| PivotField::new(*c)).collect(),
        measures: measures.iter().map(|(c, a)| measure(c, *a)).collect(),
        ..PivotLayout::default()
    }
}

/// Region, city, year, amount.
fn sales() -> Rows {
    rows(vec![
        vec![t("North"), t("Bonn"), i(2025), d("10.00")],
        vec![t("North"), t("Bonn"), i(2025), d("20.50")],
        vec![t("North"), t("Kiel"), i(2026), d("1.00")],
        vec![t("South"), t("Ulm"), i(2025), M],
        vec![t("South"), t("Ulm"), i(2025), d("10.00")],
        vec![M, t("Ulm"), i(2026), d("3")],
    ])
}

fn pivot(source: &Rows, layout: &PivotLayout) -> Pivot {
    Pivot::new(source, &columns(4), layout, PivotLimits::default()).unwrap()
}

/// The values as lines of text; `.` where no row is, `-` where no value is.
fn shown(p: &Pivot) -> Vec<String> {
    let none = BTreeSet::new();
    let columns = p.lines(PivotAxis::Columns, &none);
    p.lines(PivotAxis::Rows, &none)
        .iter()
        .map(|&r| {
            let cells = columns.iter().flat_map(|&c| {
                (0..p.measures()).map(move |m| match p.value(r, c, m) {
                    None => ".".to_owned(),
                    Some(CellValue::Missing) => "-".to_owned(),
                    Some(v) => v.to_string(),
                })
            });
            cells.collect::<Vec<_>>().join(" ")
        })
        .collect()
}

fn names(p: &Pivot, axis: PivotAxis) -> Vec<String> {
    let lines = p.lines(axis, &BTreeSet::new());
    let name = |&n: &usize| {
        let path = p.path(axis, n);
        path.last().map_or("total".to_owned(), |(_, v)| match v {
            CellValue::Missing => "-".to_owned(),
            v => v.to_string(),
        })
    };
    lines.iter().map(name).collect()
}

#[test]
fn pvt005_a_small_pivot_by_hand() {
    let p = pivot(&sales(), &layout(&["c0", "c1"], &["c2"], &[("c3", Sum)]));
    assert_eq!(
        names(&p, PivotAxis::Rows),
        ["North", "Bonn", "Kiel", "South", "Ulm", "-", "Ulm", "total"]
    );
    assert_eq!(names(&p, PivotAxis::Columns), ["2025", "2026", "total"]);
    assert_eq!(
        shown(&p),
        [
            "30.50 1.00 31.50",
            "30.50 . 30.50",
            ". 1.00 1.00",
            "10.00 . 10.00",
            "10.00 . 10.00",
            ". 3 3",
            ". 3 3",
            "40.50 4.00 44.50",
        ]
    );
    assert_eq!(p.count(), 6);
}

#[test]
fn pvt005_each_aggregate_and_pvt007_totals_from_the_rows() {
    let all = [
        ("c3", Count),
        ("c3", Sum),
        ("c3", Min),
        ("c3", Max),
        ("c3", Mean),
        ("c3", Distinct),
    ];
    let p = pivot(&sales(), &layout(&["c0"], &[], &all));
    let mean = |v: f64| Some(CellValue::Float(Finite::new(v).unwrap()));
    // South has one present value of two rows.
    assert_eq!(
        shown(&p)[1],
        "1 10.00 10.00 10.00 10.0 1".replace("10.0 1", "10 1")
    );
    // The mean of all five values, not the mean of the three means (13.5).
    assert_eq!(p.value(0, 0, 4), mean(44.5 / 5.0).as_ref());
    // 10.00 stands in North and in South and counts once.
    assert_eq!(p.value(0, 0, 5), Some(&i(4)));
}

#[test]
fn pvt005_values_without_a_meaning_are_missing() {
    let source = rows(vec![
        vec![t("a"), M, t("x"), M],
        vec![t("b"), i(1), M, M],
        vec![t("b"), CellValue::Float(Finite::new(2.0).unwrap()), M, M],
    ]);
    let l = layout(&["c0"], &[], &[("c1", Sum), ("c2", Sum), ("c1", Count)]);
    // No value, text and two sorts of numbers have no sum; a count of none is zero.
    assert_eq!(shown(&pivot(&source, &l)), ["- - 0", "- - 2", "- - 2"]);
}

#[test]
fn pvt006_a_sum_that_does_not_fit_is_an_error() {
    let source = rows(vec![vec![i(i64::MAX), t("a")], vec![i(i64::MAX), t("a")]]);
    let p = Pivot::new(
        &source,
        &columns(2),
        &layout(&[], &[], &[("c0", Sum)]),
        PivotLimits::default(),
    )
    .unwrap();
    // Beyond i64 the sum is an exact Decimal.
    assert_eq!(
        p.value(0, 0, 0).unwrap().to_string(),
        "18446744073709551614"
    );
    let top = CellValue::Decimal(Decimal::new(i128::MAX, 0).unwrap());
    let source = rows(vec![vec![top.clone()], vec![top]]);
    let result = Pivot::new(
        &source,
        &columns(1),
        &layout(&[], &[], &[("c0", Sum)]),
        PivotLimits::default(),
    );
    assert_eq!(result, Err(ModelError::Overflow));
}

#[test]
fn pvt009_order_by_value_and_by_measure() {
    let mut l = layout(&["c0"], &[], &[("c3", Sum)]);
    l.rows[0].order.descending = true;
    let p = pivot(&sales(), &l);
    // The missing member stays last.
    assert_eq!(names(&p, PivotAxis::Rows), ["South", "North", "-", "total"]);
    l.rows[0].order = PivotOrder {
        measure: Some(0),
        descending: false,
    };
    let p = pivot(&sales(), &l);
    assert_eq!(names(&p, PivotAxis::Rows), ["-", "South", "North", "total"]);
    l.rows[0].order.descending = true;
    let p = pivot(&sales(), &l);
    assert_eq!(names(&p, PivotAxis::Rows), ["North", "South", "-", "total"]);
}

#[test]
fn pvt004_equal_numbers_are_one_member() {
    let source = rows(vec![vec![d("12.5")], vec![d("12.50")], vec![M], vec![M]]);
    let p = Pivot::new(
        &source,
        &columns(1),
        &layout(&["c0"], &[], &[("c0", Count)]),
        PivotLimits::default(),
    )
    .unwrap();
    assert_eq!(names(&p, PivotAxis::Rows), ["12.5", "-", "total"]);
    assert_eq!(shown(&p), ["2", "0", "2"]);
}

#[test]
fn pvt003_filters_and_drill() {
    let mut l = layout(&["c0"], &["c2"], &[("c3", Sum)]);
    l.filters.push(FilterSpec {
        column: Id::new("c1"),
        filter: Filter::Is(vec![t("Ulm")]),
    });
    let p = pivot(&sales(), &l);
    assert_eq!(p.count(), 3);
    assert_eq!(names(&p, PivotAxis::Rows), ["South", "-", "total"]);
    let ids: Vec<_> = p.rows(0, 0).iter().map(ToString::to_string).collect();
    assert_eq!(ids, ["r3", "r4", "r5"]);
    let lines = p.lines(PivotAxis::Columns, &BTreeSet::new());
    // South has no row in 2026.
    let south = p.lines(PivotAxis::Rows, &BTreeSet::new())[0];
    assert!(!p.has_rows(south, lines[1]));
    assert_eq!(p.rows(south, lines[1]), []);
    assert_eq!(p.rows(south, lines[0]).len(), 2);
}

#[test]
fn pvt022_folding_hides_members() {
    let p = pivot(&sales(), &layout(&["c0", "c1"], &[], &[("c3", Sum)]));
    let folded = BTreeSet::from([GroupPath::new([(Id::new("c0"), t("North"))])]);
    assert_eq!(p.lines(PivotAxis::Rows, &folded).len(), 6);
}

#[test]
fn pvt026_text_with_headers_and_neutralized_formulas() {
    let source = rows(vec![
        vec![t("=1+1"), t("a"), i(2025), i(-2)],
        vec![t("b"), t("a"), i(2026), i(5)],
    ]);
    let p = Pivot::new(
        &source,
        &columns(4),
        &layout(&["c0"], &["c2"], &[("c3", Sum)]),
        PivotLimits::default(),
    )
    .unwrap();
    let none = BTreeSet::new();
    let words = PivotWords {
        total: "Total".into(),
        missing: "None".into(),
        measures: vec!["Amount".into()],
    };
    let text = p.text(
        &p.lines(PivotAxis::Rows, &none),
        &p.lines(PivotAxis::Columns, &none),
        &words,
        WriteOptions::default(),
    );
    assert_eq!(
        text,
        "\t2025\t2026\tTotal\r\n\tAmount\tAmount\tAmount\r\n'=1+1\t-2\t\t-2\r\nb\t\t5\t5\r\n\
         Total\t-2\t5\t3\r\n"
    );
}

#[test]
fn pvt002_and_pvt011_refusals() {
    let limits = PivotLimits::default();
    let try_with = |l: &PivotLayout, limits| Pivot::new(&sales(), &columns(4), l, limits);
    let twice = layout(&["c0"], &["c0"], &[]);
    assert!(matches!(
        try_with(&twice, limits),
        Err(ModelError::DuplicateId { .. })
    ));
    let unknown = layout(&["c9"], &[], &[]);
    assert!(matches!(
        try_with(&unknown, limits),
        Err(ModelError::UnknownId { .. })
    ));
    let l = layout(&["c0", "c1"], &["c2"], &[("c3", Sum)]);
    let over = |limits| match try_with(&l, limits) {
        Err(ModelError::LimitExceeded { limit }) => limit,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        over(PivotLimits {
            source_rows: 5,
            ..limits
        }),
        "source_rows"
    );
    assert_eq!(
        over(PivotLimits {
            row_headers: 6,
            ..limits
        }),
        "row_headers"
    );
    assert!(
        try_with(
            &l,
            PivotLimits {
                row_headers: 7,
                ..limits
            }
        )
        .is_ok()
    );
    assert_eq!(
        over(PivotLimits {
            column_headers: 1,
            ..limits
        }),
        "column_headers"
    );
    assert_eq!(over(PivotLimits { cells: 3, ..limits }), "cells");
    assert_eq!(
        over(PivotLimits {
            fields: 1,
            ..limits
        }),
        "fields"
    );
}

#[test]
fn pvt031_moving_fields_keeps_orders_on_their_measure() {
    let mut l = layout(&["c0"], &[], &[("c3", Sum), ("c1", Count)]);
    l.rows[0].order.measure = Some(1);
    assert!(l.move_measure(1, 0));
    assert_eq!(l.rows[0].order.measure, Some(0));
    assert!(!l.move_measure(0, 0));
    assert!(l.place(&Id::new("c3"), PivotPlace::Values, Some(0), Sum));
    // Sum of c3 is there already, so the next summary is taken, at the front.
    assert_eq!(l.measures[0], measure("c3", Count));
    assert_eq!(l.rows[0].order.measure, Some(1));
    assert!(l.take_measure(1, PivotPlace::Columns, None));
    assert_eq!(l.rows[0].order.measure, None);
    assert_eq!(l.columns, [PivotField::new("c1")]);
    assert!(l.place(&Id::new("c0"), PivotPlace::Columns, Some(0), Sum));
    assert_eq!(l.columns[0].column, Id::new("c0"));
    assert!(l.rows.is_empty());
    assert!(!l.place(&Id::new("c2"), PivotPlace::Unused, None, Sum));
}

/// A small generator with a seed, so that a failure can be repeated.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) % n
    }
}

/// Three fields with few values, and an amount; each can be missing.
fn generated(seed: u64, count: usize) -> Rows {
    let mut random = Random(seed);
    let mut value = |span: u64| match random.below(span + 1) {
        n if n == span => M,
        n => i(i64::try_from(n).unwrap() - 2),
    };
    rows(
        (0..count)
            .map(|_| vec![value(4), value(5), value(3), value(40)])
            .collect(),
    )
}

/// The aggregate by a full look at the rows, for comparison.
fn naive(
    source: &Rows,
    filter: &[(Id, CellValue)],
    aggregate: PivotAggregate,
) -> Option<CellValue> {
    let behind: Vec<usize> = (0..source.len())
        .filter(|&r| {
            filter
                .iter()
                .all(|(c, v)| source.value(r, c).compare(v).is_eq())
        })
        .collect();
    if behind.is_empty() {
        return None;
    }
    let present: Vec<i64> = behind
        .iter()
        .filter_map(|&r| match source.value(r, &Id::new("c3")) {
            CellValue::Integer(v) => Some(v),
            _ => None,
        })
        .collect();
    let number = |v: usize| i(i64::try_from(v).unwrap());
    Some(match aggregate {
        Count => number(present.len()),
        Distinct => number(present.iter().collect::<BTreeSet<_>>().len()),
        _ if present.is_empty() => M,
        Sum => i(present.iter().sum()),
        Min => i(*present.iter().min().unwrap()),
        Max => i(*present.iter().max().unwrap()),
        Mean => {
            #[allow(clippy::cast_precision_loss)]
            let mean = present.iter().sum::<i64>() as f64 / present.len() as f64;
            CellValue::Float(Finite::new(mean).unwrap())
        }
    })
}

#[test]
fn pvt007_a_naive_comparison_and_pvt010_transposition_over_generated_rows() {
    let measures: Vec<_> = PivotAggregate::ALL.iter().map(|a| ("c3", *a)).collect();
    for seed in 0..40 {
        let source = generated(seed, usize::try_from(seed).unwrap() * 5);
        let l = layout(&["c0", "c1"], &["c2"], &measures);
        let p = pivot(&source, &l);
        let swapped = pivot(&source, &layout(&["c2"], &["c0", "c1"], &measures));
        let none = BTreeSet::new();
        let (rows, cols) = (
            p.lines(PivotAxis::Rows, &none),
            p.lines(PivotAxis::Columns, &none),
        );
        let turned = swapped.lines(PivotAxis::Columns, &none);
        let across = swapped.lines(PivotAxis::Rows, &none);
        assert_eq!(turned.len(), rows.len(), "seed {seed}");
        for (y, &r) in rows.iter().enumerate() {
            for (x, &c) in cols.iter().enumerate() {
                let mut filter = p.path(PivotAxis::Rows, r);
                filter.extend(p.path(PivotAxis::Columns, c));
                for (m, a) in PivotAggregate::ALL.iter().enumerate() {
                    let wanted = naive(&source, &filter, *a);
                    assert_eq!(p.value(r, c, m), wanted.as_ref(), "seed {seed} {a:?}");
                    let other = swapped.value(across[x], turned[y], m);
                    assert_eq!(other, wanted.as_ref(), "seed {seed} swapped {a:?}");
                }
            }
        }
        // The leaves add up to the grand total.
        let leaf = |axis, n: &usize| *n != 0 && p.node(axis, *n).unwrap().children.is_empty();
        for m in [0, 1] {
            let sum: i64 = rows
                .iter()
                .filter(|n| leaf(PivotAxis::Rows, n))
                .flat_map(|&r| {
                    cols.iter()
                        .filter(|n| leaf(PivotAxis::Columns, n))
                        .map(move |&c| (r, c))
                })
                .filter_map(|(r, c)| match p.value(r, c, m) {
                    Some(CellValue::Integer(v)) => Some(*v),
                    _ => None,
                })
                .sum();
            let total = match p.value(0, 0, m) {
                Some(CellValue::Integer(v)) => *v,
                _ => 0,
            };
            assert_eq!(sum, total, "seed {seed} measure {m}");
        }
    }
}

#[test]
fn pvt012_a_hundred_thousand_rows() {
    let source = generated(7, 100_000);
    let l = layout(&["c0", "c1"], &["c2"], &[("c3", Sum), ("c3", Mean)]);
    let started = Instant::now();
    let p = pivot(&source, &l);
    println!("pivot of 100,000 rows: {:?}", started.elapsed());
    let started = Instant::now();
    let behind = p.rows(0, 0);
    println!("drill into the grand total: {:?}", started.elapsed());
    assert_eq!(behind.len(), 100_000);
    for (m, a) in [Sum, Mean].into_iter().enumerate() {
        assert_eq!(p.value(0, 0, m), naive(&source, &[], a).as_ref());
    }
}
