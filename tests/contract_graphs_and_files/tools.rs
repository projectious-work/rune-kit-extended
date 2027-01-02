//! What the modules of this package share: finding elements by what a user perceives, and the
//! pointer.

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{ElementInfo, Env, KeyEvent, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;

use crate::support::{focused, nodes, press, settle};

pub use rune_kit_extended::rune::{Cx, El, Key};

/// Every window of this package is drawn light, one pixel for a point.
pub fn start<A: 'static>(state: A, view: fn(&A, &mut Cx<A>) -> El, size: (f32, f32)) -> Runtime<A> {
    let mut rt = Runtime::new(state, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

pub fn kit() -> Kit {
    Kit::neutral(false)
}

pub fn kit_in(dark: bool) -> Kit {
    Kit::neutral(dark)
}

pub fn id(text: &str) -> Id {
    Id::new(text)
}

/// The code of the refusal.
pub fn code<T>(result: Result<T, ModelError>) -> &'static str {
    match result {
        Ok(_) => "accepted",
        Err(error) => error.code(),
    }
}

/// The name of the limit that a refusal gives.
pub fn limit<T>(result: Result<T, ModelError>) -> &'static str {
    match result {
        Err(ModelError::LimitExceeded { limit }) => limit,
        Err(error) => error.code(),
        Ok(_) => "accepted",
    }
}

/// The elements that are there, without those that are leaving.
pub fn live<A: 'static>(rt: &Runtime<A>) -> Vec<ElementInfo> {
    let all = rt.elements().into_iter();
    all.filter(|e| !e.exiting && !e.virtual_extent).collect()
}

pub fn by_key<A: 'static>(rt: &Runtime<A>, key: &str) -> Option<ElementInfo> {
    live(rt).into_iter().find(|e| e.key.as_deref() == Some(key))
}

/// The element whose key ends so, for elements that Rune Kit names below the key of a view.
pub fn by_end<A: 'static>(rt: &Runtime<A>, end: &str) -> ElementInfo {
    let all = live(rt);
    let found = all
        .iter()
        .find(|e| e.key.as_deref().is_some_and(|key| key.ends_with(end)));
    found
        .unwrap_or_else(|| panic!("no key ends with {end}"))
        .clone()
}

pub fn named<A: 'static>(rt: &Runtime<A>, role: &str, name: &str) -> ElementInfo {
    let all = rt.find_all_by_role(role, name);
    let names = || {
        let all = live(rt).into_iter();
        all.filter_map(|e| Some((e.role, e.accessible_name?)))
            .collect::<Vec<_>>()
    };
    all.into_iter()
        .next()
        .unwrap_or_else(|| panic!("no {role} named {name}, only {:?}", names()))
}

pub fn is_named<A: 'static>(rt: &Runtime<A>, role: &str, name: &str) -> bool {
    !rt.find_all_by_role(role, name).is_empty()
}

/// Presses the button (or other control) with this name.
pub fn press_named<A: 'static>(rt: &mut Runtime<A>, role: &str, name: &str) {
    let at = middle(named(rt, role, name).rect);
    click_at(rt, at);
}

/// The first text that reads exactly so.
pub fn text_of<A: 'static>(rt: &Runtime<A>, words: &str) -> Option<ElementInfo> {
    live(rt)
        .into_iter()
        .find(|e| e.text.as_deref() == Some(words))
}

/// Whether the words stand anywhere: as a text, as a name, a value or a description.
pub fn says<A: 'static>(rt: &mut Runtime<A>, words: &str) -> bool {
    let shown = live(rt).into_iter();
    let mut shown = shown.filter_map(|e| e.text);
    if shown.any(|text| text.contains(words)) {
        return true;
    }
    nodes(rt).iter().any(|node| {
        ["name", "value", "description"]
            .iter()
            .any(|part| node[part].as_str().is_some_and(|text| text.contains(words)))
    })
}

/// Whether a text is this message, whatever stands for its places like `{name}`.
pub fn fills(message: &str, text: &str) -> bool {
    let mut rest = text;
    let mut pieces = Vec::new();
    let mut left = message;
    while let Some(open) = left.find('{') {
        pieces.push(&left[..open]);
        let Some(close) = left[open..].find('}') else {
            break;
        };
        left = &left[open + close + 1..];
    }
    pieces.push(left);
    if !rest.starts_with(pieces[0]) {
        return false;
    }
    for piece in &pieces {
        let Some(at) = rest.find(piece) else {
            return false;
        };
        rest = &rest[at + piece.len()..];
    }
    pieces.last().is_none_or(|last| text.ends_with(last))
}

/// Everything that is written or said, one entry for each text.
pub fn words<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    let mut all: Vec<String> = live(rt).into_iter().filter_map(|e| e.text).collect();
    for node in nodes(rt) {
        for part in ["name", "value", "description"] {
            all.extend(node[part].as_str().map(str::to_owned));
        }
    }
    all
}

/// Whether this message stands anywhere, whatever fills its places.
pub fn tells<A: 'static>(rt: &mut Runtime<A>, message: &str) -> bool {
    words(rt).iter().any(|text| fills(message, text))
}

pub fn middle([left, top, width, height]: [f32; 4]) -> (f32, f32) {
    (left + width / 2.0, top + height / 2.0)
}

pub fn close(a: f32, b: f32, by: f32) -> bool {
    (a - b).abs() <= by
}

/// A press of the mouse, long after the one before, so that it is never a double press.
pub fn click_at<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32)) {
    rt.frame(2.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
    rt.frame(2.0);
}

pub fn double_at<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32)) {
    rt.frame(2.0);
    rt.pointer_move(x, y);
    for _ in 0..2 {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    settle(rt);
    rt.frame(2.0);
}

/// Takes the mouse from one place to another, ten steps, and keeps the button down.
pub fn hold<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
    rt.frame(2.0);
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
}

pub fn drag<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
    hold(rt, from, to);
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

/// The pane of a drawing: the largest element that takes the focus.
pub fn pane<A: 'static>(rt: &Runtime<A>) -> ElementInfo {
    let all = live(rt).into_iter().filter(|e| e.focusable && !e.inert);
    let area = |e: &ElementInfo| e.visible[2] * e.visible[3];
    all.max_by(|a, b| area(a).total_cmp(&area(b)))
        .expect("a pane that takes the focus")
}

/// Presses Tab until the focus is on the pane or on something in it that is no button.
pub fn enter_pane<A: 'static>(rt: &mut Runtime<A>) {
    let at = pane(rt).visible;
    for _ in 0..60 {
        press(rt, Key::Tab);
        let now = live(rt).into_iter().find(|e| e.focused);
        let Some(now) = now else { continue };
        let (x, y) = middle(now.rect);
        let inside = x >= at[0] && x <= at[0] + at[2] && y >= at[1] && y <= at[1] + at[3];
        if inside && now.role != "button" && now.role != "textbox" {
            return;
        }
    }
    panic!(
        "Tab does not reach the pane, the last stop is {}",
        focused(rt)
    );
}

pub fn letter(text: &str) -> Key {
    Key::Text(text.to_owned())
}

/// A press of a key with three frames after it, for tests that press hundreds of them.
pub fn tap_key<A: 'static>(rt: &mut Runtime<A>, key: Key) {
    let mods = Mods::default();
    rt.invalidate();
    rt.frame(1.0 / 60.0);
    rt.key(KeyEvent { key, mods });
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

/// Control with a letter, as Rune reports it on a system that is no Mac: as the key itself and as the
/// first key for shortcuts.
pub fn command<A: 'static>(rt: &mut Runtime<A>, letter: char, shift: bool) {
    command_on(rt, false, letter, shift);
}

/// Command on a Mac or Control elsewhere with a letter. A Mac reports no Control key for it.
pub fn command_on<A: 'static>(rt: &mut Runtime<A>, mac: bool, letter: char, shift: bool) {
    let mods = Mods {
        cmd: true,
        ctrl: !mac,
        shift,
        ..Mods::default()
    };
    let key = Key::Command(letter);
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

/// Presses place after place, from the middle of the area outwards, until the state is as wanted.
/// A drawing without an element for each node is found this way, without knowing where it begins.
pub fn hunt<A: 'static>(
    rt: &mut Runtime<A>,
    area: [f32; 4],
    step: f32,
    found: impl Fn(&A) -> bool,
) -> Option<(f32, f32)> {
    let centre = middle(area);
    let mut places = Vec::new();
    let mut y = area[1] + step / 2.0;
    while y < area[1] + area[3] {
        let mut x = area[0] + step / 2.0;
        while x < area[0] + area[2] {
            places.push((x, y));
            x += step;
        }
        y += step;
    }
    let far = |(x, y): &(f32, f32)| (x - centre.0).powi(2) + (y - centre.1).powi(2);
    places.sort_by(|a, b| far(a).total_cmp(&far(b)));
    places.insert(0, centre);
    places.into_iter().find(|&(x, y)| {
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(2.0);
        rt.frame(2.0);
        found(&rt.state)
    })
}

/// What the window shows, one pixel for a point, as red, green and blue.
pub fn picture<A: 'static>(rt: &mut Runtime<A>, width: u32, height: u32) -> Vec<[u8; 3]> {
    let mut painter = CpuPainter::new(1);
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
    let all = pixels.as_chunks::<4>().0.iter();
    all.map(|[blue, green, red, _]| [*red, *green, *blue])
        .collect()
}

pub const ALT: Mods = Mods::ALT;
pub const SHIFT: Mods = Mods::SHIFT;

/// What was announced since the last call.
pub fn announced<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    let all = rt.take_announcements().into_iter();
    all.map(|(text, _)| text).collect()
}

/// No text and no control that is in view leaves the window at its left or right edge.
pub fn assert_fits<A: 'static>(rt: &Runtime<A>, width: f32) {
    for e in live(rt) {
        let shown = e.visible[2] > 0.5 && e.visible[3] > 0.5 && e.opacity > 0.0;
        if shown && (e.text.is_some() || e.role == "button") && !inside_scroller(rt, &e) {
            assert!(
                e.rect[0] >= -0.5 && e.rect[0] + e.rect[2] <= width + 0.5,
                "{:?} {:?} leaves the window: {:?}",
                e.accessible_name,
                e.text,
                e.rect
            );
        }
    }
}

/// Whether the element stands in something that scrolls sideways or cuts what it holds.
fn inside_scroller<A: 'static>(rt: &Runtime<A>, e: &ElementInfo) -> bool {
    let all = rt.elements();
    let mut at = e.parent;
    while let Some(holder) = at.and_then(|at| all.get(at)) {
        // A drawing or a line that is shortened may cut a text, but never a control.
        if holder.scroll_axes[0] || (holder.clips && e.role != "button") {
            return true;
        }
        at = holder.parent;
    }
    false
}

/// Every control that takes a press is at least 44 points high and wide (`size.touch`).
pub fn assert_touch<A: 'static>(rt: &Runtime<A>) {
    let controls = [
        "button", "checkbox", "radio", "textbox", "switch", "link", "tab", "slider",
    ];
    let mut seen = 0;
    for e in live(rt) {
        let shown = e.visible[2] > 0.5 && e.visible[3] > 0.5;
        if shown && controls.contains(&e.role) && !e.inert {
            seen += 1;
            assert!(
                e.target[2] >= 43.5 && e.target[3] >= 43.5,
                "{} {:?} is only {:?}",
                e.role,
                e.accessible_name,
                e.target
            );
        }
    }
    assert!(seen > 0, "no control");
}

/// The marks of the buttons for editing below this key, in the line and in its menu.
pub fn edit_tools<A: 'static>(rt: &mut Runtime<A>, key: &str) -> Vec<String> {
    let of = |rt: &Runtime<A>, start: &str| -> Vec<String> {
        let keys = live(rt)
            .into_iter()
            .filter(|e| e.visible[2] > 1.0)
            .filter_map(|e| e.key);
        keys.filter_map(|one| Some(one.strip_prefix(start)?.to_owned()))
            .filter(|one| !one.contains('/'))
            .collect()
    };
    let mut all = of(rt, &format!("{key}/edit/"));
    let more = format!("{key}/edit/tools/more");
    if by_key(rt, &more).is_some() {
        crate::support::click(rt, &more);
        all.extend(of(rt, &format!("{key}/edit/tools/menu/")));
        press(rt, Key::Escape);
    }
    all.sort();
    all.dedup();
    all
}

/// Presses a button for editing, where it stands in the line or else in the menu of the line.
pub fn edit_tool<A: 'static>(rt: &mut Runtime<A>, key: &str, tool: &str) {
    let button = format!("{key}/edit/{tool}");
    if by_key(rt, &button).is_some_and(|e| e.visible[2] > 1.0) {
        crate::support::click(rt, &button);
        return;
    }
    crate::support::click(rt, &format!("{key}/edit/tools/more"));
    crate::support::click(rt, &format!("{key}/edit/tools/menu/{tool}"));
}

/// Writes into a field in place of what stands in it.
pub fn write_over<A: 'static>(rt: &mut Runtime<A>, key: &str, words: &str) {
    let field = by_key(rt, key).unwrap_or_else(|| panic!("no field {key}"));
    click_at(rt, middle(field.rect));
    command(rt, 'a', false);
    crate::support::type_text(rt, words);
}

/// What is said to assistive technology or stands on the screen while something happens.
pub fn heard<A: 'static>(rt: &mut Runtime<A>, message: &str) -> bool {
    announced(rt).iter().any(|text| fills(message, text)) || tells(rt, message)
}

/// How far the drawing in the middle of a pane went between two pictures, looked for near `guess`:
/// the way for which the pictures differ least.
pub fn shift(
    before: &[[u8; 3]],
    after: &[[u8; 3]],
    width: u32,
    pane: [f32; 4],
    guess: (i32, i32),
) -> (i32, i32) {
    let width = width as i32;
    let side = |at: f32, by: f32, part: f32| (at + by * part) as i32;
    let (left, right) = (side(pane[0], pane[2], 0.3), side(pane[0], pane[2], 0.7));
    let (top, bottom) = (side(pane[1], pane[3], 0.3), side(pane[1], pane[3], 0.7));
    let cost = |(x, y): (i32, i32)| -> u64 {
        let mut sum = 0;
        for row in (top..bottom).step_by(2) {
            for column in (left..right).step_by(2) {
                let from = before[((row - y) * width + column - x) as usize];
                let to = after[(row * width + column) as usize];
                sum += u64::from(from[1].abs_diff(to[1]));
            }
        }
        sum
    };
    let near = (-12..=12).flat_map(|y| (-12..=12).map(move |x| (guess.0 + x, guess.1 + y)));
    near.min_by_key(|way| {
        (
            cost(*way),
            (way.0 - guess.0).abs() + (way.1 - guess.1).abs(),
        )
    })
    .expect("there are places")
}

/// How many pixels of two pictures differ clearly within an area.
pub fn differs(a: &[[u8; 3]], b: &[[u8; 3]], width: u32, area: [f32; 4]) -> usize {
    spots(a, b, width, area).len()
}

/// The pixels of two pictures that differ clearly within an area, as column and row.
pub fn spots(a: &[[u8; 3]], b: &[[u8; 3]], width: u32, area: [f32; 4]) -> Vec<(u32, u32)> {
    let height = a.len() as u32 / width;
    let columns = area[0].max(0.0) as u32..((area[0] + area[2]).max(0.0) as u32).min(width);
    let rows = area[1].max(0.0) as u32..((area[1] + area[3]).max(0.0) as u32).min(height);
    let places = rows.flat_map(|row| columns.clone().map(move |column| (column, row)));
    places
        .filter(|(column, row)| {
            let at = (row * width + column) as usize;
            (0..3).any(|part| a[at][part].abs_diff(b[at][part]) > 16)
        })
        .collect()
}

/// A view with the layers that lie above it, such as questions and menus.
pub fn with_layers(main: El, layer: Vec<El>) -> El {
    rune_kit_extended::rune_kit::root(main, layer)
}

/// Buttons that stand side by side are at least `space.related` (8 points) apart.
pub fn assert_apart<A: 'static>(rt: &Runtime<A>) {
    let all: Vec<ElementInfo> = live(rt)
        .into_iter()
        .filter(|e| e.role == "button" && e.focusable && e.visible[2] > 1.0 && e.visible[3] > 1.0)
        .collect();
    for (at, a) in all.iter().enumerate() {
        for b in &all[at + 1..] {
            let (a, b) = (a.rect, b.rect);
            let level = a[1] + a[3] > b[1] + 1.0 && b[1] + b[3] > a[1] + 1.0;
            let gap = (b[0] - a[0] - a[2]).max(a[0] - b[0] - b[2]);
            assert!(
                !level || gap >= 7.5,
                "{a:?} and {b:?} are only {gap} points apart"
            );
        }
    }
}

/// What is said about an element, without where it is and whether it has the focus.
pub fn told_of(node: &serde_json::Value) -> String {
    let mut node = node.clone();
    if let Some(map) = node.as_object_mut() {
        map.retain(|part, _| {
            !part.contains("focus") && !["bounds", "rect", "id", "actions"].contains(&part.as_str())
        });
    }
    node.to_string()
}
