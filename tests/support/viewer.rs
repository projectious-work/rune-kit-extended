//! A headless window for the tests of the viewers and of the file manager: clicks, keys, the
//! accessibility tree and pictures.

// Helpers of a test are test code too, and no test uses all of them.
#![allow(clippy::unwrap_used, dead_code)]

use std::path::Path;

use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Pixels, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::tokens::Design;
use serde_json::Value;

#[path = "spacing.rs"]
pub mod spacing;

/// What a host needs for these helpers.
pub trait Host: 'static {
    fn kit(&mut self) -> &mut Kit;
    fn size(&mut self) -> &mut (f32, f32);
}

/// The component on a page with a margin, as an application shows it.
pub fn page(kit: &Kit, size: (f32, f32), content: El, layer: Vec<El>) -> El {
    let inner = col()
        .w_full()
        .h_full()
        .min_h(0.0)
        .padding(16.0)
        .child(content);
    col()
        .size(size.0, size.1)
        .fill(kit.c.bg_base)
        .child(inner)
        .children(layer)
}

pub fn run<S: Host>(mut app: S, view: fn(&S, &mut Cx<S>) -> El) -> Runtime<S> {
    let size = *app.size();
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

pub fn settle<S: 'static>(rt: &mut Runtime<S>) {
    rt.invalidate();
    // Long enough for a dialog to come or go.
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

/// Presses the tool `id` of the view `key`, in its line or in the menu of what has no room.
pub fn tool<S: 'static>(rt: &mut Runtime<S>, key: &str, id: &str) {
    let button = format!("{key}/{id}");
    if rt.find(&button).is_some() {
        return click(rt, &button);
    }
    click(rt, &format!("{key}/tools/more"));
    click(rt, &format!("{key}/tools/menu/{id}"));
}

pub fn click<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    assert!(rt.find(key).is_some(), "{key} is not there");
    rt.click(key);
    settle(rt);
}

pub fn press<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    press_with(rt, key, Mods::default());
}

pub fn press_with<S: 'static>(rt: &mut Runtime<S>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

pub fn letters<S: 'static>(rt: &mut Runtime<S>, text: &str) {
    for c in text.chars() {
        rt.key(KeyEvent {
            key: Key::Text(c.to_string()),
            mods: Mods::default(),
        });
    }
    settle(rt);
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

/// The names of the nodes with this role.
pub fn names<S: 'static>(rt: &mut Runtime<S>, role: &str) -> Vec<String> {
    let all = nodes(rt).into_iter().filter(|n| n["role"] == role);
    all.map(|n| n["name"].as_str().unwrap_or("").to_owned())
        .collect()
}

pub fn has<S: 'static>(rt: &mut Runtime<S>, name: &str) -> bool {
    nodes(rt).iter().any(|n| n["name"] == name)
}

/// The name of the control with the focus.
pub fn focused<S: 'static>(rt: &mut Runtime<S>) -> String {
    let all = nodes(rt);
    let found = all.into_iter().find(|n| {
        n["states"]
            .as_array()
            .is_some_and(|s| s.iter().any(|s| s == "focused"))
    });
    found.map_or_else(String::new, |n| n["name"].as_str().unwrap_or("").to_owned())
}

/// Presses Tab until the control with this name has the focus.
pub fn tab_to<S: 'static>(rt: &mut Runtime<S>, name: &str) {
    let mut seen = Vec::new();
    for _ in 0..60 {
        press(rt, Key::Tab);
        let now = focused(rt);
        if now == name {
            return;
        }
        seen.push(now);
    }
    panic!("Tab does not reach {name}, only {seen:?}");
}

/// The place of an element in the window: left, top, width and height.
pub fn rect<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.into_iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap_or_else(|| panic!("{key} is not there")).rect
}

/// Whether nothing with a key reaches past the right edge of the window, and which does.
pub fn past_the_edge<S: 'static>(rt: &Runtime<S>, width: f32) -> Vec<String> {
    let all = rt.elements().into_iter();
    all.filter(|e| e.visible[2] > 0.5 && e.visible[0] + e.visible[2] > width + 0.5)
        .filter_map(|e| e.key.as_deref().map(str::to_owned))
        .collect()
}

pub fn no_control_is_too_close<S: Host>(rt: &mut Runtime<S>) {
    let space = rt.state.kit().ext::<Design>().spacing();
    let found = spacing::too_close(rt, space, |_, _| false);
    assert_eq!(found, Vec::<String>::new());
}

/// On a phone 360 points wide with controls for touch: every control is at least 44 points high and
/// wide, and none reaches past the window.
pub fn a_finger_is_enough<S: Host>(mut app: S, view: fn(&S, &mut Cx<S>) -> El) {
    *app.kit() = app.kit().clone().with_touch_controls(true);
    *app.size() = (360.0, 720.0);
    let mut rt = run(app, view);
    let mut small = Vec::new();
    for node in nodes(&mut rt) {
        let acts = node["actions"].as_array();
        if !acts.is_some_and(|a| a.iter().any(|a| a == "click")) {
            continue;
        }
        let side = |i: usize| node["bounds"][i].as_f64().unwrap();
        // The box of a field is larger than its text; Rune makes it as high as a finger needs.
        if node["role"] == "text-input" {
            continue;
        }
        if side(2) < 43.9 || side(3) < 43.9 {
            small.push(format!(
                "{} {}: {}",
                node["role"], node["name"], node["bounds"]
            ));
        }
    }
    assert_eq!(small, Vec::<String>::new());
    assert_eq!(past_the_edge(&rt, 360.0), Vec::<String>::new());
}

/// An image of one color per quarter, so that a turn or a cut shows.
pub fn quarters(w: u32, h: u32) -> Pixels {
    let mut rgba = Vec::new();
    for y in 0..h {
        for x in 0..w {
            rgba.extend(match (x * 2 < w, y * 2 < h) {
                (true, true) => [220, 70, 60, 255],
                (false, true) => [60, 140, 220, 255],
                (true, false) => [70, 170, 90, 255],
                (false, false) => [240, 200, 80, 255],
            });
        }
    }
    Pixels::from_rgba(w, h, rgba)
}

/// The picture of the window as RGBA bytes.
pub fn picture<S: 'static>(rt: &mut Runtime<S>, size: (u32, u32)) -> Vec<u8> {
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
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

/// Draws a host light, dark and 360 points wide into `target/gallery/<folder>`. `prepare` brings
/// it to what the picture shows.
// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
pub fn pictures<S: Host>(
    folder: &str,
    name: &str,
    make: impl Fn() -> S,
    view: fn(&S, &mut Cx<S>) -> El,
    prepare: impl Fn(&mut Runtime<S>),
) {
    for (dark, narrow) in [(false, false), (true, false), (false, true)] {
        let mut app = make();
        let kit = Kit::neutral(dark);
        let layer = kit.ext::<Design>().into_owned();
        *app.kit() = layer.apply(kit);
        if narrow {
            *app.size() = (360.0, 760.0);
        }
        let points = *app.size();
        let size = (points.0 as u32 * 2, points.1 as u32 * 2);
        let mut rt = Runtime::new(app, view, points, Env::new(dark, 2.0));
        settle(&mut rt);
        prepare(&mut rt);
        settle(&mut rt);
        assert_eq!(past_the_edge(&rt, points.0), Vec::<String>::new(), "{name}");
        let pixels = picture(&mut rt, size);
        let file = match (dark, narrow) {
            (true, _) => "dark",
            (_, true) => "narrow",
            _ => "light",
        };
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target/gallery")
            .join(folder);
        let png =
            rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(format!("{name}-{file}.png")), png).unwrap();
    }
}
