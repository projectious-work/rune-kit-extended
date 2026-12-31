//! Helpers for tests of the layouts for phones: a finger, a picture and the accessibility tree.

use std::path::Path;

use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune_kit_extended::rune::{Key, KeyEvent, Mods, Runtime, TouchPhase, image};
use serde_json::Value;

pub fn settle<S: 'static>(rt: &mut Runtime<S>) {
    rt.invalidate();
    for _ in 0..12 {
        rt.frame(1.0 / 60.0);
    }
}

pub fn rect<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0
}

/// A finger touches the middle of `at` for a moment.
pub fn tap<S: 'static>(rt: &mut Runtime<S>, [left, top, width, height]: [f32; 4], time: f64) {
    let (x, y) = (left + width / 2.0, top + height / 2.0);
    rt.touch(1, TouchPhase::Started, x, y, time);
    rt.frame(1.0 / 60.0);
    rt.touch(1, TouchPhase::Ended, x, y, time + 0.05);
    settle(rt);
}

pub fn press<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    let mods = Mods::default();
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

/// The nodes of a role in the accessibility tree, as their JSON.
pub fn nodes<S: 'static>(rt: &Runtime<S>, role: &str) -> Vec<Value> {
    let tree = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    within(&tree, role)
}

/// The nodes with `role` in `tree`.
pub fn within(tree: &Value, role: &str) -> Vec<Value> {
    fn walk(value: &Value, role: &str, out: &mut Vec<Value>) {
        match value {
            Value::Object(map) => {
                if value["role"] == role {
                    out.push(value.clone());
                }
                map.values().for_each(|v| walk(v, role, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, role, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(tree, role, &mut out);
    out
}

pub fn names<S: 'static>(rt: &Runtime<S>, role: &str) -> Vec<String> {
    let all = nodes(rt, role);
    all.iter()
        .map(|n| n["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// Makes text visible in pictures; to be called once after `Runtime::new`.
pub fn with_text<S: 'static>(rt: &mut Runtime<S>) {
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
}

/// Writes the window as `target/gallery/<folder>/<name>.png`. The runtime needs the scale 2.
// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
pub fn save<S: 'static>(rt: &mut Runtime<S>, size: (f32, f32), folder: &str, name: &str) {
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    let size = ((size.0 * 2.0) as u32, (size.1 * 2.0) as u32);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let clear = rt.clear_color();
    let scene = Scene::new(&rt.instances, &rt.text.atlas, &rt.images, size, clear)
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        // Without these nothing that scrolls is clipped.
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/gallery")
        .join(folder);
    std::fs::create_dir_all(&folder).unwrap();
    let png = image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}
