//! The panel that offers shapes, objects and templates for a canvas (`canvas`), without a window. The
//! tests also write its pictures to `target/gallery/canvas-create/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "canvas")]

use rune_kit_extended::model::canvas::{Canvas, Form, Template, TemplateWords};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col, row};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{
    CanvasState, CanvasView, CreateItem, CreateKind, CreatePanel, CreateState,
};
use rune_kit_extended::view::messages::german;

#[path = "support/window.rs"]
mod window;
use window::{click, focused, has, names, node, press, rect, save, settle, type_text};

struct App {
    kit: Kit,
    sketch: CanvasState,
    create: CreateState,
    picked: Vec<CreateItem>,
    size: (f32, f32),
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let phone = app.size.0 < 500.0;
    let mut panel = CreatePanel::new(
        |a: &App| &a.create,
        |a: &mut App| &mut a.create,
        |a, item, _| {
            a.picked.push(item);
            let words = a.kit.ext::<TemplateWords>().into_owned();
            a.sketch.create(item, &words, None).unwrap();
        },
    );
    if phone {
        panel = panel.width(app.size.0 - 32.0);
    }
    let mut page = row()
        .size(app.size.0, app.size.1)
        .padding(16.0)
        .gap(16.0)
        .fill(app.kit.c.bg_base)
        .child(col().self_stretch().child(panel.build(app, &app.kit)));
    if !phone {
        let canvas = CanvasView::new(
            "sketch",
            "Sketch",
            |a: &App| &a.sketch,
            |a: &mut App| &mut a.sketch,
        );
        page = page.child(canvas.build(app, &app.kit));
    }
    page
}

fn run(kit: Kit, size: (f32, f32)) -> Runtime<App> {
    let dark = kit.dark;
    let app = App {
        kit,
        sketch: CanvasState::new(Canvas::new()),
        create: CreateState::new("c"),
        picked: Vec::new(),
        size,
    };
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 2.0));
    settle(&mut rt);
    rt
}

const WIDE: (f32, f32) = (1200.0, 800.0);

#[test]
fn cnv290_each_tile_has_a_name_and_a_press_takes_it() {
    let mut rt = run(Kit::neutral(false), WIDE);
    let tiles = names(&mut rt, "list-box-option");
    assert_eq!(tiles.len(), 50);
    assert_eq!(tiles[..3], ["Rectangle", "Diamond", "Ellipse"]);
    click(&mut rt, "c/item/shape-cloud");
    assert_eq!(rt.state.picked.len(), 1);
    let elements: Vec<_> = rt.state.sketch.canvas().elements().collect();
    assert!(matches!(elements[..], [e] if matches!(e.form, Form::Shape(_))));
    click(&mut rt, "c/kind/2");
    assert_eq!(names(&mut rt, "list-box-option").len(), Template::ALL.len());
    click(&mut rt, "c/item/template-daily");
    assert!(has(&mut rt, "List: Daily"));
}

#[test]
fn cnv291_the_search_finds_and_takes_with_the_keys_alone() {
    let mut rt = run(Kit::neutral(false), WIDE);
    click(&mut rt, "c/query");
    type_text(&mut rt, "arrow");
    node(&mut rt, "status", "Found: 5");
    save(&mut rt, WIDE, "canvas-create", "search");
    press(&mut rt, Key::Down);
    assert_eq!(focused(&rt), "c/list");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let taken = CreateItem::Outline(rune_kit_extended::model::canvas::Outline::ArrowLeft);
    assert_eq!(rt.state.picked, [taken]);
    rt.state.create.set_query("nothing at all");
    settle(&mut rt);
    assert!(has(&mut rt, "Nothing found"));
    save(&mut rt, WIDE, "canvas-create", "nothing");
    click(&mut rt, "c/query");
    press(&mut rt, Key::Escape);
    assert_eq!(names(&mut rt, "list-box-option").len(), 50);
}

/// Every kind of things in this look, with the pictures of it.
fn fits(name: &str, kit: Kit, size: (f32, f32)) {
    let mut rt = run(kit, size);
    for (at, kind) in CreateKind::ALL.into_iter().enumerate() {
        rt.state.create.set_kind(kind);
        settle(&mut rt);
        save(&mut rt, size, "canvas-create", &format!("{name}-{at}"));
        let [left, _, wide, _] = rect(&rt, "c");
        let mut tiles = 0;
        for tile in rt.elements() {
            let own = |k: &&str| k.starts_with("c/item/") && k.matches('/').count() == 2;
            let Some(key) = tile.key.as_deref().filter(own) else {
                continue;
            };
            let [x, _, w, h] = tile.rect;
            assert!(x >= left && x + w <= left + wide + 0.5, "{key} in {name}");
            assert!(w >= 44.0 && h >= 44.0, "{key} in {name}");
            tiles += 1;
        }
        assert!(tiles >= 6, "{kind:?} in {name}");
    }
    if size.0 > 500.0 {
        click(&mut rt, "c/item/template-kanban");
        click(&mut rt, "c/item/template-sprint-planning");
        rt.state.sketch.show_all();
        settle(&mut rt);
        save(&mut rt, size, "canvas-create", &format!("{name}-drawn"));
    }
}

#[test]
fn cnv295_the_panel_fits_a_light_theme() {
    fits("light", Kit::neutral(false), WIDE);
}

#[test]
fn cnv295_the_panel_fits_a_dark_theme() {
    fits("dark", Kit::neutral(true), WIDE);
}

#[test]
fn cnv295_the_panel_fits_german_texts() {
    fits("german", german(Kit::neutral(false)), WIDE);
}

#[test]
fn cnv295_the_panel_fits_a_phone() {
    fits("narrow", german(Kit::neutral(false)), (360.0, 760.0));
}
