//! What the tests of this package share beside the harness: finding things by role and name, and
//! comparing shown words with the texts of the library.

// Each module uses what it needs.
#![allow(dead_code)]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::{self, Kit};
use serde_json::Value;

use crate::support::{nodes, press, settle};

pub fn id(name: &str) -> Id {
    Id::new(name)
}

/// A window of the size `size` that has come to rest.
pub fn window<A: 'static>(
    state: A,
    view: fn(&A, &mut Cx<A>) -> El,
    size: (f32, f32),
) -> Runtime<A> {
    let mut rt = Runtime::new(state, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

/// The content with the layers that lie over it, as a host puts them together.
pub fn page(body: El, layer: Vec<El>) -> El {
    rune_kit::root(col().w_full().child(body), layer)
}

pub fn light() -> Kit {
    Kit::neutral(false)
}

pub fn has_state(node: &Value, state: &str) -> bool {
    node["states"]
        .as_array()
        .is_some_and(|all| all.iter().any(|s| s == state))
}

pub fn words(value: &Value) -> String {
    value.as_str().unwrap_or("").to_owned()
}

/// The node with this key.
pub fn keyed<A: 'static>(rt: &mut Runtime<A>, key: &str) -> Value {
    let all = nodes(rt);
    let found = all.iter().find(|n| n["key"] == key);
    found
        .unwrap_or_else(|| panic!("no node with the key {key} in {all:#?}"))
        .clone()
}

pub fn is_there<A: 'static>(rt: &Runtime<A>, key: &str) -> bool {
    rt.find(key).is_some()
}

/// The first node that is not a mere text and has this name.
pub fn control<A: 'static>(rt: &mut Runtime<A>, name: &str) -> Value {
    let all = nodes(rt);
    let found = all
        .iter()
        .find(|n| n["name"] == name && n["role"] != "label");
    found
        .unwrap_or_else(|| panic!("no control {name} in {all:#?}"))
        .clone()
}

/// The first node with this role.
pub fn of_role<A: 'static>(rt: &mut Runtime<A>, role: &str) -> Value {
    let all = nodes(rt);
    let found = all.iter().find(|n| n["role"] == role);
    found
        .unwrap_or_else(|| panic!("no {role} in {all:#?}"))
        .clone()
}

pub fn count_of<A: 'static>(rt: &mut Runtime<A>, role: &str) -> usize {
    nodes(rt).iter().filter(|n| n["role"] == role).count()
}

/// The rectangle of a node: left, top, width, height.
#[allow(clippy::cast_possible_truncation)]
pub fn bounds(node: &Value) -> [f32; 4] {
    std::array::from_fn(|at| node["bounds"][at].as_f64().unwrap_or(0.0) as f32)
}

pub fn middle([left, top, width, height]: [f32; 4]) -> (f32, f32) {
    (left + width / 2.0, top + height / 2.0)
}

/// Presses the pointer at this place and lets go.
pub fn click_at<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    settle(rt);
}

pub fn click_node<A: 'static>(rt: &mut Runtime<A>, node: &Value) {
    click_at(rt, middle(bounds(node)));
}

pub fn click_name<A: 'static>(rt: &mut Runtime<A>, name: &str) {
    let node = control(rt, name);
    click_node(rt, &node);
}

/// Presses, moves in steps and lets go.
pub fn drag<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
    hold(rt, from, to);
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

/// As [`drag`], but without letting go.
pub fn hold<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.frame(1.0 / 60.0);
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
}

pub fn space<A: 'static>(rt: &mut Runtime<A>) {
    press(rt, Key::Text(" ".to_owned()));
}

pub fn presses<A: 'static>(rt: &mut Runtime<A>, key: &Key, times: usize) {
    for _ in 0..times {
        press(rt, key.clone());
    }
}

pub fn mods(change: impl FnOnce(&mut Mods)) -> Mods {
    let mut mods = Mods::default();
    change(&mut mods);
    mods
}

/// Ctrl with a letter, as the platforms other than macOS send it.
pub fn command<A: 'static>(rt: &mut Runtime<A>, letter: char) {
    rt.key(KeyEvent {
        key: Key::Command(letter),
        mods: mods(|m| (m.cmd, m.ctrl) = (true, true)),
    });
    settle(rt);
}

pub fn paste<A: 'static>(rt: &mut Runtime<A>, text: &str) {
    rt.paste(text);
    settle(rt);
}

/// Everything that stands in the window or is told to a screen reader, one piece for each text.
pub fn said<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    let mut all = Vec::new();
    for node in nodes(rt) {
        for field in ["name", "description", "value"] {
            all.push(words(&node[field]));
        }
    }
    all.extend(rt.elements().into_iter().filter_map(|e| e.text));
    all.retain(|text| !text.is_empty());
    all
}

pub fn says<A: 'static>(rt: &mut Runtime<A>, text: &str) -> bool {
    said(rt).iter().any(|all| all.contains(text))
}

/// Whether one piece has the words of `text` in their order, whatever stands in its places.
pub fn says_like<A: 'static>(rt: &mut Runtime<A>, text: &str) -> bool {
    said(rt).iter().any(|all| like(text, all))
}

/// The texts that are drawn, without what only a screen reader gets.
pub fn drawn<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    let all = rt.elements().into_iter().filter(|e| !e.exiting);
    all.filter_map(|e| e.text)
        .filter(|t| !t.is_empty())
        .collect()
}

/// The rectangle of the first drawn text that is exactly this one.
pub fn text_rect<A: 'static>(rt: &mut Runtime<A>, text: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| !e.exiting && e.text.as_deref() == Some(text));
    found.unwrap_or_else(|| panic!("{text} is not drawn")).rect
}

/// The parts of a text of the library between its places such as `{count}`.
fn pieces(text: &str) -> Vec<String> {
    let mut all = Vec::new();
    for part in text.split('{') {
        let rest = part.split_once('}').map_or(part, |(_, rest)| rest);
        all.push(rest.to_owned());
    }
    all.retain(|piece| !piece.trim().is_empty());
    all
}

/// Whether `shown` has the words of `text` in their order.
pub fn like(text: &str, shown: &str) -> bool {
    let mut rest = shown;
    let pieces = pieces(text);
    !pieces.is_empty()
        && pieces.iter().all(|piece| {
            let found = rest.find(piece.as_str());
            if let Some(at) = found {
                rest = &rest[at + piece.len()..];
            }
            found.is_some()
        })
}

/// The text with each letter outside its places replaced, so that no word of it is left.
pub fn masked(text: &str) -> String {
    let mut inside = false;
    text.chars()
        .map(|sign| {
            inside = (inside || sign == '{') && sign != '}';
            if !inside && sign.is_alphabetic() {
                'ж'
            } else {
                sign
            }
        })
        .collect()
}

/// Sets these texts to [`masked`] ones and gives what they were.
macro_rules! replaced {
    ($texts:expr, $($field:ident),+ $(,)?) => {{
        let mut before = Vec::<String>::new();
        $(
            before.push($texts.$field.clone());
            $texts.$field = $crate::common::masked(&$texts.$field);
        )+
        before
    }};
}
pub(crate) use replaced;

/// No piece that is said has the words of one of `texts`, and at least one replaced text is said.
pub fn only_replaced<A: 'static>(rt: &mut Runtime<A>, texts: &[String]) {
    let all = said(rt);
    for text in texts {
        // A text of one or two signs is no word.
        if pieces(text).iter().all(|piece| piece.trim().len() < 3) {
            continue;
        }
        let left: Vec<_> = all.iter().filter(|shown| like(text, shown)).collect();
        assert!(left.is_empty(), "{text:?} is still said: {left:?}");
    }
    assert!(all.iter().any(|t| t.contains('ж')), "{all:?}");
}

/// The announcements since the last call.
pub fn announced<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    let all = rt.take_announcements();
    all.into_iter().map(|(words, _)| words).collect()
}

/// Whether the focus is on the element with this key or inside it.
pub fn focus_in<A: 'static>(rt: &Runtime<A>, key: &str) -> bool {
    let focus = rt.elements().into_iter().find(|e| e.focused);
    focus.is_some_and(|e| {
        let path = format!("/{}/", e.path);
        path.contains(&format!("/{key}/")) || e.key.as_deref() == Some(key)
    })
}

/// Presses Tab until the focus is on the element with this key or inside it.
pub fn tab_into<A: 'static>(rt: &mut Runtime<A>, key: &str) {
    for _ in 0..60 {
        press(rt, Key::Tab);
        if focus_in(rt, key) {
            return;
        }
    }
    panic!("Tab does not reach {key}");
}

/// The nodes that take a number by typing and whose name holds `name`, such as the day of a date.
pub fn part_of<A: 'static>(rt: &mut Runtime<A>, name: &str) -> Value {
    let all = nodes(rt);
    let name = name.to_lowercase();
    let found = all
        .iter()
        .find(|n| n["role"] == "spin-button" && words(&n["name"]).to_lowercase().contains(&name));
    found
        .unwrap_or_else(|| panic!("no part {name} in {all:#?}"))
        .clone()
}

/// What a screen reader was told since the last call, or reads in the parts that report changes.
pub fn told<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    fn texts(node: &Value, out: &mut Vec<String>) {
        for field in ["name", "value"] {
            out.push(words(&node[field]));
        }
        for child in node["children"].as_array().into_iter().flatten() {
            texts(child, out);
        }
    }
    fn walk(node: &Value, out: &mut Vec<String>) {
        let role = node["role"].as_str().unwrap_or("");
        let reports = ["status", "alert", "log"].contains(&role);
        let live = has_state(node, "live-polite") || has_state(node, "live-assertive");
        if reports || live {
            texts(node, out);
        }
        for child in node["children"].as_array().into_iter().flatten() {
            walk(child, out);
        }
    }
    let mut all = announced(rt);
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    walk(&tree, &mut all);
    all.retain(|text| !text.is_empty());
    all
}

/// The controls of this window that lie beside it to the left or the right.
pub fn outside<A: 'static>(rt: &Runtime<A>, width: f32) -> Vec<String> {
    let all = rt.elements().into_iter().filter(|e| !e.exiting);
    all.filter(|e| e.visible[2] > 0.0 && e.visible[3] > 0.0)
        .filter(|e| e.rect[0] < -1.0 || e.rect[0] + e.rect[2] > width + 1.0)
        .filter(|e| e.focusable || e.text.is_some())
        .map(|e| format!("{} {:?}", e.path, e.rect))
        .collect()
}

/// The node that has the focus.
pub fn focus_node<A: 'static>(rt: &mut Runtime<A>) -> Value {
    let all = nodes(rt);
    let found = all.iter().find(|n| has_state(n, "focused"));
    found
        .unwrap_or_else(|| panic!("nothing has the focus in {all:#?}"))
        .clone()
}

/// The first button whose name has the words of the text `template` and, in its place, `of`.
pub fn button_like<A: 'static>(rt: &mut Runtime<A>, template: &str, of: &str) -> Value {
    let all = nodes(rt);
    let found = all.iter().find(|n| {
        let name = words(&n["name"]);
        n["role"] == "button" && like(template, &name) && name.contains(of)
    });
    found
        .unwrap_or_else(|| panic!("no button {template} of {of} in {all:#?}"))
        .clone()
}

/// The roles of a list and of its rows.
const LISTS: [&str; 8] = [
    "list-box",
    "list-box-option",
    "list",
    "list-item",
    "tree",
    "tree-item",
    "grid",
    "row",
];

/// Presses Tab until the focus is in a list, and until it is in the next one for each of `more`.
pub fn tab_to_list<A: 'static>(rt: &mut Runtime<A>, more: usize) {
    let mut left = more;
    for _ in 0..60 {
        press(rt, Key::Tab);
        let all = nodes(rt);
        let listed = all
            .iter()
            .any(|n| has_state(n, "focused") && LISTS.contains(&n["role"].as_str().unwrap_or("")));
        if listed && left == 0 {
            return;
        }
        left -= usize::from(listed);
    }
    panic!("Tab does not reach the list {more}");
}

/// A picture of the window with two pixels for each point, as red, green and blue.
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pixels: Vec<u8>,
}

impl Picture {
    #[allow(
        clippy::disallowed_methods,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    pub fn of<A: 'static>(rt: &mut Runtime<A>, size: (f32, f32)) -> Self {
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
        Self {
            width: width as usize,
            height: height as usize,
            pixels,
        }
    }

    pub fn at(&self, x: usize, y: usize) -> [u8; 3] {
        let at = (y * self.width + x) * 4;
        [self.pixels[at + 2], self.pixels[at + 1], self.pixels[at]]
    }

    /// The number of pixels that differ within this rectangle of points.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn differs(&self, other: &Self, [left, top, width, height]: [f32; 4]) -> usize {
        let place = |points: f32| (points * 2.0).max(0.0) as usize;
        let (right, end) = (place(left + width), place(top + height));
        (place(top)..end.min(self.height))
            .flat_map(|y| (place(left)..right.min(self.width)).map(move |x| (x, y)))
            .filter(|&(x, y)| self.at(x, y) != other.at(x, y))
            .count()
    }
}
