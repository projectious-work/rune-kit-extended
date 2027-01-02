//! `data-grid@v5`: values, the plan and the arrangement, without a window.

use std::cmp::Ordering;
use std::sync::Arc;

use rune_kit_extended::model::base::{Applied, ModelError, RequestId};
use rune_kit_extended::model::grid::{
    Aggregate, COLUMN_WIDTHS, Capabilities, CellValue, ColumnView, Condition, ConditionGroup,
    Decimal, Facet, Filter, FilterSpec, Finite, PlanRow, RemoteLimits, RemoteRows, RowPlan,
    ViewConfig, facets, plan,
};
use rune_kit_extended::model::time::{Date, Instant};
use rune_kit_extended::view::grid::DataGridState;
use serde_json::{Value, json};

use crate::fixture::{
    Rows, column, day, dec, filter, id, ids, int, order_columns, orders, sort, text,
};

fn data_rows(plan: &RowPlan, source: &Rows) -> Vec<String> {
    let all = plan.rows.iter().filter_map(|one| match one {
        PlanRow::Data { row } => Some(source.all[*row].0.as_str().to_owned()),
        _ => None,
    });
    all.collect()
}

fn planned(config: &ViewConfig) -> Vec<String> {
    let source = orders();
    data_rows(&plan(&source, &order_columns(), config).unwrap(), &source)
}

fn code<T: std::fmt::Debug>(result: Result<T, ModelError>) -> &'static str {
    result.unwrap_err().code()
}

fn limit<T: std::fmt::Debug>(result: Result<T, ModelError>) -> &'static str {
    match result.unwrap_err() {
        ModelError::LimitExceeded { limit } => limit,
        other => panic!("{other:?}"),
    }
}

/// A source with one column of these values; the rows are r0, r1 and so on.
fn one_column(values: Vec<CellValue>) -> Rows {
    let all = values.into_iter().enumerate();
    Rows {
        columns: ids(&["x"]),
        all: all
            .map(|(at, one)| (id(&format!("r{at}")), vec![one]))
            .collect(),
        above: Vec::new(),
    }
}

fn sum_of(values: Vec<CellValue>) -> Result<CellValue, ModelError> {
    let mut x = column("x", "X", 100.0, None);
    x.aggregate = Some(Aggregate::Sum);
    let plan = plan(&one_column(values), &[x], &ViewConfig::default())?;
    Ok(plan.totals[0].1.clone())
}

/// `DGR-001`, J1.1: a scale of 38 is the last one; a number that is not finite is refused.
#[test]
fn dgr001_values_outside_their_range_are_refused() {
    assert_eq!(Decimal::new(1, 38).unwrap().scale(), 38);
    assert_eq!(code(Decimal::new(1, 39)), "overflow");
    assert!((Finite::new(-1.5).unwrap().get() + 1.5).abs() < f64::EPSILON);
    for wrong in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(code(Finite::new(wrong)), "non_finite");
    }
}

/// `DGR-001`: a decimal keeps its scale.
#[test]
fn dgr001_a_decimal_keeps_its_scale() {
    let price = Decimal::new(1250, 2).unwrap();
    assert_eq!((price.mantissa(), price.scale()), (1250, 2));
    assert_eq!(price.to_string(), "12.50");
}

/// `DGR-002`: kinds stand in the order Boolean, Integer and Decimal, Float, Date, Instant, Text;
/// missing values are last in both directions.
#[test]
fn dgr002_kinds_have_an_order_and_missing_is_last() {
    let source = one_column(vec![
        CellValue::Missing,
        text("a"),
        CellValue::Instant(Instant::parse("2026-01-01T00:00:00Z").unwrap()),
        day("2026-03-02"),
        CellValue::Float(Finite::new(-5.0).unwrap()),
        dec("1.5"),
        int(2),
        int(1),
        CellValue::Boolean(true),
        CellValue::Boolean(false),
    ]);
    let run = |descending| {
        let config = ViewConfig {
            sort: vec![sort("x", descending)],
            ..ViewConfig::default()
        };
        let columns = [column("x", "X", 100.0, None)];
        data_rows(&plan(&source, &columns, &config).unwrap(), &source).join(" ")
    };
    // false, true, 1, 1.5, 2, the float, the date, the instant, the text, nothing.
    assert_eq!(run(false), "r9 r8 r7 r5 r6 r4 r3 r2 r1 r0");
    assert_eq!(run(true), "r1 r2 r3 r4 r6 r5 r7 r8 r9 r0");
}

/// `DGR-002`: text goes by lower case, then by code point, so Ä comes after z.
#[test]
fn dgr002_text_goes_by_lower_case_then_code_point() {
    let before = |a: &str, b: &str| text(a).compare(&text(b)) == Ordering::Less;
    assert!(before("apple", "Banana"));
    assert!(before("Apple", "apple"));
    assert!(before("zebra", "Ärger"));
    assert_eq!(text("a").compare(&text("a")), Ordering::Equal);
}

/// `DGR-002`, J1.1: 9.99, 10 and 9.990: the equal ones keep their order in both directions.
#[test]
fn dgr002_equal_values_keep_the_order_of_the_source() {
    let source = one_column(vec![dec("9.99"), int(10), dec("9.990")]);
    let run = |descending| {
        let config = ViewConfig {
            sort: vec![sort("x", descending)],
            ..ViewConfig::default()
        };
        let columns = [column("x", "X", 100.0, None)];
        data_rows(&plan(&source, &columns, &config).unwrap(), &source).join(" ")
    };
    assert_eq!(run(false), "r0 r2 r1");
    assert_eq!(run(true), "r1 r0 r2");
}

/// `DGR-002`, J2.1: by city, then by amount descending; the missing amount is last in Bonn.
#[test]
fn dgr002_later_columns_decide_ties() {
    let by = |descending| ViewConfig {
        sort: vec![sort("city", false), sort("amount", descending)],
        ..ViewConfig::default()
    };
    assert_eq!(planned(&by(true)), ["e", "b", "f", "d", "a", "c"]);
    assert_eq!(planned(&by(false)), ["b", "e", "d", "f", "a", "c"]);
}

/// `DGR-003`, J1.1: 0.1 and 0.20 are exactly 0.30; the sum has the largest scale.
#[test]
fn dgr003_sums_are_exact() {
    assert_eq!(
        sum_of(vec![dec("0.1"), dec("0.20")]).unwrap().to_string(),
        "0.30"
    );
    assert_eq!(
        sum_of(vec![int(1), dec("0.25")]).unwrap().to_string(),
        "1.25"
    );
    // 2^53 + 1 has no place in an f64.
    let large = 9_007_199_254_740_993_i64;
    assert_eq!(
        sum_of(vec![int(large), int(0)])
            .unwrap()
            .exact()
            .unwrap()
            .mantissa(),
        i128::from(large)
    );
    assert_eq!(int(large).compare(&int(large - 1)), Ordering::Greater);
    assert_eq!(
        int(large).compare(&dec("9007199254740992.5")),
        Ordering::Greater
    );
    assert_eq!(dec("9.99").compare(&dec("9.990")), Ordering::Equal);
}

/// `DGR-003`, J1.2: a sum that does not fit is `overflow`, for the totals and for a group.
#[test]
fn dgr003_a_sum_that_does_not_fit_is_overflow() {
    let huge = || CellValue::Decimal(Decimal::new(i128::MAX, 0).unwrap());
    assert_eq!(
        sum_of(vec![huge()]).unwrap().exact().unwrap().mantissa(),
        i128::MAX
    );
    assert_eq!(code(sum_of(vec![huge(), huge()])), "overflow");
    assert_eq!(code(Aggregate::Sum.of(&[huge(), int(1)])), "overflow");
}

/// `DGR-004`, J2.2: every filter and the search have to hold; the search is without case.
#[test]
fn dgr004_filters_and_search_all_hold() {
    let with = |filters: Vec<FilterSpec>, search: &str| ViewConfig {
        filters,
        search: search.to_owned(),
        ..ViewConfig::default()
    };
    let from_five = || filter("amount", Filter::AtLeast(int(5)));
    assert_eq!(planned(&with(vec![from_five()], "")), ["a", "d", "e", "f"]);
    assert_eq!(planned(&with(vec![], "BER")), ["d", "f"]);
    assert_eq!(
        planned(&with(
            vec![from_five(), filter("note", Filter::Contains("DRA".into()))],
            ""
        )),
        ["a", "d"]
    );
    assert_eq!(
        planned(&with(
            vec![filter("amount", Filter::AtMost(dec("7.50")))],
            "ber"
        )),
        ["d", "f"]
    );
    assert_eq!(
        planned(&with(
            vec![filter(
                "city",
                Filter::Is(vec![text("Bonn"), text("Berlin")])
            )],
            "draft"
        )),
        ["a", "d"]
    );
}

/// `DGR-004`: the search looks at visible columns only.
#[test]
fn dgr004_the_search_leaves_hidden_columns_out() {
    let mut config = ViewConfig {
        search: "draft".to_owned(),
        ..ViewConfig::default()
    };
    assert_eq!(planned(&config), ["a", "d"]);
    config.columns = config.arranged(&order_columns());
    config.columns[1].visible = false;
    assert_eq!(planned(&config), Vec::<String>::new());
}

/// `DGR-004`: a missing value matches `Missing` and a list that contains it, no bound and no text,
/// also not `Contains("")`. The opposites `IsNot` and `NotContains` are tested with `FLG-003`.
#[test]
fn dgr004_a_missing_value_matches_missing_only() {
    let missing = CellValue::Missing;
    assert!(Filter::Missing.accepts(&missing));
    assert!(Filter::Is(vec![int(1), CellValue::Missing]).accepts(&missing));
    assert!(!Filter::Is(vec![int(1)]).accepts(&missing));
    assert!(!Filter::Contains(String::new()).accepts(&missing));
    assert!(!Filter::AtLeast(int(0)).accepts(&missing));
    assert!(!Filter::AtMost(int(0)).accepts(&missing));
    assert!(!Filter::Present.accepts(&missing));
    assert!(Filter::Present.accepts(&int(0)));
    assert!(!Filter::Missing.accepts(&int(0)));
}

/// The value, the count and the sum of each group line.
fn groups(plan: &RowPlan) -> Vec<(usize, String, usize, String)> {
    let all = plan.rows.iter().filter_map(|one| match one {
        PlanRow::Group {
            depth,
            value,
            count,
            aggregates,
            ..
        } => {
            let sum = aggregates
                .iter()
                .find(|(column, _)| column.as_str() == "amount");
            Some((
                *depth,
                value.to_string(),
                *count,
                sum.unwrap().1.to_string(),
            ))
        }
        _ => None,
    });
    all.collect()
}

/// `DGR-005`, J2.3: each group has its count and its exact sum over the rows that pass.
#[test]
fn dgr005_groups_carry_count_and_aggregates() {
    let config = ViewConfig {
        group: ids(&["city"]),
        sort: vec![sort("amount", true)],
        ..ViewConfig::default()
    };
    let source = orders();
    let result = plan(&source, &order_columns(), &config).unwrap();
    let mut found = groups(&result);
    found.sort();
    // Aachen 4.60 + 20.00, Berlin 5.00 + 7.50, Bonn 10.00 and a missing one.
    let expected = [("Aachen", "24.60"), ("Berlin", "12.50"), ("Bonn", "10.00")];
    let expected = expected.map(|(city, sum)| (0, city.to_owned(), 2, sum.to_owned()));
    assert_eq!(found, expected);
    assert_eq!(result.count, 6);
    assert_eq!(result.totals, [(id("amount"), dec("47.10"))]);
    // Inside each group the rows are sorted.
    let order = data_rows(&result, &source);
    let at = |row: &str| order.iter().position(|one| one == row).unwrap();
    assert!(at("e") + 1 == at("b") && at("f") + 1 == at("d") && at("a") + 1 == at("c"));
}

/// `DGR-005`: filters come first, so groups and totals count what is left; groups nest.
#[test]
fn dgr005_filters_come_before_groups() {
    let config = ViewConfig {
        group: ids(&["city", "note"]),
        filters: vec![filter("city", Filter::Is(vec![text("Aachen")]))],
        ..ViewConfig::default()
    };
    let result = plan(&orders(), &order_columns(), &config).unwrap();
    let mut found = groups(&result);
    found.sort();
    let line =
        |depth, name: &str, count, sum: &str| (depth, name.to_owned(), count, sum.to_owned());
    assert_eq!(
        found,
        [
            line(0, "Aachen", 2, "24.60"),
            line(1, "paid", 1, "20.00"),
            line(1, "sent", 1, "4.60")
        ]
    );
    assert_eq!(result.totals, [(id("amount"), dec("24.60"))]);
}

/// `DGR-005`: count leaves missing values out, mean comes from the exact sum, no value and values
/// of another kind give `Missing`.
#[test]
fn dgr005_aggregates_follow_the_catalog() {
    let values = [dec("0.1"), CellValue::Missing, dec("0.2"), int(3)];
    assert_eq!(Aggregate::Count.of(&values).unwrap(), int(3));
    assert_eq!(Aggregate::Min.of(&values).unwrap(), dec("0.1"));
    assert_eq!(Aggregate::Max.of(&values).unwrap(), int(3));
    // 3.3 / 3
    let mean = Aggregate::Mean.of(&values).unwrap();
    assert!(matches!(mean, CellValue::Float(mean) if (mean.get() - 1.1).abs() < 1e-12));
    assert_eq!(
        Aggregate::Sum.of(&[CellValue::Missing]).unwrap(),
        CellValue::Missing
    );
    assert_eq!(
        Aggregate::Sum.of(&[text("a"), text("b")]).unwrap(),
        CellValue::Missing
    );
    let half = CellValue::Float(Finite::new(0.5).unwrap());
    let sum = Aggregate::Sum.of(&[half.clone(), half]).unwrap();
    assert!(matches!(sum, CellValue::Float(sum) if (sum.get() - 1.0).abs() < 1e-12));
}

/// `DGR-006`, J2.2: the values of a column with counts under every filter but its own, in order.
#[test]
fn dgr006_facets_count_under_the_other_filters() {
    let run = |config: &ViewConfig, column: &str| {
        let all = facets(&orders(), &order_columns(), config, &id(column)).unwrap();
        all.into_iter()
            .map(|Facet { value, count }| (value, count))
            .collect::<Vec<_>>()
    };
    let mut config = ViewConfig {
        filters: vec![
            filter("amount", Filter::AtLeast(int(5))),
            filter("city", Filter::Is(vec![text("Bonn")])),
        ],
        ..ViewConfig::default()
    };
    let city = |name: &str, count| (text(name), count);
    assert_eq!(
        run(&config, "city"),
        [city("Aachen", 1), city("Berlin", 2), city("Bonn", 1)]
    );
    config.search = "ber".to_owned();
    assert_eq!(run(&config, "city"), [city("Berlin", 2)]);
    let amounts = run(&ViewConfig::default(), "amount");
    let amounts: Vec<_> = amounts
        .into_iter()
        .map(|(value, _)| value.to_string())
        .collect();
    assert_eq!(amounts[..5], ["4.60", "5.00", "7.50", "10.00", "20.00"]);
    assert_eq!(amounts.len(), 6, "the missing value is last");
}

/// `DGR-007`, J2.3: a repeated row or column is refused by name.
#[test]
fn dgr007_a_repeated_identity_is_refused() {
    let mut source = orders();
    source.all[3].0 = id("a");
    let result = plan(&source, &order_columns(), &ViewConfig::default());
    assert_eq!(result.unwrap_err(), ModelError::DuplicateId { id: id("a") });
    let mut columns = order_columns();
    columns[1].id = id("city");
    let result = plan(&orders(), &columns, &ViewConfig::default());
    assert_eq!(
        result.unwrap_err(),
        ModelError::DuplicateId { id: id("city") }
    );
}

/// `DGR-007`: wherever the arrangement names a column that is not there, it is `unknown_id`.
#[test]
fn dgr007_an_unknown_column_is_refused() {
    let none = ViewConfig::default;
    let all = [
        ViewConfig {
            sort: vec![sort("lost", false)],
            ..none()
        },
        ViewConfig {
            filters: vec![filter("lost", Filter::Present)],
            ..none()
        },
        ViewConfig {
            group: ids(&["lost"]),
            ..none()
        },
        ViewConfig {
            condition: ConditionGroup::all([Condition::Test(filter("lost", Filter::Present))]),
            ..none()
        },
        ViewConfig {
            columns: vec![ColumnView {
                id: id("lost"),
                visible: true,
                width: 100.0,
                frozen: false,
            }],
            ..none()
        },
    ];
    for config in all {
        let result = plan(&orders(), &order_columns(), &config);
        assert_eq!(
            result.unwrap_err(),
            ModelError::UnknownId { id: id("lost") }
        );
    }
}

/// `DGR-008`: an answer to a request that the grid did not make is `Stale`.
#[test]
fn dgr008_an_unknown_answer_is_stale() {
    let mut grid = DataGridState::new("grid", order_columns()).provided();
    grid.refresh(&orders()).unwrap();
    let before = grid.plan().clone();
    assert_eq!(grid.answer(RequestId(987_654)), Applied::Stale);
    assert_eq!(*grid.plan(), before);
}

fn rich() -> ViewConfig {
    let mut config = ViewConfig {
        sort: vec![sort("amount", true), sort("city", false)],
        filters: vec![
            filter("city", Filter::Is(vec![text("Bonn"), CellValue::Missing])),
            filter("amount", Filter::AtLeast(dec("1.50"))),
            filter(
                "count",
                Filter::AtMost(CellValue::Float(Finite::new(0.1).unwrap())),
            ),
            filter(
                "note",
                Filter::IsNot(vec![day("2026-03-02"), CellValue::Boolean(true)]),
            ),
            filter("note", Filter::NotContains("x".into())),
            filter("note", Filter::Present),
        ],
        condition: ConditionGroup::any([
            Condition::Test(filter("city", Filter::Contains("bo".into()))),
            Condition::Group(ConditionGroup::all([Condition::Test(filter(
                "count",
                Filter::Missing,
            ))])),
        ]),
        search: "b".to_owned(),
        group: ids(&["city"]),
        ..ViewConfig::default()
    };
    config.columns = config.arranged(&order_columns());
    config.columns[2].frozen = true;
    config.columns[3].visible = false;
    config.columns[0].width = 77.5;
    config
}

/// `DGR-009`: what is stored is read again, whole; 2 is the version that is written.
#[test]
fn dgr009_an_arrangement_is_stored_and_read() {
    let stored = serde_json::to_string(&rich()).unwrap();
    assert_eq!(serde_json::from_str::<ViewConfig>(&stored).unwrap(), rich());
    let stored: Value = serde_json::from_str(&stored).unwrap();
    assert_eq!(stored["schema_version"], 2);
}

/// `DGR-009`, J2.5: an arrangement of version 1, which has no condition, is read.
#[test]
fn dgr009_version_1_is_read_without_a_condition() {
    let mut stored = serde_json::to_value(rich()).unwrap();
    stored["schema_version"] = json!(1);
    stored.as_object_mut().unwrap().remove("condition");
    let read: ViewConfig = serde_json::from_value(stored).unwrap();
    assert!(read.condition.is_empty());
    assert_eq!(
        (&read.sort, &read.filters, &read.search),
        (&rich().sort, &rich().filters, &rich().search)
    );
    assert_eq!(
        (&read.group, &read.columns),
        (&rich().group, &rich().columns)
    );
    read.check().unwrap();
}

/// `DGR-009`, J2.5: an unknown version is refused by its number, whatever the rest looks like.
#[test]
fn dgr009_an_unknown_version_is_refused() {
    let mut stored = serde_json::to_value(rich()).unwrap();
    stored["schema_version"] = json!(99);
    for stored in [
        stored,
        json!({ "schema_version": 99, "sort": "something new" }),
    ] {
        let words = serde_json::from_value::<ViewConfig>(stored)
            .unwrap_err()
            .to_string();
        assert!(
            words.contains("unsupported_version") && words.contains("99"),
            "{words}"
        );
    }
    let mut grid = DataGridState::new("grid", order_columns());
    grid.refresh(&orders()).unwrap();
    let kept = ViewConfig {
        sort: vec![sort("city", false)],
        ..ViewConfig::default()
    };
    grid.set_config(kept).unwrap();
    let before = grid.config().clone();
    let other = ViewConfig {
        schema_version: 99,
        ..rich()
    };
    assert_eq!(
        other.check().unwrap_err(),
        ModelError::UnsupportedVersion { version: 99 }
    );
    assert_eq!(
        grid.set_config(other).unwrap_err(),
        ModelError::UnsupportedVersion { version: 99 }
    );
    assert_eq!(*grid.config(), before);
}

/// `DGR-009`: a filter of the host is not stored, the others are.
#[test]
fn dgr009_custom_filters_are_not_stored() {
    let own = Filter::Custom("own".into(), Arc::new(|_| true));
    let config = ViewConfig {
        filters: vec![filter("city", own), filter("note", Filter::Present)],
        ..ViewConfig::default()
    };
    let stored = serde_json::to_string(&config).unwrap();
    let read: ViewConfig = serde_json::from_str(&stored).unwrap();
    assert_eq!(read.filters, [filter("note", Filter::Present)]);
}

/// `DGR-009`: a stored width outside 24 to 4000 points becomes the nearest one inside.
#[test]
fn dgr009_a_stored_width_is_brought_inside() {
    assert_eq!(
        (*COLUMN_WIDTHS.start(), *COLUMN_WIDTHS.end()),
        (24.0, 4000.0)
    );
    let mut config = ViewConfig::default();
    config.columns = config.arranged(&order_columns());
    for (column, width) in config.columns.iter_mut().zip([1.0, 24.0, 4000.0, 90_000.0]) {
        column.width = width;
    }
    let stored = serde_json::to_string(&config).unwrap();
    let read: ViewConfig = serde_json::from_str(&stored).unwrap();
    let widths: Vec<_> = read.columns.iter().map(|one| one.width).collect();
    assert_eq!(widths, [24.0, 24.0, 4000.0, 4000.0]);
}

/// `DGR-010`, J2.6: the query of a provider names the condition.
#[test]
fn dgr010_the_query_names_the_condition() {
    let condition = ConditionGroup::all([Condition::Test(filter("city", Filter::Present))]);
    let mut remote = RemoteRows::new(ids(&["city"]), Capabilities::ALL, RemoteLimits::default());
    remote.arrange(&ViewConfig {
        condition: condition.clone(),
        ..ViewConfig::default()
    });
    let asked = remote.need(0, 10);
    assert!(!asked.load.is_empty());
    assert!(
        asked
            .load
            .iter()
            .all(|one| one.query.condition == condition)
    );
}

/// `DGR-010`, J2.6: where the provider cannot filter, the grid drops the condition.
#[test]
fn dgr010_a_provider_that_cannot_filter_gets_no_condition() {
    let config = ViewConfig {
        condition: ConditionGroup::all([Condition::Test(filter("city", Filter::Present))]),
        sort: vec![sort("city", false)],
        ..ViewConfig::default()
    };
    let can = Capabilities {
        sort: true,
        ..Capabilities::default()
    };
    let mut grid = DataGridState::new("grid", order_columns()).provided_with(can);
    grid.set_config(config.clone()).unwrap();
    assert!(grid.config().condition.is_empty());
    assert_eq!(grid.config().sort, config.sort);
    let mut grid = DataGridState::new("grid", order_columns()).provided_with(Capabilities::ALL);
    grid.set_config(config.clone()).unwrap();
    assert_eq!(grid.config().condition, config.condition);
}

/// `DGR-011`, J5.5: 256 filters and sorted columns pass, 257 do not; 100,000 values in all lists
/// together pass, one more does not. The old arrangement stays.
#[test]
fn dgr011_an_arrangement_above_a_limit_is_refused() {
    let filters = |count: usize| ViewConfig {
        filters: vec![filter("city", Filter::Present); count],
        ..ViewConfig::default()
    };
    let sorted = |count: usize| ViewConfig {
        sort: (0..count)
            .map(|at| sort(&format!("c{at}"), false))
            .collect(),
        ..ViewConfig::default()
    };
    let values = |count: i64| ViewConfig {
        filters: vec![
            filter("count", Filter::Is((0..50_000).map(int).collect())),
            filter("count", Filter::IsNot((50_000..count).map(int).collect())),
        ],
        ..ViewConfig::default()
    };
    filters(256).check().unwrap();
    sorted(256).check().unwrap();
    values(100_000).check().unwrap();
    for (config, name) in [
        (filters(257), "filters"),
        (sorted(257), "sort"),
        (values(100_001), "filter_values"),
    ] {
        assert_eq!(limit(config.check()), name);
        let mut grid = DataGridState::new("grid", order_columns());
        let kept = ViewConfig {
            search: "kept".into(),
            ..ViewConfig::default()
        };
        grid.set_config(kept.clone()).unwrap();
        assert_eq!(limit(grid.set_config(config)), name);
        assert_eq!(*grid.config(), kept);
    }
}

/// `DGR-011`: the search text and the `Contains` texts count together for `paragraph_effort`;
/// `document-viewer` names 490,000 English letters for one paragraph.
#[test]
fn dgr011_long_texts_count_together() {
    let config = |search: usize, contains: usize| ViewConfig {
        search: "a".repeat(search),
        filters: vec![filter("city", Filter::Contains("a".repeat(contains)))],
        ..ViewConfig::default()
    };
    config(200_000, 200_000).check().unwrap();
    assert_eq!(limit(config(300_000, 300_000).check()), "paragraph_effort");
}

/// `DGR-001`: the dates and instants of the catalog read ISO 8601 and RFC 3339.
#[test]
fn dgr001_dates_and_instants_are_read() {
    assert_eq!(
        Date::parse("2026-03-02").unwrap(),
        Date::new(2026, 3, 2).unwrap()
    );
    assert!(Date::parse("2026-02-30").is_none());
    let there = Instant::parse("2026-03-02T01:00:00+01:00").unwrap();
    assert_eq!(there, Instant::parse("2026-03-02T00:00:00Z").unwrap());
}
