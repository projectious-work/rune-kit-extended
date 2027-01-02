//! Tables on the canvas, `CNV-225` to `CNV-237`: what a user does in them.

use rune_kit_extended::model::canvas::{Canvas, Object, Table, TableAxis, fitted};
use rune_kit_extended::rune::{Key, Mods, Runtime};
use rune_kit_extended::view::canvas::{CanvasCommand, CanvasState};
use rune_kit_extended::view::messages::CanvasTableMessages;

use crate::rig::{
    ALT, App, SHIFT, Setup, act, act_in, announced, canvas, close, control, controls, double_at,
    drag, drawing, edit, fits, holds, id, note, object, object_of, open, open_with, place,
    press_ground, shows, times,
};
use crate::support::{nodes, press, press_with, settle, type_text};
use crate::tables::{placed, text};

fn words() -> CanvasTableMessages {
    CanvasTableMessages::default()
}

fn on_canvas(table: Table) -> Canvas {
    let [width, height] = table.extent();
    drawing([object(
        "t",
        Object::Table(table),
        [200.0, 200.0, width, height],
    )])
}

fn table(rt: &Runtime<App>) -> &Table {
    match object_of(canvas(rt), "t") {
        Object::Table(table) => table,
        other => panic!("{other:?}"),
    }
}

/// Goes into the table and, with the arrow keys, to its first cell.
fn go_in(rt: &mut Runtime<App>) {
    let [x, y, ..] = canvas(rt).get(&id("t")).unwrap().area;
    let (w, h) = (
        table(rt).sizes(TableAxis::Columns)[0],
        table(rt).sizes(TableAxis::Rows)[0],
    );
    let at = place(rt, [x + w / 2.0, y + h / 2.0]);
    double_at(rt, at);
    times(rt, &Key::Left, 4);
    times(rt, &Key::Up, 4);
}

fn inside(table: Table) -> Runtime<App> {
    let mut rt = open(on_canvas(table));
    go_in(&mut rt);
    rt
}

/// `CNV-225`: a single text fills all chosen cells.
#[test]
fn cnv225_a_single_text_fills_the_chosen_cells() {
    let mut rt = inside(placed(3, 3));
    press_with(&mut rt, Key::Right, SHIFT);
    press_with(&mut rt, Key::Down, SHIFT);
    rt.paste("same");
    settle(&mut rt);
    for at in table(&rt).all().cells() {
        let filled = at[0] < 2 && at[1] < 2;
        assert_eq!(text(table(&rt), at) == "same", filled, "{at:?}");
    }
}

/// `CNV-226`, `CNV-234`: the tools set color, alignment and bold letters of all chosen cells.
#[test]
fn cnv226_the_tools_change_all_chosen_cells() {
    let words = words();
    let mut rt = inside(placed(3, 3));
    press_with(&mut rt, Key::Right, SHIFT);
    act_in(&mut rt, &words.bold, &words.more);
    for at in table(&rt).all().cells() {
        let bold = table(&rt).cell(at).unwrap().bold;
        assert_eq!(bold, at[0] == 0 && at[1] < 2, "{at:?}");
    }
    act_in(&mut rt, &words.head_column, &words.more);
    let first = table(&rt).has_head(TableAxis::Columns) || table(&rt).has_head(TableAxis::Rows);
    assert!(first);
    act_in(&mut rt, &words.right, &words.more);
    let aligned = |at| table(&rt).cell(at).unwrap().align;
    assert_eq!(aligned([0, 0]), aligned([0, 1]));
    assert_ne!(aligned([0, 0]), aligned([1, 1]));
}

/// `CNV-227`: turning notes into a table and back is one step each.
#[test]
fn cnv227_each_turn_is_one_step_to_undo() {
    let start = drawing([note("a", "A", [0.0, 0.0]), note("b", "B", [200.0, 0.0])]);
    let mut state = CanvasState::new(start.clone());
    state.choose([id("a"), id("b")]);
    assert!(state.run(CanvasCommand::ToTable));
    let table = state.canvas().clone();
    assert_eq!(table.elements().len(), 1);
    assert!(state.run(CanvasCommand::ToNotes));
    assert_eq!(state.canvas().elements().len(), 2);
    assert!(state.undo());
    assert_eq!(*state.canvas(), table);
    assert!(state.undo());
    assert_eq!(*state.canvas(), start);
    assert!(!state.can_undo());
}

/// `CNV-230`: the texts are there on a light and a dark ground, and the tools fit into 360 points.
#[test]
fn cnv230_the_tools_fit_into_a_narrow_view() {
    let words = words();
    for dark in [false, true] {
        let setup = Setup {
            size: (360.0, 700.0),
            dark,
            ..Setup::default()
        };
        let canvas = on_canvas(placed(2, 2));
        let mut rt = open_with(CanvasState::new(canvas), setup);
        go_in(&mut rt);
        assert!(shows(&mut rt, "1-1"));
        let bar = bar(&mut rt, &words);
        assert!(holds([0.0, 0.0, 360.0, 700.0], bar), "{bar:?}");
        let more = control(&rt, &words.more);
        assert!(holds(bar, more.rect), "{:?} in {bar:?}", more.rect);
    }
}

fn bar(rt: &mut Runtime<App>, words: &CanvasTableMessages) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| {
        let own = e.accessible_name.as_deref().or(e.label.as_deref());
        own.is_some_and(|own| fits(&words.bar, own))
    });
    found.expect("the tools are there").rect
}

/// `CNV-230`: the tools keep their size at every scale.
#[test]
fn cnv230_the_tools_keep_their_size_at_every_scale() {
    let words = words();
    let mut rt = inside(placed(3, 3));
    let (before, scale) = (bar(&mut rt, &words), rt.state.state.scale());
    edit(&mut rt, |s| {
        s.run(CanvasCommand::ZoomIn);
        s.run(CanvasCommand::ZoomIn);
    });
    assert!(rt.state.state.scale() > scale);
    let after = bar(&mut rt, &words);
    assert!(close(before[2], after[2], 1.0) && close(before[3], after[3], 1.0));
}

/// `CNV-231`, `CNV-232`: the keys write, go to the next cell, add a row, and clear.
#[test]
fn cnv231_the_keys_write_and_go_on() {
    let mut rt = inside(Table::new(2, 2).unwrap());
    for word in ["a", "b", "c", "d"] {
        type_text(&mut rt, word);
        press(&mut rt, Key::Tab);
    }
    // After the last cell, Tab has added a row.
    assert_eq!(table(&rt).count(TableAxis::Rows), 3);
    type_text(&mut rt, "e");
    press(&mut rt, Key::Tab);
    let all = table(&rt);
    let texts: Vec<Vec<&str>> = all.texts(all.all());
    assert_eq!(texts, [["a", "b"], ["c", "d"], ["e", ""]]);
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Up);
    press_with(&mut rt, Key::Up, SHIFT);
    press(&mut rt, Key::Delete);
    let all = table(&rt);
    assert_eq!(all.texts(all.all()), [["", "b"], ["", "d"], ["e", ""]]);
}

/// `CNV-231`: Alt with an arrow key moves rows and columns.
#[test]
fn cnv231_alt_moves_rows_and_columns() {
    let mut rt = inside(placed(3, 3));
    press_with(&mut rt, Key::Down, ALT);
    assert_eq!(text(table(&rt), [0, 0]), "1-0");
    assert_eq!(text(table(&rt), [1, 0]), "0-0");
    press_with(&mut rt, Key::Right, ALT);
    assert_eq!(text(table(&rt), [1, 1]), "0-0");
    assert_eq!(text(table(&rt), [2, 1]), "2-0");
}

/// `CNV-231`: Enter begins to write; Escape ends the writing first and then leaves the table.
#[test]
fn cnv231_escape_ends_the_writing_and_then_leaves() {
    let mut rt = inside(Table::new(2, 2).unwrap());
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "one");
    press(&mut rt, Key::Escape);
    // Still in the table: an arrow key and a letter go to the cell to the right.
    press(&mut rt, Key::Right);
    type_text(&mut rt, "two");
    press(&mut rt, Key::Tab);
    assert_eq!(text(table(&rt), [0, 1]), "two");
    press(&mut rt, Key::Escape);
    // Out of the table: an arrow key moves the chosen element.
    let before = canvas(&rt).get(&id("t")).unwrap().area;
    press(&mut rt, Key::Right);
    assert!(canvas(&rt).get(&id("t")).unwrap().area[0] > before[0]);
}

/// `CNV-232`: what was written stays when the user goes elsewhere, and each cell is one step.
#[test]
fn cnv232_written_cells_stay_and_are_one_step_each() {
    let mut rt = inside(Table::new(2, 2).unwrap());
    type_text(&mut rt, "first");
    press(&mut rt, Key::Tab);
    type_text(&mut rt, "second");
    press_ground(&mut rt);
    assert_eq!(text(table(&rt), [0, 0]), "first");
    assert_eq!(text(table(&rt), [0, 1]), "second");
    edit(&mut rt, |s| assert!(s.undo()));
    assert_eq!(text(table(&rt), [0, 0]), "first");
    assert_eq!(text(table(&rt), [0, 1]), "");
    edit(&mut rt, |s| assert!(s.undo()));
    assert_eq!(text(table(&rt), [0, 0]), "");
    assert!(!rt.state.state.can_undo());
}

/// `CNV-233`: the edge of a column and of a row can be dragged.
#[test]
fn cnv233_edges_change_the_size_when_they_are_dragged() {
    for axis in [TableAxis::Columns, TableAxis::Rows] {
        let mut rt = inside(placed(3, 3));
        let [x, y, ..] = canvas(&rt).get(&id("t")).unwrap().area;
        let sizes = table(&rt).sizes(axis).to_vec();
        let other = match axis {
            TableAxis::Columns => table(&rt).sizes(TableAxis::Rows)[0] / 2.0,
            TableAxis::Rows => table(&rt).sizes(TableAxis::Columns)[0] / 2.0,
        };
        let (from, to) = match axis {
            TableAxis::Columns => ([x + sizes[0], y + other], [x + sizes[0] + 40.0, y + other]),
            TableAxis::Rows => ([x + other, y + sizes[0]], [x + other, y + sizes[0] + 40.0]),
        };
        let (from, to) = (place(&rt, from), place(&rt, to));
        drag(&mut rt, from, to);
        let now = table(&rt).sizes(axis)[0];
        assert!(close(now, sizes[0] + 40.0, 4.0), "{axis:?}: {now}");
        assert!(close(table(&rt).sizes(axis)[2], sizes[2], 0.1));
    }
}

/// `CNV-233`: sizes, order and number of rows and columns change with the tools too.
#[test]
fn cnv233_the_tools_do_it_without_dragging() {
    let words = words();
    let mut rt = inside(placed(3, 3));
    let width = table(&rt).sizes(TableAxis::Columns)[0];
    act_in(&mut rt, &words.wider, &words.more);
    assert!(table(&rt).sizes(TableAxis::Columns)[0] > width);
    let height = table(&rt).sizes(TableAxis::Rows)[0];
    act_in(&mut rt, &words.higher, &words.more);
    assert!(table(&rt).sizes(TableAxis::Rows)[0] > height);
    act_in(&mut rt, &words.row_down, &words.more);
    assert_eq!(text(table(&rt), [1, 0]), "0-0");
    act_in(&mut rt, &words.column_right, &words.more);
    assert_eq!(text(table(&rt), [1, 1]), "0-0");
    act_in(&mut rt, &words.row_after, &words.more);
    assert_eq!(table(&rt).count(TableAxis::Rows), 4);
    act_in(&mut rt, &words.column_after, &words.more);
    assert_eq!(table(&rt).count(TableAxis::Columns), 4);
}

/// `CNV-234`: a tool that would do nothing is disabled.
#[test]
fn cnv234_tools_without_an_effect_are_disabled() {
    let words = words();
    let mut rt = inside(placed(2, 2));
    let state = |rt: &mut Runtime<App>, name: &str| {
        let opened = controls(rt, name).is_empty();
        if opened {
            act(rt, &words.more);
        }
        let found = control(rt, name).disabled;
        if opened {
            press(rt, Key::Escape);
        }
        found
    };
    // One cell alone cannot be merged, split or moved up from the first row.
    assert!(state(&mut rt, &words.merge));
    assert!(state(&mut rt, &words.split));
    assert!(state(&mut rt, &words.row_up));
    assert!(!state(&mut rt, &words.row_down));
    press_with(&mut rt, Key::Right, SHIFT);
    act_in(&mut rt, &words.merge, &words.more);
    assert_eq!(table(&rt).merged().len(), 1);
    assert!(!state(&mut rt, &words.split));
}

/// `CNV-235`: a clipboard text that does not fit changes nothing and is announced.
#[test]
fn cnv235_a_text_that_does_not_fit_is_announced() {
    let mut rt = inside(placed(2, 2));
    let before = table(&rt).clone();
    announced(&mut rt);
    rt.paste(vec!["x"; 501].join("\n"));
    settle(&mut rt);
    assert_eq!(*table(&rt), before);
    let said = announced(&mut rt);
    assert!(said.iter().any(|t| fits(&words().full, t)), "{said:?}");
}

/// `CNV-236`: the columns share a new width and the rows a new height, but no row is lower than its texts.
#[test]
fn cnv236_columns_and_rows_share_the_new_size() {
    let canvas = on_canvas(placed(3, 4));
    let element = canvas.get(&id("t")).unwrap();
    let sizes = |area: [f32; 4]| {
        let now = fitted(element, area);
        let canvas = drawing([now]);
        match object_of(&canvas, "t") {
            Object::Table(table) => (
                table.sizes(TableAxis::Rows).to_vec(),
                table.sizes(TableAxis::Columns).to_vec(),
                table.letters,
            ),
            other => panic!("{other:?}"),
        }
    };
    let (rows, columns, _) = sizes([0.0, 0.0, 1_000.0, 900.0]);
    assert!(close(columns.iter().sum(), 1_000.0, 1.0), "{columns:?}");
    assert!(close(rows.iter().sum(), 900.0, 1.0), "{rows:?}");
    // The columns were equal and stay so.
    assert!(columns.iter().all(|w| close(*w, 250.0, 1.0)));
    let (rows, _, letters) = sizes([0.0, 0.0, 1_000.0, 6.0]);
    assert!(rows.iter().all(|h| *h >= letters), "{rows:?}");
    // Five lines need at least five times the height of the letters.
    let mut high = placed(3, 4);
    assert!(high.write([1, 2], "one\ntwo\nthree\nfour\nfive"));
    let canvas = on_canvas(high);
    let now = fitted(canvas.get(&id("t")).unwrap(), [0.0, 0.0, 1_000.0, 6.0]);
    let canvas = drawing([now]);
    let Object::Table(table) = object_of(&canvas, "t") else {
        panic!("a table");
    };
    let rows = table.sizes(TableAxis::Rows);
    assert!(rows[1] >= 5.0 * table.letters, "{rows:?}");
}

/// `CNV-237`: only the cells that show are built, and the drawing moves to the cell of the keys.
#[test]
fn cnv237_only_cells_that_show_are_built() {
    let mut rt = open(on_canvas(placed(500, 8)));
    edit(&mut rt, |s| s.show([180.0, 180.0, 1_200.0, 900.0]));
    let built = |rt: &mut Runtime<App>| {
        let all = nodes(rt);
        let is_cell = |t: &str| {
            t.split_once('-')
                .is_some_and(|(a, b)| a.parse::<u32>().is_ok() && b.parse::<u32>().is_ok())
        };
        let cells = all.iter().filter(|n| {
            n["name"].as_str().is_some_and(is_cell) || n["value"].as_str().is_some_and(is_cell)
        });
        cells.count()
    };
    // 900 points of height hold at most 90 rows, even if each had only 10 points; twice for cell and text.
    assert!(built(&mut rt) < 90 * 8 * 2, "{}", built(&mut rt));
    go_in(&mut rt);
    times(&mut rt, &Key::Down, 60);
    let [_, top, ..] = canvas(&rt).get(&id("t")).unwrap().area;
    let sizes = table(&rt).sizes(TableAxis::Rows);
    let from = top + sizes[..60].iter().sum::<f32>();
    let shown = rt.state.state.spot().shown;
    assert!(shown[1] <= from + 1.0 && from + sizes[60] <= shown[1] + shown[3] + 1.0);
    assert!(built(&mut rt) < 90 * 8 * 2);
}

/// `CNV-231`: the arrow keys go from cell to cell, and Delete clears the one they have come to.
#[test]
fn cnv231_the_arrow_keys_go_from_cell_to_cell() {
    let mut rt = inside(placed(3, 3));
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    press_with(&mut rt, Key::Delete, Mods::NONE);
    assert_eq!(text(table(&rt), [1, 1]), "");
    let left = table(&rt).all().cells();
    let empty = left.filter(|at| text(table(&rt), *at).is_empty());
    assert_eq!(empty.count(), 1);
}
