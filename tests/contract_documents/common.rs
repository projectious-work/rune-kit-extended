//! What the contract tests of this package share: a window around a view and words that are searched in it.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Color, Cx, El, Env, Key, Mods, Runtime, col, el};
use rune_kit_extended::rune_kit::Kit;

use crate::support;

pub const WIDE: (f32, f32) = (1000.0, 700.0);

/// A window of the usual size that shows `view`.
pub fn window<S: 'static>(state: S, view: fn(&S, &mut Cx<S>) -> El) -> Runtime<S> {
    window_of(state, view, WIDE)
}

pub fn window_of<S: 'static>(
    state: S,
    view: fn(&S, &mut Cx<S>) -> El,
    size: (f32, f32),
) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, size, Env::new(false, 2.0));
    support::settle(&mut rt);
    rt
}

/// The content over the whole window, and above it what a component puts into the layer.
pub fn root(content: El, layer: Vec<El>) -> El {
    rune_kit_extended::rune_kit::root(content, layer)
}

/// A column over the whole window.
pub fn page(parts: Vec<El>) -> El {
    parts
        .into_iter()
        .fold(col().w_full().h_full(), |page, part| page.child(part))
}

/// What takes the room that the other parts leave.
pub fn rest(part: El) -> El {
    col().w_full().grow(1.0).min_h(0.0).child(part)
}

/// A part with a fixed height over the whole width.
pub fn high(part: El, height: f32) -> El {
    el().w_full().h(height).child(part)
}

pub fn light() -> Kit {
    Kit::neutral(false)
}

/// The name of the limit in an error `limit_exceeded`.
pub fn limit<T>(result: Result<T, ModelError>) -> &'static str {
    match result {
        Err(error @ ModelError::LimitExceeded { limit }) => {
            assert_eq!(error.code(), "limit_exceeded");
            limit
        }
        Err(other) => panic!("another error: {}", other.code()),
        Ok(_) => panic!("nothing was refused"),
    }
}

/// Every text that is drawn, in the order of the tree.
pub fn drawn<S: 'static>(rt: &Runtime<S>) -> Vec<String> {
    let all = rt.elements().into_iter().filter(|e| !e.exiting);
    all.filter_map(|e| e.text).collect()
}

/// Whether one drawn text holds these words.
pub fn shows<S: 'static>(rt: &Runtime<S>, words: &str) -> bool {
    drawn(rt).iter().any(|text| text.contains(words))
}

/// Whether the words of a message, without what stands in braces, are in `said` in their order.
pub fn fits(message: &str, said: &str) -> bool {
    let mut left = said;
    let mut rest = message;
    loop {
        let (words, next) = match rest.split_once('{') {
            Some((words, more)) => (words, more.split_once('}').map_or("", |(_, next)| next)),
            None => (rest, ""),
        };
        let Some(at) = left.find(words) else {
            return false;
        };
        left = left.get(at + words.len()..).unwrap_or("");
        if next.is_empty() {
            return true;
        }
        rest = next;
    }
}

/// Whether the message stands somewhere in the window or is said there.
pub fn says<S: 'static>(rt: &mut Runtime<S>, message: &str) -> bool {
    assert!(!message.is_empty(), "the message has no words");
    drawn(rt).iter().any(|text| fits(message, text))
        || support::nodes(rt).iter().any(|node| {
            node["name"]
                .as_str()
                .is_some_and(|name| fits(message, name))
        })
}

/// Whether a voice says these words: in the name, the description or the value of some element.
pub fn said<S: 'static>(rt: &mut Runtime<S>, words: &str) -> bool {
    support::nodes(rt).iter().any(|node| {
        ["name", "description", "value"]
            .iter()
            .any(|part| node[part].as_str().is_some_and(|said| said.contains(words)))
    })
}

/// Whether an element with this key is there, also outside the view.
pub fn built<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    let all = rt.elements();
    all.iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

/// Whether the element with this key is there and can be used.
pub fn enabled<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    let all = rt.elements();
    all.iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key) && !e.disabled && !e.inert)
}

/// Whether the element with this key lies in the window, as far as its parents let it show.
pub fn in_view<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    let all = rt.elements();
    all.iter()
        .filter(|e| !e.exiting && e.key.as_deref() == Some(key))
        .any(|e| e.visible[2] > 0.5 && e.visible[3] > 0.5)
}

/// The accessible name of the element with this key.
pub fn name_of<S: 'static>(rt: &Runtime<S>, key: &str) -> String {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key));
    let found = found.unwrap_or_else(|| panic!("{key} is not there"));
    found.accessible_name.clone().unwrap_or_default()
}

/// Copies what is selected with the key for it and gives what then is on the clipboard.
pub fn copied<S: 'static>(rt: &mut Runtime<S>) -> String {
    let clipboard = rune_kit_extended::rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    support::press_with(rt, Key::Command('c'), Mods::CMD);
    clipboard
        .text()
        .map_or_else(String::new, |text| text.to_string())
}

/// The same for a button that copies.
pub fn copied_by<S: 'static>(rt: &mut Runtime<S>, press: impl FnOnce(&mut Runtime<S>)) -> String {
    let clipboard = rune_kit_extended::rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    press(rt);
    support::settle(rt);
    clipboard
        .text()
        .map_or_else(String::new, |text| text.to_string())
}

/// The primary modifier with a letter.
pub fn command<S: 'static>(rt: &mut Runtime<S>, letter: char) {
    support::press_with(rt, Key::Command(letter), Mods::CMD);
}

/// Drags the pointer from one place to another with the button held.
pub fn drag<S: 'static>(rt: &mut Runtime<S>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    rt.frame(1.0 / 60.0);
    for step in 1..=10_u8 {
        let part = f32::from(step) / 10.0;
        rt.pointer_move(
            from.0 + (to.0 - from.0) * part,
            from.1 + (to.1 - from.1) * part,
        );
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(to.0, to.1);
    support::settle(rt);
}

/// Selects the whole text of the first text element that holds `words`, by three clicks on it.
pub fn select_text<S: 'static>(rt: &mut Runtime<S>, words: &str) {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| !e.exiting && e.text.as_deref().is_some_and(|t| t.contains(words)));
    let [left, top, width, height] = found
        .unwrap_or_else(|| panic!("{words} is not drawn"))
        .visible;
    let at = (left + width.min(24.0) / 2.0, top + height.min(16.0) / 2.0);
    triple_click(rt, at);
}

pub fn triple_click<S: 'static>(rt: &mut Runtime<S>, (x, y): (f32, f32)) {
    for _ in 0..3 {
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    support::settle(rt);
}

/// The contrast of two opaque colors after WCAG 2.2.
pub fn contrast(a: Color, b: Color) -> f32 {
    let (a, b) = (a.luminance(), b.luminance());
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The picture of the window, two pixels for a point, four bytes for a pixel.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn picture<S: 'static>(rt: &mut Runtime<S>, size: (f32, f32)) -> Vec<u8> {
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
    pixels
}

/// How many pixels have a strong magenta, which no usual color of a view comes near.
pub fn magenta(picture: &[u8]) -> usize {
    let pixels = picture.as_chunks::<4>().0;
    pixels
        .iter()
        .filter(|[first, green, third, _]| *first > 200 && *third > 200 && *green < 60)
        .count()
}

/// Presses the pointer on the middle of what is visible of a place.
pub fn press_at<S: 'static>(rt: &mut Runtime<S>, [left, top, width, height]: [f32; 4]) {
    let (x, y) = (left + width / 2.0, top + height / 2.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    support::settle(rt);
}

/// Presses the control with this name that lies in the element with the key `within`.
pub fn press_named<S: 'static>(rt: &mut Runtime<S>, within: &str, name: &str) {
    let [left, top, width, height] = support::rect(rt, within);
    let inside = |r: [f32; 4]| {
        let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
        x >= left && x <= left + width && y >= top && y <= top + height
    };
    let found = rt.elements().into_iter().rfind(|e| {
        !e.exiting
            && e.accessible_name.as_deref() == Some(name)
            && e.visible[2] > 0.5
            && e.visible[3] > 0.5
            && inside(e.visible)
    });
    let found = found.unwrap_or_else(|| panic!("no {name} in {within}"));
    press_at(rt, found.visible);
}

/// Everything that is drawn within the element with this key.
pub fn drawn_in<S: 'static>(rt: &Runtime<S>, within: &str) -> Vec<String> {
    let all = rt.elements();
    let host = all
        .iter()
        .position(|e| !e.exiting && e.key.as_deref() == Some(within));
    let host = host.unwrap_or_else(|| panic!("{within} is not there"));
    let inside = |mut at: usize| loop {
        if at == host {
            return true;
        }
        match all[at].parent {
            Some(parent) => at = parent,
            None => return false,
        }
    };
    (0..all.len())
        .filter(|at| inside(*at))
        .filter_map(|at| all[at].text.clone())
        .collect()
}

pub fn shows_in<S: 'static>(rt: &Runtime<S>, within: &str, words: &str) -> bool {
    drawn_in(rt, within).iter().any(|text| text.contains(words))
}

/// What a voice says about the state of the element with this key, without the focus.
pub fn states<S: 'static>(rt: &mut Runtime<S>, key: &str) -> Vec<String> {
    let found = support::nodes(rt).into_iter().find(|n| n["key"] == key);
    let found = found.unwrap_or_else(|| panic!("{key} is not said"));
    let all = found["states"].as_array().cloned().unwrap_or_default();
    all.iter()
        .filter_map(|state| state.as_str())
        .filter(|state| !state.starts_with("focus"))
        .map(str::to_owned)
        .collect()
}

/// Whether the focus is in the element with this key or in a part of it.
pub fn focus_in<S: 'static>(rt: &Runtime<S>, within: &str) -> bool {
    let all = rt.elements();
    let mut at = all.iter().position(|e| e.focused);
    while let Some(index) = at {
        if all[index].key.as_deref() == Some(within) {
            return true;
        }
        at = all[index].parent;
    }
    false
}

/// Every control that can be pressed has a name.
pub fn controls_have_names<S: 'static>(rt: &Runtime<S>) {
    let controls = [
        "button",
        "link",
        "checkbox",
        "switch",
        "radio",
        "tab",
        "textbox",
        "searchbox",
        "combobox",
        "menuitem",
        "option",
    ];
    for e in rt.elements() {
        if controls.contains(&e.role) && !e.inert && !e.exiting {
            let name = e.accessible_name.unwrap_or_default();
            assert!(
                !name.trim().is_empty(),
                "{} {:?} has no name",
                e.role,
                e.key
            );
        }
    }
}

/// The elements that draw these words and can be seen, the smallest ones first.
pub fn drawing<S: 'static>(rt: &Runtime<S>, words: &str) -> Vec<[f32; 4]> {
    let mut found: Vec<[f32; 4]> = rt
        .elements()
        .iter()
        .filter(|e| !e.exiting && e.text.as_deref().is_some_and(|t| t.contains(words)))
        .map(|e| e.visible)
        .filter(|[_, _, width, height]| *width > 0.5 && *height > 0.5)
        .collect();
    found.sort_by(|a, b| (a[2] * a[3]).total_cmp(&(b[2] * b[3])));
    found
}

/// Drags over everything from the start of the first words to the end of the other ones, and gives the copy.
pub fn copy_across<S: 'static>(rt: &mut Runtime<S>, from: &str, to: &str) -> String {
    let place = |words: &str| {
        let found = drawing(rt, words);
        *found
            .first()
            .unwrap_or_else(|| panic!("{words} is not drawn"))
    };
    let [left, top, _, height] = place(from);
    let [end_left, end_top, end_width, end_height] = place(to);
    let start = (left + 1.0, top + height.min(16.0) / 2.0);
    let end = (
        end_left + end_width - 0.5,
        end_top + end_height - end_height.min(16.0) / 2.0,
    );
    drag(rt, start, end);
    copied(rt)
}

/// Puts the pointer into the text with these words, selects everything that goes with it, and gives the copy.
pub fn copy_all<S: 'static>(rt: &mut Runtime<S>, words: &str) -> String {
    let found = drawing(rt, words);
    let [left, top, width, height] = *found
        .first()
        .unwrap_or_else(|| panic!("{words} is not drawn"));
    let at = (left + width.min(24.0) / 2.0, top + height.min(16.0) / 2.0);
    triple_click(rt, at);
    command(rt, 'a');
    copied(rt)
}

/// Three clicks on the text with these words, and the copy.
pub fn copy_text<S: 'static>(rt: &mut Runtime<S>, words: &str) -> String {
    select_text(rt, words);
    copied(rt)
}
