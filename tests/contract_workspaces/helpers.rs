//! What the contracts of this package need beside the shared harness: a neutral kit, texts and
//! states as a user meets them, and gestures of the pointer.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, Env, LiveRegion, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use serde_json::Value;

use crate::support;

pub const ALT: Mods = Mods {
    shift: false,
    cmd: false,
    alt: true,
    ctrl: false,
    logo: false,
};
pub const SHIFT: Mods = Mods {
    shift: true,
    cmd: false,
    alt: false,
    ctrl: false,
    logo: false,
};
/// The primary shortcut modifier, as Rune reports it off macOS: *Ctrl*.
pub const CMD: Mods = Mods {
    shift: false,
    cmd: true,
    alt: false,
    ctrl: true,
    logo: false,
};

/// The primary shortcut modifier on macOS: *Cmd* alone.
pub const CMD_ALONE: Mods = Mods {
    shift: false,
    cmd: true,
    alt: false,
    ctrl: false,
    logo: false,
};

/// The mark that the tests put before every text of a message set.
pub const MARK: &str = "¤";

pub fn id(name: &str) -> Id {
    Id::new(name)
}

pub fn ids(names: &[&str]) -> Vec<Id> {
    names.iter().copied().map(Id::new).collect()
}

pub fn kit() -> Kit {
    Kit::neutral(false)
}

/// A headless window that has come to rest.
pub fn window<S: 'static>(
    state: S,
    view: fn(&S, &mut Cx<S>) -> El,
    size: (f32, f32),
) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, size, Env::new(false, 1.0));
    support::settle(&mut rt);
    rt
}

/// Gives the window another size.
pub fn resize<S: 'static>(rt: &mut Runtime<S>, size: (f32, f32)) {
    rt.set_viewport(size, 1.0);
    support::settle(rt);
}

/// Whether an element with this key is there and takes room.
pub fn there<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting && e.rect[2] > 0.0 && e.rect[3] > 0.0)
}

/// Every text that is drawn, in the order of the tree. Hidden elements take no room.
pub fn texts<S: 'static>(rt: &Runtime<S>) -> Vec<String> {
    let all = rt.elements().into_iter();
    all.filter(|e| !e.exiting && e.opacity > 0.01 && e.rect[2] > 0.0 && e.rect[3] > 0.0)
        .filter_map(|e| e.text)
        .collect()
}

/// Whether some drawn text holds these words.
pub fn says<S: 'static>(rt: &Runtime<S>, words: &str) -> bool {
    texts(rt).iter().any(|text| text.contains(words))
}

/// The rectangle of the first drawn text that is exactly this.
pub fn text_rect<S: 'static>(rt: &Runtime<S>, words: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| e.text.as_deref() == Some(words) && !e.exiting && e.rect[2] > 0.0);
    found.unwrap_or_else(|| panic!("no text {words:?}")).rect
}

/// Names, values and drawn texts together: everything that the user can learn.
pub fn everything<S: 'static>(rt: &mut Runtime<S>) -> String {
    let mut all = texts(rt);
    for node in support::nodes(rt) {
        for field in ["name", "value", "description"] {
            all.extend(node[field].as_str().map(str::to_owned));
        }
    }
    all.join("\n")
}

/// The accessibility node of the element with this key.
pub fn by_key<S: 'static>(rt: &mut Runtime<S>, key: &str) -> Value {
    let all = support::nodes(rt);
    let found = all.iter().find(|n| n["key"] == key);
    found
        .unwrap_or_else(|| panic!("no node with the key {key}"))
        .clone()
}

pub fn has_node<S: 'static>(rt: &mut Runtime<S>, key: &str) -> bool {
    support::nodes(rt).iter().any(|n| n["key"] == key)
}

pub fn name_of<S: 'static>(rt: &mut Runtime<S>, key: &str) -> String {
    let node = by_key(rt, key);
    node["name"].as_str().unwrap_or_default().to_owned()
}

pub fn is(node: &Value, state: &str) -> bool {
    node["states"]
        .as_array()
        .is_some_and(|all| all.iter().any(|s| s == state))
}

/// Whether a control with this key cannot be used.
pub fn disabled<S: 'static>(rt: &mut Runtime<S>, key: &str) -> bool {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found
        .unwrap_or_else(|| panic!("{key} is not there"))
        .disabled
}

pub fn has_role<S: 'static>(rt: &Runtime<S>, role: &str, name: &str) -> bool {
    !rt.find_all_by_role(role, name).is_empty()
}

/// Whether `text` comes from `template`, whose parts in braces stand for other words.
pub fn fits(template: &str, text: &str) -> bool {
    let mut rest = text;
    let mut first = true;
    let mut pieces = template.split('{').peekable();
    while let Some(piece) = pieces.next() {
        let literal = if first {
            piece
        } else {
            piece.split_once('}').map_or(piece, |(_, after)| after)
        };
        let last = pieces.peek().is_none();
        let place = match (first, last) {
            (true, true) => return rest == literal,
            (true, false) => rest.starts_with(literal).then_some(0),
            (false, true) => {
                return literal.is_empty() || rest.ends_with(literal);
            }
            (false, false) => rest.find(literal),
        };
        let Some(place) = place else { return false };
        rest = &rest[place + literal.len()..];
        first = false;
    }
    true
}

/// The names with this role that come from the template and hold each of the words.
pub fn named_like<S: 'static>(
    rt: &mut Runtime<S>,
    role: &str,
    template: &str,
    words: &[&str],
) -> Vec<String> {
    let all = support::names(rt, role).into_iter();
    all.filter(|name| fits(template, name) && words.iter().all(|w| name.contains(w)))
        .collect()
}

/// The one button whose name comes from the template and holds the words.
pub fn button<S: 'static>(rt: &mut Runtime<S>, template: &str, words: &[&str]) -> String {
    let found = named_like(rt, "button", template, words);
    let all = support::names(rt, "button");
    assert_eq!(
        found.len(),
        1,
        "one button like {template:?} with {words:?} in {all:?}"
    );
    found[0].clone()
}

/// Whether the contract-known places of a template give this text.
pub fn filled(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = template.to_owned();
    for (name, value) in values {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// Names and drawn texts with letters that neither carry the mark nor come from the host.
pub fn foreign<S: 'static>(rt: &mut Runtime<S>, host: &[&str]) -> Vec<String> {
    let mut all = texts(rt);
    for node in support::nodes(rt) {
        all.extend(node["name"].as_str().map(str::to_owned));
    }
    all.retain(|text| {
        text.chars().any(char::is_alphabetic)
            && !text.contains(MARK)
            && !host.iter().any(|own| own.contains(text.as_str()))
    });
    all
}

/// Puts the mark before each of the named texts.
macro_rules! marked {
    ($messages:expr, $($field:ident),+ $(,)?) => {{
        let mut messages = $messages;
        $(messages.$field = format!("{}{}", $crate::helpers::MARK, messages.$field);)+
        messages
    }};
}
pub(crate) use marked;

pub fn middle([left, top, width, height]: [f32; 4]) -> (f32, f32) {
    (left + width / 2.0, top + height / 2.0)
}

pub fn double_click<S: 'static>(rt: &mut Runtime<S>, (x, y): (f32, f32)) {
    // A pause before it, so that an earlier press does not count as the first of the two.
    rt.frame(1.0);
    rt.pointer_move(x, y);
    for _ in 0..2 {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    support::settle(rt);
}

/// Takes what is at the first place and holds it over the second one.
pub fn hold<S: 'static>(rt: &mut Runtime<S>, from: (f32, f32), to: (f32, f32)) {
    rt.frame(1.0);
    rt.pointer_move(from.0, from.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(from.0, from.1);
    rt.frame(1.0 / 60.0);
    for step in 1..=12_u8 {
        let part = f32::from(step) / 12.0;
        rt.pointer_move(
            from.0 + (to.0 - from.0) * part,
            from.1 + (to.1 - from.1) * part,
        );
        rt.frame(1.0 / 60.0);
    }
    support::settle(rt);
}

pub fn let_go<S: 'static>(rt: &mut Runtime<S>, at: (f32, f32)) {
    rt.pointer_up(at.0, at.1);
    support::settle(rt);
    // Some changes are reported with the next movement of the pointer.
    rt.pointer_move(at.0 + 1.0, at.1 + 1.0);
    support::settle(rt);
}

pub fn drag<S: 'static>(rt: &mut Runtime<S>, from: (f32, f32), to: (f32, f32)) {
    hold(rt, from, to);
    let_go(rt, to);
}

pub fn said<S: 'static>(rt: &mut Runtime<S>) -> Vec<(String, LiveRegion)> {
    rt.take_announcements()
}

/// The rectangles in which a press reaches a control, for the controls that can be used.
pub fn targets<S: 'static>(rt: &Runtime<S>) -> Vec<(String, [f32; 4])> {
    const ROLES: [&str; 12] = [
        "button", "tab", "checkbox", "switch", "radio", "segment", "menuitem", "option",
        "combobox", "textbox", "link", "slider",
    ];
    let all = rt.elements().into_iter();
    all.filter(|e| ROLES.contains(&e.role) && !e.exiting && !e.disabled && e.visible[2] > 0.0)
        .map(|e| {
            let name = e.key.clone().or(e.accessible_name.clone());
            (name.unwrap_or_default(), e.target)
        })
        .collect()
}

/// `RKE-092`: each control is at least 44 points high and wide.
#[track_caller]
pub fn all_large_enough<S: 'static>(rt: &Runtime<S>) {
    let all = targets(rt);
    assert!(!all.is_empty(), "there is no control");
    for (name, [_, _, width, height]) in all {
        assert!(
            width >= 43.99 && height >= 43.99,
            "{name} is {width} by {height}"
        );
    }
}

/// No drawn element with a key, a text or a control reaches over the sides of the window.
#[track_caller]
pub fn all_within<S: 'static>(rt: &Runtime<S>, width: f32) {
    for (name, [left, _, wide, _]) in targets(rt) {
        assert!(
            left >= -0.5 && left + wide <= width + 0.5,
            "{name} goes from {left} to {}",
            left + wide
        );
    }
    for element in rt.elements() {
        let [left, _, wide, high] = element.visible;
        if element.text.is_some() && wide > 0.0 && high > 0.0 {
            let drawn = element.rect;
            assert!(
                drawn[0] >= -0.5 && left + wide <= width + 0.5,
                "the text {:?} reaches over the side",
                element.text
            );
            if !element.truncate {
                assert!(
                    drawn[0] + drawn[2] <= width + 0.5,
                    "the text {:?} is cut off at the side",
                    element.text
                );
            }
        }
    }
}

/// Presses and releases the pointer in the middle of a rectangle.
pub fn press_at<S: 'static>(rt: &mut Runtime<S>, rect: [f32; 4]) {
    let (x, y) = middle(rect);
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    support::settle(rt);
}

pub fn contains(outer: [f32; 4], inner: [f32; 4]) -> bool {
    let (x, y) = middle(inner);
    x >= outer[0] && x <= outer[0] + outer[2] && y >= outer[1] && y <= outer[1] + outer[3]
}

/// The rectangle of the one element with this role and name.
pub fn role_rect<S: 'static>(rt: &Runtime<S>, role: &str, name: &str) -> [f32; 4] {
    let all = rt.find_all_by_role(role, name);
    let found = all.iter().find(|e| e.rect[2] > 0.0 && e.rect[3] > 0.0);
    found
        .unwrap_or_else(|| panic!("no {role} named {name:?}"))
        .rect
}

/// The rectangles of the shown elements with this role whose names come from the template.
pub fn like<S: 'static>(rt: &Runtime<S>, role: &str, template: &str) -> Vec<[f32; 4]> {
    let all = rt.elements().into_iter();
    all.filter(|e| e.role == role && !e.exiting && e.rect[2] > 0.0 && e.rect[3] > 0.0)
        .filter(|e| {
            let name = e.accessible_name.as_deref().or(e.label.as_deref());
            name.is_some_and(|name| fits(template, name))
        })
        .map(|e| e.rect)
        .collect()
}

/// Presses Tab until the element in this rectangle has the focus.
pub fn tab_into<S: 'static>(rt: &mut Runtime<S>, rect: [f32; 4]) {
    for _ in 0..60 {
        support::press(rt, rune_kit_extended::rune::Key::Tab);
        let all = rt.elements();
        if all.iter().any(|e| e.focused && e.rect == rect) {
            return;
        }
    }
    panic!("Tab does not reach what is at {rect:?}");
}

/// The element that has the focus: its role and its name.
pub fn focus<S: 'static>(rt: &Runtime<S>) -> (String, String) {
    let found = rt.elements().into_iter().find(|e| e.focused);
    found.map_or_else(Default::default, |e| {
        let name = e.accessible_name.or(e.label).unwrap_or_default();
        (e.role.to_owned(), name)
    })
}

pub fn focus_rect<S: 'static>(rt: &Runtime<S>) -> [f32; 4] {
    let found = rt.elements().into_iter().find(|e| e.focused);
    found.expect("something has the focus").rect
}

/// Whether two rectangles are the same but for rounding.
pub fn same_place(one: [f32; 4], other: [f32; 4]) -> bool {
    one.iter().zip(other).all(|(a, b)| (a - b).abs() <= 1.0)
}

/// What the window shows as pixels (red, green, blue, alpha), one pixel for a point.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn picture<S: 'static>(rt: &mut Runtime<S>, size: (f32, f32)) -> Vec<[u8; 4]> {
    use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
    let (width, height) = (size.0 as u32, size.1 as u32);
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
    pixels.as_chunks::<4>().0.to_vec()
}

/// Which pixels differ from the first one, the ground: the shape of what is drawn, without its color.
pub fn shape(pixels: &[[u8; 4]]) -> Vec<bool> {
    let ground = pixels[0];
    let differs = |p: &[u8; 4]| p.iter().zip(ground).any(|(a, b)| a.abs_diff(b) > 3);
    pixels.iter().map(differs).collect()
}

/// No two elements have the same key.
#[track_caller]
pub fn keys_are_unique<S: 'static>(rt: &Runtime<S>) {
    let all = rt.elements().into_iter().filter(|e| !e.exiting);
    let mut keys: Vec<_> = all.filter_map(|e| e.key).collect();
    keys.sort();
    for pair in keys.windows(2) {
        assert_ne!(pair[0], pair[1], "two elements have the key {}", pair[0]);
    }
}

/// Presses the control with this name, whatever its role.
#[track_caller]
pub fn press_named<S: 'static>(rt: &mut Runtime<S>, name: &str) {
    const PRESSED: [&str; 8] = [
        "button", "tab", "checkbox", "switch", "radio", "segment", "option", "menuitem",
    ];
    let all = rt.elements();
    let found = all.iter().find(|e| {
        let own = e.accessible_name.as_deref().or(e.label.as_deref());
        own == Some(name) && PRESSED.contains(&e.role) && !e.exiting && e.rect[2] > 0.0
    });
    let Some(found) = found else {
        panic!("no control named {name:?} in {:?}", texts(rt))
    };
    press_at(rt, found.rect);
}

/// The part of a picture, one pixel for a point, that lies in a rectangle.
pub fn crop<T: Copy>(picture: &[T], width: u16, rect: [f32; 4]) -> Vec<T> {
    let [left, top, wide, high] = rect;
    let inside = |place: &usize| {
        let (row, column) = (place / usize::from(width), place % usize::from(width));
        let [x, y] = [column, row].map(|n| f32::from(u16::try_from(n).unwrap_or(u16::MAX)));
        x >= left && x < left + wide && y >= top && y < top + high
    };
    (0..picture.len())
        .filter(inside)
        .map(|place| picture[place])
        .collect()
}

/// In how many places two pictures of the same size differ.
pub fn differences<T: PartialEq>(one: &[T], other: &[T]) -> usize {
    one.iter().zip(other).filter(|(a, b)| a != b).count() + one.len().abs_diff(other.len())
}

/// With `compact`, each control is at least as high as the target size of the design layer. The
/// rows of a list are entries and no controls of their own.
#[track_caller]
pub fn all_high_enough<S: 'static>(rt: &Runtime<S>) {
    let wanted = kit()
        .ext::<rune_kit_extended::view::tokens::Design>()
        .size
        .touch;
    let all = targets(rt);
    assert!(!all.is_empty(), "there is no control");
    let options: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| e.role == "option")
        .collect();
    for (name, target) in all {
        if !options.iter().any(|e| e.target == target) {
            assert!(target[3] >= wanted - 0.01, "{name} is {} high", target[3]);
        }
    }
}

/// A light kit whose accent color, magenta, nothing else has.
pub fn magenta_kit() -> Kit {
    use rune_kit_extended::rune::Color;
    Kit::from_palette(rune_kit_extended::rune_kit::PaletteSeed {
        bg: Color::WHITE,
        fg: Color::BLACK,
        accent: Color {
            r: 1.0,
            g: 0.0,
            b: 1.0,
            a: 1.0,
        },
    })
}

/// With `magenta_kit`: the tab that shows has a line in the accent color and the hidden one has
/// none, and the ground of the tab goes on into its panel without a gap.
#[track_caller]
pub fn tab_belongs_to_its_panel<S: 'static>(
    rt: &mut Runtime<S>,
    size: (f32, f32),
    shown: [f32; 4],
    hidden: [f32; 4],
    panel: [f32; 4],
) {
    // Away from the tabs, so that none of them is lit by the pointer.
    rt.pointer_move(size.0 - 20.0, size.1 - 20.0);
    support::settle(rt);
    let picture = picture(rt, size);
    let width = u16::try_from(picture.len() / usize::from(height_of(size))).unwrap();
    // Blue, green, red: full, none, full. That is the accent in either order of the channels.
    let is_accent = |p: &[u8; 4]| p[0] > 200 && p[1] < 60 && p[2] > 200;
    let accent = |place: [f32; 4]| {
        let wide = [place[0], place[1] - 2.0, place[2], place[3] + 4.0];
        crop(&picture, width, wide)
            .iter()
            .filter(|p| is_accent(p))
            .count()
    };
    assert!(accent(shown) > 10, "no line in the accent color");
    assert_eq!(accent(hidden), 0, "a hidden tab has the line too");
    // A narrow column from the middle of the tab down into its panel, beside the words.
    let (left, top) = (shown[0] + 4.0, middle(shown).1);
    let column = [left, top, 1.0, panel[1] + 4.0 - top];
    let mut colors = crop(&picture, width, column);
    colors.retain(|p| !is_accent(p));
    let first = colors[0];
    assert!(colors.iter().all(|color| *color == first), "{colors:?}");
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn height_of(size: (f32, f32)) -> u16 {
    size.1 as u16
}

/// The keys of the accessibility nodes with this role, in the order of the tree.
pub fn keys_of<S: 'static>(rt: &mut Runtime<S>, role: &str) -> Vec<String> {
    let all = support::nodes(rt).into_iter().filter(|n| n["role"] == role);
    all.map(|n| n["key"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// The drawn texts that lie in the element with this key.
pub fn inside<S: 'static>(rt: &Runtime<S>, key: &str) -> Vec<String> {
    let area = support::rect(rt, key);
    let all = rt.elements().into_iter();
    all.filter(|e| e.visible[2] > 0.0 && e.visible[3] > 0.0 && contains(area, e.visible))
        .filter_map(|e| e.text)
        .collect()
}

/// The shape of what is drawn in an element, without its buttons.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn shape_of<S: 'static>(rt: &mut Runtime<S>, size: (f32, f32), key: &str) -> Vec<bool> {
    let mut drawn = shape(&picture(rt, size));
    for button in rt.elements().iter().filter(|e| e.role == "button") {
        let [left, top, width, height] = button.rect;
        for row in (top - 1.0).max(0.0) as usize..=((top + height + 1.0).min(size.1 - 1.0) as usize)
        {
            for column in
                (left - 1.0).max(0.0) as usize..=((left + width + 1.0).min(size.0 - 1.0) as usize)
            {
                drawn[row * size.0 as usize + column] = false;
            }
        }
    }
    let area = support::rect(rt, key);
    crop(&drawn, size.0 as u16, area)
}
