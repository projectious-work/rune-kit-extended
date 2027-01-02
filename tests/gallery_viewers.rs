//! Headless tests of the gallery's pages for files and images. They also write their pictures to
//! `target/gallery/viewers-pages/`: light, dark and 360 points wide.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "viewers"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/spacing.rs"]
mod spacing;

use std::path::Path;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::view::tokens::Design;

const PAGES: [&str; 5] = [
    "json-tree",
    "images",
    "image-editing",
    "file-manager",
    "page-view",
];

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
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/viewers-pages");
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
            let space = rt.state.kit().ext::<Design>().spacing();
            let close = spacing::too_close(&rt, space, |a, b| {
                let of = |part: &str| a.starts_with(part) && b.starts_with(part);
                of("page-") || of("size/")
            });
            // The list of the pages, which scrolls below the search, and the bar at the bottom of a
            // phone are not of these pages.
            let frame = |found: &String| found.contains(" nav") || found.contains(" phone/to/");
            let close = close.into_iter().filter(|f| !frame(f));
            let close: Vec<String> = close.collect();
            assert_eq!(close, Vec::<String>::new(), "{page} {name}");
            save(&mut rt, size, &format!("{page}-{name}"));
        }
    }
}

#[test]
fn the_offer_is_drawn_and_searched() {
    let mut rt = open("page-view", false, (1200.0, 800.0), 1.0);
    assert!(tree(&rt).contains("Dear Ms Hale,"), "{}", tree(&rt));
    click(&mut rt, "offer/search");
    for c in "copper".chars() {
        let key = Key::Text(c.to_string());
        let mods = Mods::default();
        rt.key(KeyEvent { key, mods });
    }
    settle(&mut rt);
    key(&mut rt, Key::Enter);
    assert!(tree(&rt).contains("1 of 2"), "{}", tree(&rt));
    save(&mut rt, (600.0, 400.0), "page-view-search");
    click(&mut rt, "offer-file/office");
    assert!(tree(&rt).contains("Converted by the application."));
}

#[test]
fn a_saved_image_is_smaller_after_a_turn() {
    let mut rt = open("image-editing", false, (1200.0, 800.0), 1.0);
    click(&mut rt, "photo/right");
    click(&mut rt, "photo/save");
    let said = tree(&rt);
    assert!(
        said.contains("Saved a new image of 640 × 960 pixels"),
        "{said}"
    );
    click(&mut rt, "photo-original");
    assert!(tree(&rt).contains("Nothing saved yet"));
}

#[test]
fn a_change_of_the_files_is_undone() {
    let mut rt = open("file-manager", false, (1200.0, 800.0), 1.0);
    click(&mut rt, "files/new");
    for c in "Roof".chars() {
        let key = Key::Text(c.to_string());
        let mods = Mods::default();
        rt.key(KeyEvent { key, mods });
    }
    settle(&mut rt);
    save(&mut rt, (600.0, 400.0), "file-manager-new");
    key(&mut rt, Key::Enter);
    assert!(tree(&rt).contains("Created: Roof"), "{}", tree(&rt));
    click(&mut rt, "files-undo");
    assert!(tree(&rt).contains("Undone"));
    assert!(!tree(&rt).contains("Roof,"));
}

#[test]
fn broken_json_says_where() {
    let mut rt = open("json-tree", false, (1200.0, 800.0), 1.0);
    click(&mut rt, "json-data/broken");
    let shown = tree(&rt);
    assert!(shown.contains("This text is broken on purpose"));
    assert!(shown.contains("The text ends too early"), "what is wrong");
    assert!(shown.contains("order: 2048"), "the data from before stay");
    click(&mut rt, "json-data/log");
    assert!(tree(&rt).contains("List, 20000"), "{}", tree(&rt));
}
