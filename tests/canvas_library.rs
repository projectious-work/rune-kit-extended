//! The library of drawings beside a canvas (`canvas`), without a window. The tests also write its
//! pictures to `target/gallery/canvas-library/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, dead_code)]
#![cfg(feature = "canvas")]

use rune_kit_extended::model::canvas::{Library, write_library};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col, row};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{
    CanvasState, CanvasView, LibraryEvent, LibraryPanel, LibraryState,
};
use rune_kit_extended::view::messages::{CanvasLibraryMessages, german};

#[path = "support/window.rs"]
mod window;
use window::{click, focused, has, names, node, press, rect, save, settle, tab_to, type_text};

struct App {
    kit: Kit,
    sketch: CanvasState,
    library: LibraryState,
    changes: usize,
    asked: Vec<&'static str>,
    size: (f32, f32),
}

fn hear(app: &mut App, event: LibraryEvent) {
    match event {
        LibraryEvent::Insert(item) => {
            assert!(app.sketch.put(&item.canvas().unwrap(), None));
        }
        LibraryEvent::Add => {
            let chosen = app.sketch.copied().unwrap();
            assert!(app.library.add(&chosen, ""));
        }
        LibraryEvent::Changed => app.changes += 1,
        LibraryEvent::Open => app.asked.push("open"),
        LibraryEvent::Save => app.asked.push("save"),
        _ => {}
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let phone = app.size.0 < 500.0;
    let mut panel = LibraryPanel::new(
        |a: &App| &a.library,
        |a: &mut App| &mut a.library,
        |a, event, _| hear(a, event),
    )
    .adds(!app.sketch.chosen().is_empty());
    if phone {
        panel = panel.width(app.size.0 - 32.0);
    }
    let page = row()
        .size(app.size.0, app.size.1)
        .padding(16.0)
        .gap(16.0)
        .fill(app.kit.c.bg_base)
        .child(col().self_stretch().child(panel.build(app, &app.kit)));
    if phone {
        return page;
    }
    let canvas = CanvasView::new(
        "sketch",
        "Sketch",
        |a: &App| &a.sketch,
        |a: &mut App| &mut a.sketch,
    );
    page.child(canvas.build(app, &app.kit))
}

fn run(kit: Kit, size: (f32, f32)) -> Runtime<App> {
    let dark = kit.dark;
    let library = kit.ext::<CanvasLibraryMessages>().library();
    let app = App {
        kit,
        sketch: CanvasState::new(Default::default()),
        library: LibraryState::new("l", library),
        changes: 0,
        asked: Vec::new(),
        size,
    };
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 2.0));
    settle(&mut rt);
    rt
}

const WIDE: (f32, f32) = (1200.0, 800.0);

#[test]
fn cnv153_each_drawing_has_a_name_and_a_press_puts_it_on_the_canvas() {
    let mut rt = run(Kit::neutral(false), WIDE);
    let tiles = names(&mut rt, "list-box-option");
    assert_eq!(tiles.len(), 18);
    assert_eq!(tiles[0], "Sticky note");
    click(&mut rt, "l/item/7");
    let count = Library::starter().items[7].elements.len();
    assert_eq!(rt.state.sketch.canvas().elements().count(), count);
    assert_eq!(rt.state.sketch.chosen().len(), count);
    assert_eq!(rt.state.changes, 0, "the library stays as it is");
}

#[test]
fn cnv154_the_keys_alone_find_and_take_a_drawing() {
    let mut rt = run(Kit::neutral(false), WIDE);
    tab_to(&mut rt, "l/list");
    press(&mut rt, Key::End);
    press(&mut rt, Key::Enter);
    let flag = Library::starter().items[17].elements.len();
    assert_eq!(rt.state.sketch.canvas().elements().count(), flag);

    click(&mut rt, "l/query");
    type_text(&mut rt, "clo");
    node(&mut rt, "status", "Found: 2");
    press(&mut rt, Key::Down);
    assert_eq!(focused(&rt), "l/list");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Text(" ".into()));
    let clock = Library::starter().items[15].elements.len();
    assert_eq!(rt.state.sketch.canvas().elements().count(), flag + clock);

    rt.state.library.set_query("nothing at all");
    settle(&mut rt);
    assert!(has(&mut rt, "Nothing found"));
    save(&mut rt, WIDE, "canvas-library", "nothing");
    click(&mut rt, "l/query");
    press(&mut rt, Key::Escape);
    assert_eq!(names(&mut rt, "list-box-option").len(), 18);
}

#[test]
fn cnv156_a_drawing_of_the_canvas_is_added_named_deleted_and_brought_back() {
    let mut rt = run(Kit::neutral(false), WIDE);
    click(&mut rt, "l/add");
    assert_eq!(rt.state.library.library().items.len(), 18, "off");
    click(&mut rt, "l/item/2");
    click(&mut rt, "l/item/12");
    let elements = rt.state.sketch.canvas().elements();
    let all: Vec<_> = elements.map(|element| element.id.clone()).collect();
    rt.state.sketch.choose(all);
    settle(&mut rt);
    click(&mut rt, "l/add");
    assert_eq!(rt.state.changes, 1);
    // The field has the focus, so that the name can be typed at once.
    type_text(&mut rt, "Both");
    assert!(names(&mut rt, "list-box-option").contains(&"Both".into()));
    assert_eq!(rt.state.library.library().items[18].name, "Both");
    save(&mut rt, WIDE, "canvas-library", "named");
    let [_, top, _, high] = rect(&rt, "l/scroll");
    let [_, y, _, h] = rect(&rt, "l/item/18");
    assert!(y >= top && y + h <= top + high + 1.0, "the new one shows");

    // A press chooses now.
    let drawn = rt.state.sketch.canvas().elements().count();
    click(&mut rt, "l/item/17");
    assert_eq!(rt.state.sketch.canvas().elements().count(), drawn);
    tab_to(&mut rt, "l/list");
    press(&mut rt, Key::Home);
    click(&mut rt, "l/delete");
    node(&mut rt, "status", "Deleted: Sticky note");
    assert_eq!(focused(&rt), "l/list");
    save(&mut rt, WIDE, "canvas-library", "deleted");
    click(&mut rt, "l/undo");
    assert_eq!(names(&mut rt, "list-box-option")[0], "Sticky note");
    press(&mut rt, Key::Delete);
    assert_eq!(rt.state.library.library().items.len(), 18);
    click(&mut rt, "l/edit");
    assert!(!rt.state.library.edits());
}

#[test]
fn cnv157_an_empty_library_says_what_to_do_and_files_go_to_the_host() {
    let mut rt = run(Kit::neutral(false), WIDE);
    rt.state.library.set_library(Library::default());
    settle(&mut rt);
    save(&mut rt, WIDE, "canvas-library", "empty");
    click(&mut rt, "l/save");
    click(&mut rt, "l/open");
    assert_eq!(rt.state.asked, ["open"], "nothing to save yet");
    let text = write_library(&Library::starter());
    assert_eq!(rt.state.library.read(&text), Ok(18));
    settle(&mut rt);
    node(&mut rt, "status", "New drawings: 18");
    click(&mut rt, "l/save");
    assert_eq!(rt.state.asked, ["open", "save"]);
    assert!(rt.state.library.read("no library").is_err());
    settle(&mut rt);
    node(
        &mut rt,
        "alert",
        "This file is not a library that can be read.",
    );
    save(&mut rt, WIDE, "canvas-library", "foreign");
}

#[test]
fn cnv158_a_large_library_shows_a_part_until_more_is_wanted() {
    let mut rt = run(Kit::neutral(false), WIDE);
    let one = &Library::starter().items[0];
    let many = vec![one.clone(); 250];
    rt.state.library.set_library(Library { items: many });
    settle(&mut rt);
    assert_eq!(names(&mut rt, "list-box-option").len(), 100);
    tab_to(&mut rt, "l/more");
    press(&mut rt, Key::Enter);
    assert_eq!(names(&mut rt, "list-box-option").len(), 200);
}

/// The library in this look, with its pictures.
fn fits(name: &str, kit: Kit, size: (f32, f32)) {
    let mut rt = run(kit, size);
    if size.0 > 500.0 {
        for at in [6, 7, 9, 12] {
            click(&mut rt, &format!("l/item/{at}"));
        }
    }
    save(&mut rt, size, "canvas-library", name);
    rt.state.library.set_edits(true);
    settle(&mut rt);
    save(&mut rt, size, "canvas-library", &format!("{name}-edit"));
    let [left, _, wide, _] = rect(&rt, "l");
    let mut tiles = 0;
    for tile in rt.elements() {
        let own = |k: &&str| k.starts_with("l/item/") && k.matches('/').count() == 2;
        let Some(key) = tile.key.as_deref().filter(own) else {
            continue;
        };
        let [x, _, w, h] = tile.rect;
        assert!(x >= left && x + w <= left + wide + 0.5, "{key} in {name}");
        assert!(w >= 44.0 && h >= 44.0, "{key} in {name}");
        tiles += 1;
    }
    assert!(tiles >= 6, "{name}");
    for part in ["add", "open", "save", "edit"] {
        let [x, _, w, _] = rect(&rt, &format!("l/{part}"));
        assert!(x >= left && x + w <= left + wide + 0.5, "{part} in {name}");
    }
}

#[test]
fn cnv159_the_library_fits_a_light_theme() {
    fits("light", Kit::neutral(false), WIDE);
}

#[test]
fn cnv159_the_library_fits_a_dark_theme() {
    fits("dark", Kit::neutral(true), WIDE);
}

#[test]
fn cnv159_the_library_fits_german_texts() {
    fits("german", german(Kit::neutral(false)), WIDE);
}

#[test]
fn cnv159_the_library_fits_a_phone() {
    fits("narrow", german(Kit::neutral(false)), (360.0, 760.0));
}
