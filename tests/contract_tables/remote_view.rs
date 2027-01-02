//! `grid-data-providers@v1` in the window: a table of a server, read in blocks.

use rune_kit_extended::model::base::Applied;
use rune_kit_extended::model::grid::{
    Block, Capabilities, CellValue, FailureReason, Filter, LoadFailure, RemoteLimits, RemoteRow,
    RemoteRows, RowSource, ViewConfig,
};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::grid::{DataGridEvent, DataGridState};

use crate::fixture::{
    App, Window, change, column, filter, id, ids, int, middle, open, says, sort, text,
};
use rune_kit_extended::model::grid::Editor;

const LIMITS: RemoteLimits = RemoteLimits {
    block: 50,
    blocks: 6,
    pending: 10,
    rows: 100_000,
};

/// The host: it asks its server for what the grid needs and tells the rows each new query.
fn host(app: &mut App<RemoteRows>, event: &DataGridEvent) {
    match event {
        DataGridEvent::RowsNeeded { first, count, .. } => {
            let requests = app.rows.need(*first, *count);
            app.asked
                .retain(|one| !requests.cancel.contains(&one.request_id));
            app.cancelled.extend(requests.cancel);
            app.asked.extend(requests.load);
        }
        DataGridEvent::ConfigChanged(config) => query(app, config),
        DataGridEvent::Edited(changes) => app.rows.hold(changes).unwrap(),
        _ => {}
    }
}

fn query(app: &mut App<RemoteRows>, config: &ViewConfig) {
    let gone = app.rows.arrange(config);
    app.asked.retain(|one| !gone.contains(&one.request_id));
    app.cancelled.extend(gone);
    app.grid.reload(&app.rows).unwrap();
}

/// The rows `first..first + count` of a server with the rows n0, n1 and so on.
fn block(first: usize, count: usize, total: usize) -> Block {
    let row = |at: usize| RemoteRow {
        id: id(&format!("n{at}")),
        values: vec![text(&format!("Name {at}")), int(i64::try_from(at).unwrap())],
    };
    Block {
        rows: (first..(first + count).min(total)).map(row).collect(), // empty beyond the end
        total: Some(total),
    }
}

fn open_with(can: Capabilities) -> Window<RemoteRows> {
    let columns = vec![
        column("name", "Name", 300.0, Some(Editor::Text)),
        column("n", "Number", 200.0, Some(Editor::Integer)),
    ];
    let rows = RemoteRows::new(ids(&["name", "n"]), can, LIMITS);
    let mut app = App::new(DataGridState::new("grid", columns).provided_with(can), rows);
    app.react = host;
    app.parts.bar = true;
    app.parts.columns = true;
    open(app)
}

/// Answers everything that is open, and what the grid asks for then.
fn serve(window: &mut Window<RemoteRows>, total: usize) {
    for _ in 0..10 {
        if window.app().asked.is_empty() {
            return;
        }
        window.host(|app| {
            let mut gone = Vec::new();
            for one in std::mem::take(&mut app.asked) {
                if gone.contains(&one.request_id) {
                    continue;
                }
                let given = block(one.first, one.count, total);
                let answered = app.rows.answer(one.request_id, given).unwrap();
                assert_eq!(answered.applied, Applied::Accepted);
                // What lies beyond the end is no longer open.
                gone.extend(answered.cancel);
            }
            app.grid.reload(&app.rows).unwrap();
        });
    }
    panic!("the grid asks without end");
}

/// J1.1 to J1.4, `GDP-001` to `GDP-003`, `GDP-020`: the first blocks show as loading, then as rows;
/// far below other blocks are read, and the cache keeps its limit.
#[test]
fn j1_a_remote_table_is_read() {
    let mut window = open_with(Capabilities::ALL);
    let loading = window.messages().loading;
    let mut firsts: Vec<_> = window.app().asked.iter().map(|one| one.first).collect();
    firsts.sort_unstable();
    assert_eq!(firsts, [0, 50]);
    assert!(window.tells(&loading) && !window.reads("Name 0"));
    serve(&mut window, 10_000);
    assert_eq!(window.written("n0", "Name"), "Name 0");
    for _ in 0..12 {
        window.scroll(0.0, 5_000.0);
        serve(&mut window, 10_000);
        assert!(
            window.app().rows.loaded_rows() <= 300,
            "six blocks of 50 rows"
        );
    }
    assert!(window.row("n0").is_none() && !window.shown().is_empty());
}

/// `GDP-042`, `GDP-040`, J3.1: the rows of a failed block say that they are not loaded; *try again*
/// asks for that block alone and gives the focus to the grid.
#[test]
fn gdp042_a_failed_block_is_retried_by_pointer() {
    retry(|window, button| window.press_at(middle(button)));
}

/// `GDP-042`: the same by keyboard.
#[test]
fn gdp042_a_failed_block_is_retried_by_keyboard() {
    retry(|window, button| {
        let all = window.elements();
        let found = all
            .into_iter()
            .find(|one| one.rect == button && one.role == "button");
        window.reach(&found.expect("the button"));
        window.key(Key::Enter);
    });
}

fn retry(press: fn(&mut Window<RemoteRows>, [f32; 4])) {
    let mut window = open_with(Capabilities::ALL);
    let words = window.messages();
    window.host(|app| {
        for one in std::mem::take(&mut app.asked) {
            if one.first == 0 {
                assert_eq!(app.rows.fail(one.request_id, "offline"), Applied::Accepted);
            } else {
                let given = block(one.first, one.count, 10_000);
                let answered = app.rows.answer(one.request_id, given).unwrap();
                assert_eq!(answered.applied, Applied::Accepted);
            }
        }
        app.grid.reload(&app.rows).unwrap();
        app.failures = app.rows.failures();
        app.events.clear();
    });
    assert!(
        window.app().asked.is_empty(),
        "a failed block is not asked for by itself"
    );
    assert!(window.tells(&words.grid_row_failed));
    assert!(!window.tells(&words.loading), "not as loading");
    let buttons: Vec<_> = retries(&window);
    assert_eq!(buttons.len(), 1);
    press(&mut window, buttons[0]);
    assert_eq!(window.app().retried, [0]);
    let grid = window.area();
    let focused = window.elements().into_iter().find(|one| one.focused);
    let (x, y) = middle(focused.expect("something has the focus").visible);
    assert!((grid[0]..=grid[0] + grid[2]).contains(&x));
    assert!(
        (grid[1]..=grid[1] + grid[3]).contains(&y),
        "the grid has the focus"
    );
    window.host(|app| {
        let requests = app.rows.retry(0);
        assert_eq!(requests.load.len(), 1);
        assert_eq!((requests.load[0].first, requests.load[0].count), (0, 50));
        app.asked = requests.load;
        app.failures = app.rows.failures();
    });
    assert!(retries(&window).is_empty());
    serve(&mut window, 10_000);
    assert_eq!(window.written("n0", "Name"), "Name 0");
}

/// The buttons of the list of failures: those above the grid whose line names failed rows.
fn retries(window: &Window<RemoteRows>) -> Vec<[f32; 4]> {
    let words = window.messages();
    let all = window.elements();
    let lines: Vec<_> = all
        .iter()
        .filter(|one| {
            one.text.as_deref().is_some_and(|said| {
                says(&words.grid_rows_failed, said) || says(&words.grid_rows_refused, said)
            })
        })
        .map(|one| middle(one.rect).1)
        .collect();
    let buttons = all.iter().filter(|one| {
        let [_, top, _, height] = one.rect;
        one.role == "button"
            && one.path.contains("grid")
            && !one.path.contains("grid/columns")
            && !one.path.contains("grid/filter")
            && lines.iter().any(|y| (top..=top + height).contains(y))
    });
    buttons.map(|one| one.rect).collect()
}

/// `GDP-042`: a retry is offered for the three listed blocks nearest to the rows in view.
#[test]
fn gdp042_three_failures_are_offered() {
    let mut window = open_with(Capabilities::ALL);
    serve(&mut window, 10_000);
    window.host(|app| {
        let failure = |first: usize| LoadFailure {
            first,
            count: 50,
            reason: FailureReason::Host(format!("reason {first}")),
        };
        app.failures = [100, 150, 200, 250].map(failure).to_vec();
    });
    let buttons = retries(&window);
    assert_eq!(buttons.len(), 3);
    for button in buttons {
        window.press_at(middle(button));
    }
    let mut offered = window.app().retried.clone();
    offered.sort_unstable();
    assert_eq!(offered, [100, 150, 200], "the host lists the nearest first");
}

/// `GDP-050`, J2.2: a provider that declares nothing has no sorting, no filters, no search and no
/// grouping, and `set_config` drops what it cannot do.
#[test]
fn gdp050_only_declared_abilities_are_offered() {
    let none = Capabilities::default();
    for (can, offered) in [(Capabilities::ALL, true), (none, false)] {
        let mut window = open_with(can);
        serve(&mut window, 1_000);
        let words = window.messages();
        let search = window.elements().iter().any(|one| {
            matches!(one.role, "textbox" | "searchbox")
                && one
                    .accessible_name
                    .as_deref()
                    .is_some_and(|name| says(&words.grid_search, name))
        });
        assert_eq!(search, offered, "the search field");
        let sorters = [
            &words.grid_sort,
            &words.grid_sort_none,
            &words.grid_sort_ascending,
        ];
        let sorter = sorters
            .iter()
            .any(|one| window.manager("n", "Number", one).is_some());
        assert_eq!(sorter, offered, "the button that sorts");
        assert!(
            window
                .manager("n", "Number", &words.grid_group_add)
                .is_none()
        );
        window.events();
        let [left, top, _, height] = window.head("Number").rect;
        window.press_at((left + 20.0, top + height / 2.0));
        let told = window.events();
        let sorted = told
            .iter()
            .any(|one| matches!(one, DataGridEvent::ConfigChanged(_)));
        assert_eq!(sorted, offered, "the title of the column");
    }
}

/// `GDP-050`: `set_config` drops a search, filters, an order and groups that are not declared.
#[test]
fn gdp050_an_arrangement_loses_what_is_not_declared() {
    let wanted = ViewConfig {
        sort: vec![sort("n", true)],
        filters: vec![filter("n", Filter::AtLeast(int(5)))],
        search: "Name".to_owned(),
        group: ids(&["name"]),
        ..ViewConfig::default()
    };
    let only_sort = Capabilities {
        sort: true,
        ..Capabilities::default()
    };
    let mut window = open_with(only_sort);
    window.app().grid.set_config(wanted.clone()).unwrap();
    let kept = window.app().grid.config().clone();
    assert_eq!(kept.sort, wanted.sort);
    assert!(kept.filters.is_empty() && kept.search.is_empty() && kept.group.is_empty());
    let mut window = open_with(Capabilities::ALL);
    window.app().grid.set_config(wanted.clone()).unwrap();
    let kept = window.app().grid.config().clone();
    assert!(kept.filters.len() == 1 && kept.search == "Name");
    assert!(kept.group.is_empty(), "a provider has no groups");
}

/// `GDP-051`, `GDP-004`, J2.1: a selected row stays selected when the blocks are dropped, sorted
/// anew and loaded again; late answers are `Stale`.
#[test]
fn gdp051_the_selection_survives_new_blocks() {
    let mut window = open_with(Capabilities::ALL);
    serve(&mut window, 10_000);
    window.press_cell("n2", "Name");
    assert_eq!(window.selection(), ["n2"]);
    window.scroll(0.0, 5_000.0);
    let open = window.app().asked.clone();
    assert!(!open.is_empty());
    let sorter = window.sorter("n");
    window.press_at(middle(sorter.visible));
    let cancelled = window.app().cancelled.clone();
    for one in &open {
        assert!(cancelled.contains(&one.request_id));
        let late = block(one.first, one.count, 10_000);
        let answered = window.app().rows.answer(one.request_id, late).unwrap();
        assert_eq!(answered.applied, Applied::Stale);
    }
    assert_eq!(window.selection(), ["n2"]);
    serve(&mut window, 10_000);
    assert_eq!(window.selection(), ["n2"]);
}

/// `GDP-052`, J2.3: without rows a provider shows the empty preset, and the no-result preset while
/// a filter or a search is set.
#[test]
fn gdp052_a_provider_without_rows_shows_a_preset() {
    let mut window = open_with(Capabilities::ALL);
    let words = window.messages();
    serve(&mut window, 0);
    assert!(window.tells(&words.empty) && !window.tells(&words.no_results));
    let searched = ViewConfig {
        search: "nowhere".to_owned(),
        ..ViewConfig::default()
    };
    let filtered = ViewConfig {
        filters: vec![filter("n", Filter::AtLeast(int(5)))],
        ..ViewConfig::default()
    };
    for config in [searched, filtered] {
        window.host(|app| {
            app.grid.set_config(config).unwrap();
            let config = app.grid.config().clone();
            query(app, &config);
        });
        serve(&mut window, 0);
        assert!(window.tells(&words.no_results) && !window.tells(&words.empty));
    }
}

/// J4.1, `GDP-022`, `GDP-030`: an edited row stays cached and pending while the user scrolls far;
/// accepting writes the value, rejecting keeps the old one.
#[test]
fn j4_an_edit_waits_for_its_answer() {
    let mut window = open_with(Capabilities::ALL);
    serve(&mut window, 10_000);
    window.edit_cell("n1", "Number");
    window.replace("99");
    window.key(Key::Enter);
    let edit = [change("n1", "n", int(1), int(99))];
    assert_eq!(window.app().rows.pending(), ids(&["n1"]));
    for _ in 0..10 {
        window.scroll(0.0, 5_000.0);
        serve(&mut window, 10_000);
    }
    let held = |window: &mut Window<RemoteRows>| {
        let rows = &window.app().rows;
        rows.is_loaded(1).then(|| rows.value(1, &id("n")))
    };
    assert_eq!(held(&mut window), Some(int(1)), "the block is not dropped");
    window.host(|app| {
        let gone = app.rows.accept(&edit);
        app.asked.retain(|one| !gone.contains(&one.request_id));
    });
    assert_eq!(held(&mut window), Some(CellValue::Integer(99)));
    assert!(window.app().rows.pending().is_empty());
}

/// `GDP-023`: while an editor is open, the grid keeps its row, however far the user scrolls.
#[test]
fn gdp023_the_grid_keeps_the_row_of_its_editor() {
    let mut window = open_with(Capabilities::ALL);
    serve(&mut window, 10_000);
    window.edit_cell("n1", "Number");
    assert!(window.editor().is_some());
    for _ in 0..10 {
        window.scroll(0.0, 5_000.0);
        serve(&mut window, 10_000);
    }
    let rows = &window.app().rows;
    assert!(rows.pending().is_empty(), "nothing is changed yet");
    assert!(rows.is_loaded(1) && !rows.is_loaded(60));
}
