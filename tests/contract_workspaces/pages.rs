//! What the tests of the workbenches of the gallery share. The contracts name the panels, the
//! controls by what they do and the keys of `gallery-application@v7`; everything else is found as a
//! user finds it, by role, name and place.

use rune_kit_extended::rune::{Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::view::messages::Messages;
use serde_json::Value;

use crate::app::{self, Gallery, Page};
use crate::helpers::{self, CMD, contains, middle, press_at, texts, window};
use crate::support;

pub type Rect = [f32; 4];
pub const SIZE: (f32, f32) = (1_400.0, 1_000.0);

/// The gallery with one page open, as large as this, with the keys of the whole window.
pub fn open(page: Page, size: (f32, f32)) -> Runtime<Gallery> {
    let mut state = Gallery::new();
    state.set_page(page);
    let mut rt = window(state, app::view, size);
    rt.on_key = Some(app::on_key);
    rt
}

/// Whether one of two rectangles holds the middle of the other.
fn lies(outer: Rect, inner: Rect) -> bool {
    inner[2] > 0.0 && inner[3] > 0.0 && contains(outer, inner)
}

/// The panel of a dashboard: the smallest region around its button to maximize it.
#[track_caller]
pub fn panel(rt: &mut Runtime<Gallery>, board: &str, name: &str) -> Rect {
    let button = support::rect(rt, &format!("{board}/panel/{name}/maximize"));
    let all = support::nodes(rt).into_iter();
    let mut regions: Vec<Rect> = all
        .filter(|node| node["role"] == "region")
        .filter_map(|node| bounds(&node))
        .filter(|rect| lies(*rect, button))
        .collect();
    regions.sort_by(|a, b| (a[2] * a[3]).total_cmp(&(b[2] * b[3])));
    *regions
        .first()
        .unwrap_or_else(|| panic!("no region around {name}"))
}

pub fn bounds(node: &Value) -> Option<Rect> {
    let all: Vec<f32> = node["bounds"]
        .as_array()?
        .iter()
        .filter_map(|n| n.to_string().parse().ok())
        .collect();
    all.try_into().ok()
}

/// The texts that are drawn inside a rectangle.
pub fn texts_in(rt: &Runtime<Gallery>, place: Rect) -> Vec<String> {
    let all = rt.elements().into_iter();
    all.filter(|e| !e.exiting && e.opacity > 0.01 && lies(place, e.rect))
        .filter_map(|e| e.text)
        .collect()
}

/// The shown elements of these roles whose names hold one of the words, whatever their case.
pub fn named(rt: &Runtime<Gallery>, roles: &[&str], words: &[&str]) -> Vec<(String, Rect)> {
    let all = rt.elements().into_iter();
    all.filter(|e| roles.contains(&e.role) && !e.exiting && !e.disabled)
        .filter(|e| e.rect[2] > 0.0 && e.rect[3] > 0.0)
        .filter_map(|e| Some((e.accessible_name.or(e.label).or(e.text)?, e.rect)))
        .filter(|(name, _)| {
            let name = name.to_lowercase();
            words.iter().any(|word| name.contains(&word.to_lowercase()))
        })
        .collect()
}

/// Presses the first button whose name holds one of the words.
#[track_caller]
pub fn press_button(rt: &mut Runtime<Gallery>, words: &[&str]) {
    let found = named(rt, &["button"], words);
    let (_, place) = found
        .first()
        .unwrap_or_else(|| panic!("no button about {words:?} in {:?}", buttons(rt)));
    press_at(rt, *place);
}

pub fn buttons(rt: &mut Runtime<Gallery>) -> Vec<String> {
    support::names(rt, "button")
}

/// The data rows that are drawn, from top to bottom: identity and place. Their keys are
/// `r/<n>/<row id>` (`data-grid@v5`).
pub fn rows(rt: &Runtime<Gallery>) -> Vec<(String, Rect)> {
    let mut found: Vec<(usize, String, Rect)> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.rect[3] > 0.0)
        .filter_map(|e| {
            let key = e.key?;
            let (number, id) = key.strip_prefix("r/")?.split_once('/')?;
            (!id.contains('/')).then(|| Some((number.parse().ok()?, id.to_owned(), e.rect)))?
        })
        .collect();
    found.sort_by_key(|(number, ..)| *number);
    let found = found.into_iter();
    found.map(|(_, id, rect)| (id, rect)).collect()
}

/// The columns of the linked workbench in the order of its contract (`record.columns`).
const COLUMNS: [&str; 6] = ["number", "name", "city", "status", "orders", "target"];

/// The head of the first column whose name begins with this word. A contract names columns by their
/// identity only, so if no title begins like it, its place in the contract counts.
#[track_caller]
pub fn head(rt: &mut Runtime<Gallery>, word: &str) -> Rect {
    let all = support::nodes(rt);
    let heads: Vec<_> = all
        .iter()
        .filter(|n| n["role"] == "column-header")
        .collect();
    let found = heads.iter().find(|n| {
        let name = n["name"].as_str().unwrap_or_default().to_lowercase();
        name.starts_with(word)
    });
    let names: Vec<_> = heads.iter().map(|n| n["name"].clone()).collect();
    let by_place = || {
        let from_end = COLUMNS.len() - COLUMNS.iter().position(|one| *one == word)?;
        heads.get(heads.len().checked_sub(from_end)?)
    };
    let found = found.or_else(by_place);
    let found = found.unwrap_or_else(|| panic!("no column {word:?} in {names:?}"));
    bounds(found).expect("the head has a place")
}

/// The cell of a row below the head of a column.
#[track_caller]
pub fn cell(rt: &mut Runtime<Gallery>, row: Rect, column: &str) -> Rect {
    let head = head(rt, column);
    [head[0], row[1], head[2], row[3]]
}

/// Presses the row with this number among the drawn ones and gives its identity.
#[track_caller]
pub fn choose_row(rt: &mut Runtime<Gallery>, number: usize, column: &str) -> String {
    let (id, rect) = rows(rt)[number].clone();
    // So that two presses are not one double press.
    rt.frame(1.0);
    let place = cell(rt, rect, column);
    press_at(rt, place);
    id
}

/// Writes another value into a cell by keyboard.
#[track_caller]
pub fn write_cell(rt: &mut Runtime<Gallery>, number: usize, column: &str, value: &str) {
    choose_row(rt, number, column);
    support::press(rt, Key::Enter);
    replace_text(rt, value);
    support::press(rt, Key::Enter);
}

/// Writes over what stands in the field that has the focus.
pub fn replace_text(rt: &mut Runtime<Gallery>, value: &str) {
    support::press_with(rt, Key::Text("a".to_owned()), CMD);
    support::type_text(rt, value);
}

/// Puts a text into the search of the grid, which may stand among the tools.
pub fn search(rt: &mut Runtime<Gallery>, value: &str) {
    let words = Messages::default().grid_search;
    let field = |rt: &Runtime<Gallery>| {
        let all = named(rt, &["textbox", "searchbox"], &[&words]);
        all.first().map(|(_, rect)| *rect)
    };
    if field(rt).is_none() && helpers::there(rt, "workbench/tools") {
        support::click(rt, "workbench/tools");
    }
    let place = field(rt).expect("the grid has a search");
    press_at(rt, place);
    support::press_with(rt, Key::Text("a".to_owned()), CMD);
    support::press(rt, Key::Backspace);
    support::type_text(rt, value);
}

/// Goes with Tab to what lies in this rectangle.
#[track_caller]
pub fn reach(rt: &mut Runtime<Gallery>, place: Rect) {
    for _ in 0..400 {
        rt.key(KeyEvent {
            key: Key::Tab,
            mods: Mods::default(),
        });
        rt.frame(1.0 / 60.0);
        let all = rt.elements();
        let found = all.iter().find(|e| e.focused);
        if found.is_some_and(|e| helpers::same_place(e.rect, place)) {
            support::settle(rt);
            return;
        }
    }
    panic!("Tab does not reach what is at {place:?}");
}

/// Goes with Tab to the first control of these roles whose name holds one of the words.
#[track_caller]
pub fn go_to(rt: &mut Runtime<Gallery>, roles: &[&str], words: &[&str]) {
    for _ in 0..400 {
        support::press(rt, Key::Tab);
        let (role, name) = helpers::focus(rt);
        let name = name.to_lowercase();
        if roles.contains(&role.as_str()) && words.iter().any(|w| name.contains(&w.to_lowercase()))
        {
            return;
        }
    }
    panic!("Tab reaches nothing about {words:?}");
}

/// The first place of a key that ends like this, inside a rectangle.
#[track_caller]
pub fn ends_with(rt: &Runtime<Gallery>, place: Rect, end: &str) -> Rect {
    let all = rt.elements();
    let found = all.iter().find(|e| {
        e.key.as_deref().is_some_and(|key| key.ends_with(end)) && !e.exiting && lies(place, e.rect)
    });
    found
        .unwrap_or_else(|| panic!("nothing with {end:?} in {place:?}"))
        .rect
}

/// The texts that are there now and were not before.
pub fn new_texts(rt: &Runtime<Gallery>, before: &[String]) -> Vec<String> {
    let all = texts(rt).into_iter();
    all.filter(|text| !before.contains(text)).collect()
}

/// Whether two rectangles stand on one line.
pub fn beside(one: Rect, other: Rect) -> bool {
    let (_, y) = middle(other);
    y >= one[1] - 4.0 && y <= one[1] + one[3] + 4.0
}
