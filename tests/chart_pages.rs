//! The gallery pages `compare` and `trends`: every example shows its chart, and pictures of both
//! in `target/gallery/chart-pages/`.

// Helpers of a test are test code too; it writes pictures.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::Path;

use app::{Appearance, Gallery};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Runtime};
use serde_json::Value;

const PAGES: [(&str, u32); 2] = [("compare", 4000), ("trends", 4400)];

fn open(address: &str, dark: bool, size: (u32, u32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    let points = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, points, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    rt.state.open_address(address);
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<Gallery>) {
    for dt in [0.02, 0.02, 1.0, 1.0, 0.02] {
        rt.frame(dt);
    }
}

fn tree(rt: &Runtime<Gallery>) -> Value {
    serde_json::from_str(&rt.accessibility_json().to_string()).unwrap()
}

fn picture(rt: &mut Runtime<Gallery>, size: (u32, u32)) -> Vec<u8> {
    let mut painter = CpuPainter::new(1);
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
    pixels
}

fn plots(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if map.get("role").and_then(Value::as_str) == Some("application") {
                let label = map.get("name").and_then(Value::as_str);
                out.push(label.unwrap_or_default().to_owned());
            }
            map.values().for_each(|v| plots(v, out));
        }
        Value::Array(all) => all.iter().for_each(|v| plots(v, out)),
        _ => {}
    }
}

#[test]
fn every_example_shows_its_chart() {
    for (address, tall) in PAGES {
        let rt = open(address, false, (1200, tall));
        let mut names = Vec::new();
        plots(&tree(&rt), &mut names);
        // Two linked charts are one example, and an overview is a plot of its own.
        assert!(names.len() >= 7, "{address}: {names:?}");
        assert!(names.iter().all(|n| !n.is_empty()), "{names:?}");
    }
}

#[test]
fn stacking_can_be_chosen() {
    let mut rt = open("compare", false, (1200, 1000));
    let shown = |rt: &Runtime<Gallery>| {
        let all = rt.elements().into_iter();
        all.filter_map(|e| e.text.clone()).any(|t| t == "100 %")
    };
    assert!(!shown(&rt));
    rt.click("compare/stacking/1");
    settle(&mut rt);
    assert!(shown(&rt));
}

#[test]
fn pictures() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/chart-pages");
    std::fs::create_dir_all(&folder).unwrap();
    for (address, tall) in PAGES {
        for (name, dark, size) in [
            ("light", false, (1200, tall)),
            ("dark", true, (1200, tall)),
            ("narrow", false, (800, tall)),
            ("phone", false, (360, tall + 400)),
        ] {
            let mut rt = open(address, dark, size);
            let pixels = picture(&mut rt, size);
            let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
            std::fs::write(folder.join(format!("{address}-{name}.png")), png).unwrap();
        }
    }
}
