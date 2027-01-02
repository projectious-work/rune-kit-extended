//! `pivot-tables@v3`, the computation and its layout, without a window: `PVT-001` to `PVT-013` and
//! `PVT-034`.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::sync::Arc;

use rune_kit_extended::model::export::WriteOptions;
use rune_kit_extended::model::grid::{
    Aggregate, CellValue, Filter, FilterSpec, Finite, GroupPath, Measure, Pivot, PivotAggregate,
    PivotAxis, PivotField, PivotLayout, PivotLimits, PivotOrder, PivotPlace, PivotWords,
};
use rune_kit_extended::view::grid::PivotState;
use serde_json::{Value, json};

use crate::fixture::{PLAIN, Rows, code, dec, filter, id, ids, int, limit, text};
use crate::pivot_window::{by, field, measure, sale_columns, sales};

fn pivot(rows: &Rows, layout: &PivotLayout) -> Pivot {
    Pivot::new(rows, &sale_columns(), layout, PivotLimits::default()).unwrap()
}

/// The members of the axis below one node, in their order.
fn members(pivot: &Pivot, axis: PivotAxis, node: usize) -> Vec<CellValue> {
    let children = &pivot.node(axis, node).unwrap().children;
    let all = children.iter();
    all.map(|one| pivot.node(axis, *one).unwrap().value.clone())
        .collect()
}

/// The node with these members from the outside to the inside; none is the grand total.
fn node(pivot: &Pivot, axis: PivotAxis, members: &[CellValue]) -> usize {
    let mut at = 0;
    for member in members {
        let node = pivot.node(axis, at).unwrap();
        let found = node.children.iter().copied().find(|one| {
            let value = &pivot.node(axis, *one).unwrap().value;
            value.compare(member) == Ordering::Equal && value.is_missing() == member.is_missing()
        });
        at = found.unwrap_or_else(|| panic!("no member {member:?}"));
    }
    at
}

fn cell(pivot: &Pivot, rows: &[CellValue], columns: &[CellValue], measure: usize) -> CellValue {
    let row = node(pivot, PivotAxis::Rows, rows);
    let column = node(pivot, PivotAxis::Columns, columns);
    pivot
        .value(row, column, measure)
        .cloned()
        .unwrap_or(CellValue::Missing)
}

fn number(value: &CellValue) -> f64 {
    value.number().unwrap()
}

/// `PVT-001`, `PVT-005` to `PVT-008`, J1.1: sums and means of regions and years.
///
/// North 2024: 10.00 + 4.60 = 14.60, mean 7.30; North 2025 has a row without an amount. South 2024:
/// 5.00 + 2.90 = 7.90; South 2025: 7.50; West 2025: 1.00. South: 15.40 of three rows, mean 5.1333.
/// 2024: 22.50; 2025: 8.50; all: 31.00 of six amounts, mean 5.1667.
#[test]
fn pvt001_a_pivot_is_computed_from_rows_and_a_layout() {
    let layout = by(
        &["region"],
        &["year"],
        &[PivotAggregate::Sum, PivotAggregate::Mean],
    );
    let pivot = pivot(&sales(), &layout);
    let [north, south, west] = ["North", "South", "West"].map(|one| [text(one)]);
    let sum = |rows: &[CellValue], columns: &[CellValue]| cell(&pivot, rows, columns, 0);
    assert_eq!(sum(&north, &[int(2024)]), dec("14.60"));
    assert_eq!(sum(&south, &[int(2024)]), dec("7.90"));
    assert_eq!(sum(&south, &[int(2025)]), dec("7.50"));
    assert_eq!(sum(&south, &[]), dec("15.40"));
    assert_eq!(sum(&[], &[int(2024)]), dec("22.50"));
    assert_eq!(sum(&[], &[int(2025)]), dec("8.50"));
    assert_eq!(sum(&[], &[]), dec("31.00"));
    let mean = |rows: &[CellValue]| number(&cell(&pivot, rows, &[], 1));
    assert!((mean(&north) - 7.3).abs() < 1e-9);
    assert!(
        (mean(&south) - 15.4 / 3.0).abs() < 1e-9,
        "not the mean of 3.95 and 7.50"
    );
    assert!((mean(&[]) - 31.0 / 6.0).abs() < 1e-9);
    let (row, column) = (
        node(&pivot, PivotAxis::Rows, &west),
        node(&pivot, PivotAxis::Columns, &[int(2024)]),
    );
    assert!(!pivot.has_rows(row, column), "`PVT-008`");
    assert_eq!(pivot.value(row, column, 0), None, "no value, not zero");
}

/// `PVT-005`: each aggregate leaves missing values out; one without a meaning is `Missing`.
///
/// North has the amounts 10.00, 4.60 and one that is missing.
#[test]
fn pvt005_aggregates_leave_missing_values_out() {
    let layout = by(&["region"], &["year"], &PivotAggregate::ALL);
    let sales = sales();
    let pivot = pivot(&sales, &layout);
    let at = |aggregate: PivotAggregate| {
        PivotAggregate::ALL
            .iter()
            .position(|one| *one == aggregate)
            .unwrap()
    };
    let north = |aggregate| cell(&pivot, &[text("North")], &[], at(aggregate));
    assert_eq!(number(&north(PivotAggregate::Count)), 2.0);
    assert_eq!(north(PivotAggregate::Sum), dec("14.60"));
    assert_eq!(north(PivotAggregate::Min), dec("4.60"));
    assert_eq!(north(PivotAggregate::Max), dec("10.00"));
    assert_eq!(number(&north(PivotAggregate::Distinct)), 2.0);
    let none = |aggregate| cell(&pivot, &[text("North")], &[int(2025)], at(aggregate));
    assert_eq!(
        number(&none(PivotAggregate::Count)),
        0.0,
        "a row, but no value"
    );
    for aggregate in [
        PivotAggregate::Sum,
        PivotAggregate::Min,
        PivotAggregate::Mean,
    ] {
        assert_eq!(none(aggregate), CellValue::Missing, "{aggregate:?}");
    }
    let mut words = layout.clone();
    words.measures = vec![measure("product", PivotAggregate::Sum)];
    let pivot = Pivot::new(&sales, &sale_columns(), &words, PivotLimits::default()).unwrap();
    assert_eq!(
        pivot.value(0, 0, 0).cloned(),
        Some(CellValue::Missing),
        "the sum of words"
    );
}

/// `PVT-005`: the sum of an Integer and a Float has no meaning.
#[test]
fn pvt005_different_sorts_of_numbers_have_no_sum() {
    let mut rows = sales();
    rows.all.truncate(2);
    rows.all[0].1[3] = int(10);
    rows.all[1].1[3] = CellValue::Float(Finite::new(4.5).unwrap());
    let layout = by(
        &["region"],
        &[],
        &[PivotAggregate::Sum, PivotAggregate::Count],
    );
    let pivot = pivot(&rows, &layout);
    let north = |measure| cell(&pivot, &[text("North")], &[], measure);
    assert_eq!(north(0), CellValue::Missing);
    assert_eq!(number(&north(1)), 2.0);
}

/// `PVT-007`: a distinct count counts each value once, also over several members.
#[test]
fn pvt007_a_distinct_count_counts_each_value_once() {
    let mut layout = by(&["region"], &[], &[]);
    layout.measures = vec![measure("product", PivotAggregate::Distinct)];
    let pivot = pivot(&sales(), &layout);
    // North and South each have pens and ink, West pens only; together there are two.
    assert_eq!(number(&cell(&pivot, &[text("North")], &[], 0)), 2.0);
    assert_eq!(number(&cell(&pivot, &[text("West")], &[], 0)), 1.0);
    assert_eq!(number(&cell(&pivot, &[], &[], 0)), 2.0);
}

/// A table of 240 rows whose members and amounts follow from the number of the row.
fn many() -> Rows {
    let regions = ["North", "South", "West", "East", "Mid"];
    let all = (0..240_usize).map(|at| {
        let amount = if at % 11 == 0 {
            CellValue::Missing
        } else {
            dec(&format!("{}.{:02}", at * 7 % 90, at * 13 % 100))
        };
        let cells = vec![
            text(regions[at * 3 % 5]),
            text(if at % 7 < 3 { "Pen" } else { "Ink" }),
            int(2020 + i64::try_from(at % 4).unwrap()),
            amount,
        ];
        (id(&format!("s{at}")), cells)
    });
    Rows {
        columns: ids(&["region", "product", "year", "amount"]),
        all: all.collect(),
        above: Vec::new(),
    }
}

/// J1 compared with an independent computation: every node of both axes, with two fields on rows
/// and one on columns, has the sum and the count of exactly the rows that carry its members.
#[test]
fn j1_every_cell_matches_an_independent_computation() {
    let rows = many();
    let aggregates = [PivotAggregate::Sum, PivotAggregate::Count];
    let pivot = pivot(&rows, &by(&["region", "product"], &["year"], &aggregates));
    let has = |at: usize, path: &[(rune_kit_extended::model::base::Id, CellValue)]| {
        path.iter().all(|(column, value)| {
            let place = rows.columns.iter().position(|one| one == column).unwrap();
            rows.all[at].1[place] == *value
        })
    };
    let (mut compared, mut row) = (0, 0);
    while pivot.node(PivotAxis::Rows, row).is_some() {
        let mut column = 0;
        while pivot.node(PivotAxis::Columns, column).is_some() {
            let mut path = pivot.path(PivotAxis::Rows, row);
            path.extend(pivot.path(PivotAxis::Columns, column));
            let covered: Vec<_> = (0..rows.all.len()).filter(|at| has(*at, &path)).collect();
            let values: Vec<_> = covered
                .iter()
                .map(|at| rows.all[*at].1[3].clone())
                .collect();
            assert_eq!(pivot.has_rows(row, column), !covered.is_empty());
            if !covered.is_empty() {
                let sum = Aggregate::Sum.of(&values).unwrap();
                assert_eq!(pivot.value(row, column, 0), Some(&sum));
                let present = values.iter().filter(|one| !one.is_missing()).count();
                let counted = number(pivot.value(row, column, 1).unwrap());
                assert_eq!(counted, f64::from(u32::try_from(present).unwrap()));
                let mut drilled = pivot.rows(row, column);
                let mut behind: Vec<_> = covered.iter().map(|at| rows.all[*at].0.clone()).collect();
                drilled.sort();
                behind.sort();
                assert_eq!(drilled, behind);
            }
            compared += 1;
            column += 1;
        }
        row += 1;
    }
    // 1 + 5 + 10 nodes on rows and 1 + 4 on columns.
    assert_eq!(compared, 80);
}

/// `PVT-002`: unknown and repeated names and an order by a measure that is not there are refused.
#[test]
fn pvt002_a_layout_names_each_thing_once() {
    let refused = |layout: &PivotLayout| {
        let result = Pivot::new(&sales(), &sale_columns(), layout, PivotLimits::default());
        let checked = layout
            .check(&sale_columns(), PivotLimits::default())
            .unwrap_err();
        let error = result.expect_err("refused");
        assert_eq!(error, checked);
        error.code()
    };
    let sum = [PivotAggregate::Sum];
    assert_eq!(refused(&by(&["lost"], &[], &sum)), "unknown_id");
    assert_eq!(refused(&by(&["region"], &["region"], &sum)), "duplicate_id");
    assert_eq!(
        refused(&by(&["region", "region"], &[], &sum)),
        "duplicate_id"
    );
    let twice = [PivotAggregate::Sum, PivotAggregate::Sum];
    assert_eq!(refused(&by(&["region"], &[], &twice)), "duplicate_id");
    let mut layout = by(&["region"], &[], &sum);
    layout.measures[0].column = id("lost");
    assert_eq!(refused(&layout), "unknown_id");
    let mut layout = by(&["region"], &[], &sum);
    layout.filters = vec![filter("lost", Filter::Present)];
    assert_eq!(refused(&layout), "unknown_id");
    let mut layout = by(&["region"], &[], &sum);
    layout.rows[0].order.measure = Some(1);
    assert_eq!(refused(&layout), "invalid_domain");
    layout.rows[0].order.measure = Some(0);
    assert!(
        layout
            .check(&sale_columns(), PivotLimits::default())
            .is_ok()
    );
}

/// `PVT-002`: a row identity that occurs twice is refused.
#[test]
fn pvt002_a_repeated_row_is_refused() {
    let mut rows = sales();
    rows.all[3].0 = id("s1");
    let layout = by(&["region"], &[], &[PivotAggregate::Sum]);
    let result = Pivot::new(&rows, &sale_columns(), &layout, PivotLimits::default());
    assert_eq!(result.expect_err("refused").code(), "duplicate_id");
}

/// `PVT-003`: only rows that pass every filter count, with the rules of the grid.
#[test]
fn pvt003_every_filter_has_to_pass() {
    let mut layout = by(&["region"], &[], &[PivotAggregate::Sum]);
    layout.filters = vec![
        filter("amount", Filter::AtLeast(dec("4.60"))),
        filter("product", Filter::Contains("PE".to_owned())),
    ];
    let pivot = pivot(&sales(), &layout);
    // 10.00 in North and 5.00 and 7.50 in South are pens of at least 4.60.
    assert_eq!(pivot.count(), 3);
    assert_eq!(
        members(&pivot, PivotAxis::Rows, 0),
        [text("North"), text("South")]
    );
    assert_eq!(pivot.value(0, 0, 0), Some(&dec("22.50")));
}

/// `PVT-004`: equal numbers of two kinds are one member; missing values are a member of their own.
#[test]
fn pvt004_members_are_the_different_values() {
    let mut rows = sales();
    rows.all[0].1[2] = dec("2024.0");
    rows.all[1].1[2] = CellValue::Missing;
    rows.all[6].1[2] = CellValue::Missing;
    let pivot = pivot(&rows, &by(&[], &["year"], &[PivotAggregate::Sum]));
    let years = members(&pivot, PivotAxis::Columns, 0);
    assert_eq!(years.len(), 3, "{years:?}");
    assert_eq!(years[2], CellValue::Missing, "it stays last");
    let missing = node(&pivot, PivotAxis::Columns, &[CellValue::Missing]);
    assert_eq!(
        pivot.value(0, missing, 0),
        Some(&dec("5.60")),
        "4.60 and 1.00"
    );
}

/// `PVT-006`: sums are exact; one that does not fit is `overflow`.
#[test]
fn pvt006_sums_are_exact_or_an_error() {
    let mut rows = sales();
    rows.all.truncate(2);
    rows.all[0].1[3] = dec("0.1");
    rows.all[1].1[3] = dec("0.20");
    let layout = by(&["region"], &[], &[PivotAggregate::Sum]);
    assert_eq!(pivot(&rows, &layout).value(0, 0, 0), Some(&dec("0.30")));
    let largest = rune_kit_extended::model::grid::Decimal::new(i128::MAX, 0).unwrap();
    rows.all[0].1[3] = CellValue::Decimal(largest);
    rows.all[1].1[3] = CellValue::Decimal(largest);
    let result = Pivot::new(&rows, &sale_columns(), &layout, PivotLimits::default());
    assert_eq!(result.expect_err("no number").code(), "overflow");
}

fn ordered(rows: &Rows, measure: Option<usize>, descending: bool) -> Vec<CellValue> {
    let mut layout = by(&["region"], &[], &[PivotAggregate::Sum]);
    layout.rows[0].order = PivotOrder {
        measure,
        descending,
    };
    members(&pivot(rows, &layout), PivotAxis::Rows, 0)
}

/// `PVT-009`: members are ordered by value or by a total; what is missing stays last; equal totals
/// go by value.
#[test]
fn pvt009_members_are_ordered() {
    let mut rows = sales();
    let more = |name: &str, region: CellValue, amount: CellValue| {
        (id(name), vec![region, text("Pen"), int(2024), amount])
    };
    rows.all.push(more("s8", text("East"), CellValue::Missing));
    rows.all.push(more("s9", CellValue::Missing, dec("99.00")));
    // East has no total; the member without a value has the largest one, 99.00.
    let [east, north, south, west] = ["East", "North", "South", "West"].map(text);
    let none = CellValue::Missing;
    let all = [&east, &north, &south, &west, &none].map(Clone::clone);
    assert_eq!(ordered(&rows, None, false), all);
    let all = [&west, &south, &north, &east, &none].map(Clone::clone);
    assert_eq!(ordered(&rows, None, true), all);
    // West 1.00, North 14.60, South 15.40. Both missing things are last; which of them comes
    // first is not stated.
    for (descending, first) in [
        (false, [&west, &north, &south]),
        (true, [&south, &north, &west]),
    ] {
        let found = ordered(&rows, Some(0), descending);
        assert_eq!(found[..3], first.map(Clone::clone), "{descending}");
        assert!(found[3..].contains(&east) && found[3..].contains(&none));
    }
    let mut rows = sales();
    // 13.60 and 1.00 are 14.60, as much as North has.
    rows.all.push(more("s8", text("West"), dec("13.60")));
    assert_eq!(
        ordered(&rows, Some(0), false),
        [&north, &west, &south].map(Clone::clone)
    );
}

/// `PVT-009`: members are ordered within their parent.
#[test]
fn pvt009_order_holds_within_the_parent() {
    let mut layout = by(&["region", "product"], &[], &[PivotAggregate::Sum]);
    layout.rows[1].order = PivotOrder {
        measure: Some(0),
        descending: false,
    };
    let mut rows = sales();
    rows.all[1].1[3] = dec("20.00");
    let pivot = pivot(&rows, &layout);
    let below = |region: &str| {
        let at = node(&pivot, PivotAxis::Rows, &[text(region)]);
        members(&pivot, PivotAxis::Rows, at)
    };
    // North: pens 10.00, ink 20.00. South: ink 2.90, pens 12.50. All: ink 22.90, pens 23.50.
    assert_eq!(below("North"), [text("Pen"), text("Ink")]);
    assert_eq!(below("South"), [text("Ink"), text("Pen")]);
    assert_eq!(pivot.node(PivotAxis::Rows, 0).unwrap().depth, 0);
}

/// `PVT-010`: swapping the fields of rows and columns transposes the result.
#[test]
fn pvt010_swapped_axes_transpose_the_result() {
    let rows = many();
    let sum = [PivotAggregate::Sum];
    let one = pivot(&rows, &by(&["region", "product"], &["year"], &sum));
    let other = pivot(&rows, &by(&["year"], &["region", "product"], &sum));
    let lines = |pivot: &Pivot, axis| pivot.lines(axis, &BTreeSet::new());
    for row in lines(&one, PivotAxis::Rows) {
        let row_path: Vec<_> = one
            .path(PivotAxis::Rows, row)
            .into_iter()
            .map(|one| one.1)
            .collect();
        for column in lines(&one, PivotAxis::Columns) {
            let path = one.path(PivotAxis::Columns, column);
            let path: Vec<_> = path.into_iter().map(|one| one.1).collect();
            let turned = other.value(
                node(&other, PivotAxis::Rows, &path),
                node(&other, PivotAxis::Columns, &row_path),
                0,
            );
            assert_eq!(one.value(row, column, 0), turned);
        }
    }
}

type SetLimit = fn(&mut PivotLimits, usize);

/// `PVT-011`, J4.2: above each limit there is `limit_exceeded` with its name and no pivot.
#[test]
fn pvt011_limits_bound_the_computation() {
    let layout = by(
        &["region", "product"],
        &["year"],
        &[PivotAggregate::Sum, PivotAggregate::Mean],
    );
    let with = |change: SetLimit, value: usize| {
        let mut limits = PivotLimits::default();
        change(&mut limits, value);
        Pivot::new(&sales(), &sale_columns(), &layout, limits)
    };
    // Seven rows, two fields on rows and two measures: exactly at the limit, and one above.
    let exact: [(&str, SetLimit, usize); 3] = [
        ("source_rows", |limits, value| limits.source_rows = value, 7),
        ("fields", |limits, value| limits.fields = value, 2),
        ("measures", |limits, value| limits.measures = value, 2),
    ];
    for (name, change, value) in exact {
        assert!(with(change, value).is_ok(), "{name}");
        let error = with(change, value - 1).expect_err(name);
        assert_eq!(limit(Err::<(), _>(error)), name);
    }
    // Three regions and five products below them are 8 headers, 9 with the grand total; two years
    // are 2 or 3. The contract does not say whether the total counts, so both sides leave room.
    let counted: [(&str, SetLimit, usize, usize); 3] = [
        (
            "row_headers",
            |limits, value| limits.row_headers = value,
            7,
            9,
        ),
        (
            "column_headers",
            |limits, value| limits.column_headers = value,
            1,
            3,
        ),
        ("cells", |limits, value| limits.cells = value, 1, 9 * 3 * 2),
    ];
    for (name, change, few, enough) in counted {
        assert!(with(change, enough).is_ok(), "{name}");
        let error = with(change, few).expect_err(name);
        assert_eq!(limit(Err::<(), _>(error)), name);
    }
}

/// `PVT-011`, `limits`: the limits that hold where the host sets none.
#[test]
fn pvt011_default_limits_are_those_of_the_catalog() {
    let limits = PivotLimits::default();
    assert_eq!(limits.source_rows, 1_000_000);
    assert_eq!(limits.row_headers, 200_000);
    assert_eq!(limits.column_headers, 2_000);
    assert_eq!(limits.cells, 2_000_000);
    assert_eq!((limits.fields, limits.measures), (8, 16));
}

fn with_filters(filters: Vec<FilterSpec>) -> PivotLayout {
    PivotLayout {
        filters,
        ..by(&["region"], &[], &[PivotAggregate::Sum])
    }
}

/// `PVT-013`, J6.2: 257 filters or 100,001 values in them are refused, and the old pivot stays.
#[test]
fn pvt013_filters_have_the_limits_of_the_grid() {
    let filters = |count: usize| with_filters(vec![filter("region", Filter::Present); count]);
    let values = |count: usize| {
        with_filters(vec![filter(
            "region",
            Filter::Is(vec![text("North"); count]),
        )])
    };
    let check = |layout: &PivotLayout| layout.check(&sale_columns(), PivotLimits::default());
    assert!(check(&filters(256)).is_ok() && check(&values(100_000)).is_ok());
    assert_eq!(limit(check(&filters(257))), "filters");
    assert_eq!(limit(check(&values(100_001))), "filter_values");
    let rows = sales();
    let mut state = PivotState::new("p", sale_columns());
    let old = by(&["region"], &[], &[PivotAggregate::Sum]);
    state.set_layout(old.clone(), &rows).unwrap();
    assert_eq!(limit(state.set_layout(filters(257), &rows)), "filters");
    assert!(*state.layout() == old && state.error().is_none());
    assert_eq!(state.pivot().value(0, 0, 0), Some(&dec("31.00")));
}

/// `errors.change_refused`: after `refresh` failed there is no pivot, and `error` says why.
#[test]
fn pvt011_a_failed_refresh_leaves_no_pivot() {
    let mut rows = sales();
    let mut state = PivotState::new("p", sale_columns());
    let layout = by(&["region"], &[], &[PivotAggregate::Sum]);
    state.set_layout(layout, &rows).unwrap();
    rows.all[1].0 = id("s1");
    assert_eq!(code(state.refresh(&rows)), "duplicate_id");
    assert_eq!(state.error().map(|one| one.code()), Some("duplicate_id"));
    assert_eq!(state.pivot().value(0, 0, 0), None);
    state.refresh(&sales()).unwrap();
    assert!(state.error().is_none());
}

/// `PVT-034`, `stored`: a layout is written in the stored form and read again.
#[test]
fn pvt034_a_layout_is_stored_and_read() {
    let mut layout = by(
        &["region"],
        &["year"],
        &[PivotAggregate::Sum, PivotAggregate::Distinct],
    );
    layout.rows[0].order = PivotOrder {
        measure: Some(1),
        descending: true,
    };
    layout.filters = vec![filter("region", Filter::Is(vec![text("North")]))];
    let stored = serde_json::to_value(&layout).unwrap();
    let expected = json!({
        "schema_version": 1,
        "rows": [{ "column": "region", "by_measure": 1, "descending": true }],
        "columns": [{ "column": "year", "descending": false }],
        "measures": [
            { "column": "amount", "aggregate": "sum" },
            { "column": "amount", "aggregate": "distinct" }
        ],
        "filters": [["region", { "is": [{ "text": "North" }] }]]
    });
    assert_eq!(stored, expected);
    assert!(serde_json::from_value::<PivotLayout>(stored).unwrap() == layout);
}

/// `PVT-034`: another version is refused by its number, whatever else the text holds; filters of
/// the host are left out.
#[test]
fn pvt034_another_version_is_refused() {
    let strange: Value = json!({ "schema_version": 7, "rows": "new kind of rows" });
    let error = serde_json::from_value::<PivotLayout>(strange)
        .expect_err("refused")
        .to_string();
    assert!(
        error.contains("unsupported_version") && error.contains('7'),
        "{error}"
    );
    let mut layout = by(&["region"], &[], &[PivotAggregate::Sum]);
    layout.schema_version = 2;
    let checked = layout.check(&sale_columns(), PivotLimits::default());
    assert_eq!(code(checked), "unsupported_version");
    let own = Filter::Custom("odd".to_owned(), Arc::new(|_: &CellValue| true));
    let stored = serde_json::to_value(with_filters(vec![filter("region", own)])).unwrap();
    assert!(
        serde_json::from_value::<PivotLayout>(stored)
            .unwrap()
            .filters
            .is_empty()
    );
}

/// `functions`: the changes of a layout that the field list makes, and the round of the aggregates.
#[test]
fn pvt031_a_layout_is_changed_field_by_field() {
    let mut layout = by(&["region"], &[], &[]);
    let sum = PivotAggregate::Sum;
    assert!(layout.place(&id("year"), PivotPlace::Columns, None, sum));
    assert!(layout.place(&id("product"), PivotPlace::Rows, Some(0), sum));
    assert!(layout.place(&id("amount"), PivotPlace::Values, None, sum));
    let names = |fields: &[PivotField]| -> Vec<String> {
        fields
            .iter()
            .map(|one| one.column.as_str().to_owned())
            .collect()
    };
    assert_eq!(names(layout.fields(PivotAxis::Rows)), ["product", "region"]);
    assert_eq!(names(layout.fields(PivotAxis::Columns)), ["year"]);
    assert!(
        layout.measures
            == [Measure {
                column: id("amount"),
                aggregate: sum
            }]
    );
    assert!(layout.move_field(PivotAxis::Rows, 0, 1));
    assert_eq!(names(&layout.rows), ["region", "product"]);
    assert!(layout.place(
        &id("amount"),
        PivotPlace::Values,
        None,
        PivotAggregate::Mean
    ));
    assert!(layout.move_measure(1, 0));
    assert_eq!(layout.measures[0].aggregate, PivotAggregate::Mean);
    assert!(layout.take_measure(0, PivotPlace::Unused, None));
    assert!(
        layout.measures
            == [Measure {
                column: id("amount"),
                aggregate: sum
            }]
    );
    assert!(layout.place(&id("product"), PivotPlace::Unused, None, sum));
    assert_eq!(names(&layout.rows), ["region"]);
    let mut round = vec![PivotAggregate::Sum];
    for _ in 0..6 {
        round.push(round.last().unwrap().next());
    }
    assert_eq!(round[..6], PivotAggregate::ALL);
    assert_eq!(round[6], PivotAggregate::Sum);
}

/// `PVT-022`, `PVT-026`: folding takes lines away and changes no number; the text of a pivot has its
/// headers, an empty field for an empty combination, and no formula.
#[test]
fn pvt026_the_text_of_a_pivot_has_its_headers() {
    let mut rows = sales();
    rows.all[6].1[0] = text("=West");
    let layout = by(&["region"], &["year"], &[PivotAggregate::Sum]);
    let pivot = pivot(&rows, &layout);
    let words = PivotWords {
        total: "Total".to_owned(),
        missing: "None".to_owned(),
        measures: vec!["Amount, sum".to_owned()],
    };
    let all = BTreeSet::new();
    let (down, across) = (
        pivot.lines(PivotAxis::Rows, &all),
        pivot.lines(PivotAxis::Columns, &all),
    );
    let safe = WriteOptions {
        neutralize_formulas: true,
    };
    let text_of = |options| pivot.text(&down, &across, &words, options);
    let said = text_of(safe);
    let line = said.lines().find(|one| one.contains("=West")).unwrap();
    // No rows in 2024; 1.00 in 2025 and in the total.
    assert_eq!(line, "'=West\t\t1.00\t1.00");
    assert!(
        text_of(PLAIN)
            .lines()
            .any(|one| one == "=West\t\t1.00\t1.00")
    );
    assert_eq!(said.lines().last().unwrap(), "Total\t22.50\t8.50\t31.00");
    assert!(
        said.contains("Amount, sum") && said.contains("2024"),
        "{said}"
    );
}

/// `PVT-022`, `functions.lines`: a folded member has its line and none of its members.
#[test]
fn pvt022_a_folded_member_hides_its_members() {
    let pivot = pivot(
        &sales(),
        &by(&["region", "product"], &[], &[PivotAggregate::Sum]),
    );
    let all = pivot.lines(PivotAxis::Rows, &BTreeSet::new());
    // Three regions, five products below them and the grand total.
    assert_eq!(all.len(), 9);
    assert_eq!(all.last(), Some(&0), "the grand total is last");
    let north = GroupPath::new([(id("region"), text("North"))]);
    let fewer = pivot.lines(PivotAxis::Rows, &BTreeSet::from([north]));
    assert_eq!(fewer.len(), 7);
    let north = node(&pivot, PivotAxis::Rows, &[text("North")]);
    assert!(fewer.contains(&north));
    assert_eq!(pivot.value(north, 0, 0), Some(&dec("14.60")));
    let fields = [field("region"), field("product")];
    assert_eq!(pivot.fields(PivotAxis::Rows), fields.map(|one| one.column));
}
