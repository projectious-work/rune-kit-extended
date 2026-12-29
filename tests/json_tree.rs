//! The tree of structured data (`json-tree@v1`), without a window.

#![allow(clippy::unwrap_used)]
#![cfg(feature = "viewers")]

#[path = "support/viewer.rs"]
mod viewer;

use rune_kit_extended::model::viewers::{JsonDocument, JsonLimits};
use rune_kit_extended::rune::{Cx, El, Key, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::viewers::{JsonTreeState, JsonTreeView};
use viewer::{click, focused, has, letters, names, press, run, settle, tab_to};

struct App {
    kit: Kit,
    size: (f32, f32),
    state: JsonTreeState,
}

impl viewer::Host for App {
    fn kit(&mut self) -> &mut Kit {
        &mut self.kit
    }
    fn size(&mut self) -> &mut (f32, f32) {
        &mut self.size
    }
}

const ORDER: &str = r#"{
  "order": 2048,
  "customer": {"name": "Hill Bakery", "since": "2019-04-01", "vip": true},
  "lines": [
    {"item": "Flour type 550", "amount": 12.50},
    {"item": "Sea salt", "amount": 0.80}
  ],
  "note": null,
  "tags": []
}"#;

fn app(text: &str) -> App {
    let document = JsonDocument::parse(text, &JsonLimits::default()).unwrap();
    App {
        kit: Kit::neutral(false),
        size: (720.0, 480.0),
        state: JsonTreeState::new(document),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let tree = JsonTreeView::new(
        "j",
        "Order",
        |app: &App| &app.state,
        |app: &mut App| &mut app.state,
    );
    viewer::page(&app.kit, app.size, tree.build(app, &app.kit), Vec::new())
}

fn rows(rt: &mut Runtime<App>) -> Vec<String> {
    names(rt, "tree-item")
}

#[test]
fn jj1_a_person_reads_and_opens_the_data() {
    let mut rt = run(app(ORDER), view);
    assert_eq!(
        rows(&mut rt),
        [
            "Document: Object, 5",
            "order: 2048",
            "customer: Object, 3",
            "lines: List, 2",
            "note: null",
            "tags: List, 0",
        ]
    );
    let lines = rt.state.state.tree().row(3).unwrap().value;
    click(&mut rt, &format!("j/value/{lines}"));
    assert!(has(&mut rt, "Item 0: Object, 2"));
    click(&mut rt, "j/open");
    assert!(has(&mut rt, "amount: 12.50"), "a number keeps its digits");
    assert!(has(&mut rt, "name: \"Hill Bakery\""));
    click(&mut rt, "j/close");
    assert_eq!(rows(&mut rt).len(), 6);
}

#[test]
fn jj2_the_keyboard_is_enough() {
    let mut rt = run(app(ORDER), view);
    tab_to(&mut rt, "Order");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    assert_eq!(rows(&mut rt).len(), 9);
    press(&mut rt, Key::Right);
    let tree = |rt: &Runtime<App>| {
        let tree = rt.state.state.tree();
        tree.document().path(tree.row(tree.cursor()).unwrap().value)
    };
    assert_eq!(tree(&rt), "$.customer.name");
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Left);
    assert_eq!((tree(&rt).as_str(), rows(&mut rt).len()), ("$.customer", 6));
    press(&mut rt, Key::Enter);
    assert_eq!(rows(&mut rt).len(), 9);
    press(&mut rt, Key::End);
    assert_eq!(tree(&rt), "$.tags");
    press(&mut rt, Key::Home);
    assert_eq!(tree(&rt), "$");
}

#[test]
fn jj3_a_search_goes_from_match_to_match() {
    let mut rt = run(app(ORDER), view);
    tab_to(&mut rt, "Search names and values");
    letters(&mut rt, "amount");
    assert!(has(&mut rt, "1 of 2"));
    assert!(has(&mut rt, "amount: 12.50"));
    click(&mut rt, "j/next");
    assert!(has(&mut rt, "2 of 2"));
    tab_to(&mut rt, "Search names and values");
    press(&mut rt, Key::Enter);
    assert!(has(&mut rt, "1 of 2"));
    assert_eq!(focused(&mut rt), "Search names and values");
    letters(&mut rt, "x");
    assert!(has(&mut rt, "No match"));
}

#[test]
fn jj4_the_value_and_its_path_can_be_copied() {
    let mut rt = run(app(ORDER), view);
    let name = {
        let tree = rt.state.state.tree_mut();
        tree.search("hill");
        tree.row(tree.cursor()).unwrap()
    };
    assert_eq!(
        rt.state.state.tree().document().path(name.value),
        "$.customer.name"
    );
    settle(&mut rt);
    click(&mut rt, "j/copy-path");
    click(&mut rt, "j/copy");
}

#[test]
fn jj5_a_long_list_builds_only_what_is_in_view() {
    let items: Vec<String> = (0..100_000).map(|i| format!("{{\"n\":{i}}}")).collect();
    let long = format!("[{}]", items.join(","));
    let mut rt = run(app(&long), view);
    assert!(rows(&mut rt).len() < 60);
    tab_to(&mut rt, "Order");
    press(&mut rt, Key::End);
    assert!(has(&mut rt, "Item 99999: Object, 1"));
    assert!(rt.elements().len() < 800, "{}", rt.elements().len());
}

#[test]
fn jst022_a_text_that_would_stop_the_text_engine_is_shown_in_part() {
    let slow = "<-".repeat(200_000);
    let mut rt = run(app(&format!("{{\"{slow}\": \"{slow}\"}}")), view);
    assert_eq!(rows(&mut rt).len(), 2);
    // The whole text is still there to copy.
    let document = rt.state.state.tree().document();
    assert_eq!(document.shown(1).len(), slow.len());
}

#[test]
fn jst030_controls_stand_apart_and_a_story_exists() {
    let mut rt = run(app(ORDER), view);
    viewer::no_control_is_too_close(&mut rt);
}

#[test]
fn jj6_pictures() {
    viewer::pictures(
        "json-tree",
        "order",
        || app(ORDER),
        view,
        |rt| {
            let tree = rt.state.state.tree_mut();
            tree.open_levels(3);
            tree.search("salt");
        },
    );
}

#[test]
fn jst023_a_finger_is_enough_on_a_phone() {
    viewer::a_finger_is_enough(app(ORDER), view);
}
