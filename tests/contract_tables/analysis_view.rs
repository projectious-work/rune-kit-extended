//! `grid-analysis@v1` in the window: folding, grouping, totals and the keys of undo and redo.

use rune_kit_extended::model::base::Applied;
use rune_kit_extended::model::export::Delimiter;
use rune_kit_extended::model::grid::{Aggregate, EditHistory, Filter, GroupPath, ViewConfig};
use rune_kit_extended::rune::{Key, Mods};
use rune_kit_extended::view::grid::{DataGridEvent, DataGridState};

use crate::fixture::{
    App, PLAIN, Rows, Window, arranged, edits, filter, id, ids, middle, open, open_orders,
    order_columns, orders, says, sort, store, text,
};

fn by_city() -> ViewConfig {
    ViewConfig {
        group: ids(&["city"]),
        ..ViewConfig::default()
    }
}

fn open_grouped() -> Window<Rows> {
    let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
    app.grid.set_config(by_city()).unwrap();
    app.refresh();
    open(app)
}

fn city(name: &str) -> GroupPath {
    GroupPath::new([(id("city"), text(name))])
}

/// What was told about folded groups, each time the whole list.
fn folded(events: &[DataGridEvent]) -> Vec<Vec<GroupPath>> {
    let all = events.iter().filter_map(|one| match one {
        DataGridEvent::CollapsedChanged(groups) => Some(groups.clone()),
        _ => None,
    });
    all.collect()
}

fn export(window: &mut Window<Rows>) -> String {
    let app = window.app();
    app.grid.export(&app.rows, Delimiter::Csv, PLAIN)
}

/// `GRA-004`, `GRA-003`, J1.1: a press on the chevron of *Bonn* hides its rows and is told once;
/// its count, its sum, the total, the export and the selection stay.
#[test]
fn gra004_the_chevron_folds_a_group_and_changes_no_number() {
    let mut window = open_grouped();
    window.press_cell("a", "Note");
    let (line, file) = (window.group("Bonn").rect, export(&mut window));
    let said = window.words_in(line);
    assert!(said.contains("10.00") && said.contains('2'), "{said}");
    assert!(window.tells("{any}47.10{any}"));
    window.events();
    let chevron = window.chevron_in(line);
    window.press_at(middle(chevron.rect));
    assert_eq!(folded(&window.events()), [[city("Bonn")]]);
    assert!(window.row("a").is_none() && window.row("c").is_none());
    assert_eq!(window.shown().len(), 4);
    let bonn = window.group("Bonn");
    assert_eq!(bonn.expanded, Some(false));
    assert_eq!(window.words_in(bonn.rect), said, "its count and sum");
    assert!(window.tells("{any}47.10{any}"), "the total");
    assert_eq!(export(&mut window), file);
    assert_eq!(window.selection(), ["a"]);
}

/// `GRA-003`, J1.3: on the line of a group Left folds, Right opens, Enter does both; each is told
/// once, and a key that changes nothing is not told.
#[test]
fn gra003_keys_fold_a_group() {
    let mut window = open_grouped();
    let first = window.shown()[0].clone();
    window.press_cell(&first, "Note");
    window.key(Key::Up);
    window.events();
    for (key, rows, told) in [
        (Key::Left, 4, 1),
        (Key::Right, 6, 1),
        (Key::Enter, 4, 1),
        (Key::Enter, 6, 1),
        (Key::Right, 6, 0),
    ] {
        window.key(key.clone());
        assert_eq!(window.shown().len(), rows, "{key:?}");
        assert_eq!(folded(&window.events()).len(), told, "{key:?}");
    }
}

/// `GRA-002`, J1.2: a folded group stays folded after sorting, filtering and new data.
#[test]
fn gra002_a_group_stays_folded() {
    let mut window = open_grouped();
    window.host(|app| app.grid.set_collapsed([city("Bonn")]));
    assert!(
        window.events().is_empty(),
        "a call of the host is no change of the user"
    );
    window.host(|app| {
        let config = ViewConfig {
            sort: vec![sort("amount", true)],
            filters: vec![filter(
                "note",
                Filter::Is(vec![text("draft"), text("paid")]),
            )],
            ..by_city()
        };
        app.grid.set_config(config).unwrap();
        app.rows = orders();
        app.refresh();
    });
    assert_eq!(window.group("Bonn").expanded, Some(false));
    assert!(window.row("a").is_none() && window.row("c").is_none());
    assert_eq!(window.app().grid.collapsed(), [city("Bonn")]);
}

/// `GRA-005`, J1.3: a paste fills shown rows only and skips the rows that are folded away.
#[test]
fn gra005_a_paste_skips_folded_rows() {
    let mut window = open_grouped();
    // Three groups of two rows, whatever their order: the one in the middle is folded.
    let rows = window.shown();
    let middle_city = match window.app().rows.at(&rows[2], "city") {
        rune_kit_extended::model::grid::CellValue::Text(name) => name,
        other => panic!("{other:?}"),
    };
    window.host(|app| app.grid.set_collapsed([city(&middle_city)]));
    window.press_cell(&rows[1], "Note");
    window.events();
    window.paste("one\ntwo");
    let all = edits(&window.events());
    assert_eq!(all.len(), 1);
    let filled: Vec<_> = all[0]
        .iter()
        .map(|one| one.row.as_str().to_owned())
        .collect();
    assert_eq!(filled, [rows[1].clone(), rows[4].clone()]);
}

type Act = fn(&mut Window<Rows>, &str, &str, &str);

/// Adds *City* and *Note* as groups, moves *Note* outward and inward and removes it.
fn group_by_control(act: Act) {
    let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
    app.parts.columns = true;
    let mut window = open(app);
    let words = window.messages();
    let steps = [
        ("city", "City", &words.grid_group_add, vec!["city"]),
        ("note", "Note", &words.grid_group_add, vec!["city", "note"]),
        (
            "note",
            "Note",
            &words.grid_group_outer,
            vec!["note", "city"],
        ),
        (
            "note",
            "Note",
            &words.grid_group_inner,
            vec!["city", "note"],
        ),
        ("note", "Note", &words.grid_group_remove, vec!["city"]),
    ];
    for (column, title, template, expected) in steps {
        act(&mut window, column, title, template);
        assert_eq!(arranged(&window.events()), 1, "{template} {column}");
        assert_eq!(window.app().grid.config().group, ids(&expected));
    }
}

/// `GRA-010`, J2.1: groups are added, moved and removed by pointer, with one event each.
#[test]
fn gra010_groups_are_arranged_by_pointer() {
    group_by_control(|window, column, title, template| {
        let found = window.manager(column, title, template).expect(template);
        window.press_at(middle(found.visible));
    });
}

/// `GRA-010`: the same by keyboard.
#[test]
fn gra010_groups_are_arranged_by_keyboard() {
    group_by_control(|window, column, title, template| {
        let found = window.manager(column, title, template).expect(template);
        window.reach(&found);
        window.key(Key::Enter);
    });
}

/// `GRA-011`, J2.1: where a provider gives the rows there is no grouping and there are no totals.
#[test]
fn gra011_a_provider_has_no_groups_and_totals() {
    let state = DataGridState::new("grid", order_columns()).provided();
    let mut app = App::new(state, orders());
    app.parts.columns = true;
    let mut window = open(app);
    let words = window.messages();
    assert!(
        window
            .manager("city", "City", &words.grid_group_add)
            .is_none()
    );
    assert!(
        window
            .elements()
            .iter()
            .all(|one| !one.path.contains("grid/total/"))
    );
    assert!(!window.tells("{any}47.10{any}"));
}

/// The words of the total of a column, drawn or named.
fn total(window: &Window<Rows>, column: &str) -> Option<(String, [f32; 4])> {
    let part = format!("grid/total/{column}");
    let all = window.elements();
    let found = all.iter().find(|one| one.path.contains(&part))?;
    let name = found.accessible_name.clone().unwrap_or_default();
    Some((
        format!("{} {name}", window.words_in(found.rect)),
        found.rect,
    ))
}

/// `GRA-020`, J3.1: below the table stand, for each shown column with an aggregate, its title, the
/// name of the aggregate and the value over the rows that pass the filters.
#[test]
fn gra020_totals_stand_below_the_table() {
    let mut columns = order_columns();
    columns[3].aggregate = Some(Aggregate::Max);
    let mut app = App::new(DataGridState::new("grid", columns), orders());
    // Lower than its six rows, so that they scroll.
    app.size.1 = 190.0;
    let mut window = open(app);
    let words = window.messages();
    let (said, place) = total(&window, "amount").expect("a total");
    assert!(said.contains("Amount") && said.contains("47.10"), "{said}");
    assert!(
        said.to_lowercase().contains(&words.grid_sum.to_lowercase()),
        "{said}"
    );
    let (said, _) = total(&window, "count").expect("a total");
    // The largest of 3, 1, 2, 5, 4 and 6.
    assert!(said.contains("Count") && said.contains('6'), "{said}");
    assert!(
        said.to_lowercase().contains(&words.grid_max.to_lowercase()),
        "{said}"
    );
    assert!(total(&window, "city").is_none(), "it has no aggregate");
    window.scroll(0.0, 80.0);
    let (_, now) = total(&window, "amount").expect("a total");
    assert!(
        (now[1] - place[1]).abs() < 0.5,
        "scrolling does not move it"
    );
    window.host(|app| {
        let config = ViewConfig {
            filters: vec![filter("city", Filter::Is(vec![text("Berlin")]))],
            ..ViewConfig::default()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
    });
    // 5.00 + 7.50 = 12.50.
    assert!(
        total(&window, "amount")
            .expect("a total")
            .0
            .contains("12.50")
    );
    window.host(|app| {
        let mut columns = app.grid.views();
        columns[2].visible = false;
        let config = ViewConfig {
            columns,
            ..ViewConfig::default()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
    });
    assert!(
        total(&window, "amount").is_none(),
        "a hidden column has no total"
    );
}

/// `GRA-021`, J3.1: the host turns the totals off.
#[test]
fn gra021_the_host_turns_totals_off() {
    let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
    app.setup = |grid, _| grid.totals(false);
    let mut window = open(app);
    assert!(total(&window, "amount").is_none());
    let words = window.messages().grid_totals;
    let all = window.elements();
    assert!(
        all.iter()
            .all(|one| !one.label.as_deref().is_some_and(|name| says(&words, name)))
    );
    assert!(!window.tells("{any}47.10{any}"));
}

fn steps(events: &[DataGridEvent]) -> (usize, usize) {
    let undo = events
        .iter()
        .filter(|one| matches!(one, DataGridEvent::Undo))
        .count();
    let redo = events
        .iter()
        .filter(|one| matches!(one, DataGridEvent::Redo))
        .count();
    (undo, redo)
}

/// `GRA-035`: Ctrl or Cmd with Z is `Undo`, with Shift as well or Ctrl+Y `Redo`, while no editor
/// is open.
#[test]
fn gra035_keys_ask_for_undo_and_redo() {
    let mut window = open_orders();
    window.press_cell("a", "Note");
    window.events();
    window.command('z');
    assert_eq!(steps(&window.events()), (1, 0));
    let both = Mods {
        shift: true,
        ..Mods::CMD
    };
    window.key_with(Key::Command('z'), both);
    assert_eq!(steps(&window.events()), (0, 1));
    let control = Mods {
        ctrl: true,
        ..Mods::CMD
    };
    window.key_with(Key::Command('y'), control);
    assert_eq!(steps(&window.events()), (0, 1));
    window.edit_cell("a", "Note");
    window.events();
    window.command('z');
    window.key_with(Key::Command('z'), both);
    window.key_with(Key::Command('y'), control);
    assert_eq!(steps(&window.events()), (0, 0), "the editor has them");
}

/// J4.1, `GRA-030` to `GRA-034`: an edit is undone and redone with the keys.
#[test]
fn j4_an_edit_is_undone_and_redone() {
    let mut window = open_orders();
    window.app().react = store;
    let mut history = EditHistory::default();
    window.edit_cell("a", "Note");
    window.replace("checked");
    window.key(Key::Enter);
    for changes in edits(&window.events()) {
        history.accepted(changes);
    }
    assert_eq!(window.written("a", "Note"), "checked");
    window.press_cell("a", "Note");
    window.events();
    window.command('z');
    assert_eq!(steps(&window.events()), (1, 0));
    let back = history.undo(&window.app().rows).unwrap();
    window.host(|app| {
        app.rows.apply(&back.changes);
        app.refresh();
    });
    assert_eq!(history.accept(&back), Applied::Accepted);
    assert_eq!(window.written("a", "Note"), "draft");
    let forth = history.redo(&window.app().rows).unwrap();
    window.host(|app| {
        app.rows.apply(&forth.changes);
        app.refresh();
    });
    assert_eq!(history.accept(&forth), Applied::Accepted);
    assert_eq!(window.written("a", "Note"), "checked");
}
