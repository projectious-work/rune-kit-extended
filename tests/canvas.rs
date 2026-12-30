//! Headless tests of the gallery's page `canvas`. They also write its pictures to
//! `target/gallery/canvas/`: light, dark and 360 points wide.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "canvas"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/spacing.rs"]
mod spacing;

use std::path::Path;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::view::tokens::Design;

const PAGES: [&str; 1] = ["canvas"];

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
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, density));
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
                a.contains("canvas/element") || b.contains("canvas/element") || of("size/")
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

#[test]
fn cnv001_tools_draw_with_the_pointer_and_the_keys() {
    let size = (1200.0, 800.0);
    let mut rt = open("canvas", false, size, 2.0);
    let count = |rt: &Runtime<Gallery>| tree(rt).matches("canvas/element/").count();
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
