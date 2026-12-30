//! Headless tests of tables on a canvas, with the pointer and the keys. They also write pictures to
//! `target/gallery/canvas-table/`: light, dark and 360 points wide.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "canvas")]

use std::path::Path;

use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{ClipboardContent, Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Canvas, CanvasColor, CellRange, Element, Form, Hue, Object, Table, TableAxis, TextAlign,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{CanvasState, CanvasView};
use rune_kit_extended::view::messages::german;

struct App {
    canvas: CanvasState,
    kit: Kit,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let view = CanvasView::new(
        "canvas",
        "Plan",
        |app: &App| &app.canvas,
        |app: &mut App| &mut app.canvas,
    );
    let view = view.without_toolbar().build(app, &app.kit);
    col().w_full().h_full().fill(app.kit.c.page).child(view)
}

fn settle(rt: &mut Runtime<App>) {
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn filled() -> Table {
    let mut table = Table::of_texts([
        ["Work", "Who", "Until", "State"],
        ["Kitchen plan", "Anna", "12 Jan", "Done"],
        [
            "Order the oak boards and have them cut to size",
            "Ben",
            "19 Jan",
            "Doing",
        ],
        ["Electricity", "Cleo", "26 Jan", "Open"],
        ["Total", "", "", "3"],
    ])
    .unwrap();
    let fill = |hue| Some(CanvasColor::Named(hue));
    for (row, hue) in [(1, Hue::Green), (2, Hue::Yellow), (3, Hue::Red)] {
        table.change(CellRange::one([row, 3]), |cell| {
            cell.fill = fill(hue);
            cell.align = TextAlign::Center;
        });
    }
    table.merge(CellRange::new([4, 0], [4, 2]));
    table.change(CellRange::one([4, 0]), |cell| cell.bold = true);
    table
}

fn start(table: Table, kit: Kit, size: (f32, f32), area: [f32; 4]) -> Runtime<App> {
    let mut canvas = Canvas::new();
    let form = Form::Object(Box::new(Object::Table(table)));
    canvas
        .add(Element::new(Id::new("table"), form, area))
        .unwrap();
    let dark = kit.dark;
    let app = App {
        canvas: CanvasState::new(canvas),
        kit,
    };
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 2.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt.invalidate();
    settle(&mut rt);
    rt
}

const SIZE: (f32, f32) = (960.0, 560.0);

/// A table of three rows and three columns in life size, and the user in it.
fn inside() -> Runtime<App> {
    let rows = (0..3).map(|r| (0..3).map(move |c| format!("{r}{c}")));
    let table = Table::of_texts(rows).unwrap();
    let mut rt = start(table, Kit::neutral(false), SIZE, [0.0, 0.0, 480.0, 120.0]);
    enter(&mut rt);
    rt
}

fn enter(rt: &mut Runtime<App>) {
    let at = rt.find("canvas/element/table").unwrap();
    press(rt, at);
    key(rt, Key::Enter);
    assert!(rt.find("canvas/object/table/grid").is_some());
}

fn press(rt: &mut Runtime<App>, at: (f32, f32)) {
    drag(rt, at, at);
    // The next press is not the second one of a double click.
    rt.frame(2.0);
}

fn drag(rt: &mut Runtime<App>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    if from != to {
        for step in 1..=6 {
            let part = step as f32 / 6.0;
            let at = |i: f32, j: f32| i + (j - i) * part;
            rt.pointer_move(at(from.0, to.0), at(from.1, to.1));
            settle(rt);
        }
    }
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

fn key_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn key(rt: &mut Runtime<App>, key: Key) {
    key_with(rt, key, Mods::default());
}

fn command(rt: &mut Runtime<App>, letter: char) {
    let mods = Mods {
        cmd: true,
        ..Mods::default()
    };
    key_with(rt, Key::Command(letter), mods);
}

fn write(rt: &mut Runtime<App>, text: &str) {
    for letter in text.chars() {
        key(rt, Key::Text(letter.to_string()));
    }
}

fn cell(rt: &Runtime<App>, row: usize, column: usize) -> (f32, f32) {
    rt.find(&format!("canvas/object/table/cell/{row}/{column}"))
        .unwrap()
}

fn tool(rt: &mut Runtime<App>, part: &str) {
    let key = format!("canvas/object/table/tool/{part}");
    assert!(rt.find(&key).is_some(), "{key} is not there");
    rt.click(&key);
    settle(rt);
}

fn table(rt: &Runtime<App>) -> Table {
    let element = rt.state.canvas.canvas().elements().next().unwrap();
    let Form::Object(object) = &element.form else {
        panic!("{element:?}");
    };
    let Object::Table(table) = &**object else {
        panic!("{object:?}");
    };
    table.clone()
}

fn texts(rt: &Runtime<App>) -> String {
    let table = table(rt);
    let rows = table.texts(table.all());
    let rows: Vec<String> = rows.iter().map(|row| row.join(" ")).collect();
    rows.join("/")
}

fn area(rt: &Runtime<App>) -> [f32; 4] {
    let mut elements = rt.state.canvas.canvas().elements();
    elements.next().unwrap().area
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Runtime<App>, points: (f32, f32), name: &str) {
    let size = (points.0 as u32 * 2, points.1 as u32 * 2);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let atlas = &rt.text.atlas;
    let scene = Scene::new(&rt.instances, atlas, &rt.images, size, rt.clear_color())
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/canvas-table");
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

#[test]
fn cnv230_a_table_shows_its_cells_light_dark_and_narrow() {
    let area = [0.0, 0.0, 640.0, 200.0];
    for (kit, size, name) in [
        (Kit::neutral(false), SIZE, "light"),
        (german(Kit::neutral(true)), SIZE, "dark"),
        (Kit::neutral(false), (360.0, 640.0), "narrow"),
        (
            Kit::neutral(false).with_touch_controls(true),
            (360.0, 640.0),
            "touch",
        ),
    ] {
        let mut rt = start(filled(), kit, size, area);
        save(&mut rt, size, name);
        enter(&mut rt);
        key(&mut rt, Key::Down);
        save(&mut rt, size, &format!("{name}-inside"));
        tool(&mut rt, "fill");
        save(&mut rt, size, &format!("{name}-fill"));
        tool(&mut rt, "more");
        save(&mut rt, size, &format!("{name}-more"));
    }
}

#[test]
fn cnv231_the_keys_go_from_cell_to_cell_and_write() {
    let mut rt = inside();
    // A letter replaces the text, Enter goes down, Tab to the right.
    write(&mut rt, "ab");
    save(&mut rt, SIZE, "writing");
    key(&mut rt, Key::Enter);
    write(&mut rt, "c");
    key(&mut rt, Key::Tab);
    key(&mut rt, Key::Enter);
    write(&mut rt, "!");
    key(&mut rt, Key::Escape);
    assert_eq!(texts(&rt), "ab 01 02/c 11! 12/20 21 22");
    assert_eq!(rt.state.canvas.revision(), 3, "one step for each cell");
    // An arrow ends a text that began with a letter.
    write(&mut rt, "x");
    key(&mut rt, Key::Right);
    key(&mut rt, Key::Delete);
    assert_eq!(texts(&rt), "ab 01 02/c x /20 21 22");
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    key_with(&mut rt, Key::Left, shift);
    key_with(&mut rt, Key::Down, shift);
    key(&mut rt, Key::Backspace);
    assert_eq!(texts(&rt), "ab 01 02/c  /20  ");
    command(&mut rt, 'z');
    assert_eq!(texts(&rt), "ab 01 02/c x /20 21 22");
    assert!(rt.find("canvas/object/table/grid").is_some(), "still in it");
    // Tab goes on behind the last cell.
    key_with(
        &mut rt,
        Key::End,
        Mods {
            cmd: true,
            ..Mods::default()
        },
    );
    key(&mut rt, Key::Tab);
    write(&mut rt, "new");
    key(&mut rt, Key::Escape);
    assert_eq!(texts(&rt), "ab 01 02/c x /20 21 22/new  ");
    assert_eq!(area(&rt), [0.0, 0.0, 480.0, 160.0]);
    key(&mut rt, Key::Escape);
    assert!(rt.find("canvas/object/table/grid").is_none(), "outside");
}

#[test]
fn cnv232_what_is_written_stays_when_the_user_goes_elsewhere() {
    let mut rt = inside();
    write(&mut rt, "kept");
    press(&mut rt, (SIZE.0 - 20.0, SIZE.1 - 20.0));
    assert_eq!(texts(&rt), "kept 01 02/10 11 12/20 21 22");
    assert!(rt.find("canvas/object/table/grid").is_none());
    enter(&mut rt);
    write(&mut rt, "too");
    let there = cell(&rt, 2, 2);
    press(&mut rt, there);
    assert_eq!(texts(&rt), "too 01 02/10 11 12/20 21 22");
    // A press on the chosen cell writes it.
    press(&mut rt, there);
    write(&mut rt, "+");
    key(&mut rt, Key::Escape);
    assert_eq!(texts(&rt), "too 01 02/10 11 12/20 21 22+");
}

#[test]
fn cnv233_the_pointer_changes_sizes_and_moves_rows_and_columns() {
    let mut rt = inside();
    let first = cell(&rt, 0, 0);
    let second = cell(&rt, 0, 1);
    let edge = (f32::midpoint(first.0, second.0), first.1);
    drag(&mut rt, edge, (edge.0 + 60.0, edge.1));
    assert_eq!(table(&rt).sizes(TableAxis::Columns), [220.0, 160.0, 160.0]);
    assert_eq!(area(&rt), [0.0, 0.0, 540.0, 120.0]);
    command(&mut rt, 'z');
    assert_eq!(area(&rt), [0.0, 0.0, 480.0, 120.0]);
    // The strip beside the first row, to below the second one.
    let grip = (first.0 - 90.0, first.1);
    drag(&mut rt, grip, (grip.0, grip.1 + 65.0));
    assert_eq!(texts(&rt), "10 11 12/00 01 02/20 21 22");
    let grip = (first.0, first.1 - 30.0);
    drag(&mut rt, grip, (grip.0 + 330.0, grip.1));
    assert_eq!(texts(&rt), "11 12 10/01 02 00/21 22 20");
    // The strip below the last row.
    let last = cell(&rt, 2, 1);
    press(&mut rt, (last.0, last.1 + 30.0));
    assert_eq!(table(&rt).count(TableAxis::Rows), 4);
}

#[test]
fn cnv234_the_tools_work_on_the_chosen_cells() {
    let mut rt = inside();
    let (from, to) = (cell(&rt, 0, 0), cell(&rt, 1, 1));
    drag(&mut rt, from, to);
    save(&mut rt, SIZE, "range");
    tool(&mut rt, "merge");
    assert_eq!(table(&rt).merged(), [CellRange::new([0, 0], [1, 1])]);
    assert_eq!(texts(&rt), "00\n01\n10\n11  02/  12/20 21 22");
    let low = area(&rt)[3];
    assert!(low > 120.0, "the texts have room: {low}");
    save(&mut rt, SIZE, "merged");
    tool(&mut rt, "bold");
    tool(&mut rt, "center");
    tool(&mut rt, "fill");
    tool(&mut rt, "fill-7");
    let own = table(&rt).cell([0, 0]).unwrap().clone();
    assert_eq!(own.fill, Some(CanvasColor::Named(Hue::Blue)));
    assert!(own.bold && own.align == TextAlign::Center);
    tool(&mut rt, "merge");
    assert!(table(&rt).merged().is_empty());
    tool(&mut rt, "remove-row");
    assert_eq!(texts(&rt), "20 21 22");
    tool(&mut rt, "column-after");
    assert_eq!(table(&rt).count(TableAxis::Columns), 5);
    tool(&mut rt, "more");
    tool(&mut rt, "head-row");
    assert!(!table(&rt).has_head(TableAxis::Rows));
}

/// Presses the keys to paste, and answers the read of the clipboard with this text.
fn paste(rt: &mut Runtime<App>, text: &str) {
    command(rt, 'v');
    for read in rt.take_clipboard_read_requests() {
        rt.complete_clipboard_read(read.id, ClipboardContent::new(text));
    }
    settle(rt);
}

#[test]
fn cnv235_cells_come_from_a_spreadsheet_and_go_there() {
    let mut rt = inside();
    let there = cell(&rt, 2, 1);
    press(&mut rt, there);
    paste(&mut rt, "a\tb\tc\r\nd\t\"two\nlines\"\r\n");
    assert_eq!(texts(&rt), "00 01 02 /10 11 12 /20 a b c/ d two\nlines ");
    // What was pasted is chosen, and one text fills it.
    paste(&mut rt, "x");
    assert_eq!(texts(&rt), "00 01 02 /10 11 12 /20 x x x/ x x x");
    let before = table(&rt);
    paste(&mut rt, &"\t".repeat(80));
    assert_eq!(table(&rt), before, "no room for that");
    assert_eq!(rt.state.canvas.revision(), 2);
}

#[test]
fn cnv236_a_table_takes_the_size_of_its_frame_as_far_as_its_texts_let_it() {
    let area = [0.0, 0.0, 640.0, 260.0];
    let mut rt = start(filled(), Kit::neutral(false), SIZE, area);
    let at = rt.find("canvas/element/table").unwrap();
    press(&mut rt, at);
    // The corner at the right end below, a little outside.
    let corner = (at.0 + 326.0, at.1 + 136.0);
    drag(&mut rt, corner, (corner.0 - 320.0, corner.1 - 150.0));
    let [_, _, wide, high] = self::area(&rt);
    assert!((wide - 320.0).abs() < 8.0, "{wide}");
    assert!(high > 200.0, "the texts wrap more often: {high}");
    save(&mut rt, SIZE, "resized");
    let sum: f32 = table(&rt).sizes(TableAxis::Columns).iter().sum();
    assert!((sum - wide).abs() < 0.1, "{sum} {wide}");
}

/// Nothing of a large table may take long, as each frame draws it anew.
#[test]
fn cnv237_of_a_large_table_only_the_cells_that_show_are_built() {
    let rows = (0..400).map(|r| (0..10).map(move |c| format!("Cell {r} {c}")));
    let table = Table::of_texts(rows).unwrap();
    let [w, h] = table.extent();
    let mut rt = start(table, Kit::neutral(false), SIZE, [0.0, 0.0, w, h]);
    rt.state.canvas.show([0.0, 0.0, 800.0, 400.0]);
    rt.invalidate();
    settle(&mut rt);
    let at = |rt: &Runtime<App>, row| rt.find(&format!("canvas/object/table/cell/{row}/0"));
    assert!(at(&rt, 2).is_some() && at(&rt, 60).is_none());
    press(&mut rt, (400.0, 300.0));
    key(&mut rt, Key::Enter);
    save(&mut rt, SIZE, "large");
    let mods = Mods {
        cmd: true,
        ..Mods::default()
    };
    key_with(&mut rt, Key::Down, mods);
    let (_, y) = cell(&rt, 399, 0);
    assert!(
        (0.0..SIZE.1).contains(&y),
        "the keys take the view along: {y}"
    );
    let begin = std::time::Instant::now();
    for _ in 0..20 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    let large = begin.elapsed() / 20;
    let mut rt = inside();
    let begin = std::time::Instant::now();
    for _ in 0..20 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    println!(
        "{large:?} for a frame, {:?} with a small one",
        begin.elapsed() / 20
    );
}
