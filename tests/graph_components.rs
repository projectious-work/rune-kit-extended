//! Large networks, tree diagrams, system topologies and the node editor without a window, and their
//! pictures in `target/gallery/graph-components/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "node-editor")]

#[path = "graph_components/editors.rs"]
mod editors;

#[path = "graph_components/graph_edits.rs"]
mod graph_edits;

#[path = "graph_components/network_edits.rs"]
mod network_edits;

#[path = "graph_components/networks.rs"]
mod networks;

#[path = "graph_components/topologies.rs"]
mod topologies;

#[path = "graph_components/topology_edits.rs"]
mod topology_edits;

#[path = "graph_components/tree_edits.rs"]
mod tree_edits;

#[path = "graph_components/trees.rs"]
mod trees;

use std::path::Path;

use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, image};
use rune_kit_extended::rune_kit::Kit;

/// The usual size of a window and that of a phone.
const WINDOW: (u32, u32) = (1000, 760);
const PHONE: (u32, u32) = (390, 780);

/// The host of one component.
struct App<T> {
    dark: bool,
    own: T,
    build: fn(&App<T>, &Kit) -> El,
}

fn view<T: 'static>(app: &App<T>, _: &mut Cx<App<T>>) -> El {
    let kit = Kit::neutral(app.dark);
    col()
        .w_full()
        .h_full()
        .padding(16.0)
        .fill(kit.c.bg_base)
        .child((app.build)(app, &kit))
}

fn settle<T: 'static>(rt: &mut Runtime<App<T>>) {
    rt.invalidate();
    // The later frames let what the test changed by itself finish its transition.
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn run<T: 'static>(
    own: T,
    build: fn(&App<T>, &Kit) -> El,
    dark: bool,
    size: (u32, u32),
) -> Runtime<App<T>> {
    let app = App { dark, own, build };
    let points = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(app, view, points, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn click<T: 'static>(rt: &mut Runtime<App<T>>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press<T: 'static>(rt: &mut Runtime<App<T>>, key: Key) {
    press_with(rt, key, Mods::default());
}

fn press_with<T: 'static>(rt: &mut Runtime<App<T>>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn typed(text: &str) -> Key {
    Key::Text(text.into())
}

fn keys<T: 'static>(rt: &Runtime<App<T>>) -> Vec<String> {
    rt.elements().into_iter().filter_map(|e| e.key).collect()
}

fn shows<T: 'static>(rt: &Runtime<App<T>>, key: &str) -> bool {
    rt.elements().iter().any(|e| e.key.as_deref() == Some(key))
}

fn rect<T: 'static>(rt: &Runtime<App<T>>, key: &str) -> [f32; 4] {
    let elements = rt.elements();
    let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
    found
        .unwrap_or_else(|| panic!("no {key}: {:?}", keys(rt)))
        .rect
}

/// Presses and releases at a point, so many times in a row.
fn tap<T: 'static>(rt: &mut Runtime<App<T>>, [x, y]: [f32; 2], times: usize) {
    for _ in 0..times {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
    }
    settle(rt);
}

fn drag<T: 'static>(rt: &mut Runtime<App<T>>, from: [f32; 2], to: [f32; 2]) {
    rt.pointer_down(from[0], from[1]);
    for step in [0.3, 0.6, 1.0] {
        let at = [0, 1].map(|i| from[i] + (to[i] - from[i]) * step);
        rt.pointer_move(at[0], at[1]);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(to[0], to[1]);
    settle(rt);
}

/// Presses, moves and holds: what shows while something is dragged.
fn hold<T: 'static>(rt: &mut Runtime<App<T>>, from: [f32; 2], to: [f32; 2]) {
    rt.pointer_down(from[0], from[1]);
    for step in [0.3, 0.6, 1.0] {
        let at = [0, 1].map(|i| from[i] + (to[i] - from[i]) * step);
        rt.pointer_move(at[0], at[1]);
    }
    settle(rt);
}

/// The middle of an element.
fn middle<T: 'static>(rt: &Runtime<App<T>>, key: &str) -> [f32; 2] {
    let [x, y, w, h] = rect(rt, key);
    [x + w / 2.0, y + h / 2.0]
}

/// Types into the field that has the focus, letter by letter.
fn write<T: 'static>(rt: &mut Runtime<App<T>>, text: &str) {
    for letter in text.chars() {
        press(rt, typed(&letter.to_string()));
    }
}

/// Presses a letter with Command or Control, whichever the platform uses.
fn command<T: 'static>(rt: &mut Runtime<App<T>>, key: char, shift: bool) {
    let mods = Mods {
        cmd: cfg!(target_os = "macos"),
        ctrl: !cfg!(target_os = "macos"),
        shift,
        ..Mods::default()
    };
    press_with(rt, Key::Command(key), mods);
}

/// The accessibility tree as text.
fn spoken<T: 'static>(rt: &Runtime<App<T>>) -> String {
    rt.accessibility_json().to_string()
}

/// Everything that can be pressed is inside the window, wide enough for the text on it.
fn within<T: 'static>(rt: &Runtime<App<T>>, wide: f32, what: &str) {
    for e in rt.elements() {
        // What lies in a pane is clipped by it.
        let inside = ["/name/", "/node/", "/fold/", "/group/", "/port/", "/pane:"];
        let Some(key) = e
            .key
            .filter(|k| !inside.iter().any(|part| k.contains(part)))
        else {
            continue;
        };
        let [x, _, w, _] = e.rect;
        assert!(
            x >= -1.0 && x + w <= wide + 1.0,
            "{what}: {key} at {x} is {w} wide"
        );
    }
}

fn picture<T: 'static>(rt: &mut Runtime<App<T>>, size: (u32, u32)) -> Vec<u8> {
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
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save<T: 'static>(rt: &mut Runtime<App<T>>, name: &str, size: (u32, u32)) {
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/graph-components");
    std::fs::create_dir_all(&folder).unwrap();
    let png = image::encode_png_rgba8(size.0, size.1, &picture(rt, size)).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

/// Saves the pictures of a component in light, dark and on a phone.
fn pictures<T: 'static>(
    name: &str,
    make: impl Fn() -> T,
    build: fn(&App<T>, &Kit) -> El,
    act: impl Fn(&mut Runtime<App<T>>),
) {
    for (look, dark, size) in [
        ("light", false, WINDOW),
        ("dark", true, WINDOW),
        ("phone", false, PHONE),
    ] {
        let mut rt = run(make(), build, dark, size);
        act(&mut rt);
        within(&rt, size.0 as f32, &format!("{name}-{look}"));
        save(&mut rt, &format!("{name}-{look}"), size);
    }
}
