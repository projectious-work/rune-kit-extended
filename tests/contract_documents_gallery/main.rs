//! Contract tests of `text-copying@v3` in the gallery, written from the contracts and the public interface alone
//! (`SDD-035`): `TXC-008`, `TXC-010`, `TXC-012`, RJ4. They go through all pages.
#![cfg(all(
    feature = "algorithms",
    feature = "assistant",
    feature = "bibliography",
    feature = "biology",
    feature = "canvas",
    feature = "charts-core",
    feature = "charts-financial",
    feature = "charts-network",
    feature = "charts-special",
    feature = "charts-statistical",
    feature = "chemistry",
    feature = "chess",
    feature = "chords",
    feature = "data-grid",
    feature = "diagrams",
    feature = "document-view",
    feature = "drawings",
    feature = "editors",
    feature = "embeds",
    feature = "exchange",
    feature = "export",
    feature = "maps",
    feature = "math",
    feature = "mobile",
    feature = "node-editor",
    feature = "notices",
    feature = "operations",
    feature = "patterns",
    feature = "planning",
    feature = "print",
    feature = "scheduling",
    feature = "serde",
    feature = "special-inputs",
    feature = "stories",
    feature = "theme-projectious",
    feature = "themes",
    feature = "viewers",
    feature = "workbench"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../examples/gallery/app.rs"]
mod app;
#[path = "../contract_support/mod.rs"]
mod support;

use std::collections::HashSet;

use app::{Gallery, PAGES, Page};
use rune_kit_extended::rune::{Cursor, ElementInfo, Env, Key, Mods, Runtime, clipboard};

/// Wider than the window of the gallery and much higher, so that a page needs few turns of the wheel.
const SIZE: (f32, f32) = (1400.0, 2000.0);

/// Each name on one of these is a name on a control (`not_selected.controls`).
const CONTROLS: [&str; 16] = [
    "button",
    "checkbox",
    "columnheader",
    "combobox",
    "menu",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "navigation",
    "radio",
    "searchbox",
    "slider",
    "spinbutton",
    "switch",
    "tab",
    "textbox",
];

/// `not_selected.canvas`: on these pages a drag moves the objects. Title and sentence are tested there too.
const CANVAS: [&str; 2] = ["canvas", "whiteboard"];

/// `not_selected.rune` and `not_selected.controls`: each other text that cannot be selected, by page and words: what a
/// component or a diagram of Rune draws without a way to say so, and names in a legend or a list of parts that can be
/// pressed, which may be selected but need not (`TXC-010`: "name each other text").
const NAMED: [(&str, &str); 0] = [];

fn frames(rt: &mut Runtime<Gallery>, count: usize) {
    for _ in 0..count {
        rt.frame(1.0 / 60.0);
    }
}

fn open(rt: &mut Runtime<Gallery>, page: Page) {
    rt.update(|s, _| s.set_page(page));
    frames(rt, 12);
}

fn gallery() -> Runtime<Gallery> {
    let mut rt = Runtime::new(Gallery::new(), app::view, SIZE, Env::new(false, 1.0));
    frames(&mut rt, 2);
    rt
}

/// Whether the element or something around it has one of the roles.
fn is_within(all: &[ElementInfo], at: usize, roles: &[&str]) -> bool {
    let mut next = Some(at);
    while let Some(now) = next {
        if roles.contains(&all[now].role) {
            return true;
        }
        next = all[now].parent;
    }
    false
}

/// Bullets, numbers of lines and counts on a bell (`not_selected.signs`): nothing but signs, or nothing but a number. The
/// second also passes over the whole numbers at an axis; their labels with words are tested.
fn is_sign(text: &str) -> bool {
    !text.chars().any(char::is_alphanumeric) || text.trim().chars().all(|c| c.is_ascii_digit())
}

/// The texts in the window that a user can see and that are no names on controls, with the places where they are.
fn texts(rt: &Runtime<Gallery>) -> Vec<(String, [f32; 4])> {
    let all = rt.elements();
    let controls: HashSet<&str> = all
        .iter()
        .filter(|e| CONTROLS.contains(&e.role))
        .filter_map(|e| e.accessible_name.as_deref())
        .collect();
    let mut found = Vec::new();
    for (at, e) in all.iter().enumerate() {
        let Some(text) = e.text.as_deref().filter(|t| !is_sign(t)) else {
            continue;
        };
        let [left, top, width, height] = e.visible;
        let is_seen = !e.exiting && !e.inert && e.opacity > 0.1 && width > 6.0 && height > 6.0;
        let is_inside = left >= 0.0 && top >= 0.0 && left + width <= SIZE.0;
        // The label beside a field is its name as well.
        let is_name = controls.contains(text) || is_within(&all, at, &CONTROLS);
        if is_seen && is_inside && !is_name {
            found.push((text.to_owned(), e.visible));
        }
    }
    found
}

/// Whether some of this text is selected now.
fn is_chosen(rt: &Runtime<Gallery>, text: &str) -> bool {
    rt.elements().iter().any(|e| {
        e.text.as_deref() == Some(text) && e.selected.as_deref().is_some_and(|s| !s.is_empty())
    })
}

/// Rune shows the sign for text over what can be selected. Where a control around it keeps its own sign, a drag over the
/// text must select it. Where a drag moves something, two clicks must.
fn can_be_selected(
    rt: &mut Runtime<Gallery>,
    text: &str,
    [left, top, width, height]: [f32; 4],
) -> bool {
    let middle = top + height.min(16.0) / 2.0;
    rt.pointer_move(left + width.min(12.0) / 2.0, middle);
    if rt.cursor() == Cursor::Text {
        return true;
    }
    rt.pointer_move(left + 1.0, middle);
    rt.pointer_down(left + 1.0, middle);
    frames(rt, 1);
    for part in [0.3, 0.6, 1.0] {
        rt.pointer_move(left + (width - 1.0).min(300.0) * part, middle);
        frames(rt, 1);
    }
    let dragged = is_chosen(rt, text);
    // Away from everything that it could be dropped on.
    support::press(rt, Key::Escape);
    rt.pointer_move(-50.0, -50.0);
    rt.pointer_up(-50.0, -50.0);
    frames(rt, 2);
    if dragged {
        return true;
    }
    let at = (left + width.min(12.0) / 2.0, middle);
    for _ in 0..2 {
        rt.pointer_move(at.0, at.1);
        rt.pointer_down(at.0, at.1);
        rt.pointer_up(at.0, at.1);
        frames(rt, 1);
    }
    is_chosen(rt, text)
}

/// The outermost part of the window that scrolls up and down: its visible place and a key in it, by which the window tells
/// how far it is. Nothing if the page does not scroll.
fn scroller(rt: &Runtime<Gallery>) -> Option<([f32; 4], String)> {
    let all = rt.elements();
    let outer = |mut at: usize| {
        let mut found = None;
        loop {
            if all[at].scroll_axes[1] {
                found = Some(at);
            }
            match all[at].parent {
                Some(next) => at = next,
                None => return found,
            }
        }
    };
    let area = |at: usize| all[at].visible[2] * all[at].visible[3];
    let scrolling = (0..all.len()).filter(|at| !all[*at].exiting && outer(*at) == Some(*at));
    let widest = scrolling.max_by(|a, b| area(*a).total_cmp(&area(*b)))?;
    // The nearest part around the key must be this one and not another in it.
    let nearest = |mut at: usize| loop {
        if all[at].scroll_axes[1] || all[at].scroll_axes[0] {
            return at;
        }
        match all[at].parent {
            Some(next) => at = next,
            None => return at,
        }
    };
    let key = (0..all.len())
        .filter(|at| nearest(*at) == widest)
        .find_map(|at| all[at].key.clone());
    let key = key.expect("something in the part that scrolls has a key");
    Some((all[widest].visible, key))
}

/// Turns the wheel once and says whether there was more to see. A drawing may take the wheel for itself, so the pointer
/// tries several places. It fails when the page has more and does not move.
fn goes_on(rt: &mut Runtime<Gallery>, page: &str) -> bool {
    let Some(([left, top, width, height], key)) = scroller(rt) else {
        return false;
    };
    let offset = |rt: &Runtime<Gallery>| rt.scroll_offset_f64(&key).expect("how far it is").1;
    let end = rt.scroll_max_f64(&key).expect("how far it goes").1;
    let before = offset(rt);
    if before >= end - 1.0 {
        return false;
    }
    for y in [0.5, 0.1, 0.9] {
        for x in [0.6, 0.01, 0.99, 0.3] {
            let at = (left + width * x, top + height * y);
            rt.pointer_move(at.0, at.1);
            rt.wheel(at.0, at.1, -height * 0.8);
            frames(rt, 12);
            if offset(rt) > before + 0.5 {
                return true;
            }
        }
    }
    panic!("{page} stays at {before} of {end}");
}

/// The texts of a page that cannot be selected, from its top to its end. What needs clicks to find out is tried last, because they may change the page.
fn refused(rt: &mut Runtime<Gallery>, page: Page) -> Vec<String> {
    let id = page.id();
    open(rt, page);
    let mut known: HashSet<String> = HashSet::new();
    let mut refused = Vec::new();
    let mut steps = 0;
    loop {
        let fresh: Vec<_> = texts(rt)
            .into_iter()
            .filter(|(text, _)| known.insert(text.clone()))
            .collect();
        for (text, place) in fresh {
            if NAMED.contains(&(id, text.as_str())) {
                continue;
            }
            if !can_be_selected(rt, &text, place) {
                // Clicks on the texts before may have moved it, or opened the page anew at its top.
                let now = texts(rt).into_iter().find(|(words, _)| *words == text);
                match now {
                    Some((_, now)) if now == place || !can_be_selected(rt, &text, now) => {
                        refused.push(format!("{id}: {text}"));
                    }
                    Some(_) => (),
                    // It is tried when the walk comes to it again.
                    None => drop(known.remove(&text)),
                }
            }
            if rt.state.page() != page {
                open(rt, page);
            }
        }
        if !goes_on(rt, id) {
            return refused;
        }
        steps += 1;
        assert!(steps < 100, "the end of {id} is not reached");
    }
}

/// The pages of this library. Those of Rune's standard components show what Rune draws.
fn own_pages() -> Vec<Page> {
    let own = PAGES.iter().copied();
    let own = own.filter(|page| !matches!(page, Page::Standard(_) | Page::Planned(_)));
    own.filter(|page| !CANVAS.contains(&page.id())).collect()
}

/// At most eight pages in one window: the part of this number.
fn all_texts_of(part: usize) {
    let pages = own_pages();
    let mut rt = gallery();
    let mut found = Vec::new();
    for page in pages.iter().skip(part * 8).take(8) {
        found.extend(refused(&mut rt, *page));
    }
    assert!(
        found.is_empty(),
        "{} texts cannot be selected:\n{}",
        found.len(),
        found.join("\n")
    );
}

/// `TXC-008`, `TXC-010`, `TXC-012`: every text on each page can be selected. One test for eight pages each.
macro_rules! every_text {
    ($($name:ident: $part:literal,)*) => {
        $(#[test] fn $name() { all_texts_of($part); })*

        /// The parts above have all pages.
        #[test]
        fn txc010_no_page_is_left_out() {
            let parts = [$($part),*];
            assert!(own_pages().len() <= parts.len() * 8);
        }
    };
}

every_text! {
    txc010_every_text_part_01: 0,
    txc010_every_text_part_02: 1,
    txc010_every_text_part_03: 2,
    txc010_every_text_part_04: 3,
    txc010_every_text_part_05: 4,
    txc010_every_text_part_06: 5,
    txc010_every_text_part_07: 6,
    txc010_every_text_part_08: 7,
    txc010_every_text_part_09: 8,
    txc010_every_text_part_10: 9,
    txc010_every_text_part_11: 10,
    txc010_every_text_part_12: 11,
    txc010_every_text_part_13: 12,
    txc010_every_text_part_14: 13,
}

/// Three clicks on the first text that is exactly this, outside of every control, and the copy.
fn copy_of(rt: &mut Runtime<Gallery>, text: &str) -> String {
    let found = texts(rt).into_iter().find(|(t, _)| t == text);
    let (_, [left, top, width, height]) = found.unwrap_or_else(|| panic!("{text} is not drawn"));
    let at = (left + width.min(24.0) / 2.0, top + height.min(16.0) / 2.0);
    for _ in 0..3 {
        rt.pointer_move(at.0, at.1);
        rt.pointer_down(at.0, at.1);
        rt.pointer_up(at.0, at.1);
        frames(rt, 1);
    }
    let clipboard = clipboard::memory();
    rt.use_clipboard(&clipboard);
    support::press_with(rt, Key::Command('c'), Mods::CMD);
    clipboard.text().map_or_else(String::new, |t| t.to_string())
}

/// `TXC-010`, RJ4.1: the sentence of a page, then the name of an example, also on the pages with their own rules.
#[test]
fn txc010_sentence_and_example_are_copied() {
    for id in ["formulas", "approvals", "canvas", "whiteboard"] {
        let page = Page::from_id(id).unwrap_or_else(|| panic!("the page {id}"));
        let mut rt = gallery();
        open(&mut rt, page);
        assert_eq!(copy_of(&mut rt, page.lead()), page.lead());
        // Pages that fill the window may name no example in themselves.
        if let Some(example) = app::catalog::examples(page).first()
            && !page.fills()
        {
            assert_eq!(copy_of(&mut rt, example.title), example.title);
        }
    }
}
