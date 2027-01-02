//! `range-entry@v1` in the window: `RGE-010` to `RGE-017` and both journeys.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    Block, Capabilities, CellBlock, CellValue, Editor, RemoteLimits, RemoteRow, RemoteRows,
    RowSource, ViewConfig,
};
use rune_kit_extended::rune::{ElementInfo, Key, Mods};
use rune_kit_extended::view::grid::{DataGridEvent, DataGridState};

use crate::fixture::{
    App, Rows, Window, column, edits, id, ids, int, middle, open, order_columns, orders, store,
    text,
};

/// Six rows r0 to r5 with a name and three months; January begins with 10 and 20.
fn plan_rows() -> Rows {
    let none = CellValue::Missing;
    let row = |name: &str, first: CellValue| vec![text(name), first, none.clone(), none.clone()];
    let all = vec![
        ("r0", row("Ada", int(10))),
        ("r1", row("Bea", int(20))),
        ("r2", row("Cem", none.clone())),
        ("r3", row("Dora", none.clone())),
        ("r4", row("Emil", none.clone())),
        ("r5", row("Fee", none.clone())),
    ];
    Rows::new(&["name", "jan", "feb", "mar"], all)
}

fn plan_app() -> App<Rows> {
    let month = |key: &str, title: &str| column(key, title, 110.0, Some(Editor::Integer));
    let columns = vec![
        column("name", "Name", 140.0, Some(Editor::Text)),
        month("jan", "January"),
        month("feb", "February"),
        month("mar", "March"),
    ];
    let mut app = App::new(
        DataGridState::new("grid", columns).with_blocks(),
        plan_rows(),
    );
    app.react = store;
    app
}

fn open_plan() -> Window<Rows> {
    open(plan_app())
}

/// A host that accepts at most 100.
fn open_checked() -> Window<Rows> {
    let mut app = plan_app();
    app.setup = |grid, _| {
        grid.check(|_, _, _, value| match value {
            CellValue::Integer(number) if *number > 100 => Some("At most 100 hours".to_owned()),
            _ => None,
        })
    };
    open(app)
}

fn corners(block: &CellBlock) -> [Id; 4] {
    let (mut rows, mut columns) = (
        [block.from.0.clone(), block.to.0.clone()],
        [block.from.1.clone(), block.to.1.clone()],
    );
    rows.sort();
    columns.sort();
    let ([top, bottom], [left, right]) = (rows, columns);
    [top, bottom, left, right]
}

fn block(window: &mut Window<Rows>) -> Option<[Id; 4]> {
    window.app().grid.block().as_ref().map(corners)
}

/// The upper and the lower row, and both columns in the order of their names.
fn of(rows: [&str; 2], columns: [&str; 2]) -> [Id; 4] {
    [id(rows[0]), id(rows[1]), id(columns[0]), id(columns[1])]
}

fn blocks(events: &[DataGridEvent]) -> Vec<[Id; 4]> {
    let all = events.iter().filter_map(|one| match one {
        DataGridEvent::BlockChanged(block) => Some(corners(block)),
        _ => None,
    });
    all.collect()
}

fn select(window: &mut Window<Rows>, from: (&str, &str), to: (&str, &str)) {
    let block = CellBlock {
        from: (id(from.0), id(from.1)),
        to: (id(to.0), id(to.1)),
    };
    window.host(|app| assert!(app.grid.select_block(&block)));
    window.events();
}

fn values(window: &mut Window<Rows>, column: &str) -> Vec<CellValue> {
    let rows = &window.app().rows;
    rows.all
        .iter()
        .map(|(row, _)| rows.at(row.as_str(), column))
        .collect()
}

fn numbers(all: &[i64]) -> Vec<CellValue> {
    let filled = all.iter().map(|one| int(*one));
    filled
        .chain(std::iter::repeat(CellValue::Missing))
        .take(6)
        .collect()
}

/// `RGE-010`: Shift with the arrows, with a press and a drag select a block from the cursor; each
/// new block is told once.
#[test]
fn rge010_blocks_are_selected() {
    let mut window = open_plan();
    window.press_cell("r1", "January");
    window.events();
    window.key_with(Key::Down, Mods::SHIFT);
    assert_eq!(blocks(&window.events()), [of(["r1", "r2"], ["jan", "jan"])]);
    window.key_with(Key::Right, Mods::SHIFT);
    assert_eq!(blocks(&window.events()), [of(["r1", "r2"], ["feb", "jan"])]);
    assert_eq!(block(&mut window), Some(of(["r1", "r2"], ["feb", "jan"])));
    assert_eq!(
        window.cursor(),
        Some(("r1".into(), "jan".into())),
        "the cursor stays"
    );
    window.holding(Mods::SHIFT, |window| window.press_cell("r4", "January"));
    assert_eq!(blocks(&window.events()), [of(["r1", "r4"], ["jan", "jan"])]);
    let (from, to) = (window.place("r2", "January"), window.place("r4", "March"));
    window.drag(from, to);
    let told = blocks(&window.events());
    assert_eq!(told.last(), Some(&of(["r2", "r4"], ["jan", "mar"])));
    let mut once = told.clone();
    once.dedup();
    assert_eq!(told, once, "the same block is not told twice");
}

/// `RGE-010`, catalog *keys*: with Ctrl or Cmd to the edge, all, and back to one cell.
#[test]
fn rge010_keys_select_up_to_the_edge() {
    let mut window = open_plan();
    window.press_cell("r1", "January");
    window.key_with(Key::Down, Mods::SHIFT | Mods::CMD);
    assert_eq!(block(&mut window), Some(of(["r1", "r5"], ["jan", "jan"])));
    window.key_with(Key::Right, Mods::SHIFT | Mods::CMD);
    assert_eq!(block(&mut window), Some(of(["r1", "r5"], ["jan", "mar"])));
    window.command('a');
    // All columns: by their names, February is first and the names are last.
    let all = window.app().grid.block().unwrap();
    let ends = [all.from.1.as_str(), all.to.1.as_str()];
    assert!(ends.contains(&"name") && ends.contains(&"mar"), "{all:?}");
    let ends = [all.from.0.as_str(), all.to.0.as_str()];
    assert!(ends.contains(&"r0") && ends.contains(&"r5"), "{all:?}");
    window.key(Key::Escape);
    let one = window.app().grid.block();
    assert!(one.is_none_or(|one| one.from == one.to), "one cell");
}

/// J1.1, `RGE-001`, `RGE-010`, `RGE-013`: 10 and 20 are typed, and the keys fill 30, 40 and 50.
#[test]
fn j1_a_plan_is_filled_by_keyboard() {
    let mut window = open_plan();
    window.press_cell("r0", "February");
    window.write("10");
    window.key(Key::Enter);
    window.write("20");
    window.key(Key::Enter);
    assert_eq!(edits(&window.events()).len(), 2);
    window.press_cell("r0", "February");
    for _ in 0..4 {
        window.key_with(Key::Down, Mods::SHIFT);
    }
    window.events();
    window.command('d');
    let all = edits(&window.events());
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].len(), 3);
    assert_eq!(values(&mut window, "feb"), numbers(&[10, 20, 30, 40, 50]));
}

/// The handle at the corner of the block.
fn handle(window: &Window<Rows>) -> ElementInfo {
    let all = window.elements();
    let found = all.into_iter().find(|one| {
        let key = one.key.as_deref().unwrap_or("");
        key == "fill" || key.ends_with("/fill")
    });
    found.expect("a handle")
}

/// `RGE-011`, J1.1: dragging the handle down fills the cells that it passes.
#[test]
fn rge011_the_handle_fills() {
    let mut window = open_plan();
    window.press_cell("r0", "January");
    window.key_with(Key::Down, Mods::SHIFT);
    let from = middle(handle(&window).rect);
    let to = window.place("r4", "January");
    window.events();
    window.drag(from, to);
    assert_eq!(edits(&window.events()).len(), 1);
    assert_eq!(values(&mut window, "jan"), numbers(&[10, 20, 30, 40, 50]));
}

/// `RGE-011`: the longer way decides the direction.
#[test]
fn rge011_the_longer_way_decides() {
    let mut window = open_plan();
    window.press_cell("r0", "January");
    let from = middle(handle(&window).rect);
    // Two columns to the right and one row down.
    let to = window.place("r1", "March");
    window.events();
    window.drag(from, to);
    let all = edits(&window.events());
    assert_eq!(all.len(), 1);
    let mut cells: Vec<_> = all[0]
        .iter()
        .map(|one| (one.row.as_str(), one.column.as_str(), one.after.clone()))
        .collect();
    cells.sort_by_key(|one| one.1);
    assert_eq!(cells, [("r0", "feb", int(10)), ("r0", "mar", int(10))]);
}

/// `RGE-012`, J1.4: on a phone a button makes the next tap the other corner, and buttons fill and
/// empty the block.
#[test]
fn rge012_buttons_do_it_without_keys() {
    let mut app = plan_app();
    app.touch = true;
    let mut window = open(app);
    window.press_cell("r0", "January");
    window.click("grid/block/extend");
    window.press_cell("r3", "January");
    assert_eq!(block(&mut window), Some(of(["r0", "r3"], ["jan", "jan"])));
    window.events();
    window.click("grid/block/down");
    assert_eq!(edits(&window.events()).len(), 1);
    assert_eq!(values(&mut window, "jan"), numbers(&[10, 20, 30, 40]));
    window.click("grid/block/empty");
    assert_eq!(edits(&window.events()).len(), 1);
    assert_eq!(values(&mut window, "jan"), numbers(&[]));
    window.press_cell("r0", "Name");
    assert_eq!(window.cursor().unwrap().1, "name", "a tap is a tap again");
}

/// `RGE-012`, `RGE-013`, J1.2: fill to the right by button and by keys; a name is repeated.
#[test]
fn rge013_keys_fill_and_empty() {
    for button in [true, false] {
        let mut window = open_plan();
        select(&mut window, ("r0", "jan"), ("r1", "mar"));
        if button {
            window.click("grid/block/right");
        } else {
            window.press_cell("r0", "January");
            window.holding(Mods::SHIFT, |window| window.press_cell("r1", "March"));
            window.events();
            window.command('r');
        }
        let all = edits(&window.events());
        assert_eq!((all.len(), all[0].len()), (1, 4), "button: {button}");
        assert_eq!(values(&mut window, "mar"), numbers(&[10, 20]));
    }
    let mut window = open_plan();
    window.press_cell("r0", "Name");
    window.holding(Mods::SHIFT, |window| window.press_cell("r2", "Name"));
    window.events();
    window.command('d');
    assert_eq!(edits(&window.events()).len(), 1);
    let names = values(&mut window, "name");
    assert_eq!(
        names[..4],
        [text("Ada"), text("Ada"), text("Ada"), text("Dora")]
    );
    for key in [Key::Delete, Key::Backspace] {
        window.press_cell("r3", "Name");
        window.holding(Mods::SHIFT, |window| window.press_cell("r3", "January"));
        window.host(|app| {
            app.rows.all[3].1[0] = text("Dora");
            app.refresh();
        });
        window.events();
        window.key(key.clone());
        let all = edits(&window.events());
        // January is empty already.
        assert_eq!((all.len(), all[0].len()), (1, 1), "{key:?}");
        window.key(key);
        assert!(edits(&window.events()).is_empty(), "nothing changes");
    }
}

/// `RGE-003`, J1.2: a name does not go into a column of numbers; the user is told.
#[test]
fn rge003_a_name_is_not_filled_into_numbers() {
    let mut window = open_plan();
    window.press_cell("r0", "Name");
    window.holding(Mods::SHIFT, |window| window.press_cell("r1", "January"));
    window.events();
    let before: Vec<_> = window
        .elements()
        .into_iter()
        .filter_map(|one| one.text)
        .collect();
    window.command('r');
    assert!(edits(&window.events()).is_empty());
    let after: Vec<_> = window
        .elements()
        .into_iter()
        .filter_map(|one| one.text)
        .collect();
    assert_ne!(before, after, "an error shows");
}

/// `RGE-014`, J1.4: typing opens the editor with what was typed; Enter and Tab commit and go on,
/// with Shift back.
#[test]
fn rge014_typing_edits_and_goes_on() {
    let mut window = open_plan();
    window.press_cell("r2", "February");
    window.events();
    window.write("7");
    let editor = window.editor().expect("an editor");
    assert_eq!(editor.text.as_deref(), Some("7"));
    for (key, mods, next) in [
        (Key::Enter, Mods::NONE, ("r3", "feb")),
        (Key::Tab, Mods::NONE, ("r3", "mar")),
        (Key::Enter, Mods::SHIFT, ("r2", "mar")),
        (Key::Tab, Mods::SHIFT, ("r2", "feb")),
    ] {
        let at = window.cursor();
        if window.editor().is_none() {
            window.write("8");
        }
        window.key_with(key.clone(), mods);
        assert_eq!(edits(&window.events()).len(), 1, "{key:?} at {at:?}");
        assert!(window.editor().is_none());
        assert_eq!(
            window.cursor(),
            Some((next.0.into(), next.1.into())),
            "{key:?}"
        );
    }
    assert_eq!(window.app().rows.at("r2", "feb"), int(7));
    assert_eq!(window.app().rows.at("r3", "mar"), int(8));
}

/// `RGE-015`, J2.1: a fill with a refused value proposes nothing, says why and marks the cell.
#[test]
fn rge015_a_refused_fill_changes_nothing() {
    let mut window = open_checked();
    window.host(|app| {
        app.rows.all[0].1[1] = int(90);
        app.rows.all[1].1[1] = int(100);
        app.refresh();
    });
    window.press_cell("r0", "January");
    window.holding(Mods::SHIFT, |window| window.press_cell("r2", "January"));
    window.events();
    let refused = window.cell("r2", "January").rect;
    let before = window.picture().colors(refused);
    window.command('d');
    assert!(edits(&window.events()).is_empty());
    assert!(window.reads("At most 100 hours"));
    assert_eq!(window.app().rows.at("r2", "jan"), CellValue::Missing);
    let now = window.cell("r2", "January").rect;
    assert_ne!(window.picture().colors(now), before, "the cell is marked");
}

/// `RGE-015`: a paste with a refused value proposes nothing; a refused entry stays in its editor.
#[test]
fn rge015_a_refused_entry_stays_in_its_editor() {
    let mut window = open_checked();
    window.press_cell("r2", "February");
    window.events();
    window.paste("50\n500");
    assert!(edits(&window.events()).is_empty());
    assert!(window.reads("At most 100 hours"));
    let mut window = open_checked();
    window.press_cell("r2", "February");
    window.events();
    window.write("500");
    window.key(Key::Enter);
    assert!(edits(&window.events()).is_empty());
    assert!(window.reads("At most 100 hours"));
    assert_eq!(
        window.editor().and_then(|one| one.text).as_deref(),
        Some("500")
    );
    window.replace("50");
    window.key(Key::Enter);
    assert_eq!(edits(&window.events()).len(), 1);
    assert_eq!(window.app().rows.at("r2", "feb"), int(50));
}

/// `RGE-005`, `RGE-006`, `RGE-016`, J1.3: two cells are copied and fill six; the sum stands below.
#[test]
fn rge016_copy_and_paste_take_the_block() {
    let mut window = open_plan();
    window.press_cell("r0", "January");
    window.key_with(Key::Down, Mods::SHIFT);
    window.command('c');
    assert_eq!(window.copied().trim_end(), "10\n20");
    window.press_cell("r0", "March");
    window.holding(Mods::SHIFT, |window| window.press_cell("r5", "March"));
    window.events();
    window.command('v');
    let all = edits(&window.events());
    assert_eq!((all.len(), all[0].len()), (1, 6));
    assert_eq!(
        values(&mut window, "mar"),
        numbers(&[10, 20, 10, 20, 10, 20])
    );
    let texts = window.texts();
    // 3 * (10 + 20) = 90, and 90 / 6 = 15
    for (words, number) in [
        (&texts.block_filled, "6"),
        (&texts.block_sum, "90"),
        (&texts.block_mean, "15"),
    ] {
        let said = window.told(words).unwrap_or_else(|| panic!("{words}"));
        assert!(said.contains(number), "{said}");
    }
}

/// `RGE-017`, J2.2: group rows and details are no cells of a block.
#[test]
fn rge017_groups_and_details_are_no_cells() {
    let grid = DataGridState::new("grid", order_columns()).with_blocks();
    let mut app = App::new(grid, orders());
    app.setup = |grid, _| grid.details(|_, _, _| rune_kit_extended::rune::text("A detail").h(40.0));
    let mut window = open(app);
    window.arrange(ViewConfig {
        group: vec![id("city")],
        ..ViewConfig::default()
    });
    // Aachen (b, e), Berlin (d, f), Bonn (a, c)
    window.host(|app| app.grid.set_opened_details([id("e")]));
    window.press_cell("e", "Count");
    window.key_with(Key::Down, Mods::SHIFT);
    assert_eq!(block(&mut window), Some(of(["d", "e"], ["count", "count"])));
    window.command('c');
    assert_eq!(window.copied().trim_end(), "4\n5");
    let texts = window.texts();
    let filled = window.told(&texts.block_filled).expect("the filled cells");
    assert!(filled.contains('2'), "{filled}");
    let sum = window.told(&texts.block_sum).expect("the sum");
    assert!(sum.contains('9'), "{sum}");
}

/// A provider of 60 rows that has answered for its first 50 only.
fn open_half() -> Window<RemoteRows> {
    let can = Capabilities::ALL;
    let limits = RemoteLimits {
        block: 50,
        ..RemoteLimits::default()
    };
    let columns = vec![column("n", "Number", 200.0, Some(Editor::Integer))];
    let grid = DataGridState::new("grid", columns)
        .provided_with(can)
        .with_blocks();
    let mut app = App::new(grid, RemoteRows::new(ids(&["n"]), can, limits));
    app.react = |app, event| {
        if let DataGridEvent::RowsNeeded { first, count, .. } = event {
            app.asked.extend(app.rows.need(*first, *count).load);
        }
    };
    let mut window = open(app);
    window.host(|app| {
        let first = app.asked.iter().position(|one| one.first == 0).unwrap();
        let asked = app.asked.swap_remove(first);
        let rows = (0..50).map(|at| RemoteRow {
            id: id(&format!("n{at}")),
            values: vec![int(at)],
        });
        let given = Block {
            rows: rows.collect(),
            total: Some(60),
        };
        let answered = app.rows.answer(asked.request_id, given).unwrap();
        assert!(answered.cancel.is_empty());
        app.grid.reload(&app.rows).unwrap();
    });
    window
}

/// `RGE-017`: a block with a row that is not loaded is not changed.
#[test]
fn rge017_a_block_with_missing_rows_is_not_changed() {
    let mut window = open_half();
    assert!(!window.app().rows.is_loaded(50));
    window.press_cell("n0", "Number");
    for _ in 0..48 {
        window.key(Key::Down);
    }
    assert_eq!(window.cursor().unwrap().0, "n48");
    window.key_with(Key::Down, Mods::SHIFT);
    window.events();
    window.key(Key::Delete);
    let all = edits(&window.events());
    assert_eq!((all.len(), all[0].len()), (1, 2), "both are loaded");
    for _ in 0..3 {
        window.key_with(Key::Down, Mods::SHIFT);
    }
    window.events();
    window.key(Key::Delete);
    assert!(edits(&window.events()).is_empty());
}
