//! Contract test of `edit-beside@v2` in the gallery (`EDB-035`), written from the contracts and the
//! public interface alone (`SDD-035`). It stands apart from `contract_forms`, because it needs the
//! gallery and with it every feature.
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
    feature = "special-inputs",
    feature = "stories",
    feature = "theme-projectious",
    feature = "themes",
    feature = "viewers",
    feature = "workbench"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../examples/gallery/app.rs"]
#[allow(dead_code, unused_imports)]
mod app;
#[path = "../contract_forms/common.rs"]
#[allow(unused_macros, unused_imports)]
mod common;
#[path = "../contract_support/mod.rs"]
mod support;

use rune_kit_extended::model::drawing::Automaton;
use rune_kit_extended::rune::{Key, Runtime};

use app::{Gallery, Page};
use common::{click_at, drag, middle, mods, window};
use support::{press, press_with, settle, type_text};

/// The text of the page; its key is `machines/text` (`test_entry` of `gallery-application`).
fn text(rt: &Runtime<Gallery>) -> (String, [f32; 4]) {
    let all = rt.elements().into_iter().filter(|e| !e.exiting);
    let mut all = all.filter(|e| format!("/{}/", e.path).contains("/machines/text/"));
    let found = all.find(|e| rt.text_line(&e.path, 0).is_some());
    let found = found.expect("the text of the machine");
    (found.text.unwrap_or_default(), found.visible)
}

fn state(rt: &Runtime<Gallery>, name: &str) -> (f32, f32) {
    let all = rt.elements().into_iter().filter(|e| !e.exiting);
    let mut all = all.filter(|e| e.path.ends_with(&format!("/part/{name}")));
    middle(all.next().expect("the state").visible)
}

/// Drags the second state of the picture in the contract (`design/drag.png`) down by 120 points.
fn drag_down(rt: &mut Runtime<Gallery>) {
    let from = state(rt, "q1");
    drag(rt, from, (from.0, from.1 + 120.0));
}

/// `EDB-035`: while a line cannot be read, a drag changes nothing; afterwards it does again.
#[test]
fn edb035_no_drag_while_the_text_cannot_be_read() {
    let mut gallery = Gallery::new();
    gallery.set_page(Page::Machines);
    let mut rt = window(gallery, app::view, (1_400.0, 1_400.0));
    let (whole, place) = text(&rt);
    assert!(Automaton::parse(&whole).is_ok(), "{whole}");
    click_at(&mut rt, middle(place));
    press_with(&mut rt, Key::End, mods(|m| (m.cmd, m.ctrl) = (true, true)));
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "\"open");
    let (broken, _) = text(&rt);
    assert!(broken.ends_with("\"open"), "{broken}");
    assert!(Automaton::parse(&broken).is_err());
    drag_down(&mut rt);
    assert_eq!(text(&rt).0, broken);
    for _ in 0..6 {
        press(&mut rt, Key::Backspace);
    }
    settle(&mut rt);
    let (before, _) = text(&rt);
    assert_eq!(before, whole);
    drag_down(&mut rt);
    assert_ne!(text(&rt).0, whole, "the same drag moves a state now");
}
