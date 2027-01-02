//! `data-grid@v5`, what a user does with the grid: `DGR-030` to `DGR-042`, journeys J2, J3 and J5.

use std::cell::Cell;

use rune_kit_extended::model::base::{Applied, Id, Loadable};
use rune_kit_extended::model::grid::{
    Capabilities, CellValue, Editor, Filter, RowSource, ViewConfig,
};
use rune_kit_extended::rune::{Key, Mods, row, text as label};
use rune_kit_extended::rune_kit::Button;
use rune_kit_extended::view::grid::{DataGridEvent, DataGridState};

use crate::fixture::{
    App, Parts, Rows, Window, arranged, change, chosen, column, day, dec, edits, filter, has_state,
    id, ids, int, middle, open, open_orders, order_columns, orders, row_id, sort, store, text,
};

/// A table of any size whose values say where they stand.
struct Field {
    rows: Vec<Id>,
}

impl Field {
    fn new(rows: usize) -> Self {
        Self {
            rows: (0..rows).map(|row| Id::new(format!("row-{row}"))).collect(),
        }
    }
}

impl RowSource for Field {
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn id(&self, row: usize) -> &Id {
        &self.rows[row]
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        text(&format!("{} {row}", column.as_str()))
    }
}

fn built(rows: usize, columns: usize) -> usize {
    let columns = (0..columns)
        .map(|at| column(&format!("c{at}"), &format!("Column {at}"), 120.0, None))
        .collect();
    let app = App::new(DataGridState::new("grid", columns), Field::new(rows));
    open(app).elements().len()
}

/// `DGR-030`, J5.1: what is built depends on the visible area only, in both directions.
#[test]
fn dgr030_large_tables_build_no_more_elements() {
    let small = built(1_000, 20);
    assert!(small > 20, "the cells in view are built");
    assert!(built(100_000, 20) <= small, "more rows");
    assert!(built(1_000, 100) <= small, "more columns");
    assert!(built(100_000, 100) <= small, "more of both");
}

/// Selects the rows *a* and *b*.
fn select_two(window: &mut Window<Rows>) {
    window.press_cell("a", "City");
    window.key_with(Key::Down, Mods::SHIFT);
    assert_eq!(window.selection(), ["a", "b"]);
    window.events();
}

/// `DGR-031`, J2.4: two rows are selected, the rows are sorted and filtered, and one of the two
/// is gone in new data: the other one stays selected.
#[test]
fn dgr031_selection_follows_the_row() {
    let mut window = open_orders();
    select_two(&mut window);
    window.host(|app| {
        let config = ViewConfig {
            sort: vec![sort("amount", true)],
            ..app.grid.config().clone()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
    });
    assert_eq!(window.selection(), ["a", "b"]);
    window.host(|app| {
        let config = ViewConfig {
            filters: vec![filter("city", Filter::Is(vec![text("Berlin")]))],
            ..app.grid.config().clone()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
    });
    assert_eq!(window.shown(), ["f", "d"], "neither of them is shown");
    assert_eq!(window.selection(), ["a", "b"]);
    window.host(|app| {
        app.rows.all.retain(|(row, _)| row.as_str() != "b");
        app.refresh();
    });
    assert_eq!(window.selection(), ["a"]);
}

/// `DGR-031`: with a provider a row that is not there may still exist, so it stays selected.
#[test]
fn dgr031_a_provider_keeps_rows_that_are_not_there() {
    let state = DataGridState::new("grid", order_columns()).provided();
    let mut window = open(App::new(state, orders()));
    select_two(&mut window);
    window.host(|app| {
        app.rows.all.retain(|(row, _)| row.as_str() != "b");
        app.refresh();
    });
    assert_eq!(window.selection(), ["a", "b"]);
}

/// A window that also shows the column manager; the columns are wider than the grid.
fn with_manager() -> Window<Rows> {
    let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
    app.parts.columns = true;
    app.size = (400.0, 400.0);
    open(app)
}

fn part(column: &str) -> String {
    format!("grid/columns/column/{column}/")
}

/// What one step leaves: exactly one `ConfigChanged`, with the arrangement of the state.
fn one_arrangement(window: &mut Window<Rows>) -> ViewConfig {
    let events = window.events();
    assert_eq!(arranged(&events), 1, "{} events", events.len());
    let told = events.iter().find_map(|one| match one {
        DataGridEvent::ConfigChanged(config) => Some(config.clone()),
        _ => None,
    });
    let told = told.unwrap();
    assert!(
        told == *window.app().grid.config(),
        "the event has the new arrangement"
    );
    told
}

fn sorted(config: &ViewConfig) -> Vec<(&str, bool)> {
    let all = config.sort.iter();
    all.map(|one| (one.column.as_str(), one.descending))
        .collect()
}

fn order(window: &mut Window<Rows>) -> Vec<String> {
    let views = window.app().grid.views();
    views.iter().map(|one| one.id.as_str().to_owned()).collect()
}

fn is_visible(window: &mut Window<Rows>, column: &str) -> bool {
    let views = window.app().grid.views();
    views
        .iter()
        .any(|one| one.id.as_str() == column && one.visible)
}

fn is_frozen(window: &mut Window<Rows>, column: &str) -> bool {
    let views = window.app().grid.views();
    views
        .iter()
        .any(|one| one.id.as_str() == column && one.frozen)
}

fn width(window: &mut Window<Rows>, column: &str) -> f32 {
    let views = window.app().grid.views();
    views
        .iter()
        .find(|one| one.id.as_str() == column)
        .unwrap()
        .width
}

/// `DGR-032`: one press on *sort* goes from none to ascending, descending and none; a second
/// sorted column is used for ties. Each press emits one event.
#[test]
fn dgr032_columns_are_sorted_by_pointer() {
    let mut window = with_manager();
    for expected in [vec![("city", false)], vec![("city", true)], vec![]] {
        let sorter = window.sorter("city");
        window.press_at(middle(sorter.visible));
        let config = one_arrangement(&mut window);
        assert_eq!(sorted(&config), expected);
    }
    for column in ["city", "count"] {
        let sorter = window.sorter(column);
        window.press_at(middle(sorter.visible));
        one_arrangement(&mut window);
    }
    let config = window.app().grid.config().clone();
    assert_eq!(sorted(&config), [("city", false), ("count", false)]);
    // Aachen 1 and 4, Berlin 5 and 6, Bonn 2 and 3.
    assert_eq!(window.shown(), ["b", "e", "d", "f", "c", "a"]);
}

/// `DGR-032`: the same by keyboard.
#[test]
fn dgr032_columns_are_sorted_by_keyboard() {
    let mut window = with_manager();
    let sorter = window.sorter("count");
    window.reach(&sorter);
    for expected in [vec![("count", false)], vec![("count", true)], vec![]] {
        window.key(Key::Enter);
        let config = one_arrangement(&mut window);
        assert_eq!(sorted(&config), expected, "the focus stays on the button");
    }
}

/// `DGR-032`: a press on the title of a column sorts by it and says so once.
#[test]
fn dgr032_a_title_sorts_its_column() {
    let mut window = open_orders();
    let [left, top, _, height] = window.head("Count").rect;
    window.press_at((left + 20.0, top + height / 2.0));
    let config = one_arrangement(&mut window);
    assert_eq!(sorted(&config), [("count", false)]);
    assert_eq!(window.shown(), ["b", "c", "a", "e", "d", "f"]);
}

/// Hides, shows, freezes and moves *Note* with the controls of the manager.
fn arrange_note(window: &mut Window<Rows>, press: fn(&mut Window<Rows>, &str, &str)) {
    let words = window.messages();
    let note = part("note");
    press(window, &note, &words.grid_show);
    one_arrangement(window);
    assert!(!is_visible(window, "note") && !window.has_head("Note"));
    press(window, &note, &words.grid_show);
    one_arrangement(window);
    assert!(is_visible(window, "note") && window.has_head("Note"));
    press(window, &note, &words.grid_freeze);
    one_arrangement(window);
    assert!(is_frozen(window, "note"));
    press(window, &note, &words.grid_freeze);
    one_arrangement(window);
    assert!(!is_frozen(window, "note"));
    press(window, &note, &words.grid_move_later);
    one_arrangement(window);
    assert_eq!(order(window), ["city", "amount", "note", "count"]);
    press(window, &note, &words.grid_move_earlier);
    one_arrangement(window);
    assert_eq!(order(window), ["city", "note", "amount", "count"]);
}

/// `DGR-032`: columns are hidden, shown, frozen and moved by pointer, with one event each.
#[test]
fn dgr032_columns_are_arranged_by_pointer() {
    arrange_note(&mut with_manager(), |window, part, words| {
        window.press_control(part, words);
    });
}

/// `DGR-032`, J2.5: the same by keyboard.
#[test]
fn dgr032_columns_are_arranged_by_keyboard() {
    arrange_note(&mut with_manager(), |window, part, words| {
        window.key_control(part, words);
    });
}

/// `DGR-032`: a frozen column stays in view while the others scroll sideways.
#[test]
fn dgr032_a_frozen_column_stays_in_view() {
    let mut window = with_manager();
    let words = window.messages();
    window.press_control(&part("city"), &words.grid_freeze);
    let before = window.head("City").rect;
    window.scroll(60.0, 0.0);
    assert!((window.head("City").rect[0] - before[0]).abs() < 1.0);
    window.app().events.clear();
}

/// `DGR-032`: the last visible column cannot be hidden.
#[test]
fn dgr032_the_last_visible_column_stays() {
    let mut window = with_manager();
    let words = window.messages();
    for column in ["city", "note", "amount"] {
        window.press_control(&part(column), &words.grid_show);
    }
    window.events();
    let last = window.control(&part("count"), &words.grid_show).unwrap();
    window.press_at(middle(last.visible));
    assert_eq!(arranged(&window.events()), 0);
    assert!(is_visible(&mut window, "count"));
}

/// `DGR-032`: a column gets another width at its edge, with one event when the drag is over.
#[test]
fn dgr032_a_column_is_resized_by_pointer() {
    let mut window = with_manager();
    let (x, y) = middle(window.edge("City").rect);
    window.pull((x, y), (x + 60.0, y));
    assert_eq!(arranged(&window.events()), 0, "the change is not completed");
    window.rt.pointer_up(x + 60.0, y);
    window.settle();
    one_arrangement(&mut window);
    // 140 and 60 are 200; the first points of a drag may be lost to its start.
    let now = width(&mut window, "city");
    assert!((180.0..=202.0).contains(&now), "{now}");
    assert!((window.head("City").rect[2] - now).abs() < 1.5);
}

/// `DGR-032`, J2.5: the edge takes the focus, and each step of the arrow keys emits one event.
#[test]
fn dgr032_a_column_is_resized_by_keyboard() {
    let mut window = with_manager();
    let edge = window.edge("City");
    window.reach(&edge);
    window.events();
    window.key(Key::Right);
    one_arrangement(&mut window);
    let wide = width(&mut window, "city");
    assert!(wide > 140.0, "{wide}");
    window.key(Key::Left);
    one_arrangement(&mut window);
    assert!(width(&mut window, "city") < wide);
}

/// `DGR-033`, J3.1: an edit is one event with one change. The host that stores nothing keeps the
/// old value in the cell (`DGR-035`).
#[test]
fn dgr033_an_edit_is_proposed_once() {
    let mut window = open_orders();
    window.edit_cell("a", "Note");
    assert!(window.editor().is_some());
    window.replace("checked");
    assert!(
        edits(&window.events()).is_empty(),
        "nothing is committed yet"
    );
    window.key(Key::Enter);
    let expected = change("a", "note", text("draft"), text("checked"));
    assert_eq!(edits(&window.events()), [[expected]]);
    assert!(window.editor().is_none());
    assert_eq!(
        window.written("a", "Note"),
        "draft",
        "the host stored nothing"
    );
}

/// `DGR-033`: a text that the editor cannot read shows an error and emits nothing; Escape leaves.
#[test]
fn dgr033_an_unreadable_entry_is_an_error() {
    let mut window = open_orders();
    let invalid = window.messages().grid_invalid;
    window.edit_cell("a", "Count");
    window.replace("three");
    window.key(Key::Enter);
    assert!(edits(&window.events()).is_empty());
    assert!(window.editor().is_some() && window.tells(&invalid));
    window.key(Key::Escape);
    assert!(window.editor().is_none());
    assert!(edits(&window.events()).is_empty());
    assert_eq!(window.written("a", "Count"), "3");
}

/// `DGR-033`: an entry that the user did not change is no edit, nor is one that equals the value.
#[test]
fn dgr033_an_unchanged_entry_is_no_edit() {
    let mut window = open_orders();
    window.edit_cell("a", "Note");
    window.key(Key::Enter);
    window.edit_cell("a", "Note");
    window.replace("draft");
    window.key(Key::Enter);
    assert!(edits(&window.events()).is_empty());
}

/// `DGR-033`: `before` is the value that the editor was opened on, even where the host has stored
/// another one since.
#[test]
fn dgr033_before_is_what_the_user_saw() {
    let mut window = open_orders();
    window.edit_cell("a", "Note");
    window.replace("checked");
    window.host(|app| {
        let other = change("a", "note", text("draft"), text("moved"));
        app.rows.apply(&[other]);
        app.refresh();
    });
    window.key(Key::Enter);
    let expected = change("a", "note", text("draft"), text("checked"));
    assert_eq!(edits(&window.events()), [[expected]]);
}

/// `DGR-033`: a press beside the editor commits an entry that can be read.
#[test]
fn dgr033_a_press_beside_commits() {
    let mut window = open_orders();
    window.edit_cell("a", "Count");
    window.replace("8");
    window.press_cell("d", "City");
    assert_eq!(
        edits(&window.events()),
        [[change("a", "count", int(3), int(8))]]
    );
    assert!(window.editor().is_none());
}

/// `DGR-033`: a press beside an entry that cannot be read keeps the editor, its error and the
/// cursor.
#[test]
fn dgr033_a_press_beside_an_error_changes_nothing() {
    let mut window = open_orders();
    let invalid = window.messages().grid_invalid;
    window.edit_cell("a", "Count");
    let cursor = window.cursor();
    assert_eq!(cursor, Some(("a".to_owned(), "count".to_owned())));
    window.replace("three");
    window.press_cell("d", "City");
    assert!(edits(&window.events()).is_empty());
    assert!(window.tells(&invalid) && window.reads("three"));
    assert_eq!(window.cursor(), cursor);
}

/// An editor of the host for the city, with a button that commits one and a button that leaves.
fn open_with_own_editor() -> Window<Rows> {
    let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
    app.setup = |grid, _| {
        grid.editor(id("city"), |value, kit, edit| {
            let now = match value {
                CellValue::Text(now) => now.clone(),
                _ => String::new(),
            };
            row().children([
                label(format!("editing {now}")),
                Button::new("Choose Kassel")
                    .on_press(edit.commit(text("Kassel")))
                    .build(kit),
                Button::new("Leave").on_press(edit.cancel()).build(kit),
            ])
        })
    };
    open(app)
}

fn press_named(window: &mut Window<Rows>, name: &str) {
    let all = window.elements();
    let found = all
        .into_iter()
        .find(|one| one.role == "button" && one.accessible_name.as_deref() == Some(name));
    let found = found.unwrap_or_else(|| panic!("no button {name}"));
    window.press_at(middle(found.rect));
}

/// `DGR-036`, J3.2: an editor of the host commits a value and cancels. `DGR-033`: `before` is the
/// value that it was opened on.
#[test]
fn dgr036_an_own_editor_commits_and_cancels() {
    let mut window = open_with_own_editor();
    window.edit_cell("a", "City");
    assert!(window.reads("editing Bonn"));
    press_named(&mut window, "Leave");
    assert!(!window.reads("editing Bonn"));
    assert!(edits(&window.events()).is_empty());
    window.edit_cell("a", "City");
    window.host(|app| {
        let other = change("a", "city", text("Bonn"), text("Trier"));
        app.rows.apply(&[other]);
        app.refresh();
    });
    press_named(&mut window, "Choose Kassel");
    let expected = change("a", "city", text("Bonn"), text("Kassel"));
    assert_eq!(edits(&window.events()), [[expected]]);
}

/// `DGR-033`: selecting another row closes an editor of the host without a change.
#[test]
fn dgr033_another_row_closes_an_own_editor() {
    let mut window = open_with_own_editor();
    window.edit_cell("a", "City");
    assert!(window.reads("editing Bonn"));
    window.press_cell("f", "Count");
    assert!(!window.reads("editing Bonn"));
    assert!(edits(&window.events()).is_empty());
}

/// `DGR-036`: cell renderers and formats of the host.
#[test]
fn dgr036_an_own_renderer_and_format_are_used() {
    let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
    app.setup = |grid, _| {
        grid.render(|column, value, _| match value {
            CellValue::Text(note) if column.as_str() == "note" => Some(label(format!("~{note}~"))),
            _ => None,
        })
        .format(|column, value| match value {
            CellValue::Integer(count) if column.as_str() == "count" => format!("{count} pcs"),
            CellValue::Text(words) => words.clone(),
            _ => "-".to_owned(),
        })
    };
    let window = open(app);
    assert_eq!(window.written("a", "Note"), "~draft~");
    assert_eq!(window.written("a", "Count"), "3 pcs");
    assert_eq!(window.written("a", "City"), "Bonn");
}

/// `DGR-033`, J3.2: a paste of 2 x 2 cells is one event with four changes.
#[test]
fn dgr033_a_paste_is_one_event() {
    let mut window = open_orders();
    window.press_cell("a", "City");
    window.events();
    window.paste("Ulm\tnew\nJena\told");
    let expected = [
        change("a", "city", text("Bonn"), text("Ulm")),
        change("a", "note", text("draft"), text("new")),
        change("b", "city", text("Aachen"), text("Jena")),
        change("b", "note", text("sent"), text("old")),
    ];
    let all = edits(&window.events());
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].len(), 4);
    assert!(expected.iter().all(|one| all[0].contains(one)), "{all:?}");
}

/// `DGR-034`, J3.2: a paste past the last column or row, or with a word for a number, shows an
/// error and proposes nothing, not even the part that would fit.
#[test]
fn dgr034_a_paste_that_does_not_fit_proposes_nothing() {
    let words = open_orders().messages();
    let cases = [
        ("a", "Count", "1\t2", &words.grid_paste_shape),
        ("f", "City", "Ulm\nJena", &words.grid_paste_shape),
        ("a", "Note", "new\tabc", &words.grid_paste_invalid),
    ];
    for (row, title, pasted, error) in cases {
        let mut window = open_orders();
        window.press_cell(row, title);
        assert!(!window.tells(error));
        window.paste(pasted);
        assert!(edits(&window.events()).is_empty(), "{pasted}");
        assert!(window.tells(error), "{pasted}");
    }
}

/// `DGR-035`: a row that the host marks as pending shows a sign.
#[test]
fn dgr035_pending_rows_show_a_sign() {
    let mut window = open_orders();
    let sign = window.messages().grid_pending;
    assert!(!window.tells(&sign));
    window.host(|app| app.pending = ids(&["b"]));
    assert!(window.tells(&sign));
    window.host(|app| app.pending.clear());
    assert!(!window.tells(&sign));
}

/// Rows of which the host has loaded the first ones only. It refuses to give another value.
struct Partly {
    field: Field,
    loaded: usize,
    read: Cell<usize>,
}

impl RowSource for Partly {
    fn len(&self) -> usize {
        self.field.len()
    }
    fn id(&self, row: usize) -> &Id {
        self.field.id(row)
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        assert!(row < self.loaded, "the value of row {row} is not loaded");
        self.read.set(self.read.get() + 1);
        self.field.value(row, column)
    }
    fn is_loaded(&self, row: usize) -> bool {
        row < self.loaded
    }
}

fn needed(
    events: &[DataGridEvent],
) -> Vec<(rune_kit_extended::model::base::RequestId, usize, usize)> {
    let all = events.iter().filter_map(|one| match one {
        DataGridEvent::RowsNeeded {
            request_id,
            first,
            count,
        } => Some((*request_id, *first, *count)),
        _ => None,
    });
    all.collect()
}

/// `DGR-037` and `DGR-008`, J5.2: one request for the rows in view; a newer one cancels it, and
/// its late answer is `Stale`.
#[test]
fn dgr037_rows_in_view_are_asked_for_once() {
    let columns = vec![column("c0", "Column 0", 200.0, None)];
    let source = Partly {
        field: Field::new(5_000),
        loaded: 0,
        read: Cell::new(0),
    };
    let state = DataGridState::new("grid", columns).provided_with(Capabilities::ALL);
    let mut window = open(App::new(state, source));
    window.settle();
    let first = needed(&window.events());
    assert_eq!(first.len(), 1, "{first:?}");
    let (old, at, count) = first[0];
    // The grid is 400 points high, so that at least five rows are in view.
    assert_eq!(at, 0);
    assert!(
        (5..=101).contains(&count),
        "within 100 rows of the first: {count}"
    );
    window.scroll(0.0, 20_000.0);
    let events = window.events();
    let cancelled = events
        .iter()
        .filter(|one| matches!(one, DataGridEvent::Cancelled { request_id } if *request_id == old));
    assert_eq!(cancelled.count(), 1);
    let (new, at, _) = *needed(&events).last().unwrap();
    assert!(at > 100, "{at}");
    assert_eq!(window.app().grid.answer(old), Applied::Stale);
    assert_eq!(window.app().grid.answer(new), Applied::Accepted);
}

/// `DGR-037`: loaded rows are not asked for.
#[test]
fn dgr037_loaded_rows_are_not_asked_for() {
    let columns = vec![column("c0", "Column 0", 200.0, None)];
    let source = Partly {
        field: Field::new(50),
        loaded: 50,
        read: Cell::new(0),
    };
    let state = DataGridState::new("grid", columns).provided();
    let mut window = open(App::new(state, source));
    assert!(needed(&window.events()).is_empty());
    assert!(window.app().rows.read.get() > 0 && window.reads("c0 0"));
}

/// `DGR-038`, J5.3: each of loading, empty, no result and failed shows its preset.
#[test]
fn dgr038_every_state_has_its_preset() {
    let mut window = open_orders();
    let words = window.messages();
    let all = [
        &words.loading,
        &words.empty,
        &words.no_results,
        &words.failed,
    ];
    assert!(all.iter().all(|one| !window.tells(one)));
    window.host(|app| app.data = Loadable::Loading);
    assert!(window.tells(&words.loading));
    window.host(|app| app.data = Loadable::Empty);
    assert!(window.tells(&words.empty));
    window.host(|app| app.data = Loadable::Failed("The server is asleep".to_owned()));
    assert!(window.tells(&words.failed) && window.tells("The server is asleep"));
    window.host(|app| {
        app.data = Loadable::Ready(());
        let config = ViewConfig {
            search: "nowhere".to_owned(),
            ..app.grid.config().clone()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
    });
    assert!(window.tells(&words.no_results));
    window.host(|app| {
        app.grid.set_config(ViewConfig::default()).unwrap();
        app.rows.all.clear();
        app.refresh();
    });
    assert!(window.tells(&words.empty) && !window.tells(&words.no_results));
}

/// `DGR-039`, J5.3: the tree has the roles, the counts, the direction of the order and the
/// selected row.
#[test]
fn dgr039_assistive_technology_gets_roles_and_counts() {
    let mut window = open_orders();
    window.press_cell("b", "City");
    window.host(|app| {
        let config = ViewConfig {
            sort: vec![sort("count", true)],
            ..app.grid.config().clone()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
    });
    let grid = window.grid_node();
    assert_eq!(grid["columnCount"], 4);
    // The contract does not say whether the head counts as a row.
    let count = grid["rowCount"].as_u64().unwrap();
    assert!((6..=7).contains(&count), "{count}");
    let heads = window.nodes_of("column-header");
    assert_eq!(heads.len(), 4);
    let sorted: Vec<_> = heads.iter().filter(|one| !one["sort"].is_null()).collect();
    assert_eq!(sorted.len(), 1, "{heads:#?}");
    assert_eq!(sorted[0]["sort"], "descending");
    let selected = window.nodes_of("row");
    let selected = selected.iter().filter(|one| has_state(one, "selected"));
    assert_eq!(selected.count(), 1);
    assert!(window.nodes_of("grid-cell").len() >= 24);
}

/// `DGR-039`: the keys of rows, totals, the filter list and the column panel.
#[test]
fn dgr039_elements_have_the_keys_of_the_catalog() {
    let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
    app.rows.all[0].0 = id("a/b%c");
    app.refresh();
    app.parts = Parts {
        bar: true,
        columns: true,
        ..Parts::default()
    };
    let window = open(app);
    let all = window.elements();
    let keys: Vec<_> = all.iter().filter_map(|one| one.key.as_deref()).collect();
    let row = keys
        .iter()
        .find(|one| one.starts_with("r/") && one.ends_with("/a%2Fb%25c"));
    assert!(row.is_some(), "in an identity % is %25 and / is %2F");
    assert!(
        all.iter()
            .any(|one| row_id(one).as_deref() == Some("a/b%c"))
    );
    let has = |part: &str| all.iter().any(|one| one.path.contains(part));
    for part in [
        "grid/total/amount",
        "grid/filter/city",
        "grid/columns/column/city/",
    ] {
        assert!(has(part), "{part}");
    }
}

fn at(window: &Window<Rows>) -> (String, String) {
    window.cursor().unwrap()
}

/// `DGR-039`, `data_grid.keys`: the keys that move the cursor.
#[test]
fn dgr039_keys_move_the_cursor() {
    let mut window = open_orders();
    let place = |row: &str, column: &str| (row.to_owned(), column.to_owned());
    window.press_cell("b", "Note");
    assert_eq!(at(&window), place("b", "note"));
    for (key, mods, expected) in [
        (Key::Right, Mods::default(), place("b", "amount")),
        (Key::Left, Mods::default(), place("b", "note")),
        (Key::Down, Mods::default(), place("c", "note")),
        (Key::Up, Mods::default(), place("b", "note")),
        (Key::End, Mods::default(), place("b", "count")),
        (Key::Home, Mods::default(), place("b", "city")),
    ] {
        window.key_with(key, mods);
        assert_eq!(at(&window), expected);
    }
    window.key_with(Key::End, Mods::CMD);
    assert_eq!(at(&window).0, "f", "the last row");
    window.key_with(Key::Home, Mods::CMD);
    assert_eq!(at(&window).0, "a", "the first row");
    window.key(Key::PageDown);
    assert_eq!(at(&window).0, "f", "a page is longer than the table");
    window.key(Key::PageUp);
    assert_eq!(at(&window).0, "a");
}

/// `DGR-039`: in a long table a page is as far as the rows in view, not the whole table.
#[test]
fn dgr039_a_page_is_a_part_of_a_long_table() {
    let columns = vec![column("c0", "Column 0", 200.0, None)];
    let state = DataGridState::new("grid", columns);
    let mut window = open(App::new(state, Field::new(5_000)));
    window.press_cell("row-0", "Column 0");
    let mut press = |key: Key| {
        window.key(key);
        let (row, _) = window.cursor().expect("a cursor");
        row["row-".len()..].parse::<usize>().unwrap()
    };
    let (first, second) = (press(Key::PageDown), press(Key::PageDown));
    // The grid is 400 points high: at least 5 rows and at most 30.
    assert!((4..=30).contains(&first), "{first}");
    assert!((first + 4..=first + 30).contains(&second), "{second}");
    assert!(press(Key::PageUp) < second);
}

/// `DGR-039`: without boxes Space selects the row of the cursor.
#[test]
fn dgr039_space_selects_the_row() {
    let mut window = open_orders();
    window.press_cell("b", "Note");
    window.key(Key::Escape);
    assert!(window.selection().is_empty());
    window.events();
    window.space();
    assert_eq!(window.selection(), ["b"]);
    assert_eq!(chosen(&window.events()), [["b"]]);
}

/// `DGR-039`: Enter edits and commits, Escape cancels the edit.
#[test]
fn dgr039_keys_edit_a_cell() {
    let mut window = open_orders();
    window.press_cell("a", "Note");
    window.events();
    window.key(Key::Enter);
    assert!(window.editor().is_some());
    window.replace("checked");
    window.key(Key::Escape);
    assert!(window.editor().is_none() && edits(&window.events()).is_empty());
    window.key(Key::Enter);
    window.replace("checked");
    window.key(Key::Enter);
    assert_eq!(edits(&window.events()).len(), 1);
}

/// `DGR-039`: Ctrl or Cmd with C and V, as TSV.
#[test]
fn dgr039_keys_copy_and_paste() {
    let mut window = open_orders();
    window.app().react = store;
    window.press_cell("a", "City");
    window.key_with(Key::Down, Mods::SHIFT);
    window.command('c');
    let copied = window.copied();
    let lines: Vec<_> = copied.lines().collect();
    assert_eq!(lines, ["Bonn\tdraft\t10.00\t3", "Aachen\tsent\t4.60\t1"]);
    window.press_cell("d", "City");
    window.events();
    window.command('v');
    assert_eq!(edits(&window.events()).len(), 1);
    assert_eq!(window.app().rows.at("e", "amount"), dec("4.60"));
}

/// `DGR-040`: each change of the selection by the user emits one event with the new selection.
#[test]
fn dgr040_each_change_of_the_selection_is_told_once() {
    let mut window = open_orders();
    window.press_cell("b", "City");
    assert_eq!(chosen(&window.events()), [["b"]]);
    window.key_with(Key::Down, Mods::SHIFT);
    assert_eq!(chosen(&window.events()), [["b", "c"]]);
    window.command('a');
    assert_eq!(chosen(&window.events()), [["a", "b", "c", "d", "e", "f"]]);
    window.press_cell("d", "City");
    assert_eq!(chosen(&window.events()), [["d"]]);
    window.press_cell("d", "City");
    assert!(
        chosen(&window.events()).is_empty(),
        "the same selection is no change"
    );
}

/// `DGR-042` and `data_grid.keys`: Escape reduces the selection to the row of the cursor, and
/// empties it when it is that already.
#[test]
fn dgr042_escape_empties_the_selection() {
    let mut window = open_orders();
    window.press_cell("b", "City");
    window.command('a');
    window.events();
    window.key(Key::Escape);
    let now = window.selection();
    assert_eq!(now, [window.cursor().unwrap().0]);
    assert_eq!(chosen(&window.events()), [now]);
    window.key(Key::Escape);
    assert!(window.selection().is_empty());
    assert_eq!(chosen(&window.events()), [Vec::<String>::new()]);
}

/// `DGR-042`: the host selects one shown row and empties the selection, without an event.
#[test]
fn dgr042_the_host_selects_without_an_event() {
    let mut window = open_orders();
    window.host(|app| assert!(app.grid.select_row(&id("c"))));
    assert_eq!(window.selection(), ["c"]);
    window.host(|app| assert!(!app.grid.select_row(&id("nobody"))));
    assert_eq!(window.selection(), ["c"], "an unknown row changes nothing");
    window.host(|app| app.grid.clear_selection());
    assert!(window.selection().is_empty());
    assert!(window.events().is_empty());
}

/// `DGR-041`: a paste that comes as no key goes to the grid while the focus is in it only.
#[test]
fn dgr041_the_root_hands_on_a_paste() {
    let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
    app.root_paste = true;
    app.parts.columns = true;
    let mut window = open(app);
    window.press_cell("a", "City");
    window.events();
    window.rt.paste("Ulm");
    window.settle();
    assert_eq!(window.app().taken, [true]);
    let expected = change("a", "city", text("Bonn"), text("Ulm"));
    assert_eq!(edits(&window.events()), [[expected]]);
    let sorter = window.sorter("city");
    window.press_at(middle(sorter.visible));
    window.events();
    window.rt.paste("Ulm");
    window.settle();
    assert_eq!(
        window.app().taken,
        [true, false],
        "the focus is on a button"
    );
    assert!(edits(&window.events()).is_empty());
}

/// `DGR-041`: the keys paste wherever the grid stands in the window.
#[test]
fn dgr041_keys_paste_without_the_root() {
    let mut window = open_orders();
    window.press_cell("b", "Count");
    window.paste("9");
    assert_eq!(
        edits(&window.events()),
        [[change("b", "count", int(1), int(9))]]
    );
}

/// J2, step by step in the window: sort by city and amount, search, group, select.
#[test]
fn j2_find_and_arrange() {
    let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
    app.parts.bar = true;
    let mut window = open(app);
    window.host(|app| {
        let config = ViewConfig {
            sort: vec![sort("city", false), sort("amount", true)],
            ..app.grid.config().clone()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
    });
    // Aachen 20.00 and 4.60, Berlin 7.50 and 5.00, Bonn 10.00 and none, which is last.
    assert_eq!(window.shown(), ["e", "b", "f", "d", "a", "c"]);
    window.events();
    let words = window.messages().grid_search;
    let all = window.elements();
    let field = all.into_iter().find(|one| {
        matches!(one.role, "textbox" | "searchbox")
            && one
                .accessible_name
                .as_deref()
                .is_some_and(|name| crate::fixture::says(&words, name))
    });
    window.press_at(middle(field.unwrap().rect));
    window.write("ber");
    assert_eq!(window.shown(), ["f", "d"]);
    assert_eq!(window.app().grid.config().search, "ber");
    window.host(|app| {
        let config = ViewConfig {
            search: String::new(),
            group: ids(&["city"]),
            ..app.grid.config().clone()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
    });
    let bonn = window.group("Bonn");
    let written = window.words_in(bonn.rect);
    assert!(
        written.contains('2') && written.contains("10.00"),
        "{written}"
    );
}

/// `data_grid.filter_bar`: a value of the list filters; *clear* takes all away; the export has a
/// row of titles and the shown rows.
#[test]
fn dgr039_the_filter_bar_filters_clears_and_exports() {
    let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
    app.parts.bar = true;
    let mut window = open(app);
    let words = window.messages();
    let all = window.elements();
    let bonn = all.iter().find(|one| {
        one.path.contains("grid/filter/city")
            && one.role == "checkbox"
            && one
                .accessible_name
                .as_deref()
                .is_some_and(|name| name.contains("Bonn"))
    });
    window.press_at(middle(bonn.expect("a box for Bonn").rect));
    assert_eq!(window.shown(), ["a", "c"]);
    assert_eq!(arranged(&window.events()), 1);
    window.press_control("", &words.grid_export);
    let events = window.events();
    let text = events.iter().find_map(|one| match one {
        DataGridEvent::Export { text } => Some(text.clone()),
        _ => None,
    });
    let text = text.unwrap();
    let lines: Vec<_> = text.lines().collect();
    let expected = [
        "City,Note,Amount,Count",
        "Bonn,draft,10.00,3",
        "Bonn,paid,,2",
    ];
    assert_eq!(lines, expected);
    window.press_control("", &words.grid_clear_filters);
    assert_eq!(window.shown().len(), 6);
    assert_eq!(arranged(&window.events()), 1);
}

/// `DGR-033`: a date is edited as text and told as a date.
#[test]
fn dgr033_an_edited_date_is_a_date() {
    let columns = vec![
        column("done", "Done", 160.0, Some(Editor::Boolean)),
        column("due", "Due", 200.0, Some(Editor::Date)),
    ];
    let cells = vec![CellValue::Boolean(false), day("2026-03-02")];
    let rows = Rows::new(&["done", "due"], vec![("a", cells)]);
    let mut window = open(App::new(DataGridState::new("grid", columns), rows));
    window.edit_cell("a", "Due");
    window.replace("2026-03-09");
    window.key(Key::Enter);
    let expected = change("a", "due", day("2026-03-02"), day("2026-03-09"));
    assert_eq!(edits(&window.events()), [[expected]]);
}
