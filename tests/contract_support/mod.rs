//! The harness of the contract tests (`SDD-035`): a headless window, what a user does in it and what
//! they and a screen reader get. It knows Rune only, no component of this library.

// Each test uses what it needs.
#![allow(dead_code, clippy::unwrap_used)]

use std::path::Path;

use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Key, KeyEvent, Mods, Runtime, TouchPhase};
use serde_json::Value;

/// Draws the state again, also after the test changed it, until nothing moves any more.
pub fn settle<A: 'static>(rt: &mut Runtime<A>) {
    rt.invalidate();
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

pub fn click<A: 'static>(rt: &mut Runtime<A>, key: &str) {
    assert!(rt.find(key).is_some(), "{key} is not there");
    rt.click(key);
    settle(rt);
}

pub fn press<A: 'static>(rt: &mut Runtime<A>, key: Key) {
    press_with(rt, key, Mods::default());
}

pub fn press_with<A: 'static>(rt: &mut Runtime<A>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

pub fn type_text<A: 'static>(rt: &mut Runtime<A>, words: &str) {
    for sign in words.chars() {
        rt.key(KeyEvent {
            key: Key::Text(sign.to_string()),
            mods: Mods::default(),
        });
    }
    settle(rt);
}

/// Every node of the accessibility tree, without its children.
pub fn nodes<A: 'static>(rt: &mut Runtime<A>) -> Vec<Value> {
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

/// The names of the nodes with this role.
pub fn names<A: 'static>(rt: &mut Runtime<A>, role: &str) -> Vec<String> {
    let all = nodes(rt).into_iter().filter(|n| n["role"] == role);
    all.map(|n| n["name"].as_str().unwrap_or("").to_owned())
        .collect()
}

pub fn has<A: 'static>(rt: &mut Runtime<A>, name: &str) -> bool {
    nodes(rt).iter().any(|n| n["name"] == name)
}

/// The node with this role and name.
pub fn node<A: 'static>(rt: &mut Runtime<A>, role: &str, name: &str) -> Value {
    let all = nodes(rt);
    let found = all.iter().find(|n| n["role"] == role && n["name"] == name);
    found
        .unwrap_or_else(|| panic!("{role} {name} in {all:#?}"))
        .clone()
}

/// The rectangle of the element with this key.
pub fn rect<A: 'static>(rt: &Runtime<A>, key: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap_or_else(|| panic!("{key} is not there")).rect
}

/// The key of the element that has the focus.
pub fn focused<A: 'static>(rt: &Runtime<A>) -> String {
    let found = rt.elements().into_iter().find(|e| e.focused);
    found
        .and_then(|e| e.key)
        .map_or_else(String::new, |key| key.to_string())
}

/// Presses Tab until the element with this key has the focus.
pub fn tab_to<A: 'static>(rt: &mut Runtime<A>, key: &str) {
    let mut seen = Vec::new();
    for _ in 0..60 {
        press(rt, Key::Tab);
        let now = focused(rt);
        if now == key {
            return;
        }
        seen.push(now);
    }
    panic!("Tab does not reach {key}, only {seen:?}");
}

/// Writes what the window shows to `target/gallery/<folder>/<name>.png`, two pixels for a point.
#[allow(
    clippy::disallowed_methods,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn save<A: 'static>(rt: &mut Runtime<A>, size: (f32, f32), folder: &str, name: &str) {
    let (width, height) = ((size.0 * 2.0) as u32, (size.1 * 2.0) as u32);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        (width, height),
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (width * height * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, width, height));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let png = rune_kit_extended::rune::image::encode_png_rgba8(width, height, &pixels).unwrap();
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/gallery")
        .join(folder);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

/// A finger touches the middle of `at` for a moment; `time` is in seconds and has to grow.
pub fn tap<A: 'static>(rt: &mut Runtime<A>, [left, top, width, height]: [f32; 4], time: f64) {
    let (x, y) = (left + width / 2.0, top + height / 2.0);
    rt.touch(1, TouchPhase::Started, x, y, time);
    rt.frame(1.0 / 60.0);
    rt.touch(1, TouchPhase::Ended, x, y, time + 0.05);
    settle(rt);
}

/// A finger goes from one place to another in ten steps.
pub fn swipe<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32), time: f64) {
    rt.touch(1, TouchPhase::Started, from.0, from.1, time);
    rt.frame(1.0 / 60.0);
    for step in 1..=10_u8 {
        let part = f32::from(step) / 10.0;
        let (x, y) = (
            from.0 + (to.0 - from.0) * part,
            from.1 + (to.1 - from.1) * part,
        );
        rt.touch(1, TouchPhase::Moved, x, y, time + f64::from(step) / 60.0);
        rt.frame(1.0 / 60.0);
    }
    rt.touch(1, TouchPhase::Ended, to.0, to.1, time + 0.2);
    settle(rt);
}
