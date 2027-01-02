//! The gallery pages of the special charts and of the chart builder (`gallery-application`), at three
//! sizes. It also writes pictures to `target/gallery/special-pages/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-special", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::PathBuf;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Key, KeyEvent, Runtime};

const PAGES: [(&str, usize); 9] = [
    ("goals-and-stages", 4),
    ("distributions", 5),
    ("ranges", 6),
    ("scientific", 5),
    ("functions", 11),
    ("directions", 4),
    ("spreadsheet", 7),
    ("pies", 7),
    ("chart-builder", 0),
];

fn open(dark: bool, size: (u32, u32), id: &str) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.open_address(id);
    let size = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<Gallery>) {
    rt.invalidate();
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn click(rt: &mut Runtime<Gallery>, key: &str) {
    rt.click(key);
    settle(rt);
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn shot(rt: &mut Runtime<Gallery>, size: (u32, u32), name: &str) {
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
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/special-pages");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    std::fs::write(folder.join(name), png).unwrap();
}

/// The name of every chart on the page.
fn charts(tree: &serde_json::Value, found: &mut Vec<String>) {
    if tree["role"] == "application" {
        found.push(tree["name"].as_str().unwrap_or_default().to_owned());
    }
    for child in tree["children"].as_array().into_iter().flatten() {
        charts(child, found);
    }
}

fn pages(dark: bool, look: &str, width: u32, heights: [u32; 2]) {
    for (id, count) in PAGES {
        // The page of the builder fills the window.
        let size = (width, heights[usize::from(count == 0)]);
        let mut rt = open(dark, size, id);
        assert_eq!(rt.state.page().id(), id);
        shot(&mut rt, size, &format!("{id}-{look}.png"));
        let mut found = Vec::new();
        let tree = rt.accessibility_json().to_string();
        charts(&serde_json::from_str(&tree).unwrap(), &mut found);
        assert_eq!(found.len(), count.max(1), "{id}: {found:?}");
        assert!(found.iter().all(|name| !name.is_empty()), "{id}: {found:?}");
    }
}

#[test]
fn the_pages_in_light() {
    pages(false, "light", 1200, [6700, 800]);
}

#[test]
fn the_pages_in_dark() {
    pages(true, "dark", 1200, [6700, 800]);
}

#[test]
fn the_pages_at_the_width_of_a_phone() {
    pages(false, "narrow", 360, [7200, 844]);
}

#[test]
fn a_chart_of_a_page_says_what_was_chosen() {
    let mut rt = open(false, (1200, 800), "goals-and-stages/funnel");
    assert_eq!(rt.state.example(), Some("funnel"));
    click(&mut rt, "special-funnel/plot");
    rt.key(KeyEvent::from(Key::Down));
    rt.key(KeyEvent::from(Key::Enter));
    settle(&mut rt);
    let tree = rt.accessibility_json().to_string();
    assert!(tree.contains("Chosen: "), "{tree}");
}

#[test]
fn the_builder_of_the_gallery_opens_its_lists_and_changes_its_chart() {
    let mut rt = open(false, (1200, 800), "chart-builder");
    click(&mut rt, "chart-builder/kind-trigger");
    click(&mut rt, "chart-builder/kind-option-1");
    assert!(Page::from_id("chart-builder").unwrap().fills());
    let tree = rt.accessibility_json().to_string();
    assert!(tree.contains("From 240 orders"), "{tree}");
}

#[test]
fn the_builder_of_the_gallery_shows_a_map_of_its_own() {
    let mut rt = open(false, (1200, 800), "chart-builder");
    click(&mut rt, "chart-builder/table/2");
    click(&mut rt, "chart-builder/kind-trigger");
    // The map is the last of the kinds.
    rt.key(KeyEvent::from(Key::End));
    rt.key(KeyEvent::from(Key::Enter));
    settle(&mut rt);
    settle(&mut rt);
    let tree = rt.accessibility_json().to_string();
    assert!(tree.contains("16 countries on the map"), "{tree}");
    shot(&mut rt, (1200, 800), "chart-builder-map.png");
    assert!(rt.presented("chart-builder-map/map").is_some() || tree.contains("Germany"));
}

#[test]
fn the_choices_of_the_spreadsheet_pages_change_their_charts() {
    let mut rt = open(false, (1200, 4400), "spreadsheet");
    for key in ["toward/2", "stacking/1", "energy/1", "trend/4"] {
        click(&mut rt, &format!("spreadsheet/{key}"));
    }
    settle(&mut rt);
    let tree = rt.accessibility_json().to_string();
    assert!(tree.contains("Exponential"), "{tree}");
    shot(&mut rt, (1200, 4400), "spreadsheet-chosen.png");
    let mut rt = open(false, (1200, 4400), "pies");
    click(&mut rt, "spreadsheet/rest/1");
    shot(&mut rt, (1200, 4400), "pies-chosen.png");
}

#[test]
fn a_row_to_read_shows_its_whole_readout_as_in_a_browser() {
    let size = (1200, 800);
    let mut rt = open(true, size, "ranges/reading");
    rt.state.near_only = true;
    settle(&mut rt);
    let key = "special-reading-4";
    let rect = |rt: &Runtime<Gallery>, part: &str| {
        let all = rt.elements();
        let key = format!("{key}/{part}");
        let found = all.iter().find(|e| e.key.as_deref() == Some(&*key));
        found.unwrap_or_else(|| panic!("{key} is not there")).rect
    };
    let [x, y, wide, high] = rect(&rt, "plot");
    rt.pointer_move(x + 0.55 * wide, y + high / 2.0);
    settle(&mut rt);
    shot(&mut rt, size, "ranges-readout.png");
    let [_, top, _, told] = rect(&rt, "tooltip");
    assert!(
        told > high && top >= 0.0 && top + told <= y,
        "{top} {told} {y}"
    );
}
