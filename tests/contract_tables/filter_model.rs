//! `filter-groups@v1`, the model: `FLG-001` to `FLG-005`.

use rune_kit_extended::model::grid::{
    CONDITION_DEPTH, CONDITION_TESTS, CellValue, Condition, ConditionGroup, Filter, FilterSpec,
    ViewConfig, plan,
};
use rune_kit_extended::view::grid::DataGridState;

use crate::fixture::{code, dec, filter, id, int, order_columns, orders, sort, text};

pub fn test(column: &str, one: Filter) -> Condition {
    Condition::Test(filter(column, one))
}

fn city(name: &str) -> Condition {
    test("city", Filter::Is(vec![text(name)]))
}

fn rows(config: &ViewConfig) -> usize {
    plan(&orders(), &order_columns(), config).unwrap().count
}

fn with(condition: ConditionGroup) -> ViewConfig {
    ViewConfig {
        condition,
        ..ViewConfig::default()
    }
}

/// `FLG-001`: a group joins its parts by and or by or, groups inside too, and holds beside the
/// filters and the search.
#[test]
fn flg001_groups_join_by_and_and_or() {
    let draft = || test("note", Filter::Is(vec![text("draft")]));
    // Bonn: a and c; draft: a and d.
    assert_eq!(rows(&with(ConditionGroup::all([city("Bonn"), draft()]))), 1);
    assert_eq!(rows(&with(ConditionGroup::any([city("Bonn"), draft()]))), 3);
    // Aachen, or Berlin and draft: b, e and d.
    let inner = ConditionGroup::all([city("Berlin"), draft()]);
    let mixed = ConditionGroup::any([city("Aachen"), Condition::Group(inner)]);
    assert_eq!(rows(&with(mixed.clone())), 3);
    let config = ViewConfig {
        filters: vec![filter("amount", Filter::AtMost(dec("5.00")))],
        ..with(mixed.clone())
    };
    // Of these b with 4.60 and d with 5.00.
    assert_eq!(rows(&config), 2);
    let config = ViewConfig {
        search: "draft".to_owned(),
        ..with(mixed)
    };
    assert_eq!(rows(&config), 1);
}

/// `FLG-002`, J2.2: a group without a test says neither yes nor no.
#[test]
fn flg002_an_empty_group_has_no_say() {
    let empty = || Condition::Group(ConditionGroup::any([]));
    let hollow = || Condition::Group(ConditionGroup::all([empty(), empty()]));
    for none in [
        ConditionGroup::any([]),
        ConditionGroup::all([]),
        ConditionGroup::any([hollow()]),
    ] {
        assert!(none.is_empty());
        assert_eq!(rows(&with(none)), 6);
    }
    for group in [
        ConditionGroup::any([city("Bonn"), empty()]),
        ConditionGroup::all([city("Bonn"), hollow()]),
    ] {
        assert!(!group.is_empty());
        assert_eq!(rows(&with(group)), 2);
    }
}

/// `FLG-003`: `IsNot` and `NotContains` are the opposites, for a missing value too.
#[test]
fn flg003_the_opposites_are_exact() {
    let values = [
        CellValue::Missing,
        text(""),
        text("Bonn"),
        text("bonn"),
        int(3),
        dec("3.0"),
        CellValue::Boolean(true),
    ];
    let lists = [
        Vec::new(),
        vec![CellValue::Missing],
        vec![text("Bonn"), int(3)],
    ];
    for value in &values {
        for list in &lists {
            let (is, is_not) = (Filter::Is(list.clone()), Filter::IsNot(list.clone()));
            assert_ne!(
                is.accepts(value),
                is_not.accepts(value),
                "{value:?} {list:?}"
            );
        }
        for part in ["", "on", "3"] {
            let has = Filter::Contains(part.to_owned());
            let has_not = Filter::NotContains(part.to_owned());
            assert_ne!(
                has.accepts(value),
                has_not.accepts(value),
                "{value:?} {part}"
            );
        }
    }
    assert!(Filter::IsNot(vec![text("Bonn")]).accepts(&CellValue::Missing));
}

fn many(count: usize) -> Vec<Condition> {
    (0..count).map(|_| city("Bonn")).collect()
}

/// Groups inside each other, the outermost included, with one test in the innermost.
fn nested(depth: usize) -> ConditionGroup {
    (1..depth).fold(ConditionGroup::all([city("Bonn")]), |inner, _| {
        ConditionGroup::all([Condition::Group(inner)])
    })
}

/// `FLG-004`, J2.2: 100 parts, groups included, and 5 levels are the most.
#[test]
fn flg004_size_and_depth_are_limited() {
    assert_eq!((CONDITION_TESTS, CONDITION_DEPTH), (100, 5));
    ConditionGroup::all(many(100)).check().unwrap();
    assert_eq!(
        code(ConditionGroup::all(many(101)).check()),
        "limit_exceeded"
    );
    let with_group = |tests: usize| {
        let mut parts = many(tests);
        parts.push(Condition::Group(ConditionGroup::any(many(1))));
        ConditionGroup::all(parts)
    };
    // 98 tests, a group and the test in it.
    with_group(98).check().unwrap();
    assert_eq!(code(with_group(99).check()), "limit_exceeded");
    nested(5).check().unwrap();
    assert_eq!(code(nested(6).check()), "limit_exceeded");
}

/// `FLG-004`: the arrangement and the grid refuse such a condition and keep what they have.
#[test]
fn flg004_an_arrangement_with_too_much_is_refused() {
    for wrong in [ConditionGroup::any(many(101)), nested(6)] {
        let config = with(wrong);
        assert_eq!(code(config.check()), "limit_exceeded");
        let mut grid = DataGridState::new("grid", order_columns());
        let before = with(ConditionGroup::all(many(1)));
        grid.set_config(before.clone()).unwrap();
        assert_eq!(code(grid.set_config(config)), "limit_exceeded");
        assert!(grid.config().same_as(&before, &order_columns()));
    }
}

fn columns_of(group: &ConditionGroup) -> Vec<&str> {
    let all = group.tests();
    all.into_iter()
        .map(|one: &FilterSpec| one.column.as_str())
        .collect()
}

/// `FLG-005`, J2.2: what names a lost column is left out, with the groups that are empty then, and
/// the call says so.
#[test]
fn flg005_lost_columns_are_left_out() {
    let lost = || test("gone", Filter::Present);
    let inner = ConditionGroup::any([lost(), Condition::Group(ConditionGroup::all([lost()]))]);
    let config = ViewConfig {
        filters: vec![
            filter("gone", Filter::Present),
            filter("note", Filter::Present),
        ],
        sort: vec![sort("gone", false), sort("city", true)],
        group: vec![id("gone")],
        ..with(ConditionGroup::all([
            city("Bonn"),
            lost(),
            Condition::Group(inner),
        ]))
    };
    let known = |column: &rune_kit_extended::model::base::Id| column.as_str() != "gone";
    let (fitted, left_out) = config.fitted(known);
    assert!(left_out);
    assert_eq!(columns_of(&fitted.condition), ["city"]);
    assert_eq!(fitted.condition.parts.len(), 1, "no empty group is left");
    assert_eq!(
        (fitted.filters.len(), fitted.sort.len(), fitted.group.len()),
        (1, 1, 0)
    );
    let (again, left_out) = fitted.clone().fitted(known);
    assert!(!left_out && again.same_as(&fitted, &order_columns()));
}
