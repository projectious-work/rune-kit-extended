//! Headless tests of `feynman-diagrams@v1` on the gallery's page `feynman`. They write their pictures
//! to `target/gallery/feynman/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(
    feature = "charts-core",
    feature = "planning",
    feature = "drawings",
    feature = "math"
))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::PathBuf;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Key, KeyEvent, Mods, Runtime};

const WIDE: (u32, u32) = (1_200, 800);
const NARROW: (u32, u32) = (390, 844);
const SAMPLES: [&str; 9] = [
    "feynman-pair",
    "feynman-muon",
    "feynman-higgs",
    "feynman-cloud",
    "feynman-moment",
    "feynman-own",
    "feynman-gluons",
    "feynman-neutron",
    "feynman-kinds",
];

/// A particle at the left and one at the right of each sample.
const ENDS: [[&str; 2]; 9] = [
    ["electron", "antimuon"],
    ["muon", "nu-electron"],
    ["g1", "y2"],
    ["in1", "out2"],
    ["light", "positron"],
    ["e1", "e2"],
    ["q1", "q4"],
    ["d1", "neutrino"],
    ["from-0", "to-12"],
];

fn open(dark: bool, pixels: (u32, u32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::Feynman);
    let size = (pixels.0 as f32, pixels.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<Gallery>) {
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn click(rt: &mut Runtime<Gallery>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn said(rt: &Runtime<Gallery>, key: &str) -> String {
    let details = rt.element_details(key).unwrap();
    details.displayed_text().unwrap_or_default().to_owned()
}

fn picture(rt: &mut Runtime<Gallery>, size: (u32, u32), name: &str) {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let clear = rt.clear_color();
    let scene = Scene::new(&rt.instances, &rt.text.atlas, &rt.images, size, clear)
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/feynman");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

fn press(rt: &mut Runtime<Gallery>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

/// Every sample. The choice walks by arrow keys, because it rolls sideways on a phone.
fn every_sample(name: &str, dark: bool, size: (u32, u32)) {
    let mut rt = open(dark, size);
    click(&mut rt, "feynman/pick/0");
    for (n, key) in SAMPLES.into_iter().enumerate() {
        if n > 0 {
            press(&mut rt, Key::Right);
        }
        assert!(rt.presented(&format!("{key}/pane")).is_some(), "{key}");
        let rect = |key: &str| rt.presented(key).unwrap().0;
        let pane = rect(&format!("{key}/pane"));
        for end in ENDS[n] {
            let [x, y, w, h] = rect(&format!("{key}/part/{end}"));
            assert!(x >= pane[0] && x + w <= pane[0] + pane[2], "{key} {end}");
            assert!(y >= pane[1] && y + h <= pane[1] + pane[3], "{key} {end}");
        }
        picture(&mut rt, size, &format!("{key}-{name}"));
    }
}

#[test]
fn fey031_every_sample_is_drawn_light() {
    every_sample("light", false, WIDE);
}

#[test]
fn fey031_every_sample_is_drawn_dark() {
    every_sample("dark", true, WIDE);
}

#[test]
fn fey031_every_sample_is_drawn_narrow() {
    every_sample("narrow", false, NARROW);
}

/// The parts are reached by keyboard, and what stands below the drawing says what they are.
#[test]
fn fey030_the_keys_walk_from_part_to_part() {
    let mut rt = open(false, WIDE);
    let ([x, y, ..], ..) = rt.presented("feynman-pair/pane").unwrap();
    rt.pointer_down(x + 4.0, y + 4.0);
    rt.pointer_up(x + 4.0, y + 4.0);
    settle(&mut rt);
    let whole = "Incoming: 2, outgoing: 2, vertices: 2, loops: 0";
    assert_eq!(said(&rt, "feynman-pair/summary"), whole);
    press(&mut rt, Key::Home);
    picture(&mut rt, WIDE, "selected");
    let said_now = said(&rt, "feynman-pair/summary");
    assert!(said_now.ends_with(": comes in, to Vertex 1"), "{said_now}");
    // The last part is a line.
    press(&mut rt, Key::End);
    let said_now = said(&rt, "feynman-pair/summary");
    assert!(said_now.contains("fermion from "), "{said_now}");
}

/// The names of all parts of the drawing. The text beside it has the notation of TeX.
fn parts(node: &serde_json::Value, out: &mut String) {
    if node["role"] == "list-box-option" {
        out.push_str(node["name"].as_str().unwrap_or_default());
    }
    let inner = node["children"].as_array();
    inner.into_iter().flatten().for_each(|one| parts(one, out));
}

/// A voice hears words, not the notation of TeX.
#[test]
fn fey032_names_are_read_as_formulas() {
    let mut rt = open(false, WIDE);
    click(&mut rt, "feynman/pick/1");
    let mut told = String::new();
    let tree = rt.accessibility_json().to_string();
    parts(&serde_json::from_str(&tree).unwrap(), &mut told);
    assert!(told.contains("nu"), "the names are there");
    assert!(!told.contains('$') && !told.contains("\\bar"), "{told}");
}
