//! The examples of the page `forms` for records and signs, by pointer and keyboard, and their
//! pictures in light, dark and at the width of a phone in `target/gallery/entries/`.

#![allow(clippy::unwrap_used, reason = "a failed step stops the test")]
#![cfg(all(
    feature = "charts-core",
    feature = "planning",
    feature = "special-inputs"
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
    rt.state.open_address(&format!("forms/{example}"));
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
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/entries");
    std::fs::create_dir_all(&folder).unwrap();
    #[allow(clippy::disallowed_methods, reason = "the test writes its pictures")]
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

#[test]
fn the_pictures_of_the_examples() {
    let examples = [
        "invoice",
        "records",
        "rating",
        "codes",
        "signature",
        "barcodes",
    ];
    for example in examples {
        for (dark, size, name) in [
            (false, WIDE, "light"),
            (true, WIDE, "dark"),
            (false, PHONE, "phone"),
        ] {
            let mut rt = open(example, dark, size);
            match example {
                "invoice" if dark => click(&mut rt, "entries/german"),
                "records" => {
                    click(&mut rt, "entries/customer-trigger");
                    type_text(&mut rt, "oak graz");
                }
                "codes" => {
                    click(&mut rt, "entries/code/boxes");
                    type_text(&mut rt, "4711");
                }
                "signature" => sign(&mut rt),
                _ => {}
            }
            save(&mut rt, size, &format!("{example}-{name}"));
        }
    }
}

/// Draws a wave on the pad.
fn sign(rt: &mut Runtime<Gallery>) {
    let [x, y, w, h] = rt.presented("entries/signature/pad").unwrap().0;
    let at = |i: u8| {
        let t = f32::from(i) / 60.0;
        (
            x + w * (0.1 + 0.7 * t),
            y + h * (0.5 + 0.3 * (t * 25.0).sin() * (1.0 - t)),
        )
    };
    rt.pointer_down(at(0).0, at(0).1);
    for i in 1..=60 {
        rt.pointer_move(at(i).0, at(i).1);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(at(60).0, at(60).1);
    settle(rt);
}

#[test]
fn the_invoice_changes_its_language_and_its_lines() {
    let mut rt = open("invoice", false, (1000, 1200));
    assert!(said(&rt).contains("Add Line"));
    click(&mut rt, "entries/german");
    let tree = said(&rt);
    assert!(tree.contains("Position hinzufügen") && tree.contains("Position 2 entfernen"));
    assert!(!tree.contains("Add Line"));
    click(&mut rt, "invoice/group/lines/add");
    assert!(said(&rt).contains("Position 3 entfernen"));
}

#[test]
fn the_other_examples_report_to_the_host() {
    let mut rt = open("records", false, WIDE);
    click(&mut rt, "entries/customer-trigger");
    type_text(&mut rt, "oak graz");
    rt.key(KeyEvent::from(Key::Enter));
    settle(&mut rt);
    assert!(said(&rt).contains("Number reported: 1"), "{}", said(&rt));

    let mut rt = open("codes", false, WIDE);
    click(&mut rt, "entries/code/boxes");
    type_text(&mut rt, "123456");
    assert!(said(&rt).contains("Code refused"));
    type_text(&mut rt, "471100");
    assert!(said(&rt).contains("Code taken"));

    let mut rt = open("signature", false, WIDE);
    sign(&mut rt);
    assert!(said(&rt).contains("Lines reported: 1"));
}
