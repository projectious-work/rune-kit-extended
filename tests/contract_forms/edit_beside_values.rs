//! `edit-beside@v2`, the values of a drawing in a small table (`EDB-040` to `EDB-043`, `EDB-050` to
//! `EDB-053`, `EDB-060`), journey EJ4.

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::grid::{
    CellChange, CellValue, ColumnSpec, Editor, EntryTable, MOST_ENTRY_ROWS, RowSource,
};
use rune_kit_extended::rune::{Cx, El, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::grid::{EntryEditor, EntryState};
use rune_kit_extended::view::messages::SourceMessages;

use crate::common::{
    click_at, drawn, focus_in, id, keyed, light, middle, only_replaced, outside, paste, replaced,
    says, tab_into, text_rect, told, window, words,
};
use crate::support::{click, press, rect, settle, type_text};

const SIZE: (f32, f32) = (700.0, 900.0);

fn columns() -> Vec<ColumnSpec> {
    let column = |name: &str, title: &str, editor| {
        let mut column = ColumnSpec::new(id(name), title, 160.0);
        column.editor = Some(editor);
        column
    };
    vec![
        column("region", "Region", Editor::Text),
        column("orders", "Orders", Editor::Integer),
    ]
}

fn table() -> EntryTable {
    let rows: [&[&str]; 3] = [&["North", "420"], &["South", "310"], &["West", "280"]];
    EntryTable::read(columns(), &rows).unwrap()
}

/// A table with the regions r1, r2 and so on.
fn many(rows: usize) -> EntryTable {
    let rows = (1..=rows).map(|n| {
        let orders = i64::try_from(n).unwrap();
        vec![CellValue::Text(format!("r{n}")), CellValue::Integer(orders)]
    });
    EntryTable::new(columns(), rows.collect()).unwrap()
}

fn cells(table: &EntryTable) -> Vec<Vec<CellValue>> {
    table.rows().map(<[CellValue]>::to_vec).collect()
}

fn regions(table: &EntryTable) -> Vec<String> {
    let all = table.rows().map(|row| match &row[0] {
        CellValue::Text(text) => text.clone(),
        _ => String::new(),
    });
    all.collect()
}

fn orders(table: &EntryTable) -> Vec<Option<f64>> {
    table.numbers(&id("orders")).unwrap()
}

fn change(table: &EntryTable, row: usize, after: CellValue) -> CellChange {
    let column = usize::from(!matches!(after, CellValue::Text(_)));
    CellChange {
        row: table.id(row).clone(),
        column: table.columns()[column].id.clone(),
        before: table.rows().nth(row).unwrap()[column].clone(),
        after,
    }
}

/// `EDB-040`: each change of the table is one step, and undo, redo and reset lead through them.
#[test]
fn edb040_each_change_is_one_step() {
    let mut table = table();
    let first = cells(&table);
    assert_eq!((table.steps(), table.is_changed()), ([0, 0], false));
    assert!(!table.undo() && !table.redo());
    let block = [
        change(&table, 0, CellValue::Integer(1)),
        change(&table, 1, CellValue::Integer(2)),
        change(&table, 1, CellValue::Text("Sud".to_owned())),
    ];
    assert!(table.apply(&block));
    assert_eq!(table.steps(), [1, 0], "a block is one step");
    assert_eq!(orders(&table), [Some(1.0), Some(2.0), Some(280.0)]);
    let new = table.add_row(None).unwrap();
    assert_eq!(table.steps(), [2, 0]);
    let north = table.id(0).clone();
    assert!(table.remove_row(&north));
    assert_eq!(table.steps(), [3, 0]);
    assert_eq!(regions(&table), ["Sud", "West", ""]);
    assert_eq!(table.id(2), &new);
    let last = cells(&table);
    for left in (0..3).rev() {
        assert!(table.undo());
        assert_eq!(table.steps(), [left, 3 - left]);
    }
    assert_eq!((cells(&table), table.is_changed()), (first.clone(), false));
    for _ in 0..3 {
        assert!(table.redo());
    }
    assert_eq!(cells(&table), last);
    assert!(table.reset());
    assert_eq!(cells(&table), first);
}

/// `EDB-041`: a new row stands below the given one or at the end.
#[test]
fn edb041_where_a_new_row_stands() {
    let mut table = table();
    let first = table.id(0).clone();
    let below = table.add_row(Some(&first)).unwrap();
    assert_eq!(regions(&table), ["North", "", "South", "West"]);
    assert_eq!(table.id(1), &below);
    assert!(cells(&table)[1].iter().all(CellValue::is_missing));
    let end = table.add_row(None).unwrap();
    assert_eq!((table.len(), table.id(4)), (5, &end));
}

/// `EDB-041`: 2,000 rows and no more, also in the values that a table begins with.
#[test]
fn edb041_the_limit_of_the_rows() {
    assert_eq!(MOST_ENTRY_ROWS, 2_000);
    let mut table = many(1_999);
    assert!(table.add_row(None).is_some());
    assert_eq!((table.len(), table.steps()), (2_000, [1, 0]));
    let first = table.id(0).clone();
    assert_eq!(table.add_row(None), None);
    assert_eq!(table.add_row(Some(&first)), None);
    assert_eq!((table.len(), table.steps()), (2_000, [1, 0]));
    let rows = vec![vec![CellValue::Missing, CellValue::Missing]; 2_001];
    let error = EntryTable::new(columns(), rows).err().unwrap();
    assert_eq!(error.code(), "limit_exceeded");
}

/// `EDB-042`: a value of another kind is refused, also in a block with others.
#[test]
fn edb042_a_value_that_does_not_fit() {
    let mut table = table();
    let before = cells(&table);
    let mut wrong = change(&table, 1, CellValue::Integer(7));
    wrong.after = CellValue::Text("many".to_owned());
    let good = change(&table, 0, CellValue::Integer(7));
    assert!(!table.apply(std::slice::from_ref(&wrong)));
    assert_eq!((cells(&table), table.steps()), (before, [0, 0]));
    let _ = table.apply(&[good, wrong]);
    assert_eq!(orders(&table)[1], Some(310.0));
    let twice = || vec![columns().remove(0), columns().remove(0)];
    let error: Option<ModelError> = EntryTable::new(twice(), Vec::new()).err();
    assert_eq!(error.map(|e| e.code()), Some("duplicate_id"));
}

/// `EDB-040`: the numbers of a column, with a gap where a cell is empty.
#[test]
fn edb040_the_numbers_of_a_column() {
    let rows: [&[&str]; 2] = [&["North", "-4"], &["South", ""]];
    let table = EntryTable::read(columns(), &rows).unwrap();
    assert_eq!(orders(&table), [Some(-4.0), None]);
    assert_eq!(table.numbers(&id("nothing")), None);
}

/// `EDB-060`: the debug output has no value.
#[test]
fn edb060_debug_hides_the_values() {
    let state = EntryState::new("t", table());
    for shown in [format!("{:?}", table()), format!("{state:?}")] {
        for value in ["North", "South", "420", "310", "280"] {
            assert!(!shown.contains(value), "{shown}");
        }
    }
}

struct App {
    entry: EntryState,
    kit: Kit,
    /// The rows at each change that the table told.
    told: Vec<Vec<Vec<CellValue>>>,
    /// A value that the application does not want.
    unwanted: Option<i64>,
    width: f32,
}

fn editor() -> EntryEditor<App> {
    EntryEditor::new(
        "Values",
        |app: &App| &app.entry,
        |app: &mut App| &mut app.entry,
        |app: &mut App, _| {
            let now = cells(app.entry.table());
            app.told.push(now);
        },
    )
    .check(|app: &App, _: &Id, _: &Id, value| {
        let unwanted = app.unwanted.map(CellValue::Integer);
        (Some(value) == unwanted.as_ref()).then(|| "This is not wanted.".to_owned())
    })
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    col().w(app.width).child(editor().build(app, &app.kit))
}

fn show(table: EntryTable) -> Runtime<App> {
    let app = App {
        entry: EntryState::new("t", table),
        kit: light(),
        told: Vec::new(),
        unwanted: None,
        width: SIZE.0,
    };
    window(app, view, SIZE)
}

/// Presses the cell that shows this text.
fn to_cell(rt: &mut Runtime<App>, text: &str) {
    let place = middle(text_rect(rt, text));
    click_at(rt, place);
}

/// Writes into the cell of the cursor.
fn write(rt: &mut Runtime<App>, value: &str) {
    press(rt, Key::Enter);
    crate::common::command(rt, 'a');
    type_text(rt, value);
    press(rt, Key::Enter);
}

/// `EDB-040`, `EDB-041`, EJ4: a number, a new row, and both are taken back.
#[test]
fn edb040_journey4_change_values() {
    let mut rt = show(table());
    to_cell(&mut rt, "310");
    write(&mut rt, "99");
    assert_eq!(rt.state.told.len(), 1, "told once");
    assert_eq!(
        orders(rt.state.entry.table()),
        [Some(420.0), Some(99.0), Some(280.0)]
    );
    to_cell(&mut rt, "99");
    click(&mut rt, "t/add-row");
    assert_eq!(rt.state.told.len(), 2);
    let now = regions(rt.state.entry.table());
    assert_eq!(now, ["North", "South", "", "West"], "below the cursor");
    assert_eq!(rt.state.entry.table().steps(), [2, 0]);
    click(&mut rt, "t/undo");
    assert_eq!(rt.state.entry.table().len(), 3);
    click(&mut rt, "t/undo");
    assert!(!rt.state.entry.table().is_changed());
    assert!(drawn(&mut rt).iter().any(|t| t == "310"));
    click(&mut rt, "t/redo");
    assert!(drawn(&mut rt).iter().any(|t| t == "99"));
    click(&mut rt, "t/reset");
    assert!(!rt.state.entry.table().is_changed());
}

/// `EDB-040`, `EDB-041`: the row of the cursor goes; without a cursor a new one stands at the end.
#[test]
fn edb040_rows_come_and_go_by_button() {
    let mut rt = show(table());
    click(&mut rt, "t/add-row");
    assert_eq!(
        regions(rt.state.entry.table()),
        ["North", "South", "West", ""]
    );
    to_cell(&mut rt, "South");
    click(&mut rt, "t/remove-row");
    assert_eq!(regions(rt.state.entry.table()), ["North", "West", ""]);
    assert_eq!(rt.state.told.len(), 2);
    assert_eq!(rt.state.entry.table().steps(), [2, 0]);
}

/// `EDB-040`: a block that is pasted is told once and is one step.
#[test]
fn edb040_a_block_is_pasted() {
    let block = "East\t1\nWest\t2";
    for by_host in [false, true] {
        let mut rt = show(table());
        to_cell(&mut rt, "North");
        if by_host {
            rt.update(|app: &mut App, tx| {
                assert!(editor().take_paste(app, block, tx));
            });
            settle(&mut rt);
        } else {
            paste(&mut rt, block);
        }
        let table = rt.state.entry.table();
        assert_eq!(regions(table), ["East", "West", "West"], "{by_host}");
        assert_eq!(orders(table), [Some(1.0), Some(2.0), Some(280.0)]);
        assert_eq!((rt.state.told.len(), table.steps()), (1, [1, 0]));
    }
}

/// `EDB-042`: what does not fit the column or what the application refuses changes nothing.
#[test]
fn edb042_the_value_before_is_kept() {
    for (value, unwanted) in [("many", None), ("13", Some(13))] {
        let mut rt = show(table());
        rt.state.unwanted = unwanted;
        settle(&mut rt);
        to_cell(&mut rt, "310");
        write(&mut rt, value);
        assert!(!rt.state.entry.table().is_changed(), "{value}");
        assert!(rt.state.told.is_empty());
        if unwanted.is_some() {
            assert!(says(&mut rt, "This is not wanted."));
        }
        press(&mut rt, Key::Escape);
        assert!(drawn(&mut rt).iter().any(|t| t == "310"));
    }
}

/// The regions r1, r2 and so on whose whole height is in sight.
fn in_sight(rt: &Runtime<App>) -> Vec<String> {
    let grid = rect(rt, "t/grid");
    let all = rt.elements().into_iter().filter(|e| !e.exiting);
    all.filter(|e| e.visible[3] > e.rect[3] - 0.5 && e.rect[1] >= grid[1])
        .filter_map(|e| e.text)
        .filter(|t| {
            t.strip_prefix('r')
                .is_some_and(|n| n.parse::<u32>().is_ok())
        })
        .collect()
}

/// `EDB-043`, EJ4: twelve rows without scrolling, and never more.
#[test]
fn edb043_twelve_rows_at_most() {
    for (rows, most) in [(3, 3), (12, 12), (13, 12), (200, 12)] {
        let rt = show(many(rows));
        let seen = in_sight(&rt);
        assert_eq!(seen.len(), most, "{rows} rows: {seen:?}");
        assert_eq!(seen[0], "r1");
    }
}

/// `EDB-043`, `EDB-052`: below the rows stands whether they are drawn, and a screen reader hears it.
#[test]
fn edb043_whether_the_rows_are_drawn() {
    let mut rt = show(table());
    let fine = SourceMessages::default().fine;
    assert!(says(&mut rt, &fine));
    let [_, top, _, height] = rect(&rt, "t/grid");
    assert!(rect(&rt, "t/status")[1] >= top + height - 0.5);
    let _ = told(&mut rt);
    let words = "The shares add up to more than one.";
    rt.state.entry.set_mistake(Some(words.to_owned()));
    settle(&mut rt);
    let now = told(&mut rt);
    assert!(now.iter().any(|t| t.contains(words)), "{now:?}");
    assert!(says(&mut rt, words) && !says(&mut rt, &fine));
    assert!(rect(&rt, "t/status")[1] >= top + height - 0.5);
    rt.state.entry.set_mistake(None);
    settle(&mut rt);
    assert!(says(&mut rt, &fine) && !says(&mut rt, words));
}

/// `EDB-040`: the application changes the table by itself.
#[test]
fn edb040_the_application_changes_the_table() {
    let mut rt = show(table());
    rt.state.entry.change(|table| {
        let more = change(table, 2, CellValue::Integer(77));
        assert!(table.apply(&[more]));
    });
    settle(&mut rt);
    assert!(drawn(&mut rt).iter().any(|t| t == "77"));
    assert_eq!(rt.state.entry.table().steps(), [1, 0]);
}

/// `EDB-050`, `EDB-051`: names, one stop above the table, and the focus stays after a key.
#[test]
fn edb050_the_buttons_of_the_table() {
    let mut rt = show(table());
    to_cell(&mut rt, "310");
    write(&mut rt, "99");
    for button in ["undo", "redo", "reset", "add-row", "remove-row"] {
        let node = keyed(&mut rt, &format!("t/{button}"));
        assert!(!words(&node["name"]).is_empty(), "{button}");
    }
    let above = ["t/undo", "t/redo", "t/reset"];
    let mut stops = 0;
    for _ in 0..12 {
        press(&mut rt, Key::Tab);
        if above.iter().any(|button| focus_in(&rt, button)) {
            stops += 1;
            press(&mut rt, Key::Home);
            assert!(focus_in(&rt, "t/undo"));
        }
        if stops > 0 && focus_in(&rt, "t/grid") {
            break;
        }
    }
    assert_eq!(stops, 1);
    tab_into(&mut rt, "t/add-row");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.entry.table().len(), 4);
    assert!(focus_in(&rt, "t/add-row"));
}

/// `EDB-050`: on touch each button is at least 44 points high.
#[test]
fn edb050_buttons_of_the_table_for_a_finger() {
    let mut rt = show(table());
    rt.state.kit = light().with_touch_controls(true);
    settle(&mut rt);
    for button in ["undo", "redo", "reset", "add-row", "remove-row"] {
        let node = keyed(&mut rt, &format!("t/{button}"));
        assert!(crate::common::bounds(&node)[3] >= 43.5, "{node:#?}");
    }
}

/// `EDB-050`: at 360 points nothing is cut off.
#[test]
fn edb050_a_narrow_table() {
    let mut app = show(table()).state;
    app.width = 360.0;
    let rt = window(app, view, (360.0, 700.0));
    assert_eq!(outside(&rt, 360.0), Vec::<String>::new());
}

/// `EDB-053`: every text beside the cells comes from `SourceMessages`.
#[test]
fn edb053_the_texts_of_the_table_can_be_replaced() {
    let mut texts = SourceMessages::default();
    let before = replaced!(
        texts, add_row, remove_row, undo, redo, reset, tools, fine, refused,
    );
    let mut rt = show(table());
    rt.state.kit = light().with_ext(texts);
    settle(&mut rt);
    only_replaced(&mut rt, &before);
}
