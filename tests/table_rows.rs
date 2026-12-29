//! Details of rows, rows below rows and boxes (`detail-rows`, `tree-table`, `bulk-actions`) without a
//! window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "data-grid")]

#[path = "support/table.rs"]
#[allow(dead_code, reason = "each test uses a part of it")]
mod support;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{Delimiter, ViewConfig, WriteOptions};
use rune_kit_extended::rune::{Key, Runtime, TouchPhase};
use rune_kit_extended::view::grid::{DataGridEvent, DataGridState};
use serde_json::Value;
use support::*;

fn detailed() -> App {
    let mut app = app(|grid| grid);
    app.details = true;
    app
}

#[test]
fn dtr001_the_sign_opens_the_details_below_the_row() {
    let mut rt = run(detailed());
    let before = rt.presented("r/0/c").unwrap().0;
    click(&mut rt, "r/0/b/c0/chevron");
    assert_eq!(
        events(&mut rt),
        [DataGridEvent::DetailsChanged(ids(&["b"]))]
    );
    let detail = rt.presented("more/b").unwrap().0;
    let row = rt.presented("r/0/b").unwrap().0;
    let after = rt.presented("r/0/c").unwrap().0;
    assert!(
        detail[1] >= row[1] + row[3] - 1.0,
        "{detail:?} below {row:?}"
    );
    assert!(after[1] - before[1] >= detail[3], "the next row makes room");
    assert!(says(&mut rt, "Details of Draft"));
    click(&mut rt, "r/0/b/c0/chevron");
    assert_eq!(events(&mut rt), [DataGridEvent::DetailsChanged(vec![])]);
    assert!(rt.find("more/b").is_none());
}

#[test]
fn dtr007_details_say_whose_they_are() {
    let mut app = detailed();
    app.grid.set_opened_details(ids(&["b", "e"]));
    let App { grid, rows, .. } = &mut app;
    grid.refresh(rows).unwrap();
    let mut rt = run(app);
    assert!(says(&mut rt, "Details of Draft") && says(&mut rt, "Details of Code"));
    assert!(!says(&mut rt, "Details of Review"));
}

#[test]
fn dtr002_keys_open_details_and_the_cursor_passes_them() {
    let mut rt = run(detailed());
    click(&mut rt, "r/0/b");
    events(&mut rt);
    let alt = rune_kit_extended::rune::Mods { alt: true, ..PLAIN };
    press(&mut rt, Key::Down, alt);
    assert_eq!(
        events(&mut rt),
        [DataGridEvent::DetailsChanged(ids(&["b"]))]
    );
    press(&mut rt, Key::Down, PLAIN);
    assert_eq!(rt.state.grid.cursor().unwrap().0, Id::new("c"));
    press(&mut rt, Key::Up, PLAIN);
    assert_eq!(rt.state.grid.cursor().unwrap().0, Id::new("b"));
    press(&mut rt, Key::Up, alt);
    assert!(rt.state.grid.opened_details().is_empty());
    // The last row has nothing below its details.
    rt.state.grid.set_opened_details(ids(&["f"]));
    let App { grid, rows, .. } = &mut rt.state;
    grid.refresh(rows).unwrap();
    click(&mut rt, "r/0/f");
    press(&mut rt, Key::Down, PLAIN);
    assert_eq!(rt.state.grid.cursor().unwrap().0, Id::new("f"));
}

#[test]
fn dtr003_a_press_on_details_selects_their_row() {
    let mut rt = run(detailed());
    click(&mut rt, "r/0/c/c0/chevron");
    events(&mut rt);
    click(&mut rt, "more/c");
    assert_eq!(rt.state.grid.selection(), ids(&["c"]));
}

#[test]
fn dtr004_details_stay_with_their_row_and_go_with_it() {
    let mut rt = run(detailed());
    let App { grid, rows, .. } = &mut rt.state;
    grid.set_opened_details(ids(&["b", "e"]));
    rows.0.remove(1);
    rows.0.reverse();
    grid.refresh(rows).unwrap();
    settle(&mut rt);
    assert_eq!(rt.state.grid.opened_details(), ids(&["e"]));
    let App { grid, rows, .. } = &mut rt.state;
    let csv = grid.export(rows, Delimiter::Csv, WriteOptions::default());
    assert_eq!(csv.lines().count(), 6, "details are no rows: {csv}");
}

#[test]
fn dtr005_details_of_a_provider() {
    let mut app = detailed();
    app.grid = DataGridState::new("grid", columns()).provided();
    app.grid.set_opened_details(ids(&["b", "d"]));
    app.grid.refresh(&app.rows).unwrap();
    let mut rt = run(app);
    assert!(rt.find("more/b").is_some() && rt.find("more/d").is_some());
    let at = |id: &str| rt.presented(id).unwrap().0[1];
    let order = [
        "r/0/a", "r/0/b", "more/b", "r/0/c", "r/0/d", "more/d", "r/0/e", "r/0/f",
    ];
    let tops: Vec<f32> = order.iter().map(|id| at(id)).collect();
    assert!(tops.is_sorted(), "{tops:?}");
    click(&mut rt, "r/0/e");
    assert_eq!(rt.state.grid.selection(), ids(&["e"]));
    click(&mut rt, "r/0/b/c0/chevron");
    assert!(rt.find("more/b").is_none() && rt.find("r/0/f").is_some());
}

#[test]
fn dtr006_a_finger_opens_details_with_a_large_sign() {
    let mut app = detailed();
    app.touch = true;
    app.size = (390.0, 700.0);
    let mut rt = run(app);
    let sign = rt.presented("r/0/b/c0/chevron").unwrap().0;
    assert!(sign[2] >= 44.0 && sign[3] >= 44.0, "{sign:?}");
    let (x, y) = (sign[0] + 4.0, sign[1] + 4.0);
    rt.touch(1, TouchPhase::Started, x, y, 0.0);
    rt.touch(1, TouchPhase::Ended, x, y, 0.05);
    settle(&mut rt);
    assert_eq!(rt.state.grid.opened_details(), ids(&["b"]));
    let detail = rt.presented("grid/details/b").unwrap().0;
    assert!(
        detail[0] >= 0.0 && detail[0] + detail[2] <= 390.0,
        "{detail:?}"
    );
    picture(&mut rt, (390, 700), "details-narrow.png");
}

fn tree() -> App {
    app(DataGridState::tree)
}

#[test]
fn trt010_rows_open_and_close_by_pointer_and_keys() {
    let mut rt = run(tree());
    assert!(says(&mut rt, "30"), "the sum of the rows below");
    click(&mut rt, "r/0/a/c0/chevron");
    assert_eq!(
        events(&mut rt),
        [DataGridEvent::ClosedRowsChanged(ids(&["a"]))]
    );
    assert!(!shown(&rt, "b") && shown(&rt, "e"));
    assert_eq!(rt.state.grid.plan().count, 6, "closing filters nothing");
    click(&mut rt, "r/0/a/c0");
    press(&mut rt, Key::Right, PLAIN);
    assert!(shown(&rt, "b"), "the right key opens");
    press(&mut rt, Key::Right, PLAIN);
    let (row, column) = rt.state.grid.cursor().unwrap();
    assert_eq!((row.as_str(), column.as_str()), ("a", "c1"), "then goes on");
    press(&mut rt, Key::Left, PLAIN);
    press(&mut rt, Key::Left, PLAIN);
    assert!(
        !shown(&rt, "b"),
        "the left key closes from the first column"
    );
    press(&mut rt, Key::Enter, PLAIN);
    assert!(
        rt.find("grid/editor").is_some(),
        "a cell with an editor opens it"
    );
}

#[test]
fn trt011_a_closed_row_takes_the_cursor_and_the_editor_along() {
    let mut rt = run(tree());
    click(&mut rt, "r/0/b");
    press(&mut rt, Key::Enter, PLAIN);
    events(&mut rt);
    click(&mut rt, "r/0/a/c0/chevron");
    let cursor = |rt: &Runtime<App>| rt.state.grid.cursor().map(|(row, _)| row);
    assert_eq!(cursor(&rt), Some(Id::new("a")));
    assert!(rt.find("grid/editor").is_none());
    assert_eq!(rt.state.grid.selection(), ids(&["a"]));
    let told = events(&mut rt);
    assert!(told.contains(&DataGridEvent::SelectionChanged(ids(&["a"]))));
    press(&mut rt, Key::Down, PLAIN);
    assert_eq!(cursor(&rt), Some(Id::new("d")), "the keys go on from there");

    // Several selected rows stay selected.
    click(&mut rt, "r/0/a/c0/chevron");
    click(&mut rt, "r/0/b");
    press(&mut rt, Key::Down, shift());
    assert_eq!(rt.state.grid.selection(), ids(&["b", "c"]));
    click(&mut rt, "r/0/a/c0/chevron");
    assert_eq!(rt.state.grid.selection(), ids(&["b", "c"]));
    assert_eq!(cursor(&rt), None);

    // The boxes select rows without the cursor.
    let mut rt = run(app(|g| g.tree().with_boxes()));
    click(&mut rt, "grid/tick/c");
    click(&mut rt, "r/0/b");
    click(&mut rt, "r/0/a/c0/chevron");
    assert_eq!(cursor(&rt), Some(Id::new("a")));
    assert_eq!(rt.state.grid.selection(), ids(&["c"]));
}

#[test]
fn trt012_a_search_shows_where_its_hits_stand() {
    let mut app = tree();
    app.grid.set_closed_rows(ids(&["a", "d"]));
    let config = ViewConfig {
        search: "Test".into(),
        ..ViewConfig::default()
    };
    app.grid.set_config(config).unwrap();
    app.grid.refresh(&app.rows).unwrap();
    assert_eq!(app.grid.plan().count, 1);
    let mut rt = run(app);
    assert!(shown(&rt, "d") && shown(&rt, "f") && !shown(&rt, "e") && !shown(&rt, "a"));
    let glyph = "r/0/d/c0/chevron/glyph";
    assert!(rt.find(glyph).is_none(), "context cannot be closed");
    picture(&mut rt, (700, 460), "tree-search.png");
}

#[test]
fn trt013_a_wrong_tree_shows_the_error_state() {
    let mut app = tree();
    app.rows.0[0].above = Some(Id::new("b"));
    assert_eq!(
        app.grid.refresh(&app.rows).unwrap_err().code(),
        "dependency_cycle"
    );
    let rt = run(app);
    assert!(rt.find("grid/state").is_some());
}

#[test]
fn trt014_leaves_of_a_tree_have_details() {
    let mut app = tree();
    app.details = true;
    let mut rt = run(app);
    click(&mut rt, "r/0/e/c0/chevron");
    assert!(rt.find("more/e").is_some());
    click(&mut rt, "r/0/d/c0/chevron");
    assert!(rt.find("more/d").is_none() && !shown(&rt, "e"));
}

fn boxed() -> App {
    app(DataGridState::with_boxes)
}

#[test]
fn bka010_boxes_select_rows_without_keys() {
    let mut rt = run(boxed());
    click(&mut rt, "grid/tick/b");
    click(&mut rt, "grid/tick/e");
    assert_eq!(rt.state.grid.selection(), ids(&["b", "e"]));
    let known = events(&mut rt);
    assert_eq!(
        known.last(),
        Some(&DataGridEvent::SelectionChanged(ids(&["b", "e"])))
    );
    click(&mut rt, "r/0/c");
    assert_eq!(
        rt.state.grid.selection(),
        ids(&["b", "e"]),
        "a press moves the cursor"
    );
    assert!(events(&mut rt).is_empty());
    picture(&mut rt, (700, 460), "boxes.png");
    press(&mut rt, Key::Text(" ".into()), PLAIN);
    assert_eq!(rt.state.grid.selection(), ids(&["b", "c", "e"]));
    press(&mut rt, Key::End, command());
    press(&mut rt, Key::Text(" ".into()), shift());
    assert_eq!(rt.state.grid.selection(), ids(&["b", "c", "d", "e", "f"]));
    press(&mut rt, Key::Escape, PLAIN);
    assert!(rt.state.grid.selection().is_empty());
}

#[test]
fn bka011_the_box_above_selects_all_and_none() {
    let mut rt = run(boxed());
    click(&mut rt, "grid/tick/b");
    let above = |rt: &mut Runtime<App>, checked: &str| {
        let all = nodes(rt);
        // Every node around the box holds its words too, so the shortest one is the box.
        let named = all.iter().map(Value::to_string);
        let named = named.filter(|n| n.contains("Select all shown rows"));
        let named = named.min_by_key(String::len).unwrap();
        assert!(named.contains(checked), "{named}");
    };
    above(&mut rt, "mixed");
    click(&mut rt, "grid/tick-all");
    assert_eq!(rt.state.grid.selection().len(), 6);
    above(&mut rt, "\"checked\"");
    click(&mut rt, "grid/tick-all");
    assert!(rt.state.grid.selection().is_empty());
    click(&mut rt, "r/0/a");
    press(&mut rt, Key::Command('a'), command());
    assert_eq!(rt.state.grid.selection().len(), 6);
    assert!(says(&mut rt, "Select all shown rows"));
}

#[test]
fn bka012_a_row_that_goes_is_not_selected() {
    let mut rt = run(boxed());
    rt.state.grid.select_rows(ids(&["b", "gone", "c"]));
    rt.state.rows.0.remove(1);
    let App { grid, rows, .. } = &mut rt.state;
    grid.refresh(rows).unwrap();
    assert_eq!(rt.state.grid.selection(), ids(&["c"]));
}

#[test]
fn rows_are_drawn_in_light_and_dark() {
    for dark in [false, true] {
        let mut app = tree();
        app.dark = dark;
        app.details = true;
        app.grid.set_opened_details(ids(&["b"]));
        app.grid.refresh(&app.rows).unwrap();
        let mut rt = run(app);
        let name = if dark {
            "tree-dark.png"
        } else {
            "tree-light.png"
        };
        picture(&mut rt, (700, 460), name);
    }
}
