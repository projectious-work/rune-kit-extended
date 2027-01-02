//! What the modules share: a gallery in a window of a given size, and how a person and a screen reader
//! find things in it. Keys come from `test_entry.keys`, roles and names from `accessibility`.

use rune_kit_extended::rune::{Color, ElementInfo, Env, Key, KeyEvent, Mods, Runtime, WheelEvent};
use rune_kit_extended::rune_kit::Kit;

use crate::app::{self, Gallery, Page};
use crate::support::settle;

/// `example.window.size`.
pub const WINDOW: (f32, f32) = (1200.0, 800.0);
/// The size at which `MOG-010` is measured.
pub const PHONE: (f32, f32) = (360.0, 780.0);

pub type Window = Runtime<Gallery>;

/// A window with this gallery, its key handler and its poll, as the example connects them.
pub fn window(gallery: Gallery, size: (f32, f32)) -> Window {
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(false, 1.0));
    rt.on_key = Some(app::on_key);
    rt.poll = Some(app::poll);
    settle(&mut rt);
    rt
}

/// The gallery opened at an address such as `#forms/order` (`GAL-060`).
pub fn at(address: &str) -> Window {
    at_size(address, WINDOW)
}

pub fn at_size(address: &str, size: (f32, f32)) -> Window {
    let mut gallery = Gallery::new();
    gallery.open_address(address);
    let rt = window(gallery, size);
    let wanted = address.trim_start_matches('#');
    assert_eq!(
        rt.state.address().trim_start_matches('#'),
        wanted,
        "{address} did not open"
    );
    rt
}

/// The same pages on a phone that is used by touch.
pub fn on_phone(address: &str, size: (f32, f32)) -> Window {
    let mut gallery = Gallery::new();
    gallery.open_address(address);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(false, 1.0));
    rt.on_key = Some(app::on_key);
    rt.poll = Some(app::poll);
    rt.set_touch_controls(true);
    settle(&mut rt);
    rt
}

pub fn page(id: &str) -> Page {
    Page::from_id(id).unwrap_or_else(|| panic!("the gallery has no page {id}"))
}

/// Opens another page in the same window.
pub fn go(rt: &mut Window, address: &str) {
    rt.state.open_address(address);
    settle(rt);
}

/// The element with this key, or none.
pub fn element(rt: &Window, key: &str) -> Option<ElementInfo> {
    let tail = format!("/{key}");
    let all = rt.elements();
    let own = all
        .iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key));
    let found = own.or_else(|| all.iter().find(|e| !e.exiting && e.path.ends_with(&tail)));
    found.cloned()
}

pub fn get(rt: &Window, key: &str) -> ElementInfo {
    element(rt, key).unwrap_or_else(|| panic!("{key} is not there"))
}

pub fn is_there(rt: &Window, key: &str) -> bool {
    element(rt, key).is_some()
}

/// The element itself and everything inside of it.
pub fn inside(rt: &Window, key: &str) -> Vec<ElementInfo> {
    let all = rt.elements();
    let tail = format!("/{key}");
    let root = all
        .iter()
        .position(|e| !e.exiting && e.key.as_deref() == Some(key));
    let root = root.or_else(|| {
        all.iter()
            .position(|e| !e.exiting && e.path.ends_with(&tail))
    });
    let root = root.unwrap_or_else(|| panic!("{key} is not there"));
    let within = |mut at: usize| loop {
        if at == root {
            return true;
        }
        match all[at].parent {
            Some(parent) => at = parent,
            None => return false,
        }
    };
    let found = (0..all.len()).filter(|i| within(*i));
    found.map(|i| all[i].clone()).collect()
}

fn words(elements: &[ElementInfo]) -> String {
    let texts = elements.iter().filter(|e| !e.exiting);
    let texts = texts.filter_map(|e| e.text.as_deref().or(e.accessible_name.as_deref()));
    texts.collect::<Vec<_>>().join("\n")
}

/// All words that the element with this key shows, one text below the other.
pub fn words_in(rt: &Window, key: &str) -> String {
    words(&inside(rt, key))
}

/// All words of the window.
pub fn all_words(rt: &Window) -> String {
    words(&rt.elements())
}

/// The words of the open page.
pub fn page_words(rt: &Window) -> String {
    words_in(rt, &format!("page/{}", rt.state.page().id()))
}

/// Whether the element with this key has this role and name for a screen reader.
pub fn is_named(rt: &Window, key: &str, role: &str, name: &str) -> bool {
    let place = get(rt, key).rect;
    let found = rt.find_all_by_role(role, name);
    found.iter().any(|e| overlap(e.rect, place))
}

pub fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
    let across = a[0] < b[0] + b[2] && b[0] < a[0] + a[2];
    across && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

/// Whether any part of it can be seen.
pub fn is_seen(e: &ElementInfo) -> bool {
    !e.exiting && e.opacity > 0.0 && e.visible[2] > 0.5 && e.visible[3] > 0.5
}

/// Brings the element into view and presses it with the pointer.
pub fn push(rt: &mut Window, key: &str) {
    if rt.try_click(key).is_err() {
        assert!(is_there(rt, key), "{key} is not there");
        let wanted = key.to_owned();
        rt.update(move |_, tx| tx.scroll_into_view(wanted));
        settle(rt);
        rt.click(key);
    }
    settle(rt);
}

/// The roles of what a person can press.
const PRESSED: [&str; 11] = [
    "button",
    "radio",
    "tab",
    "switch",
    "checkbox",
    "link",
    "option",
    "menuitem",
    "togglebutton",
    "combobox",
    "treeitem",
];

/// What can be pressed and has this name, first in the open page, then anywhere.
pub fn named(rt: &Window, name: &str) -> Option<ElementInfo> {
    let fits = |e: &ElementInfo| {
        !e.exiting && e.accessible_name.as_deref().or(e.text.as_deref()) == Some(name)
    };
    let on_page = format!("page/{}", rt.state.page().id());
    let mut places = if is_there(rt, &on_page) {
        vec![inside(rt, &on_page)]
    } else {
        Vec::new()
    };
    places.push(rt.elements());
    let pressed = |e: &&ElementInfo| fits(e) && (e.focusable || PRESSED.contains(&e.role));
    places
        .iter()
        .find_map(|place| place.iter().find(pressed).cloned())
}

/// Presses what has this name: a button, a choice, a switch or a link.
pub fn push_named(rt: &mut Window, name: &str) {
    let found = named(rt, name).unwrap_or_else(|| panic!("nothing to press is named {name}"));
    push(rt, &found.path);
}

/// Opens the list with this name and takes the entry; where all choices are in view, presses the one.
pub fn choose(rt: &mut Window, list: &str, entry: &str) {
    if named(rt, entry).is_none() {
        push_named(rt, list);
    }
    push_named(rt, entry);
}

/// Everything that the page tells by words and to a screen reader, without what stands at or below `but`.
pub fn told(rt: &Window, but: &str) -> String {
    let all = inside(rt, &format!("page/{}", rt.state.page().id()));
    let kept = all
        .iter()
        .filter(|e| but.is_empty() || !e.path.contains(but));
    let words = kept.filter_map(|e| {
        let parts = [
            e.accessible_name.as_deref(),
            e.text.as_deref(),
            e.description.as_deref(),
        ];
        let parts: Vec<&str> = parts.into_iter().flatten().collect();
        (!parts.is_empty()).then(|| parts.join(" | "))
    });
    words.collect::<Vec<_>>().join("\n")
}

/// The days since 1970-01-01 of a date such as `2026-03-02`.
pub fn day(date: &str) -> i64 {
    let parts: Vec<i64> = date
        .split('-')
        .map(|p| p.parse().unwrap_or_else(|_| panic!("{date} is no date")))
        .collect();
    let (month, year) = (parts[1], parts[0] - i64::from(parts[1] <= 2));
    let era_day = year * 365 + year / 4 - year / 100 + year / 400;
    era_day + (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + parts[2] - 1 - 719_468
}

/// The value that a screen reader gets for the element with this key, or its text.
pub fn value_of(rt: &Window, key: &str) -> String {
    fn walk(at: &serde_json::Value, key: &str) -> Option<String> {
        let here = at["key"]
            .as_str()
            .is_some_and(|k| k == key || k.ends_with(&format!("/{key}")));
        if let (true, Some(value)) = (here, at["value"].as_str()) {
            return Some(value.to_owned());
        }
        at["children"].as_array()?.iter().find_map(|c| walk(c, key))
    }
    let tree: serde_json::Value =
        serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    walk(&tree, key).unwrap_or_else(|| words_in(rt, key))
}

/// Cmd on a Mac, Ctrl elsewhere.
pub fn command(rt: &mut Window, sign: char) {
    let mods = Mods {
        cmd: true,
        ctrl: !cfg!(target_os = "macos"),
        ..Mods::default()
    };
    rt.key(KeyEvent {
        key: Key::Command(sign),
        mods,
    });
    settle(rt);
}

pub fn alt(rt: &mut Window, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods {
            alt: true,
            ..Mods::default()
        },
    });
    settle(rt);
}

/// The place where text is written at or inside of the element with this key.
pub fn field(rt: &Window, key: &str) -> ElementInfo {
    let all = inside(rt, key);
    let found = all.iter().find(|e| e.focusable && is_text_field(e));
    found
        .unwrap_or_else(|| panic!("{key} holds no text field"))
        .clone()
}

fn is_text_field(e: &ElementInfo) -> bool {
    matches!(
        e.role,
        "text-input"
            | "textbox"
            | "textarea"
            | "text-area"
            | "multiline-text-input"
            | "search-input"
            | "searchbox"
            | "search"
            | "combobox"
            | "spinbutton"
            | "spin-button"
    ) || e.edit_range.is_some()
}

/// Puts `text` in place of everything that the field holds, as a person does: press the field, choose
/// all, paste.
pub fn write(rt: &mut Window, key: &str, text: &str) {
    let place = field(rt, key);
    push(rt, &place.path);
    command(rt, 'a');
    rt.paste(text.to_owned());
    settle(rt);
}

/// Drags with the pointer from one point to another in ten steps.
pub fn drag(rt: &mut Window, from: (f32, f32), to: (f32, f32)) {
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
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

pub fn middle(rect: [f32; 4]) -> (f32, f32) {
    (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0)
}

/// The contrast ratio of WCAG 2.2: (L1 + 0.05) / (L2 + 0.05), the lighter one above. A color that lets
/// light through is first laid on its ground.
pub fn contrast(front: Color, ground: Color) -> f32 {
    let over = |f: f32, b: f32| f * front.a + b * (1.0 - front.a);
    let light = |r: f32, g: f32, b: f32| 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let a = light(
        over(front.r, ground.r),
        over(front.g, ground.g),
        over(front.b, ground.b),
    );
    let b = light(ground.r, ground.g, ground.b);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

pub fn same_color(a: Color, b: Color) -> bool {
    let near = |x: f32, y: f32| (x - y).abs() < 0.002;
    near(a.r, b.r) && near(a.g, b.g) && near(a.b, b.b) && near(a.a, b.a)
}

/// Words of a `Kit` that show whether two of them draw in the same colors.
pub fn colors(kit: &Kit) -> String {
    format!("{:?}", kit.c)
}

/// Turns the wheel over a point; a negative `dy` scrolls down.
pub fn wheel(rt: &mut Window, at: (f32, f32), dx: f32, dy: f32) {
    rt.pointer_move(at.0, at.1);
    rt.frame(1.0 / 60.0);
    rt.wheel_event(WheelEvent::new(dx, dy).at(at.0, at.1));
    settle(rt);
}

/// The controls and texts at or inside of `key` that reach over one of the two sides, with their places.
/// What lies in an area that scrolls sideways, or in a drawing that the user moves, does not count.
pub fn beyond(rt: &Window, key: &str, left: f32, right: f32) -> Vec<(String, [f32; 4])> {
    let all = rt.elements();
    let within: Vec<String> = inside(rt, key).into_iter().map(|e| e.path).collect();
    let moves = |e: &ElementInfo| {
        e.scroll_axes[0] || e.path.ends_with("/pane") || e.path.ends_with("/drawing")
    };
    let is_held = |e: &ElementInfo| {
        let mut above = e.parent;
        while let Some(at) = above {
            if moves(&all[at]) {
                return true;
            }
            above = all[at].parent;
        }
        moves(e)
    };
    let counts = |e: &&ElementInfo| {
        (e.text.is_some() || e.focusable) && is_seen(e) && within.contains(&e.path)
    };
    let over = |e: &&ElementInfo| e.rect[0] < left || e.rect[0] + e.rect[2] > right;
    let found = all
        .iter()
        .filter(counts)
        .filter(over)
        .filter(|e| !is_held(e));
    found
        .map(|e| (e.text.clone().unwrap_or_else(|| e.path.clone()), e.rect))
        .collect()
}
