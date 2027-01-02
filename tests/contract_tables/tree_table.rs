//! `tree-table@v1`: rows that stand below other rows.

use std::collections::BTreeSet;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::grid::{
    Aggregate, CellValue, ColumnSpec, Editor, Filter, TREE_DEPTH, TreePlan, ViewConfig, plan_tree,
    shown_rows,
};
use rune_kit_extended::rune::{Key, Mods};
use rune_kit_extended::view::grid::{DataGridEvent, DataGridState};

use crate::fixture::{
    App, Rows, Window, code, column, dec, edits, filter, id, ids, int, middle, open, sort, text,
};

/// Build (Walls 20.00, Roof 7.50) and Plan, which has the amount 99.00 of its own (Sketch 10.00 with
/// Measure 1.00 below it, Permit 4.60).
pub fn tasks() -> Rows {
    let all = [
        ("build", "", "Build", CellValue::Missing),
        ("walls", "build", "Walls", dec("20.00")),
        ("roof", "build", "Roof", dec("7.50")),
        ("plan", "", "Plan", dec("99.00")),
        ("sketch", "plan", "Sketch", dec("10.00")),
        ("measure", "sketch", "Measure", dec("1.00")),
        ("permit", "plan", "Permit", dec("4.60")),
    ];
    Rows {
        columns: ids(&["task", "amount"]),
        all: all
            .iter()
            .map(|(row, _, name, amount)| (id(row), vec![text(name), amount.clone()]))
            .collect(),
        above: all
            .iter()
            .map(|(_, above, ..)| (!above.is_empty()).then(|| id(above)))
            .collect(),
    }
}

/// The task cannot be edited, the amount can and has a sum.
pub fn task_columns() -> Vec<ColumnSpec> {
    let mut amount = column("amount", "Amount", 140.0, Some(Editor::Decimal));
    amount.aggregate = Some(Aggregate::Sum);
    vec![column("task", "Task", 260.0, None), amount]
}

fn planned(config: &ViewConfig) -> (Rows, TreePlan) {
    let source = tasks();
    let plan = plan_tree(&source, &task_columns(), config).unwrap();
    (source, plan)
}

fn names(source: &Rows, plan: &TreePlan) -> Vec<String> {
    let all = plan.rows.iter();
    all.map(|one| source.all[one.row].0.as_str().to_owned())
        .collect()
}

fn searched(words: &str) -> ViewConfig {
    ViewConfig {
        search: words.to_owned(),
        ..ViewConfig::default()
    }
}

fn total(plan: &TreePlan) -> &CellValue {
    let found = plan
        .totals
        .iter()
        .find(|(column, _)| *column == id("amount"));
    &found.expect("a total").1
}

/// `TRT-001`, J1.1: rows are sorted below their own row only.
#[test]
fn trt001_rows_are_sorted_below_their_row() {
    let config = ViewConfig {
        sort: vec![sort("task", false)],
        ..ViewConfig::default()
    };
    let (source, plan) = planned(&config);
    let expected = [
        "build", "roof", "walls", "plan", "permit", "sketch", "measure",
    ];
    assert_eq!(names(&source, &plan), expected);
    let depths: Vec<_> = plan
        .rows
        .iter()
        .map(|one| one.depth - plan.rows[0].depth)
        .collect();
    assert_eq!(depths, [0, 1, 1, 0, 1, 1, 2]);
    let config = ViewConfig {
        sort: vec![sort("task", true)],
        ..ViewConfig::default()
    };
    let (source, plan) = planned(&config);
    let expected = [
        "plan", "sketch", "measure", "permit", "build", "walls", "roof",
    ];
    assert_eq!(names(&source, &plan), expected);
}

/// `TRT-002`, J1.2: a hit keeps the rows above and below it; the rows above are context only, are
/// not counted and not added up.
#[test]
fn trt002_a_hit_keeps_its_place() {
    let (source, plan) = planned(&searched("Permit"));
    assert_eq!(names(&source, &plan), ["plan", "permit"]);
    let context: Vec<_> = plan.rows.iter().map(|one| one.context).collect();
    assert_eq!(context, [true, false]);
    assert_eq!(plan.count, 1);
    assert_eq!(*total(&plan), dec("4.60"));
    let (source, plan) = planned(&searched("Measure"));
    assert_eq!(names(&source, &plan), ["plan", "sketch", "measure"]);
    assert_eq!(plan.rows.iter().filter(|one| one.context).count(), 2);
    // Sketch is the hit, Measure is below it.
    let (source, plan) = planned(&searched("Sketch"));
    assert_eq!(names(&source, &plan), ["plan", "sketch", "measure"]);
    let context: Vec<_> = plan.rows.iter().map(|one| one.context).collect();
    assert_eq!(context, [true, false, false]);
    // 10.00 + 1.00
    assert_eq!(*total(&plan), dec("11.00"));
    // 20.00 + 7.50 + 99.00 + 10.00 + 1.00 + 4.60
    let (_, plan) = planned(&ViewConfig::default());
    assert_eq!((plan.count, total(&plan)), (7, &dec("142.10")));
}

/// `TRT-002`: a filter and a condition keep rows as a search does.
#[test]
fn trt002_filters_and_conditions_keep_places_too() {
    use rune_kit_extended::model::grid::{Condition, ConditionGroup};
    let small = filter("amount", Filter::AtMost(dec("4.60")));
    let by_filter = ViewConfig {
        filters: vec![small.clone()],
        ..ViewConfig::default()
    };
    let by_condition = ViewConfig {
        condition: ConditionGroup::all([Condition::Test(small)]),
        ..ViewConfig::default()
    };
    for config in [by_filter, by_condition] {
        let (source, plan) = planned(&config);
        assert_eq!(
            names(&source, &plan),
            ["plan", "sketch", "measure", "permit"]
        );
        assert_eq!(plan.count, 2);
        // 1.00 + 4.60
        assert_eq!(*total(&plan), dec("5.60"));
    }
}

/// `TRT-003`: a closed row hides every row below it; a row of the context is open.
#[test]
fn trt003_a_closed_row_hides_what_is_below() {
    let closed = BTreeSet::from([id("plan")]);
    let (source, plan) = planned(&ViewConfig::default());
    let shown = |source: &Rows, plan: &TreePlan| -> Vec<String> {
        let places = shown_rows(&plan.rows, source, &closed);
        let all = names(source, plan);
        places.into_iter().map(|at| all[at].clone()).collect()
    };
    assert_eq!(shown(&source, &plan), ["build", "walls", "roof", "plan"]);
    let (source, plan) = planned(&searched("Permit"));
    assert_eq!(shown(&source, &plan), ["plan", "permit"]);
}

/// Rows that are all below each other.
fn chain(length: usize) -> Rows {
    Rows {
        columns: ids(&["task", "amount"]),
        all: (0..length)
            .map(|at| (id(&format!("t{at}")), vec![text("Task"), int(1)]))
            .collect(),
        above: (0..length)
            .map(|at| at.checked_sub(1).map(|above| id(&format!("t{above}"))))
            .collect(),
    }
}

fn plan_of(source: &Rows) -> Result<TreePlan, ModelError> {
    plan_tree(source, &task_columns(), &ViewConfig::default())
}

/// `TRT-004`: a row above that does not exist, and a circle with the rows that are in it.
#[test]
fn trt004_wrong_rows_above_are_refused() {
    let mut source = tasks();
    source.above[1] = Some(id("nowhere"));
    assert_eq!(code(plan_of(&source)), "unknown_id");
    let mut source = tasks();
    // Plan stands below Measure, which stands below Sketch and Plan.
    source.above[3] = Some(id("measure"));
    let refused = plan_of(&source).unwrap_err();
    assert_eq!(refused.code(), "dependency_cycle");
    let ModelError::DependencyCycle { ids: mut found } = refused else {
        panic!("{refused:?}");
    };
    found.sort();
    found.dedup();
    assert_eq!(found, ids(&["measure", "plan", "sketch"]));
    let mut source = tasks();
    source.above[0] = Some(id("build"));
    assert_eq!(
        code(plan_of(&source)),
        "dependency_cycle",
        "a row above itself"
    );
}

/// `TRT-004`, J2.2: 64 rows below each other are planned, one more level is refused; 20,000 rows
/// below one row are planned.
#[test]
fn trt004_the_depth_is_limited() {
    assert_eq!(TREE_DEPTH, 64);
    let plan = plan_of(&chain(64)).unwrap();
    assert_eq!(plan.rows.len(), 64);
    assert_eq!(code(plan_of(&chain(65))), "limit_exceeded");
    let mut wide = chain(1);
    for at in 1..=20_000 {
        wide.all
            .push((id(&format!("t{at}")), vec![text("Task"), int(1)]));
        wide.above.push(Some(id("t0")));
    }
    let plan = plan_of(&wide).unwrap();
    assert_eq!((plan.rows.len(), plan.count), (20_001, 20_001));
    assert_eq!(*total(&plan), int(20_001));
}

/// `TRT-005`, J1.4: a row with others below it carries their sums, of those that pass.
#[test]
fn trt005_rows_carry_the_sums_of_what_is_below() {
    let sum = |config: &ViewConfig, row: &str| {
        let (source, plan) = planned(config);
        let at = names(&source, &plan)
            .iter()
            .position(|one| one == row)
            .unwrap();
        let sums = &plan.rows[at].sums;
        sums.iter()
            .find(|(one, _)| *one == id("amount"))
            .map(|one| one.1.clone())
    };
    let all = ViewConfig::default();
    assert_eq!(sum(&all, "build"), Some(dec("27.50")));
    // 10.00 + 1.00 + 4.60; Measure is below Plan too.
    assert_eq!(sum(&all, "plan"), Some(dec("15.60")));
    assert_eq!(sum(&all, "sketch"), Some(dec("1.00")));
    assert_eq!(sum(&searched("Permit"), "plan"), Some(dec("4.60")));
    let (_, plan) = planned(&all);
    let below: Vec<_> = plan.rows.iter().map(|one| one.below > 0).collect();
    assert_eq!(below, [true, false, false, true, true, false, false]);
}

/// A window with the tasks.
pub fn open_tasks() -> Window<Rows> {
    open(App::new(
        DataGridState::new("grid", task_columns()).tree(),
        tasks(),
    ))
}

fn closings(window: &mut Window<Rows>) -> Vec<Vec<Id>> {
    let events = window.events();
    let all = events.into_iter().filter_map(|one| match one {
        DataGridEvent::ClosedRowsChanged(rows) => Some(rows),
        _ => None,
    });
    all.collect()
}

fn press_sign(window: &mut Window<Rows>, row: &str) {
    let sign = window.chevron_in(window.row(row).unwrap().rect);
    window.press_at(middle(sign.rect));
}

/// `TRT-005`: a row without a value of its own shows the sum, one with a value shows that.
#[test]
fn trt005_a_value_of_its_own_wins() {
    let window = open_tasks();
    assert!(window.written("build", "Amount").contains("27.50"));
    let plan = window.written("plan", "Amount");
    assert!(plan.contains("99.00") && !plan.contains("15.60"), "{plan}");
}

/// `TRT-010`, J1.3: the sign, the arrow keys and Enter open and close a row, with one event each.
#[test]
fn trt010_rows_open_and_close() {
    let mut window = open_tasks();
    press_sign(&mut window, "build");
    assert_eq!(closings(&mut window), [ids(&["build"])]);
    assert_eq!(
        window.shown(),
        ["build", "plan", "sketch", "measure", "permit"]
    );
    press_sign(&mut window, "plan");
    let mut all = closings(&mut window);
    assert_eq!(all.len(), 1);
    all[0].sort();
    assert_eq!(all[0], ids(&["build", "plan"]), "all closed rows");
    window.press_cell("build", "Task");
    window.events();
    window.key(Key::Right);
    assert_eq!(closings(&mut window), [ids(&["plan"])]);
    window.key(Key::Right);
    assert!(closings(&mut window).is_empty(), "it is open already");
    assert_eq!(
        window.cursor().unwrap().1,
        "amount",
        "on to the next column"
    );
    window.press_cell("roof", "Task");
    window.key(Key::Left);
    assert!(closings(&mut window).is_empty());
    assert_eq!(
        window.cursor(),
        Some(("build".into(), "task".into())),
        "the row above"
    );
    window.key(Key::Left);
    assert_eq!(closings(&mut window).len(), 1);
    window.key(Key::Enter);
    assert_eq!(closings(&mut window), [ids(&["plan"])]);
    window.key(Key::Enter);
    assert_eq!(closings(&mut window).len(), 1);
}

/// `TRT-011`, J1.3: when the row of the cursor goes, the cursor and the one selected row are the
/// row that was closed.
#[test]
fn trt011_the_cursor_goes_to_the_closed_row() {
    let mut window = open_tasks();
    window.press_cell("measure", "Task");
    assert_eq!(window.selection(), ["measure"]);
    // By the host: a press in the row of *plan* could choose it by itself.
    window.host(|app| app.grid.set_closed_rows([id("plan")]));
    assert_eq!(window.cursor().map(|one| one.0).as_deref(), Some("plan"));
    assert_eq!(window.selection(), ["plan"]);
}

/// `TRT-011`: several selected rows stay selected, and there is no cursor.
#[test]
fn trt011_several_selected_rows_stay_selected() {
    let mut window = open_tasks();
    window.press_cell("walls", "Task");
    window.key_with(Key::Down, Mods::SHIFT);
    assert_eq!(window.selection(), ["roof", "walls"]);
    window.host(|app| app.grid.set_closed_rows([id("build")]));
    assert_eq!(window.selection(), ["roof", "walls"]);
    assert_eq!(window.cursor(), None);
}

/// `TRT-011`: an open editor in a row that goes closes without a change.
#[test]
fn trt011_an_open_editor_closes_without_a_change() {
    let mut window = open_tasks();
    window.edit_cell("walls", "Amount");
    assert!(window.editor().is_some());
    window.replace("77");
    window.host(|app| app.grid.set_closed_rows([id("build")]));
    assert!(window.editor().is_none());
    assert!(edits(&window.events()).is_empty());
    window.host(|app| app.grid.set_closed_rows([]));
    assert_eq!(window.written("walls", "Amount"), "20.00");
}

/// `TRT-012`: assistive technology gets the depth of a row and whether it is open.
#[test]
fn trt012_rows_carry_depth_and_state() {
    let mut window = open_tasks();
    window.host(|app| app.grid.set_closed_rows([id("build")]));
    let rows = window.nodes_of("row");
    let levels: Vec<_> = rows
        .iter()
        .filter_map(|one| one["level"].as_u64())
        .collect();
    // Build, Plan, Sketch, Measure and Permit.
    assert_eq!(levels.len(), 5, "{rows:#?}");
    let depths: Vec<_> = levels.iter().map(|one| one - levels[0]).collect();
    assert_eq!(depths, [0, 0, 1, 2, 1]);
    for (row, expected) in [
        ("build", Some(false)),
        ("plan", Some(true)),
        ("measure", None),
    ] {
        assert_eq!(window.row(row).unwrap().expanded, expected, "{row}");
    }
}

/// `TRT-013`: a closed row stays closed through sorting, a search and new data; the host closes
/// and opens without an event.
#[test]
fn trt013_closed_rows_stay_closed() {
    let mut window = open_tasks();
    window.host(|app| app.grid.set_closed_rows([id("build")]));
    assert!(window.events().is_empty());
    window.host(|app| {
        app.rows
            .all
            .push((id("garden"), vec![text("Garden"), int(1)]));
        app.rows.above.push(Some(id("build")));
        let config = ViewConfig {
            sort: vec![sort("task", true)],
            ..ViewConfig::default()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
    });
    assert_eq!(
        window.shown(),
        ["plan", "sketch", "measure", "permit", "build"]
    );
    window.host(|app| {
        app.grid.set_config(searched("Permit")).unwrap();
        app.refresh();
    });
    assert_eq!(window.shown(), ["plan", "permit"]);
    window.host(|app| {
        app.grid.set_config(ViewConfig::default()).unwrap();
        app.refresh();
    });
    assert_eq!(window.app().grid.closed_rows(), ids(&["build"]));
    assert!(window.row("walls").is_none() && window.row("garden").is_none());
    window.host(|app| app.grid.set_closed_rows([]));
    assert!(window.row("walls").is_some());
    assert!(window.events().is_empty());
}

/// `TRT-002`, J1.2: in the window, a row that is only context is quieter than a hit.
#[test]
fn trt002_context_is_written_in_quiet_text() {
    let mut window = open_tasks();
    let before = ink_of(&mut window, "plan");
    window.host(|app| {
        app.grid.set_config(searched("Permit")).unwrap();
        app.refresh();
    });
    let after = ink_of(&mut window, "plan");
    assert!(after < before, "{before} {after}");
}

/// How strong the strongest sign of the task stands out from its ground.
fn ink_of(window: &mut Window<Rows>, row: &str) -> u8 {
    let name = window.elements().into_iter().find(|one| {
        one.text.as_deref() == Some("Plan") && one.rect[1] >= window.row(row).unwrap().rect[1] - 1.0
    });
    let rect = name.expect("its name").rect;
    let picture = window.picture();
    let ground = picture.ground(rect);
    picture.strongest(rect, ground)
}

/// J2.1, `TRT-004`: rows above each other show an error that names both.
#[test]
fn j2_a_circle_is_an_error_that_names_its_rows() {
    let mut window = open_tasks();
    window.host(|app| {
        app.rows.above[0] = Some(id("walls"));
        let refused = app.grid.refresh(&app.rows).unwrap_err();
        assert_eq!(refused.code(), "dependency_cycle");
    });
    assert_eq!(
        window.app().grid.error().unwrap().code(),
        "dependency_cycle"
    );
    assert!(window.reads("walls") && window.reads("build"));
}
