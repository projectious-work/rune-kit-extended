//! `filter-groups@v1`, the controls: `FLG-010` to `FLG-023` and both journeys.

use std::sync::Arc;

use rune_kit_extended::model::grid::{
    Capabilities, CellValue, Condition, ConditionGroup, Editor, Filter, Join, RemoteLimits,
    RemoteRows, RowSource, ViewConfig,
};
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::rune::{ElementInfo, Key};
use rune_kit_extended::view::grid::DataGridState;
use rune_kit_extended::view::tokens::Design;

use crate::filter_model::test;
use crate::fixture::{
    App, Rows, Window, arranged, column, dec, id, ids, int, middle, open, open_in, order_columns,
    orders, says, text,
};

fn app_with(condition: ConditionGroup) -> App<Rows> {
    let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
    app.parts.builder = true;
    let config = ViewConfig {
        condition,
        ..ViewConfig::default()
    };
    app.grid.set_config(config).unwrap();
    app.refresh();
    app
}

fn open_with(condition: ConditionGroup) -> Window<Rows> {
    open(app_with(condition))
}

/// The elements `grid/conditions/<n>/<part>`, from top to bottom.
fn parts<R: RowSource + 'static>(window: &Window<R>, part: &str) -> Vec<ElementInfo> {
    let end = format!("/{part}");
    let all = window.elements().into_iter().filter(|one| {
        let key = one.key.as_deref().unwrap_or("");
        key.strip_prefix("grid/conditions/")
            .and_then(|rest| rest.strip_suffix(&end))
            .is_some_and(|number| !number.contains('/'))
    });
    let mut all: Vec<_> = all.collect();
    all.sort_by(|a, b| a.rect[1].total_cmp(&b.rect[1]));
    all
}

fn press_part(window: &mut Window<Rows>, part: &str, at: usize) {
    let found = parts(window, part).swap_remove(at);
    window.press_at(middle(found.rect));
}

/// What a choice says.
fn said(one: &ElementInfo) -> Option<&str> {
    one.text.as_deref().or(one.accessible_name.as_deref())
}

/// Opens the choices of a control and gives what was not in the window before.
fn choices(window: &mut Window<Rows>, part: &str, at: usize) -> Vec<ElementInfo> {
    let before: Vec<_> = window.elements().into_iter().map(|one| one.path).collect();
    press_part(window, part, at);
    let all = window.elements().into_iter();
    all.filter(|one| !before.contains(&one.path)).collect()
}

fn choose(window: &mut Window<Rows>, part: &str, at: usize, words: &str) {
    let all = choices(window, part, at);
    let found = all.iter().find(|one| said(one) == Some(words));
    let found = found.unwrap_or_else(|| panic!("no choice {words} at {part}"));
    window.press_at(middle(found.rect));
}

fn enter(window: &mut Window<Rows>, at: usize, words: &str) {
    press_part(window, "value", at);
    window.replace(words);
    window.key(Key::Enter);
}

/// The element that says what the condition number `at` does.
fn effect(window: &Window<Rows>, at: usize) -> String {
    window.words_in(parts(window, "says")[at].rect)
}

fn condition(window: &mut Window<Rows>) -> ConditionGroup {
    window.app().grid.config().condition.clone()
}

fn the_test(window: &mut Window<Rows>, at: usize) -> (String, Filter) {
    let all = condition(window);
    let one = all.tests()[at].clone();
    (one.column.as_str().to_owned(), one.filter)
}

fn words(window: &Window<Rows>) -> String {
    window.words_in(crate::support::rect(&window.rt, "grid/conditions/words"))
}

/// J1.1 to J1.3, `FLG-001`, `FLG-011`, `FLG-012`, `FLG-013`, `FLG-020`: a filter is built with the
/// pointer.
#[test]
fn j1_a_filter_is_built() {
    let mut window = open_with(ConditionGroup::default());
    let texts = window.texts();
    press_part(&mut window, "add", 0);
    assert_eq!(window.shown().len(), 6);
    assert!(
        says(&texts.condition_open, &effect(&window, 0)),
        "{}",
        effect(&window, 0)
    );
    choose(&mut window, "column", 0, "Amount");
    choose(&mut window, "operator", 0, &texts.op_at_least);
    enter(&mut window, 0, "ten");
    assert_eq!(window.shown().len(), 6);
    assert!(
        says(&texts.condition_unread, &effect(&window, 0)),
        "{}",
        effect(&window, 0)
    );
    enter(&mut window, 0, "10");
    // 10.00 and 20.00
    assert_eq!(window.shown(), ["a", "e"]);
    let effect_now = effect(&window, 0);
    assert!(
        says(&texts.condition_rows, &effect_now) && effect_now.contains('2'),
        "{effect_now}"
    );
    let result = window.words_in(crate::support::rect(&window.rt, "grid/conditions/result"));
    assert!(
        says(&texts.condition_result, &result) && result.contains('2'),
        "{result}"
    );
    press_part(&mut window, "add", 0);
    choose(&mut window, "column", 1, "Note");
    choose(&mut window, "operator", 1, &texts.op_contains);
    enter(&mut window, 1, "sent");
    assert!(window.shown().is_empty(), "10.00 and 20.00 are not sent");
    choose(&mut window, "join", 0, &texts.match_any);
    assert_eq!(window.shown(), ["a", "b", "e", "f"]);
    assert_eq!(condition(&mut window).join, Join::Any);
    let sentence = words(&window);
    let joined = format!(" {} ", texts.word_or);
    assert!(
        sentence.contains(&joined) && sentence.contains("sent"),
        "{sentence}"
    );
    // Each by itself still leaves two rows: a and e, b and f.
    for at in 0..2 {
        assert!(effect(&window, at).contains('2'));
    }
}

/// `FLG-010`, J2.1: a condition from elsewhere is shown in words, and an untouched one is written
/// back as it was.
#[test]
fn flg010_conditions_from_elsewhere_stay() {
    let large = Filter::Custom(
        "a large city".to_owned(),
        Arc::new(|value| *value == text("Bonn")),
    );
    let list = Filter::Is(vec![text("Bonn"), text("Berlin")]);
    let inner = ConditionGroup::any([test("city", large), test("note", Filter::Present)]);
    let all = ConditionGroup::all([test("city", list), Condition::Group(inner)]);
    let mut window = open_with(all.clone());
    let sentence = words(&window);
    for one in ["Bonn", "Berlin", "a large city"] {
        assert!(sentence.contains(one), "{one}: {sentence}");
    }
    let group = |group: &ConditionGroup| {
        let tests = group.tests();
        tests
            .iter()
            .map(|one| (one.column.clone(), one.filter.clone()))
            .collect::<Vec<_>>()
    };
    assert!(
        group(&condition(&mut window)) == group(&all),
        "looking changes nothing"
    );
    assert!(window.events().is_empty());
    let count = parts(&window, "add").len();
    assert_eq!(count, 2, "one in each group");
    press_part(&mut window, "add", 0);
    let after = group(&condition(&mut window));
    assert_eq!(after.len(), 4);
    for one in group(&all) {
        assert!(after.contains(&one), "{one:?}");
    }
}

/// `FLG-011`: another column keeps the comparison and the value where it has them.
#[test]
fn flg011_another_column_keeps_comparison_and_value() {
    let mut window = open_with(ConditionGroup::all([test(
        "city",
        Filter::Contains("a".into()),
    )]));
    choose(&mut window, "column", 0, "Note");
    let (column, kept) = the_test(&mut window, 0);
    assert_eq!(column, "note");
    assert!(kept == Filter::Contains("a".into()), "{kept:?}");
    let mut window = open_with(ConditionGroup::all([test(
        "amount",
        Filter::AtLeast(dec("5")),
    )]));
    choose(&mut window, "column", 0, "Count");
    let (column, kept) = the_test(&mut window, 0);
    assert_eq!(column, "count");
    let same = |value: &CellValue| *value == int(5) || *value == dec("5");
    assert!(
        matches!(&kept, Filter::AtLeast(value) if same(value)),
        "{kept:?}"
    );
}

/// `FLG-012`: the comparisons follow the editor of a column, or else its first values.
#[test]
fn flg012_comparisons_follow_the_column() {
    let instant = CellValue::Instant(Instant::parse("2026-01-01T00:00:00Z").unwrap());
    let rows = Rows::new(
        &["name", "age", "done", "seen", "free"],
        vec![(
            "a",
            vec![
                text("Ada"),
                CellValue::Missing,
                CellValue::Boolean(true),
                instant,
                int(4),
            ],
        )],
    );
    let columns = vec![
        column("name", "Name", 100.0, Some(Editor::Text)),
        column("age", "Age", 100.0, Some(Editor::Integer)),
        column("done", "Done", 100.0, None),
        column("seen", "Seen", 100.0, None),
        column("free", "Free", 100.0, None),
    ];
    for (name, expected) in [
        ("name", "text"),
        ("age", "number"),
        ("done", "boolean"),
        ("seen", "other"),
        ("free", "number"),
    ] {
        let mut app = App::new(DataGridState::new("grid", columns.clone()), rows.clone());
        app.parts.builder = true;
        let config = ViewConfig {
            condition: ConditionGroup::all([test(name, Filter::Present)]),
            ..ViewConfig::default()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
        let mut window = open(app);
        let t = window.texts();
        let all = [
            (&t.op_contains, "text other"),
            (&t.op_contains_not, "text other"),
            (&t.op_at_least, "number"),
            (&t.op_at_most, "number"),
            (&t.op_is, "text number boolean"),
            (&t.op_is_not, "text number"),
            (&t.op_missing, "text number boolean other"),
            (&t.op_present, "text number boolean other"),
        ];
        let offered = choices(&mut window, "operator", 0);
        for (words, kinds) in all {
            let there = offered.iter().any(|one| said(one) == Some(words.as_str()));
            assert_eq!(there, kinds.contains(expected), "{name}: {words}");
        }
    }
}

/// `FLG-013`: the sentence has brackets only where and and or meet.
#[test]
fn flg013_the_sentence_has_brackets_where_needed() {
    let plain = || {
        [
            test("city", Filter::Contains("o".into())),
            test("note", Filter::Present),
        ]
    };
    let window = open_with(ConditionGroup::all(plain()));
    let texts = window.texts();
    let sentence = words(&window);
    assert!(
        sentence.contains(&format!(" {} ", texts.word_and)),
        "{sentence}"
    );
    assert!(!sentence.contains('('), "{sentence}");
    let inner = Condition::Group(ConditionGroup::any(plain()));
    let amount = test("amount", Filter::AtLeast(dec("5")));
    let window = open_with(ConditionGroup::all([amount, inner]));
    let sentence = words(&window);
    let (from, to) = (sentence.find('(').unwrap(), sentence.find(')').unwrap());
    let or = sentence.find(&format!(" {} ", texts.word_or)).unwrap();
    let and = sentence.find(&format!(" {} ", texts.word_and)).unwrap();
    assert!(and < from && from < or && or < to, "{sentence}");
}

fn counts<R: RowSource + 'static>(window: &Window<R>) -> usize {
    let words = window.texts().condition_rows;
    let all = parts(window, "says");
    all.iter()
        .filter(|one| says(&words, &window.words_in(one.rect)))
        .count()
}

/// `FLG-020`: no counts where a provider gives the rows.
#[test]
fn flg020_a_provider_gives_no_counts() {
    let can = Capabilities::ALL;
    let rows = RemoteRows::new(ids(&["city"]), can, RemoteLimits::default());
    let columns = vec![column("city", "City", 200.0, Some(Editor::Text))];
    let mut app = App::new(DataGridState::new("grid", columns).provided_with(can), rows);
    app.parts.builder = true;
    let config = ViewConfig {
        condition: ConditionGroup::all([test("city", Filter::Contains("a".into()))]),
        ..ViewConfig::default()
    };
    app.grid.set_config(config).unwrap();
    app.grid.reload(&app.rows).unwrap();
    let window = open(app);
    assert_eq!(counts(&window), 0);
    assert!(
        window.is_there("grid/conditions/words"),
        "the sentence is there"
    );
}

/// `FLG-020`: 10,000 rows with 100 conditions are 1,000,000 values and counted, one row more is not.
#[test]
fn flg020_very_many_values_are_not_counted() {
    for (rows, counted) in [(10_000, true), (10_001, false)] {
        let conditions = (0..100).map(|_| test("city", Filter::Contains("o".into())));
        let mut app = App::new(
            DataGridState::new("grid", order_columns()),
            Rows {
                columns: orders().columns,
                all: (0..rows)
                    .map(|at| {
                        let cells = vec![text("Bonn"), text("sent"), CellValue::Missing, int(at)];
                        (id(&format!("o{at}")), cells)
                    })
                    .collect(),
                above: Vec::new(),
            },
        );
        app.parts.builder = true;
        let config = ViewConfig {
            condition: ConditionGroup::all(conditions),
            ..ViewConfig::default()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
        let window = open(app);
        assert_eq!(counts(&window) > 0, counted, "{rows} rows");
    }
}

fn focus_in_controls(window: &Window<Rows>) -> bool {
    let all = window.elements();
    all.iter()
        .any(|one| one.focused && one.path.contains("grid/conditions"))
}

fn key_part(window: &mut Window<Rows>, part: &str, at: usize) {
    let found = parts(window, part).swap_remove(at);
    window.reach(&found);
    window.key(Key::Enter);
    assert!(focus_in_controls(window), "the focus stays after {part}");
}

/// `FLG-021`, J1.4: conditions and groups come and go by keyboard, each step with one event, and the
/// focus stays in the controls.
#[test]
fn flg021_a_filter_is_built_by_keyboard() {
    let mut window = open_with(ConditionGroup::default());
    for (part, tests, parts) in [("add", 1, 1), ("add-group", 2, 2), ("remove", 1, 1)] {
        key_part(&mut window, part, 0);
        assert_eq!(arranged(&window.events()), 1, "{part}");
        let all = condition(&mut window);
        // A new group may begin with a condition of its own or without one.
        assert!(all.tests().len() <= tests, "{part}");
        assert_eq!(all.parts.len(), parts, "{part}");
    }
    let mut window = open_with(ConditionGroup::all([test(
        "amount",
        Filter::AtLeast(dec("5")),
    )]));
    let value = parts(&window, "value").swap_remove(0);
    window.reach(&value);
    window.events();
    window.replace("9");
    window.key(Key::Enter);
    assert_eq!(arranged(&window.events()), 1, "one change");
    assert_eq!(window.shown(), ["a", "e"]);
    assert!(focus_in_controls(&window));
    let clear = parts(&window, "clear").swap_remove(0);
    window.reach(&clear);
    window.key(Key::Enter);
    assert_eq!(arranged(&window.events()), 1);
    assert!(condition(&mut window).is_empty());
    assert_eq!(window.shown().len(), 6);
}

/// Takes another choice of a control with the keys alone; it is one change.
fn key_choice(window: &mut Window<Rows>, part: &str) {
    let before = condition(window);
    for steps in 1..=4 {
        let found = parts(window, part).swap_remove(0);
        window.reach(&found);
        window.events();
        window.key(Key::Enter);
        for _ in 0..steps {
            window.key(Key::Down);
        }
        window.key(Key::Enter);
        if condition(window) != before {
            assert_eq!(arranged(&window.events()), 1, "{part}");
            assert!(focus_in_controls(window), "the focus stays after {part}");
            return;
        }
    }
    panic!("the keys choose nothing at {part}");
}

/// `FLG-021`, J1.4: the column, the comparison and the word between conditions are chosen by keyboard.
#[test]
fn flg021_choices_are_made_by_keyboard() {
    for part in ["column", "operator", "join"] {
        let mut window = open_with(ConditionGroup::all([
            test("amount", Filter::AtLeast(dec("5"))),
            test("city", Filter::Present),
        ]));
        key_choice(&mut window, part);
        let now = condition(&mut window);
        let first = now.tests().first().map(|one| (*one).clone());
        match part {
            "join" => assert_eq!(now.join, Join::Any),
            "column" => assert!(first.is_none_or(|one| one.column != id("amount"))),
            _ => assert!(first.is_none_or(|one| one.filter != Filter::AtLeast(dec("5")))),
        }
    }
}

/// `FLG-021`: the same by pointer; a group inside is removed as a whole.
#[test]
fn flg021_groups_go_by_pointer() {
    let inner = ConditionGroup::any([test("note", Filter::Present), test("city", Filter::Present)]);
    let all = ConditionGroup::all([
        test("amount", Filter::AtLeast(dec("10"))),
        Condition::Group(inner),
    ]);
    let mut window = open_with(all);
    let words = window.texts().condition_remove_group;
    window.press_control("grid/conditions", &words);
    let left = condition(&mut window);
    assert_eq!((left.parts.len(), left.tests().len()), (1, 1));
    assert_eq!(arranged(&window.events()), 1);
    assert!(focus_in_controls(&window));
}

/// `FLG-023`, J1.4: at 390 points nothing is cut off, and on touch each control is large enough.
#[test]
fn flg023_the_controls_fit_a_phone() {
    let inner = ConditionGroup::any([
        test("note", Filter::Contains("a".into())),
        test("count", Filter::AtLeast(int(2))),
    ]);
    let all = ConditionGroup::all([
        test("amount", Filter::AtLeast(dec("10"))),
        Condition::Group(inner),
    ]);
    let mut app = app_with(all);
    app.touch = true;
    app.size = (390.0, 300.0);
    let window = open_in(app, (390.0, 2_000.0));
    let touch = window.kit().ext::<Design>().size.touch;
    let mut seen = 0;
    for part in [
        "column",
        "operator",
        "value",
        "remove",
        "join",
        "add",
        "add-group",
        "clear",
    ] {
        let all = parts(&window, part);
        assert!(!all.is_empty(), "{part}");
        for one in all {
            let [left, _, width, height] = one.rect;
            assert!(
                left >= -0.5 && left + width <= 390.5,
                "{part}: {:?}",
                one.rect
            );
            assert!(
                one.visible[2] >= width - 0.5 && one.visible[3] >= height - 0.5,
                "{part}"
            );
            assert!(
                width >= touch - 0.01 && height >= touch - 0.01,
                "{part}: {width} {height}"
            );
            seen += 1;
        }
    }
    // Three conditions with four controls each, and the controls of two groups.
    assert!(seen >= 12 + 4, "{seen}");
}
