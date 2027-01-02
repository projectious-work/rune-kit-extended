//! Headless tests of the gallery's page `canvas`. They also write its pictures to
//! `target/gallery/canvas/`: light, dark and 360 points wide.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "charts-core",
    feature = "planning",
    feature = "canvas",
    feature = "theme-projectious"
))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/spacing.rs"]
mod spacing;

use std::path::Path;

use app::{Appearance, Gallery, Page, Theme};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::view::canvas::{CanvasCommand, CanvasPanel};
use rune_kit_extended::view::theme_projectious::FONTS;
use rune_kit_extended::view::tokens::Design;

const PAGES: [&str; 2] = ["canvas", "whiteboard"];

fn settle(rt: &mut Runtime<Gallery>) {
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn open(id: &str, dark: bool, size: (f32, f32), density: f32) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id(id).unwrap());
    show(gallery, dark, size, density)
}

fn show(gallery: Gallery, dark: bool, size: (f32, f32), density: f32) -> Runtime<Gallery> {
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, density));
    rt.poll = Some(app::poll);
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt.invalidate();
    settle(&mut rt);
    rt
}

fn click(rt: &mut Runtime<Gallery>, key: &str) {
    assert!(rt.find(key).is_some(), "{key} is not there");
    rt.click(key);
    settle(rt);
}

fn key(rt: &mut Runtime<Gallery>, key: Key) {
    let mods = Mods::default();
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn drag(rt: &mut Runtime<Gallery>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    for step in 1..=8 {
        let part = step as f32 / 8.0;
        let at = |i: f32, j: f32| i + (j - i) * part;
        rt.pointer_move(at(from.0, to.0), at(from.1, to.1));
        settle(rt);
    }
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

fn tree(rt: &Runtime<Gallery>) -> String {
    rt.accessibility_json().to_string()
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Runtime<Gallery>, points: (f32, f32), name: &str) {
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
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/canvas");
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

#[test]
fn the_pages_fit_light_dark_and_narrow() {
    for page in PAGES {
        for (dark, size, name) in [
            (false, (1200.0, 800.0), "light"),
            (true, (1200.0, 800.0), "dark"),
            (false, (360.0, 760.0), "narrow"),
        ] {
            let mut rt = open(page, dark, size, 2.0);
            save(&mut rt, size, &format!("{page}-{name}"));
            let space = rt.state.kit().ext::<Design>().spacing();
            let close = spacing::too_close(&rt, space, |a, b| {
                // Elements of a drawing stand where the user puts them.
                let of = |part: &str| a.contains(part) && b.contains(part);
                a.contains("/element") || b.contains("/element") || of("size/")
            });
            // The list of the pages, which scrolls below the search, and the bar at the bottom of a
            // phone are not of these pages.
            let frame = |found: &String| found.contains(" nav") || found.contains(" phone/to/");
            let close = close.into_iter().filter(|f| !frame(f));
            let close: Vec<String> = close.collect();
            assert_eq!(close, Vec::<String>::new(), "{page} {name}");
        }
    }
}

/// How many elements the drawing shows.
fn count(rt: &Runtime<Gallery>) -> usize {
    tree(rt).matches("canvas/element/").count()
}

#[test]
fn cnv001_tools_draw_with_the_pointer_and_the_keys() {
    let size = (1200.0, 800.0);
    let mut rt = open("canvas", false, size, 2.0);
    let before = count(&rt);
    save(&mut rt, size, "start");
    click(&mut rt, "canvas/rectangle");
    // Below the boxes, where the drawing leaves some room.
    let (x, y) = rt.find("canvas/stage").unwrap();
    let from = (x - 200.0, y + 175.0);
    drag(&mut rt, from, (from.0 + 72.0, from.1 + 80.0));
    save(&mut rt, size, "chosen");
    assert!(count(&rt) > before, "{}", tree(&rt));
    key(&mut rt, Key::Enter);
    for letter in "A new step".chars() {
        key(&mut rt, Key::Text(letter.to_string()));
    }
    settle(&mut rt);
    save(&mut rt, size, "writing");
    key(&mut rt, Key::Escape);
    assert!(tree(&rt).contains("Rectangle: A new step"));
    key(&mut rt, Key::Delete);
    assert_eq!(count(&rt), before);
    key(&mut rt, Key::Text("?".into()));
    assert!(tree(&rt).contains("Keyboard shortcuts"));
    save(&mut rt, size, "keys");
}

#[test]
fn cnv054_a_view_of_the_application_takes_input_only_when_one_goes_into_it() {
    let size = (1200.0, 800.0);
    let mut rt = open("canvas", false, size, 2.0);
    let (x, y) = rt.find("canvas/element/chart").unwrap();
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    key(&mut rt, Key::Enter);
    save(&mut rt, size, "inside");
    // A drag inside is for the chart, and moves it only after one has left it.
    drag(&mut rt, (x, y), (x + 40.0, y));
    assert_eq!(rt.find("canvas/element/chart"), Some((x, y)));
    key(&mut rt, Key::Escape);
    drag(&mut rt, (x, y), (x + 40.0, y));
    let moved = rt.find("canvas/element/chart").unwrap();
    assert!((moved.0 - x - 40.0).abs() < 6.0, "{moved:?}");
}

#[test]
fn cnv056_what_is_taken_from_the_panel_stands_on_the_canvas() {
    let size = (1200.0, 800.0);
    let mut rt = open("canvas", false, size, 2.0);
    click(&mut rt, "canvas/insert");
    save(&mut rt, size, "panel-insert");
    let steps = count(&rt);
    click(&mut rt, "canvas/create/item/shape-triangle");
    assert_eq!(count(&rt), steps + 1);
    // The new shape is chosen, and the keys belong to the drawing again.
    key(&mut rt, Key::Text("s".into()));
    save(&mut rt, size, "panel-look");
    key(&mut rt, Key::Delete);
    assert_eq!(count(&rt), steps);
}

/// Does what a button of the application would do.
fn run(rt: &mut Runtime<Gallery>, command: CanvasCommand) {
    rt.update(move |g, _| {
        g.canvas_mut().run(command);
    });
    settle(rt);
}

/// Gives the keys to the drawing, with nothing chosen.
fn begin(rt: &mut Runtime<Gallery>) {
    let (x, y) = rt.find("canvas/stage").unwrap();
    rt.pointer_move(x, y + 255.0);
    rt.pointer_down(x, y + 255.0);
    rt.pointer_up(x, y + 255.0);
    settle(rt);
}

#[test]
fn cnv057_the_map_and_the_contents_lead_through_the_drawing() {
    let size = (1200.0, 800.0);
    let mut rt = open("canvas", false, size, 2.0);
    begin(&mut rt);
    key(&mut rt, Key::Text("m".into()));
    run(&mut rt, CanvasCommand::Panel(CanvasPanel::Contents));
    save(&mut rt, size, "map");
    assert!(rt.find("canvas/map").is_some());
    run(&mut rt, CanvasCommand::Next);
    save(&mut rt, size, "contents");
}

#[test]
fn cnv058_frames_are_shown_as_slides() {
    let size = (1200.0, 800.0);
    let mut rt = open("canvas", false, size, 2.0);
    run(&mut rt, CanvasCommand::Panel(CanvasPanel::Slides));
    save(&mut rt, size, "slides");
    click(&mut rt, "canvas/slides/present");
    save(&mut rt, size, "presentation");
    key(&mut rt, Key::Escape);
    assert!(rt.find("canvas/show").is_none());
    assert!(rt.find("canvas/element/check").is_some());
}

#[test]
fn cnv059_a_narrow_view_keeps_the_drawing_above_one_panel() {
    let size = (360.0, 760.0);
    let mut rt = open("canvas", false, size, 2.0);
    click(&mut rt, "canvas/insert");
    save(&mut rt, size, "narrow-insert");
    run(&mut rt, CanvasCommand::Panel(CanvasPanel::Look));
    save(&mut rt, size, "narrow-look");
    assert!(rt.find("canvas/create-panel").is_none());
    assert!(rt.find("canvas/look-panel").is_some());
}

#[test]
fn cnv240_a_board_from_the_panel_begins_with_tasks() {
    let size = (1200.0, 800.0);
    let mut rt = open("canvas", false, size, 2.0);
    click(&mut rt, "canvas/insert");
    click(&mut rt, "canvas/create/kind/1");
    save(&mut rt, size, "panel-objects");
    click(&mut rt, "canvas/create/item/board");
    save(&mut rt, size, "board");
    // It stands beside what was there, and is in view.
    let new = rt.state.canvas_mut().chosen()[0].to_string();
    assert!(rt.find(&format!("canvas/element/{new}")).is_some());
    run(&mut rt, CanvasCommand::Stop);
    click(&mut rt, "canvas/create/kind/2");
    save(&mut rt, size, "panel-templates");
}

/// Opens the menu of the canvas at the middle of an element.
fn menu(rt: &mut Runtime<Gallery>, id: &str) {
    let at = rt.find(id).unwrap();
    rt.secondary_down(at.0, at.1);
    rt.secondary_up(at.0, at.1);
    settle(rt);
}

#[test]
fn cnv064_the_menu_turns_a_shape_into_a_note_and_sorts() {
    let size = (1200.0, 900.0);
    let mut rt = open("canvas", false, size, 2.0);
    menu(&mut rt, "canvas/element/send");
    click(&mut rt, "canvas/menu/turn");
    save(&mut rt, size, "menu-turn");
    click(&mut rt, "canvas/menu/turn/note");
    assert!(tree(&rt).contains("Sticky note: Send it"), "{}", tree(&rt));
    run(&mut rt, CanvasCommand::ChooseAll);
    menu(&mut rt, "canvas/element/send");
    click(&mut rt, "canvas/menu/arrange");
    click(&mut rt, "canvas/menu/arrange/color");
    save(&mut rt, size, "sorted");
}

#[test]
fn cnv066_a_text_is_found_from_the_keyboard() {
    let size = (1200.0, 800.0);
    let mut rt = open("canvas", false, size, 2.0);
    click(&mut rt, "canvas/element/check");
    rt.key(KeyEvent {
        key: Key::Command('f'),
        mods: Mods {
            ctrl: true,
            ..Mods::default()
        },
    });
    settle(&mut rt);
    for letter in "supplier".chars() {
        key(&mut rt, Key::Text(letter.to_string()));
    }
    settle(&mut rt);
    save(&mut rt, size, "find");
    assert!(tree(&rt).contains("Found: 1"));
    key(&mut rt, Key::Enter);
    let chosen = rt.state.canvas_mut().chosen()[0].to_string();
    assert_eq!(chosen, "buy");
}

#[test]
fn cnv067_the_library_stands_beside_the_canvas() {
    let size = (1200.0, 800.0);
    let mut rt = open("canvas", false, size, 2.0);
    run(&mut rt, CanvasCommand::Panel(CanvasPanel::Library));
    save(&mut rt, size, "library");
}

/// The page in a theme.
fn themed(theme: Theme, dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_theme(theme);
    gallery.set_page(Page::Canvas);
    let mut rt = show(gallery, dark, size, 2.0);
    if theme == Theme::Projectious {
        rt.update(|_, tx| {
            for font in FONTS {
                assert!(!tx.add_static_font(font).is_empty(), "a font loads");
            }
            let (text, code) = Theme::Projectious.families();
            tx.set_font_families(text, code);
        });
        settle(&mut rt);
    }
    rt
}

/// Lets time pass in the gallery, in steps in which it draws.
fn wait(rt: &mut Runtime<Gallery>, seconds: usize) {
    for _ in 0..seconds * 4 {
        rt.frame(0.25);
    }
    settle(rt);
}

/// Clicks something of the panel, which scrolls, as the page of a phone does.
fn press(rt: &mut Runtime<Gallery>, key: &'static str) {
    for part in ["canvas/session-panel", key] {
        rt.update(move |_, tx| tx.scroll_into_view(part));
        settle(rt);
    }
    click(rt, key);
}

#[test]
fn cnv359_the_others_vote_and_write_in_the_example() {
    for (theme, name) in [(Theme::default(), ""), (Theme::Projectious, "-projectious")] {
        for (dark, size) in [
            (false, (1200.0, 800.0)),
            (true, (1200.0, 800.0)),
            (false, (360.0, 760.0)),
        ] {
            let look = match (dark, size.0 < 600.0) {
                (true, _) => "dark",
                (_, true) => "narrow",
                _ => "light",
            };
            let mut rt = themed(theme, dark, size);
            run(&mut rt, CanvasCommand::Panel(CanvasPanel::Session));
            for key in [
                "canvas/session/start/3",
                "canvas/session/open/1",
                "canvas/session/vote",
            ] {
                press(&mut rt, key);
            }
            wait(&mut rt, 8);
            let said = tree(&rt);
            assert!(said.contains("Ben Okafor (2), Mara Voss (1)"), "{said}");
            save(&mut rt, size, &format!("session-vote-{look}{name}"));
            for key in [
                "canvas/session/end",
                "canvas/session/close",
                "canvas/session/veil",
            ] {
                press(&mut rt, key);
            }
            wait(&mut rt, 7);
            let said = tree(&rt);
            assert!(said.contains("Mara Voss"), "{said}");
            assert!(!said.contains("Print labels"), "{said}");
            save(&mut rt, size, &format!("session-hidden-{look}{name}"));
        }
    }
}

#[test]
fn cnv306_two_others_work_along_and_leave() {
    let size = (1200.0, 800.0);
    let mut rt = open("whiteboard", false, size, 2.0);
    rt.poll = Some(app::poll);
    click(&mut rt, "whiteboard-mates");
    for _ in 0..6 {
        rt.frame(1.2);
    }
    settle(&mut rt);
    assert!(rt.find("whiteboard/pointer/ben").is_some());
    assert!(tree(&rt).contains("get well soon"));
    let own = rt.state.whiteboard_mut();
    assert!(!own.can_undo(), "nothing here is a step of the user");
    save(&mut rt, size, "whiteboard-together");
    click(&mut rt, "whiteboard-mates");
    assert!(rt.find("whiteboard/people").is_none());
    assert!(rt.find("whiteboard/pointer/ben").is_none());
}

/// Seen from far away, the name of a frame gets smaller before it lies on the frame above.
#[test]
fn the_name_of_a_frame_stays_below_the_frame_above() {
    for size in [(360.0, 780.0), (1200.0, 800.0)] {
        let rt = open("whiteboard", false, size, 2.0);
        let all = rt.elements();
        let rect = |key: &str| {
            all.iter()
                .find(|e| e.key.as_deref() == Some(key))
                .unwrap()
                .rect
        };
        let above = rect("whiteboard/frame/back/edge");
        let name = rect("whiteboard/frame/ahead/name");
        let own = rect("whiteboard/frame/ahead/edge");
        assert!(name[3] > 8.0, "{name:?}");
        assert!(above[1] + above[3] <= name[1] + 0.5, "{above:?} {name:?}");
        assert!(name[1] + name[3] <= own[1] + 0.5, "{name:?} {own:?}");
    }
}
