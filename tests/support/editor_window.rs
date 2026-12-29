//! What the tests of the editors do with a headless window.

#![allow(
    dead_code,
    clippy::unwrap_used,
    reason = "shared by several tests, and each uses a part"
)]

use std::path::Path;

use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Key, KeyEvent, Mods, Runtime};
use serde_json::Value;

pub const COMMAND: Mods = Mods {
    shift: false,
    cmd: true,
    alt: false,
    ctrl: false,
    logo: false,
};

/// Draws until everything that moves has come to rest.
pub fn settle<S: 'static>(rt: &mut Runtime<S>) {
    rt.invalidate();
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

pub fn click<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    rt.click(key);
    settle(rt);
}

pub fn chord<S: 'static>(rt: &mut Runtime<S>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

pub fn press<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    chord(rt, key, Mods::default());
}

/// Types a text at once.
pub fn write<S: 'static>(rt: &mut Runtime<S>, text: &str) {
    press(rt, Key::Text(text.into()));
}

/// Every node of the accessibility tree, without its children.
pub fn nodes<S: 'static>(rt: &mut Runtime<S>) -> Vec<Value> {
    fn walk(value: &Value, out: &mut Vec<Value>) {
        match value {
            Value::Object(map) => {
                if map.contains_key("role") {
                    let mut node = value.clone();
                    if let Some(node) = node.as_object_mut() {
                        node.remove("children");
                    }
                    out.push(node);
                }
                map.values().for_each(|v| walk(v, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, &mut out);
    out
}

/// Whether there is an element with this role and name.
pub fn has<S: 'static>(rt: &mut Runtime<S>, role: &str, name: &str) -> bool {
    let all = nodes(rt);
    all.iter().any(|n| n["role"] == role && n["name"] == name)
}

/// Whether anything says these words.
pub fn says<S: 'static>(rt: &mut Runtime<S>, words: &str) -> bool {
    let quoted = Value::from(words).to_string();
    let inside = quoted.trim_matches('"');
    nodes(rt).iter().any(|n| n.to_string().contains(inside))
}

/// The name of the element with the focus.
pub fn focused<S: 'static>(rt: &mut Runtime<S>) -> String {
    let on = |n: &Value| {
        let states = n["states"].as_array();
        states.is_some_and(|s| s.iter().any(|s| s == "focused"))
    };
    let found = nodes(rt).into_iter().find(on);
    found.map_or_else(String::new, |n| n["name"].as_str().unwrap_or("").to_owned())
}

/// Saves a picture of the window in `target/gallery`.
#[allow(
    clippy::disallowed_methods,
    reason = "the rule against file access protects the library; a test may write its pictures"
)]
pub fn save<S: 'static>(rt: &mut Runtime<S>, folder: &str, name: &str, size: (f32, f32)) {
    let (wide, high) = (size.0 as u32, size.1 as u32);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        (wide, high),
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (wide * high * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, wide, high));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/gallery")
        .join(folder);
    let bytes = rune_kit_extended::rune::image::encode_png_rgba8(wide, high, &pixels).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}
