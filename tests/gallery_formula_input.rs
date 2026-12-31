//! The page `formula-input`, by pointer and keyboard, and its pictures in light, dark and at the
//! width of a phone in `target/gallery/formula-input/`.

#![allow(clippy::unwrap_used, reason = "a failed step stops the test")]
#![cfg(all(
    feature = "charts-core",
    feature = "planning",
    feature = "special-inputs",
    feature = "math"
))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::PathBuf;

use app::{Appearance, Gallery};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Key, KeyEvent, Runtime};

const WIDE: (u32, u32) = (1000, 800);
const PHONE: (u32, u32) = (390, 844);

fn open(example: &str, dark: bool, size: (u32, u32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    let points = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, points, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    rt.state.open_address(&format!("formula-input/{example}"));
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
    assert!(rt.find(key).is_some(), "{key}");
    rt.click(key);
    settle(rt);
}

fn type_text(rt: &mut Runtime<Gallery>, text: &str) {
    for c in text.chars() {
        rt.key(KeyEvent::from(Key::Text(c.to_string())));
        rt.frame(1.0 / 60.0);
    }
    settle(rt);
}

fn said(rt: &Runtime<Gallery>) -> String {
    rt.accessibility_json().to_string()
}

fn save(rt: &mut Runtime<Gallery>, size: (u32, u32), name: &str) {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        size,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/formula-input");
    std::fs::create_dir_all(&folder).unwrap();
    #[allow(clippy::disallowed_methods, reason = "the test writes its pictures")]
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

/// `GAL-104`: the host keeps a formula that is finished, and says why it keeps nothing.
#[test]
fn gal104_a_finished_formula_is_kept_in_memory() {
    let mut rt = open("formula", false, WIDE);
    click(&mut rt, "formula/tex");
    rt.key(KeyEvent::from(Key::Tab));
    settle(&mut rt);
    type_text(&mut rt, "2");
    rt.key(KeyEvent::from(Key::Enter));
    settle(&mut rt);
    let words = said(&rt);
    assert!(words.contains("Kept in memory: "), "{words}");
    let rt = open("formula-mistake", false, WIDE);
    assert!(said(&rt).contains("gama"));
}

#[test]
fn pictures() {
    for (name, dark, size) in [
        ("page-light", false, WIDE),
        ("page-dark", true, WIDE),
        ("page-phone", false, PHONE),
    ] {
        let mut rt = open("", dark, size);
        save(&mut rt, size, name);
    }
}
