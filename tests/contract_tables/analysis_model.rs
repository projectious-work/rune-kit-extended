//! `grid-analysis@v1`: folded groups and the history of edits, without a window.

use std::collections::BTreeSet;

use rune_kit_extended::model::base::Applied;
use rune_kit_extended::model::grid::{
    Blocked, CellChange, CellValue, Conflict, Direction, EditHistory, Filter, GroupPath, PlanRow,
    RowPlan, ViewConfig, plan, shown,
};

use crate::fixture::{Rows, change, dec, filter, id, ids, int, order_columns, orders, sort, text};

fn grouped(rows: &Rows, by: &[&str]) -> RowPlan {
    let config = ViewConfig {
        group: ids(by),
        ..ViewConfig::default()
    };
    plan(rows, &order_columns(), &config).unwrap()
}

fn city(name: &str) -> GroupPath {
    GroupPath::new([(id("city"), text(name))])
}

/// `GRA-001`: a group is its path of columns and values, also the one of its outer groups.
#[test]
fn gra001_a_group_is_its_path() {
    let plan = grouped(&orders(), &["city", "note"]);
    let paths = GroupPath::of(&plan);
    let lines = plan.rows.iter();
    let lines = lines
        .filter(|one| matches!(one, PlanRow::Group { .. }))
        .count();
    assert_eq!(paths.len(), lines);
    // Three cities, and two notes in each of them.
    assert_eq!(paths.len(), 9);
    let different: BTreeSet<_> = paths.iter().cloned().collect();
    assert_eq!(different.len(), 9, "draft in Bonn is not draft in Berlin");
    let inner = GroupPath::new([(id("city"), text("Bonn")), (id("note"), text("draft"))]);
    assert!(paths.contains(&inner));
    assert_eq!(
        inner.levels(),
        [(id("city"), text("Bonn")), (id("note"), text("draft"))]
    );
}

/// `GRA-001`: values that the plan groups together, such as 2 and 2.0, give one identity.
#[test]
fn gra001_equal_values_give_one_identity() {
    let mut rows = orders();
    rows.all[0].1[2] = int(2);
    rows.all[1].1[2] = dec("2.0");
    let paths = GroupPath::of(&grouped(&rows, &["amount"]));
    let of = |value: CellValue| GroupPath::new([(id("amount"), value)]);
    assert_eq!(of(int(2)), of(dec("2.0")));
    assert_eq!(paths.iter().filter(|one| **one == of(int(2))).count(), 1);
}

/// `GRA-002`, `GRA-004`: a folded group shows its own line only; the plan keeps every number.
#[test]
fn gra002_a_folded_group_hides_its_rows_and_inner_groups() {
    let plan = grouped(&orders(), &["city", "note"]);
    assert_eq!(
        shown(&plan, &BTreeSet::new()),
        (0..plan.rows.len()).collect::<Vec<_>>()
    );
    let folded = BTreeSet::from([city("Bonn")]);
    let left: Vec<_> = shown(&plan, &folded)
        .into_iter()
        .map(|at| &plan.rows[at])
        .collect();
    // Bonn has two inner groups and two rows.
    assert_eq!(left.len(), plan.rows.len() - 4);
    assert!(left.iter().any(|one| matches!(one,
        PlanRow::Group { value, count: 2, depth: 0, .. } if *value == text("Bonn"))));
    assert!(
        !left
            .iter()
            .any(|one| matches!(one, PlanRow::Data { row: 0 | 2 }))
    );
}

/// `GRA-002`, J1.2: sorting, filtering and new data leave the same path, so it stays folded.
#[test]
fn gra002_a_group_stays_folded_in_another_plan() {
    let config = ViewConfig {
        group: ids(&["city"]),
        sort: vec![sort("city", true)],
        filters: vec![filter("amount", Filter::AtLeast(int(5)))],
        ..ViewConfig::default()
    };
    let mut rows = orders();
    rows.all.remove(3);
    let plan = plan(&rows, &order_columns(), &config).unwrap();
    let left = shown(&plan, &BTreeSet::from([city("Bonn")]));
    let hidden: Vec<_> = (0..plan.rows.len())
        .filter(|at| !left.contains(at))
        .collect();
    assert_eq!(hidden.len(), 1);
    assert_eq!(plan.rows[hidden[0]], PlanRow::Data { row: 0 });
}

/// A host that changes the amount of a row and records it.
fn edit(rows: &mut Rows, history: &mut EditHistory, row: &str, to: &str) -> Vec<CellChange> {
    let changes = vec![change(row, "amount", rows.at(row, "amount"), dec(to))];
    rows.apply(&changes);
    history.accepted(changes.clone());
    changes
}

/// `GRA-030`, `GRA-032`, `GRA-034`, J4.1: undo proposes the way back, redo the way forth; a
/// proposal changes nothing before the host accepts it.
#[test]
fn gra032_undo_and_redo_are_proposals() {
    let (mut rows, mut history) = (orders(), EditHistory::new(10));
    let first = edit(&mut rows, &mut history, "a", "1.0");
    let second = edit(&mut rows, &mut history, "a", "2.0");
    let back = history.undo(&rows).unwrap();
    assert_eq!(back.direction, Direction::Undo);
    assert_eq!(
        back.changes,
        [change("a", "amount", dec("2.0"), dec("1.0"))]
    );
    assert_eq!(
        (history.undo_len(), history.redo_len()),
        (2, 0),
        "proposing changes nothing"
    );
    assert_eq!(rows.at("a", "amount"), dec("2.0"));
    rows.apply(&back.changes);
    assert_eq!(history.accept(&back), Applied::Accepted);
    assert_eq!((history.undo_len(), history.redo_len()), (1, 1));
    let forth = history.redo(&rows).unwrap();
    assert_eq!(
        (forth.direction, &forth.changes),
        (Direction::Redo, &second)
    );
    rows.apply(&forth.changes);
    assert_eq!(history.accept(&forth), Applied::Accepted);
    assert_eq!((history.undo_len(), history.redo_len()), (2, 0));
    assert_eq!(first[0].after, dec("1.0"));
}

/// `GRA-030`: a list of changes is one step, and a new one drops the steps to redo.
#[test]
fn gra030_a_list_is_one_step_and_drops_the_redo() {
    let (mut rows, mut history) = (orders(), EditHistory::default());
    let both = vec![
        change("a", "amount", dec("10.00"), dec("1")),
        change("b", "amount", dec("4.60"), dec("2")),
    ];
    rows.apply(&both);
    history.accepted(both);
    assert_eq!(history.undo_len(), 1);
    let back = history.undo(&rows).unwrap();
    assert_eq!(back.changes.len(), 2);
    rows.apply(&back.changes);
    assert_eq!(history.accept(&back), Applied::Accepted);
    assert_eq!(history.redo_len(), 1);
    assert_eq!(
        (rows.at("a", "amount"), rows.at("b", "amount")),
        (dec("10.00"), dec("4.60"))
    );
    edit(&mut rows, &mut history, "d", "9");
    assert_eq!((history.undo_len(), history.redo_len()), (1, 0));
}

/// `GRA-030`: a step that changed one cell twice goes back to the first value.
#[test]
fn gra032_a_step_with_one_cell_twice_goes_all_the_way_back() {
    let (mut rows, mut history) = (orders(), EditHistory::default());
    let twice = vec![
        change("a", "count", int(3), int(4)),
        change("a", "count", int(4), int(5)),
    ];
    rows.apply(&twice);
    history.accepted(twice);
    let back = history.undo(&rows).unwrap();
    rows.apply(&back.changes);
    assert_eq!(rows.at("a", "count"), int(3));
}

/// `GRA-031`, J4.2: at most the limit is kept, and the oldest step goes; 100 is the default.
#[test]
fn gra031_the_oldest_step_goes() {
    let (mut rows, mut history) = (orders(), EditHistory::new(2));
    for to in ["1", "2", "3"] {
        edit(&mut rows, &mut history, "a", to);
    }
    assert_eq!(history.undo_len(), 2);
    for expected in ["2", "1"] {
        let back = history.undo(&rows).unwrap();
        rows.apply(&back.changes);
        assert_eq!(history.accept(&back), Applied::Accepted);
        assert_eq!(rows.at("a", "amount"), dec(expected));
    }
    assert_eq!(history.undo(&rows).unwrap_err(), Blocked::Empty);
    let mut history = EditHistory::default();
    for at in 0..101 {
        edit(&mut rows, &mut history, "a", &at.to_string());
    }
    assert_eq!(history.undo_len(), 100);
}

/// `GRA-033`, J4.2: a cell that the host changed since, or a row that is gone, is named and there
/// is no proposal; the host can drop the step and reach the older one.
#[test]
fn gra033_a_conflict_is_named() {
    let (mut rows, mut history) = (orders(), EditHistory::default());
    edit(&mut rows, &mut history, "b", "1");
    let both = vec![
        change("a", "amount", dec("10.00"), dec("7")),
        change("d", "amount", dec("5.00"), dec("8")),
        change("e", "amount", dec("20.00"), dec("9")),
    ];
    rows.apply(&both);
    history.accepted(both);
    rows.apply(&[change("a", "amount", dec("7"), dec("7.5"))]);
    rows.all.retain(|(row, _)| row.as_str() != "d");
    let Blocked::Changed(mut all) = history.undo(&rows).unwrap_err() else {
        panic!("the step is there");
    };
    all.sort_by_key(|one| one.row.as_str().to_owned());
    let conflict = |row: &str, expected: &str, found: Option<&str>| Conflict {
        row: id(row),
        column: id("amount"),
        expected: dec(expected),
        found: found.map(dec),
    };
    assert_eq!(
        all,
        [conflict("a", "7", Some("7.5")), conflict("d", "8", None)]
    );
    assert_eq!(history.undo_len(), 2);
    history.discard(Direction::Undo);
    let back = history.undo(&rows).unwrap();
    assert_eq!(back.changes, [change("b", "amount", dec("1"), dec("4.60"))]);
}

/// `GRA-034`: a proposal that is no longer the latest is `Stale`.
#[test]
fn gra034_an_old_proposal_is_stale() {
    let (mut rows, mut history) = (orders(), EditHistory::default());
    edit(&mut rows, &mut history, "a", "1");
    let old = history.undo(&rows).unwrap();
    edit(&mut rows, &mut history, "b", "2");
    assert_eq!(history.accept(&old), Applied::Stale);
    assert_eq!((history.undo_len(), history.redo_len()), (2, 0));
    history.clear();
    assert_eq!((history.undo_len(), history.redo_len()), (0, 0));
    assert_eq!(history.redo(&rows).unwrap_err(), Blocked::Empty);
}
