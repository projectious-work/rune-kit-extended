use super::*;
use crate::model::grid::{ColumnView, Decimal, Filter, FilterSpec, Finite, SortSpec};
use std::sync::Arc;

struct Rows(Vec<(Id, Vec<CellValue>)>);

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn id(&self, row: usize) -> &Id {
        &self.0[row].0
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        let at = ["city", "amount", "note"]
            .iter()
            .position(|c| *c == column.as_str());
        at.map_or(CellValue::Missing, |i| self.0[row].1[i].clone())
    }
}

fn text(value: &str) -> CellValue {
    CellValue::Text(value.into())
}

fn money(value: &str) -> CellValue {
    Decimal::parse(value).map_or(CellValue::Missing, CellValue::Decimal)
}

fn source() -> Rows {
    let rows = [
        ("Berlin", "10.00", "lamp"),
        ("Bonn", "9.99", "Berta"),
        ("Berlin", "-", "chair"),
        ("Bonn", "10", "table"),
        ("Aachen", "0.10", "lamp"),
        ("Berlin", "0.2", "amber"),
    ];
    let rows = rows.iter().enumerate();
    Rows(
        rows.map(|(i, (c, a, n))| (Id::new(format!("r{i}")), vec![text(c), money(a), text(n)]))
            .collect(),
    )
}

fn columns() -> Vec<ColumnSpec> {
    let column = |id: &str, aggregate| ColumnSpec {
        id: Id::new(id),
        title: id.into(),
        width: 100.0,
        editor: None,
        aggregate,
    };
    vec![
        column("city", None),
        column("amount", Some(Aggregate::Sum)),
        column("note", None),
    ]
}

fn sort(column: &str, descending: bool) -> SortSpec {
    SortSpec {
        column: Id::new(column),
        descending,
    }
}

fn filter(column: &str, filter: Filter) -> FilterSpec {
    FilterSpec {
        column: Id::new(column),
        filter,
    }
}

fn order(config: &ViewConfig) -> Vec<usize> {
    let plan = plan(&source(), &columns(), config).unwrap();
    let data = plan.rows.iter().filter_map(|r| match r {
        PlanRow::Data { row } => Some(*row),
        PlanRow::Group { .. } => None,
    });
    data.collect()
}

fn filtered(filters: Vec<FilterSpec>) -> Vec<usize> {
    order(&ViewConfig {
        filters,
        ..ViewConfig::default()
    })
}

#[test]
fn dgr002_later_columns_decide_ties_and_missing_is_last() {
    let by = |sort| {
        order(&ViewConfig {
            sort,
            ..ViewConfig::default()
        })
    };
    assert_eq!(by(vec![]), [0, 1, 2, 3, 4, 5]);
    assert_eq!(
        by(vec![sort("city", false), sort("amount", true)]),
        [4, 0, 5, 2, 3, 1]
    );
    assert_eq!(by(vec![sort("amount", false)]), [4, 5, 1, 0, 3, 2]);
    // 10.00 and 10 are equal, so the order of the source stays in both directions.
    assert_eq!(by(vec![sort("amount", true)]), [0, 3, 1, 5, 4, 2]);
}

#[test]
fn dgr004_filters_and_search_combine() {
    assert_eq!(
        filtered(vec![filter("amount", Filter::Is(vec![money("10.0")]))]),
        [0, 3]
    );
    assert_eq!(
        filtered(vec![filter(
            "amount",
            Filter::AtLeast(CellValue::Integer(1))
        )]),
        [0, 1, 3]
    );
    assert_eq!(
        filtered(vec![filter("amount", Filter::AtMost(money("0.2")))]),
        [4, 5]
    );
    // A text is neither larger nor smaller than a number.
    assert!(filtered(vec![filter("city", Filter::AtLeast(CellValue::Integer(1)))]).is_empty());
    assert_eq!(filtered(vec![filter("amount", Filter::Missing)]), [2]);
    assert_eq!(
        filtered(vec![filter("amount", Filter::Is(vec![CellValue::Missing]))]),
        [2]
    );
    assert_eq!(
        filtered(vec![filter("amount", Filter::Contains(String::new()))]).len(),
        5
    );
    assert_eq!(
        filtered(vec![filter("note", Filter::Contains("LAM".into()))]),
        [0, 4]
    );
    let long = Arc::new(|v: &CellValue| v.to_string().len() > 4);
    assert_eq!(
        filtered(vec![filter("note", Filter::Custom("long".into(), long))]),
        [1, 2, 3, 5]
    );
    let mut config = ViewConfig {
        search: "BER".into(),
        ..ViewConfig::default()
    };
    assert_eq!(order(&config), [0, 1, 2, 5]);
    config.filters = vec![
        filter("amount", Filter::Present),
        filter("city", Filter::Contains("b".into())),
    ];
    assert_eq!(order(&config), [0, 1, 5]);
    // A hidden column is not searched.
    let hidden = ColumnView {
        id: Id::new("city"),
        visible: false,
        width: 1.0,
        frozen: false,
    };
    config.columns = vec![hidden];
    assert_eq!(order(&config), [1, 5]);
}

#[test]
fn dgr005_groups_carry_counts_and_exact_sums() {
    let config = ViewConfig {
        group: vec![Id::new("city"), Id::new("note")],
        sort: vec![sort("city", true)],
        ..ViewConfig::default()
    };
    let plan = plan(&source(), &columns(), &config).unwrap();
    let lines: Vec<String> = plan
        .rows
        .iter()
        .map(|row| match row {
            PlanRow::Data { row } => format!("{row}"),
            PlanRow::Group {
                depth,
                value,
                count,
                aggregates,
                ..
            } => {
                format!("{depth} {value} {count} {}", aggregates[0].1)
            }
        })
        .collect();
    assert_eq!(
        lines,
        [
            "0 Bonn 2 19.99",
            "1 Berta 1 9.99",
            "1",
            "1 table 1 10",
            "3",
            "0 Berlin 3 10.20",
            "1 amber 1 0.2",
            "5",
            "1 chair 1 ",
            "2",
            "1 lamp 1 10.00",
            "0",
            "0 Aachen 1 0.10",
            "1 lamp 1 0.10",
            "4",
        ]
    );
    assert_eq!(plan.count, 6);
    assert_eq!(plan.totals, [(Id::new("amount"), money("30.29"))]);
}

#[test]
fn dgr006_facets_ignore_the_filter_of_their_own_column() {
    let config = ViewConfig {
        filters: vec![
            filter("city", Filter::Is(vec![text("Bonn")])),
            filter("amount", Filter::Present),
        ],
        ..ViewConfig::default()
    };
    let of = |column: &str| {
        let all = facets(&source(), &columns(), &config, &Id::new(column)).unwrap();
        all.iter()
            .map(|f| format!("{} {}", f.value, f.count))
            .collect::<Vec<_>>()
    };
    assert_eq!(of("city"), ["Aachen 1", "Berlin 2", "Bonn 2"]);
    assert_eq!(of("amount"), ["9.99 1", "10 1"]);
}

#[test]
fn dgr007_identities_are_checked() {
    let ok = ViewConfig::default();
    let mut twice = source();
    twice.0[3].0 = Id::new("r1");
    assert_eq!(
        plan(&twice, &columns(), &ok),
        Err(ModelError::DuplicateId { id: Id::new("r1") })
    );
    let mut cols = columns();
    cols.push(cols[0].clone());
    assert_eq!(
        plan(&source(), &cols, &ok),
        Err(ModelError::DuplicateId {
            id: Id::new("city")
        })
    );
    let id = || Id::new("x");
    let view = ColumnView {
        id: id(),
        visible: true,
        width: 1.0,
        frozen: false,
    };
    for config in [
        ViewConfig {
            sort: vec![sort("x", false)],
            ..ok.clone()
        },
        ViewConfig {
            filters: vec![filter("x", Filter::Missing)],
            ..ok.clone()
        },
        ViewConfig {
            group: vec![id()],
            ..ok.clone()
        },
        ViewConfig {
            columns: vec![view],
            ..ok.clone()
        },
    ] {
        assert_eq!(
            plan(&source(), &columns(), &config),
            Err(ModelError::UnknownId { id: id() })
        );
    }
    assert_eq!(
        facets(&source(), &columns(), &ok, &id()),
        Err(ModelError::UnknownId { id: id() })
    );
    assert_eq!(plan(&Rows(vec![]), &columns(), &ok).unwrap().count, 0);
}

#[test]
fn dgr003_aggregates_are_exact_or_an_error() {
    let float = |v| CellValue::Float(Finite::new(v).unwrap());
    let int = CellValue::Integer;
    let top = CellValue::Decimal(Decimal::new(i128::MAX, 0).unwrap());
    let sum = |values: &[CellValue]| Aggregate::Sum.of(values);
    assert_eq!(sum(&[int(2), CellValue::Missing, int(3)]), Ok(int(5)));
    assert_eq!(
        sum(&[int(i64::MAX), int(1)]),
        Ok(money("9223372036854775808"))
    );
    assert_eq!(sum(&[int(1), money("0.50")]), Ok(money("1.50")));
    assert_eq!(sum(&[top, int(1)]), Err(ModelError::Overflow));
    assert_eq!(
        sum(&[float(f64::MAX), float(f64::MAX)]),
        Err(ModelError::Overflow)
    );
    assert_eq!(sum(&[float(0.5), float(0.25)]), Ok(float(0.75)));
    for none in [
        vec![],
        vec![CellValue::Missing],
        vec![text("a")],
        vec![int(1), float(1.0)],
    ] {
        assert_eq!(sum(&none), Ok(CellValue::Missing), "{none:?}");
        assert_eq!(Aggregate::Mean.of(&none), Ok(CellValue::Missing));
    }
    let some = [int(3), CellValue::Missing, money("0.5"), int(1)];
    assert_eq!(Aggregate::Count.of(&some), Ok(int(3)));
    assert_eq!(Aggregate::Min.of(&some), Ok(money("0.5")));
    assert_eq!(Aggregate::Max.of(&some), Ok(int(3)));
    assert_eq!(Aggregate::Mean.of(&some), Ok(float(1.5)));
}
