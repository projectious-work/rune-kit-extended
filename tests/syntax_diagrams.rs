//! Headless tests of the gallery's page `syntax-diagrams`. They write their pictures to
//! `target/gallery/syntax-diagrams/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "drawings"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::PathBuf;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Key, KeyEvent, Mods, Runtime};

const WIDE: (u32, u32) = (1_200, 800);
const NARROW: (u32, u32) = (360, 780);

fn open(dark: bool, pixels: (u32, u32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id("syntax-diagrams").unwrap());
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

fn tree(rt: &Runtime<Gallery>) -> String {
    rt.accessibility_json().to_string()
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
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/syntax-diagrams");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

#[test]
fn every_language_is_drawn_light_dark_and_narrow() {
    for (name, dark, size) in [
        ("light", false, WIDE),
        ("dark", true, WIDE),
        ("narrow", false, NARROW),
        ("narrow-dark", true, NARROW),
    ] {
        let mut rt = open(dark, size);
        for (at, (language, rules)) in [("number", 3), ("data", 7), ("search", 5)].iter().enumerate()
        {
            if at > 0 {
                click(&mut rt, &format!("syntax/language/{at}"));
            }
            assert_eq!(said(&rt, "syntax/summary"), format!("{rules} rules"));
            picture(&mut rt, size, &format!("{language}-{name}"));
        }
    }
}

#[test]
fn a_box_leads_to_its_rule() {
    let mut rt = open(false, WIDE);
    // The third box of the first rule is `digit`, the second one a point.
    click(&mut rt, "syntax/part/0.2");
    assert!(said(&rt, "syntax/summary").starts_with("digit: digit = "));
    let enter = KeyEvent::new(Key::Enter, Mods::default());
    rt.key_down(enter);
    settle(&mut rt);
    assert_eq!(said(&rt, "syntax/said"), "Went to: digit");
    click(&mut rt, "syntax/part/0.1");
    assert_eq!(
        said(&rt, "syntax/summary"),
        "\".\": exactly these letters"
    );
    assert!(tree(&rt).contains("unsigned integer: unsigned integer = digit, { digit }"));
}

#[test]
fn a_mistake_is_told_with_its_place_and_keeps_the_drawing() {
    let mut rt = open(false, WIDE);
    let field = "syntax/text";
    click(&mut rt, field);
    let mut type_text = |text: &str| {
        rt.text_input(text);
        settle(&mut rt);
        let told = tree(&rt);
        (told, said(&rt, "syntax/summary"))
    };
    let (told, summary) = type_text("a = (b ; ");
    assert!(told.contains("Nothing closes what begins at line"), "{told}");
    assert_eq!(summary, "3 rules");
}
