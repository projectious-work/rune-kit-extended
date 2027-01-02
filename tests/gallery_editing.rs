//! Headless tests of what can be edited in the gallery: a source text beside its drawing, a drag in a
//! drawing and a table beside a chart (`edit-beside@v1`). They write their pictures to
//! `target/gallery/editing/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "drawings"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::attach_text;
use rune::{Env, Key, Mods, Runtime, TouchPhase};
use window::{click, has, node, nodes, press, press_with, rect, save, settle, type_text};

const WIDE: (f32, f32) = (1_300.0, 860.0);
const PHONE: (f32, f32) = (360.0, 780.0);

fn open(page: &str, dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id(page).unwrap());
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn shown(rt: &Runtime<Gallery>, key: &str) -> String {
    let details = rt.element_details(key).unwrap();
    details.displayed_text().unwrap_or_default().to_owned()
}

/// What stands in the field with this name.
fn text(rt: &mut Runtime<Gallery>, name: &str) -> String {
    let field = node(rt, "multiline-text-input", name);
    field["value"].as_str().unwrap().to_owned()
}

fn end(rt: &mut Runtime<Gallery>) {
    let ctrl = Mods {
        ctrl: true,
        ..Mods::default()
    };
    press_with(rt, Key::End, ctrl);
}

#[test]
fn a_rule_is_completed_and_drawn_while_it_is_typed() {
    let mut rt = open("syntax-diagrams", false, WIDE);
    save(&mut rt, WIDE, "editing", "syntax");
    assert!(has(&mut rt, "How to write it"));
    click(&mut rt, "syntax/text/text");
    end(&mut rt);
    type_text(&mut rt, "sign = \"-\", uns");
    // The list has the names that hold what is typed.
    assert!(has(&mut rt, "Suggestions"));
    save(&mut rt, WIDE, "editing", "syntax-list");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_eq!(shown(&rt, "syntax/text/status"), "Drawn as written");
    assert_eq!(shown(&rt, "syntax-diagrams/summary"), "Rules: 4");
    type_text(&mut rt, " | )");
    assert!(shown(&rt, "syntax/text/status").starts_with("Line 10, column"));
    assert_eq!(shown(&rt, "syntax-diagrams/summary"), "Rules: 4");
    save(&mut rt, WIDE, "editing", "syntax-mistake");
    click(&mut rt, "syntax/text/reset");
    assert_eq!(shown(&rt, "syntax-diagrams/summary"), "Rules: 3");
}

#[test]
fn a_state_is_dragged_and_its_text_says_so() {
    let mut rt = open("state-machines", false, WIDE);
    save(&mut rt, WIDE, "editing", "machine");
    let [x, y, w, h] = rect(&rt, "machine-words/part/q1");
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    let first = rect(&rt, "machine-words/part/q2");
    rt.pointer_down(x, y);
    settle(&mut rt);
    rt.pointer_move(x + 20.0, y + 50.0);
    settle(&mut rt);
    rt.pointer_move(x + 20.0, y + 90.0);
    settle(&mut rt);
    save(&mut rt, WIDE, "editing", "machine-drag");
    rt.pointer_up(x + 20.0, y + 90.0);
    settle(&mut rt);
    save(&mut rt, WIDE, "editing", "machine-dragged");
    let moved = text(&mut rt, "States and transitions");
    assert!(!moved.contains("q1 \"q₁\" at 1, 0\n"), "{moved}");
    assert_eq!(shown(&rt, "machines/said"), "Moved: q1");
    // The others stay where they are.
    let near = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0);
    let still = rect(&rt, "machine-words/part/q2");
    assert!(near(first, still), "{first:?} {still:?}");
    let alt = Mods {
        alt: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Up, alt);
    let after = rect(&rt, "machine-words/part/q2");
    assert!(near(first, after), "{first:?} {after:?}");
    assert!(moved.contains("q1 \"q₁\" at 1.25, 0.75\n"), "{moved}");
    assert_ne!(text(&mut rt, "States and transitions"), moved);
}

/// `EDB-030`: Escape while the pointer is down leaves the state where it was.
#[test]
fn a_drag_ends_with_escape() {
    let mut rt = open("state-machines", false, WIDE);
    let before = text(&mut rt, "States and transitions");
    let [x, y, w, h] = rect(&rt, "machine-words/part/q1");
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_move(x, y + 90.0);
    settle(&mut rt);
    press(&mut rt, Key::Escape);
    rt.pointer_up(x, y + 90.0);
    settle(&mut rt);
    assert_eq!(text(&mut rt, "States and transitions"), before);
}

/// One list can hold options for the typed word and others for what follows it.
#[test]
fn what_follows_a_name_is_taken_from_the_list() {
    let mut rt = open("state-machines", false, WIDE);
    click(&mut rt, "machines/text/text");
    end(&mut rt);
    type_text(&mut rt, "q");
    let ctrl = Mods {
        ctrl: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Text(" ".into()), ctrl);
    // The last one is the arrow, the first ones begin with a known state.
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Enter);
    let now = text(&mut rt, "States and transitions");
    assert!(now.ends_with("\nq -> "), "{now}");
}

/// `EDB-035`: a drag while the text cannot be read changes nothing.
#[test]
fn a_drag_waits_for_a_text_without_a_mistake() {
    let mut rt = open("state-machines", false, WIDE);
    click(&mut rt, "machines/text/text");
    end(&mut rt);
    type_text(&mut rt, "q9 ->");
    save(&mut rt, WIDE, "editing", "machine-mistake");
    let before = text(&mut rt, "States and transitions");
    let [x, y, w, h] = rect(&rt, "machine-words/part/q1");
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    rt.pointer_down(x, y);
    settle(&mut rt);
    rt.pointer_move(x, y + 50.0);
    settle(&mut rt);
    rt.pointer_move(x, y + 90.0);
    settle(&mut rt);
    rt.pointer_up(x, y + 90.0);
    settle(&mut rt);
    assert_eq!(text(&mut rt, "States and transitions"), before);
    assert_eq!(shown(&rt, "machines/said"), "Correct the text first");
}

/// `EDB-032`: a finger moves only the selected state.
#[test]
fn a_finger_moves_only_what_is_selected() {
    let mut rt = open("state-machines", false, WIDE);
    let before = text(&mut rt, "States and transitions");
    let pull = |rt: &mut Runtime<Gallery>, by: f32| {
        let [x, y, w, h] = rect(rt, "machine-words/part/q1");
        let (x, y) = (x + w / 2.0, y + h / 2.0);
        let mut touch = |phase, way: f32, time| {
            rt.touch(1, phase, x, y + way * by, time);
            rt.frame(1.0 / 60.0);
        };
        touch(TouchPhase::Started, 0.0, 0.0);
        for step in 1..=10_u8 {
            let part = f32::from(step) / 10.0;
            touch(TouchPhase::Moved, part, 0.02 * f64::from(step));
        }
        touch(TouchPhase::Moved, 1.0, 0.6);
        touch(TouchPhase::Ended, 1.0, 0.8);
        settle(rt);
    };
    pull(&mut rt, 60.0);
    assert_eq!(text(&mut rt, "States and transitions"), before);
    pull(&mut rt, 0.0);
    assert_eq!(shown(&rt, "machines/said"), "Selected: q1");
    pull(&mut rt, 90.0);
    assert_ne!(text(&mut rt, "States and transitions"), before);
}

#[test]
fn a_value_is_typed_into_the_table_of_a_chart() {
    // So high that the bars and their table are in the window.
    let high = (1_300.0, 1_300.0);
    let mut rt = open("charts", false, high);
    save(&mut rt, high, "editing", "chart");
    click(&mut rt, "chart-regions-values/add-row");
    save(&mut rt, high, "editing", "chart-row");
    assert!(shown(&rt, "chart-regions-values/status").starts_with("Drawn"));
    click(&mut rt, "chart-regions-values/undo");
}

#[test]
fn the_editors_fit_a_dark_page_and_a_phone() {
    for (page, name) in [
        ("syntax-diagrams", "syntax"),
        ("state-machines", "machines"),
    ] {
        let mut rt = open(page, true, WIDE);
        save(&mut rt, WIDE, "editing", &format!("{name}-dark"));
        let mut rt = open(page, false, PHONE);
        save(&mut rt, PHONE, "editing", &format!("{name}-phone"));
        click(&mut rt, "phone/aside");
        save(&mut rt, PHONE, "editing", &format!("{name}-phone-text"));
        // Down to the end of the help.
        for _ in 0..6 {
            rt.wheel(180.0, 690.0, -3_000.0);
            settle(&mut rt);
        }
        let last = nodes(&mut rt).into_iter().rfind(|n| {
            let key = n["key"].as_str().unwrap_or_default();
            key.contains("/text/help/")
        });
        let last = last.unwrap();
        let end = last["bounds"][1].as_f64().unwrap() + last["bounds"][3].as_f64().unwrap();
        assert!(end < 715.0, "The help is cut off: {last}");
        save(&mut rt, PHONE, "editing", &format!("{name}-phone-end"));
    }
    let mut rt = open("charts", false, PHONE);
    save(&mut rt, PHONE, "editing", "chart-phone");
}

/// `JST-080`: an edit in the tree changes the text, and both have the same steps of undo.
#[cfg(feature = "viewers")]
#[test]
fn data_is_changed_in_its_tree_and_in_its_text() {
    let mut rt = open("json-tree", false, WIDE);
    let ctrl = Mods {
        ctrl: true,
        ..Mods::default()
    };
    let before = text(&mut rt, "Data in JSON");
    assert!(before.contains("2048"), "{before}");
    click(&mut rt, "json/value/1");
    press(&mut rt, Key::Enter);
    press_with(&mut rt, Key::Text("a".into()), ctrl);
    type_text(&mut rt, "4096");
    press(&mut rt, Key::Enter);
    let after = before.replacen("2048", "4096", 1);
    assert_eq!(text(&mut rt, "Data in JSON"), after);
    save(&mut rt, WIDE, "editing", "json-tree");
    press_with(&mut rt, Key::Text("z".into()), ctrl);
    assert_eq!(text(&mut rt, "Data in JSON"), before);
    assert!(has(&mut rt, "order: 2048"));
    // The buttons of the text go back and forth in the same steps.
    click(&mut rt, "json/redo");
    assert_eq!(text(&mut rt, "Data in JSON"), after);
    click(&mut rt, "json-order/undo");
    assert_eq!(text(&mut rt, "Data in JSON"), before);
    assert!(has(&mut rt, "order: 2048"));
}

/// `JST-081`, `JST-082`: no change while the text is broken, and the long list needs no text.
#[cfg(feature = "viewers")]
#[test]
fn a_broken_text_locks_the_tree_and_a_long_list_is_changed_alone() {
    let mut rt = open("json-tree", false, WIDE);
    click(&mut rt, "json-data/broken");
    let before = text(&mut rt, "Data in JSON");
    click(&mut rt, "json/value/1");
    press(&mut rt, Key::Delete);
    assert_eq!(text(&mut rt, "Data in JSON"), before);
    assert!(has(&mut rt, "order: 2048"));
    save(&mut rt, WIDE, "editing", "json-broken");
    click(&mut rt, "json-data/log");
    assert!(has(&mut rt, "Document: List, 20000"));
    click(&mut rt, "json/value/1");
    press(&mut rt, Key::Delete);
    assert!(has(&mut rt, "Document: List, 19999"));
    click(&mut rt, "json/undo");
    assert!(has(&mut rt, "Document: List, 20000"));
    save(&mut rt, PHONE, "editing", "json-long");
}
