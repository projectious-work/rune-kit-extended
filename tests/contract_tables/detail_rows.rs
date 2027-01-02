//! `detail-rows@v1`: more about a row, below the row.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    Block, Capabilities, CellValue, ColumnSpec, Editor, Filter, RemoteLimits, RemoteRow,
    RemoteRows, RowSource, ViewConfig,
};
use rune_kit_extended::rune::{El, ElementInfo, Key, Mods, col};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::grid::{DataGrid, DataGridEvent, DataGridState};
use rune_kit_extended::view::tokens::Design;

use crate::fixture::{
    App, Rows, Window, column, filter, id, ids, int, middle, open, open_in, orders, says, sort,
    text,
};
use crate::tree_table::{task_columns, tasks};

/// The host's details: a text and a button that it hears of.
fn about<R: 'static>(_: &App<R>, row: &Id, kit: &Kit) -> El {
    let words = format!("More about {}", row.as_str());
    let button = Button::new(format!("Ask {}", row.as_str()))
        .on_press(|s: &mut App<R>| s.retried.push(7))
        .build(kit);
    col()
        .h(80.0)
        .child(rune_kit_extended::rune::text(words))
        .child(button)
}

fn with_details<R: RowSource + 'static>(
    grid: DataGrid<App<R>, R>,
    _: &App<R>,
) -> DataGrid<App<R>, R> {
    grid.details(about)
}

/// The columns of `orders` without an editor in the first one; they are wider than the grid.
fn columns() -> Vec<ColumnSpec> {
    vec![
        column("city", "City", 300.0, None),
        column("note", "Note", 300.0, Some(Editor::Text)),
        column("amount", "Amount", 300.0, None),
        column("count", "Count", 300.0, None),
    ]
}

fn app() -> App<Rows> {
    let mut app = App::new(DataGridState::new("grid", columns()), orders());
    app.setup = with_details;
    app
}

fn details<R: RowSource + 'static>(window: &Window<R>, row: &str) -> Option<ElementInfo> {
    let key = format!("d/{row}");
    window
        .elements()
        .into_iter()
        .find(|one| one.key.as_deref() == Some(key.as_str()))
}

fn opened<R: RowSource + 'static>(window: &mut Window<R>) -> Vec<Vec<Id>> {
    let events = window.events();
    let all = events.into_iter().filter_map(|one| match one {
        DataGridEvent::DetailsChanged(mut rows) => {
            rows.sort();
            Some(rows)
        }
        _ => None,
    });
    all.collect()
}

fn press_sign<R: RowSource + 'static>(window: &mut Window<R>, row: &str) {
    let sign = window.chevron_in(window.row(row).unwrap().rect);
    window.press_at(middle(sign.rect));
}

fn stands_below<R: RowSource + 'static>(window: &Window<R>, row: &str) -> bool {
    let [_, top, _, height] = window.row(row).unwrap().rect;
    (details(window, row).unwrap().rect[1] - top - height).abs() < 2.0
}

/// `DTR-001`, `DTR-004`, J1.1: the sign of a row opens its details below it, several at once, with
/// one event each that names all.
#[test]
fn dtr001_signs_open_details() {
    let mut window = open(app());
    for row in ["a", "b", "c", "d", "e", "f"] {
        window.chevron_in(window.row(row).unwrap().rect);
    }
    press_sign(&mut window, "b");
    assert_eq!(opened(&mut window), [ids(&["b"])]);
    assert!(window.reads("More about b") && stands_below(&window, "b"));
    press_sign(&mut window, "d");
    assert_eq!(opened(&mut window), [ids(&["b", "d"])]);
    assert!(stands_below(&window, "b") && stands_below(&window, "d"));
    press_sign(&mut window, "b");
    assert_eq!(opened(&mut window), [ids(&["d"])]);
    assert!(details(&window, "b").is_none());
}

/// `DTR-002`, J1.2: Alt with the arrows and Enter open and close, and the cursor passes details.
#[test]
fn dtr002_keys_open_and_pass_details() {
    let mut window = open(app());
    window.press_cell("a", "City");
    window.events();
    window.key_with(Key::Down, Mods::ALT);
    assert_eq!(opened(&mut window), [ids(&["a"])]);
    assert_eq!(window.cursor().unwrap().0, "a");
    window.key(Key::Down);
    assert_eq!(window.cursor().unwrap().0, "b");
    window.key(Key::Up);
    assert_eq!(window.cursor().unwrap().0, "a");
    window.key_with(Key::Up, Mods::ALT);
    assert_eq!(opened(&mut window), [Vec::new()]);
    window.key(Key::Enter);
    assert_eq!(opened(&mut window), [ids(&["a"])]);
    window.key(Key::Enter);
    assert_eq!(opened(&mut window), [Vec::new()]);
    window.press_cell("a", "Note");
    window.key(Key::Enter);
    assert!(
        opened(&mut window).is_empty() && window.editor().is_some(),
        "it edits"
    );
}

/// `DTR-003`, J1.5: a press on details selects their row; a control inside works.
#[test]
fn dtr003_a_press_on_details_selects_their_row() {
    let mut window = open(app());
    window.host(|app| app.grid.set_opened_details([id("c")]));
    assert!(window.events().is_empty());
    let [left, top, width, height] = details(&window, "c").unwrap().visible;
    window.press_at((left + width - 30.0, top + height / 2.0));
    assert_eq!(window.selection(), ["c"]);
    window.press_control("d/c", "Ask c");
    assert_eq!(window.app().retried, [7]);
}

/// `DTR-004`, J1.3: details stay with their row through sorting and filtering and go with a row
/// that is gone.
#[test]
fn dtr004_details_stay_with_their_row() {
    let mut window = open(app());
    window.host(|app| app.grid.set_opened_details(ids(&["a", "e"])));
    let sorted = ViewConfig {
        sort: vec![sort("count", true)],
        ..ViewConfig::default()
    };
    // Count from above: f 6, d 5, e 4, a 3, c 2, b 1.
    window.host(|app| {
        app.grid.set_config(sorted.clone()).unwrap();
        app.refresh();
    });
    assert!(stands_below(&window, "a") && stands_below(&window, "e"));
    assert!(details(&window, "e").unwrap().rect[1] < details(&window, "a").unwrap().rect[1]);
    window.host(|app| {
        let filters = vec![filter("city", Filter::Is(vec![text("Aachen")]))];
        app.grid
            .set_config(ViewConfig { filters, ..sorted })
            .unwrap();
        app.refresh();
    });
    assert!(details(&window, "a").is_none() && stands_below(&window, "e"));
    window.host(|app| {
        app.grid.set_config(ViewConfig::default()).unwrap();
        app.refresh();
    });
    assert!(stands_below(&window, "a"), "it was open");
    window.host(|app| {
        app.rows.all.remove(0);
        app.refresh();
    });
    assert_eq!(window.app().grid.opened_details(), ids(&["e"]));
}

/// `DTR-005`, J1.5: details of rows of a provider.
#[test]
fn dtr005_rows_of_a_provider_have_details() {
    let columns = vec![column("name", "Name", 300.0, None)];
    let rows = RemoteRows::new(ids(&["name"]), Capabilities::ALL, RemoteLimits::default());
    let grid = DataGridState::new("grid", columns).provided_with(Capabilities::ALL);
    let mut app = App::new(grid, rows);
    app.setup = with_details;
    app.react = |app, event| {
        if let DataGridEvent::RowsNeeded { first, count, .. } = event {
            app.asked.extend(app.rows.need(*first, *count).load);
        }
    };
    let mut window = open(app);
    window.host(|app| {
        for one in std::mem::take(&mut app.asked) {
            let all = (one.first..(one.first + one.count).min(3)).map(|at| RemoteRow {
                id: id(&format!("n{at}")),
                values: vec![text("Name")],
            });
            let given = Block {
                rows: all.collect(),
                total: Some(3),
            };
            let answered = app.rows.answer(one.request_id, given).unwrap();
            assert!(answered.cancel.is_empty());
        }
        app.grid.reload(&app.rows).unwrap();
    });
    window.events();
    press_sign(&mut window, "n1");
    assert_eq!(opened(&mut window), [ids(&["n1"])]);
    assert!(stands_below(&window, "n1") && window.reads("More about n1"));
}

/// `DTR-001`, `DTR-005`, J1.5: in a tree only rows without others below them have details.
#[test]
fn dtr005_leaves_of_a_tree_have_details() {
    let mut app = App::new(DataGridState::new("grid", task_columns()).tree(), tasks());
    app.setup = with_details;
    let mut window = open(app);
    press_sign(&mut window, "roof");
    assert_eq!(opened(&mut window), [ids(&["roof"])]);
    assert!(stands_below(&window, "roof"));
    press_sign(&mut window, "plan");
    assert!(opened(&mut window).is_empty() && details(&window, "plan").is_none());
    assert!(
        window.row("permit").is_none(),
        "its sign closes the rows below it"
    );
}

/// `DTR-006`, J1.3: details are as wide as the visible part and stay there while the columns scroll
/// sideways.
#[test]
fn dtr006_details_stay_in_view_sideways() {
    let mut window = open(app());
    window.host(|app| app.grid.set_opened_details([id("b")]));
    let [left, _, width, _] = window.area();
    let before = details(&window, "b").unwrap().rect;
    // The lines at the sides and a bar for scrolling may take a little.
    assert!(
        (before[0] - left).abs() <= 2.0 && (before[2] - width).abs() <= 20.0,
        "{before:?}"
    );
    let city = window.head("City").rect[0];
    window.scroll(250.0, 0.0);
    assert!(window.has_head("Count") && (window.head("Note").rect[0] - city - 50.0).abs() < 2.0);
    let after = details(&window, "b").unwrap().rect;
    assert!((after[0] - before[0]).abs() < 1.0 && (after[2] - before[2]).abs() < 1.0);
    let content = window
        .elements()
        .into_iter()
        .find(|one| one.text.as_deref() == Some("More about b"));
    let content = content.unwrap();
    assert!(content.visible[2] > content.rect[2] - 0.5, "it is in view");
}

/// `DTR-006`, J1.4: on a phone the sign is large enough to tap, and the details fit the width.
#[test]
fn dtr006_details_open_on_a_phone() {
    let mut app = app();
    app.touch = true;
    app.size = (390.0, 600.0);
    let mut window = open_in(app, (390.0, 844.0));
    let touch = window.kit().ext::<Design>().size.touch;
    let sign = window.chevron_in(window.row("a").unwrap().rect).rect;
    assert!(
        sign[2] >= touch - 0.01 && sign[3] >= touch - 0.01,
        "{sign:?}"
    );
    crate::support::tap(&mut window.rt, sign, 1.0);
    window.settle();
    assert_eq!(opened(&mut window), [ids(&["a"])]);
    let [left, _, width, _] = details(&window, "a").unwrap().rect;
    assert!(left >= -0.5 && left + width <= 390.5);
}

/// `DTR-007`: the name of details says whose they are.
#[test]
fn dtr007_details_say_whose_they_are() {
    let mut window = open(app());
    window.host(|app| app.grid.set_opened_details(ids(&["a", "b"])));
    let words = window.texts().details;
    let all = crate::support::nodes(&mut window.rt);
    let mut names: Vec<_> = all
        .iter()
        .filter_map(|one| one["name"].as_str())
        .filter(|name| says(&words, name) && *name != words)
        .collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 2, "one name for each of both rows");
}

/// `detail-rows@v1`, quality: details that are not in view are not built.
#[test]
fn dtr001_only_visible_details_are_built() {
    let mut app = app();
    app.rows = Rows {
        columns: app.rows.columns.clone(),
        all: (0..1_000)
            .map(|at| {
                let cells = vec![text("Bonn"), text("sent"), CellValue::Missing, int(at)];
                (id(&format!("o{at}")), cells)
            })
            .collect(),
        above: Vec::new(),
    };
    app.refresh();
    let all: Vec<_> = app.rows.all.iter().map(|(row, _)| row.clone()).collect();
    app.grid.set_opened_details(all);
    let window = open(app);
    let built = window
        .elements()
        .into_iter()
        .filter(|one| one.key.as_deref().is_some_and(|key| key.starts_with("d/")));
    // 400 points hold at most five details of 80 points; some more may be built around them.
    let count = built.count();
    assert!((1..=25).contains(&count), "{count}");
}
