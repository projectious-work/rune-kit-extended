//! Changing structured data in its tree (`json-tree@v2`), without a window.

#![allow(clippy::unwrap_used)]
#![cfg(feature = "viewers")]

#[path = "support/viewer.rs"]
mod viewer;

use rune_kit_extended::model::viewers::{JsonDocument, JsonKind, JsonLimits};
use rune_kit_extended::rune::{Cx, El, Key, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::viewers::{JsonTreeEvent, JsonTreeState, JsonTreeView};
use viewer::{click, focused, has, letters, nodes, press, press_with, rect, run, settle};

struct App {
    kit: Kit,
    size: (f32, f32),
    state: JsonTreeState,
    locked: bool,
    /// Whether the host takes the changes.
    takes: bool,
    events: usize,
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
  "customer": {"name": "Hill Bakery", "vip": true},
  "lines": [
    {"item": "Flour", "amount": 12.50},
    {"item": "Salt", "amount": 0.80}
  ],
  "note": null
}"#;

fn app(text: &str) -> App {
    let document = JsonDocument::parse(text, &JsonLimits::default()).unwrap();
    App {
        kit: Kit::neutral(false),
        size: (720.0, 560.0),
        state: JsonTreeState::new(document),
        locked: false,
        takes: true,
        events: 0,
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let tree = JsonTreeView::new(
        "j",
        "Order",
        |app: &App| &app.state,
        |app: &mut App| &mut app.state,
    )
    .on_edit(|app: &mut App, event: JsonTreeEvent, _| {
        app.events += 1;
        if app.takes {
            app.state.take(&event);
        }
    })
    .locked(app.locked)
    .build_in(app, &app.kit, &mut layer);
    viewer::page(&app.kit, app.size, tree, layer)
}

fn source(rt: &Runtime<App>) -> String {
    rt.state.state.tree().document().source().to_owned()
}

fn path(rt: &Runtime<App>) -> String {
    let tree = rt.state.state.tree();
    tree.document().path(tree.row(tree.cursor()).unwrap().value)
}

/// Makes the value at a path the current row, with the focus on the tree.
fn go(rt: &mut Runtime<App>, to: &str) {
    let tree = rt.state.state.tree_mut();
    tree.open_levels(usize::MAX);
    let count = tree.len();
    let at = (0..count).find(|at| {
        let value = tree.row(*at).unwrap().value;
        tree.document().path(value) == to
    });
    tree.move_to(at.unwrap_or_else(|| panic!("{to} is not there")));
    settle(rt);
    if focused(rt) != "Order" {
        viewer::tab_to(rt, "Order");
    }
}

fn ctrl() -> Mods {
    Mods {
        ctrl: true,
        ..Mods::default()
    }
}

fn alt() -> Mods {
    Mods {
        alt: true,
        ..Mods::default()
    }
}

fn text(letter: &str) -> Key {
    Key::Text(letter.into())
}

fn status(rt: &mut Runtime<App>) -> Option<String> {
    rt.find("j/status")?;
    let found = nodes(rt).into_iter().find(|n| n["role"] == "status");
    found.map(|n| n["name"].as_str().unwrap_or("").to_owned())
}

#[test]
fn je1_a_value_changes_in_its_row() {
    let mut rt = run(app(ORDER), view);
    go(&mut rt, "$.lines[0].amount");
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&mut rt), "Value of amount");
    // All of it is selected, so typing replaces it.
    letters(&mut rt, "13.");
    press(&mut rt, Key::Enter);
    assert!(status(&mut rt).unwrap().starts_with("This is no number"));
    assert_eq!(rt.state.events, 0);
    letters(&mut rt, "70");
    assert_eq!(status(&mut rt), None);
    press(&mut rt, Key::Enter);
    assert_eq!(source(&rt), ORDER.replace("12.50", "13.70"));
    assert_eq!((focused(&mut rt).as_str(), rt.state.events), ("Order", 1));
    press_with(&mut rt, text("z"), ctrl());
    assert_eq!(source(&rt), ORDER);
    assert_eq!(path(&rt), "$.lines[0].amount");
    press_with(&mut rt, text("y"), ctrl());
    assert_eq!(source(&rt), ORDER.replace("12.50", "13.70"));
    press_with(&mut rt, text("y"), ctrl());
    assert_eq!(rt.state.events, 3, "nothing is left to redo");
}

#[test]
fn je2_escape_leaves_and_true_and_false_flip() {
    let mut rt = run(app(ORDER), view);
    go(&mut rt, "$.customer.name");
    press(&mut rt, Key::Enter);
    letters(&mut rt, "x");
    press(&mut rt, Key::Escape);
    assert_eq!((source(&rt).as_str(), rt.state.events), (ORDER, 0));
    assert_eq!(focused(&mut rt), "Order");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events, 0, "the same text is no change");
    go(&mut rt, "$.customer.vip");
    press(&mut rt, Key::Enter);
    assert_eq!(source(&rt), ORDER.replace("true", "false"));
}

#[test]
fn je3_a_name_changes_and_has_to_be_free() {
    let mut rt = run(app(ORDER), view);
    go(&mut rt, "$.order");
    press(&mut rt, Key::Function(2));
    assert_eq!(focused(&mut rt), "Name");
    letters(&mut rt, "note");
    press(&mut rt, Key::Tab);
    assert_eq!(
        status(&mut rt).as_deref(),
        Some("Another entry has this name.")
    );
    letters(&mut rt, "s");
    press(&mut rt, Key::Tab);
    assert_eq!(source(&rt), ORDER.replace("\"order\"", "\"notes\""));
    go(&mut rt, "$.lines[0]");
    press(&mut rt, Key::Function(2));
    assert_eq!(focused(&mut rt), "Order", "a place has no name");
}

#[test]
fn je4_a_new_entry_asks_for_its_name_and_its_value() {
    let mut rt = run(app(ORDER), view);
    go(&mut rt, "$.customer");
    press(&mut rt, Key::Insert);
    assert_eq!(path(&rt), "$.customer['name 2']");
    assert_eq!(focused(&mut rt), "Name");
    letters(&mut rt, "city");
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&mut rt), "Value of city");
    letters(&mut rt, "Ulm");
    press(&mut rt, Key::Tab);
    let new = ORDER.replace("\"vip\": true", "\"vip\": true, \"city\": \"Ulm\"");
    assert_eq!(source(&rt), new);
    // In a list the value comes at once, and below an entry that holds nothing.
    let mut rt = run(app("[1, 2]"), view);
    go(&mut rt, "$[0]");
    press_with(&mut rt, Key::Enter, ctrl());
    assert_eq!(source(&rt), "[1, \"\", 2]");
    letters(&mut rt, "a");
    press(&mut rt, Key::Enter);
    assert_eq!(source(&rt), "[1, \"a\", 2]");
}

#[test]
fn je5_entries_go_double_and_move_by_keys() {
    let mut rt = run(app("{\"a\": [1, 2], \"b\": 3, \"c\": {}}"), view);
    go(&mut rt, "$.b");
    press_with(&mut rt, text("d"), ctrl());
    assert_eq!(
        source(&rt),
        "{\"a\": [1, 2], \"b\": 3, \"b 2\": 3, \"c\": {}}"
    );
    press(&mut rt, Key::Delete);
    assert_eq!(path(&rt), "$.c");
    go(&mut rt, "$.b");
    press_with(&mut rt, Key::Right, alt());
    assert_eq!(source(&rt), "{\"a\": [1, 2, 3], \"c\": {}}");
    assert_eq!(path(&rt), "$.a[2]");
    press_with(&mut rt, Key::Up, alt());
    press_with(&mut rt, Key::Up, alt());
    press_with(&mut rt, Key::Up, alt());
    assert_eq!(source(&rt), "{\"a\": [3, 1, 2], \"c\": {}}");
    press_with(&mut rt, Key::Down, alt());
    press_with(&mut rt, Key::Left, alt());
    assert_eq!(source(&rt), "{\"a\": [1, 2], \"name\": 3, \"c\": {}}");
    go(&mut rt, "$");
    let events = rt.state.events;
    for key in [Key::Delete, Key::Backspace, Key::Function(2)] {
        press(&mut rt, key);
    }
    press_with(&mut rt, text("d"), ctrl());
    assert_eq!(rt.state.events, events);
}

#[test]
fn je6_the_menu_of_a_row_has_everything() {
    let mut rt = run(app(ORDER), view);
    go(&mut rt, "$.order");
    click(&mut rt, "j/more");
    for part in [
        "edit-value",
        "edit-name",
        "add-inside",
        "add-below",
        "duplicate",
        "kind",
        "move-up",
        "move-down",
        "move-out",
        "move-in",
        "copy",
        "copy-path",
        "remove",
    ] {
        assert!(rt.find(&format!("j/menu/{part}")).is_some(), "{part}");
    }
    click(&mut rt, "j/menu/kind");
    click(&mut rt, "j/menu/kind/text");
    assert_eq!(source(&rt), ORDER.replace("2048", "\"2048\""));
    assert_eq!(rt.find("j/menu/copy"), None, "the menu closed");
    assert_eq!(focused(&mut rt), "Order");
    click(&mut rt, "j/more");
    click(&mut rt, "j/menu/edit-value");
    assert_eq!(focused(&mut rt), "Value of order");
    press(&mut rt, Key::Escape);
    // Nothing has no field, but a menu with the kinds.
    go(&mut rt, "$.note");
    press(&mut rt, Key::Enter);
    assert!(rt.find("j/menu/kind").is_some());
    press(&mut rt, Key::Escape);
    assert_eq!(rt.find("j/menu/kind"), None);
    press_with(
        &mut rt,
        Key::Function(10),
        Mods {
            shift: true,
            ..Mods::default()
        },
    );
    assert!(rt.find("j/menu/kind").is_some());
}

#[test]
fn je7_two_presses_open_the_field_under_the_pointer() {
    let mut rt = run(app(ORDER), view);
    let twice = |rt: &mut Runtime<App>, key: &str| {
        rt.click(key);
        rt.click(key);
        settle(rt);
    };
    twice(&mut rt, "j/text/1");
    assert_eq!(focused(&mut rt), "Value of order");
    letters(&mut rt, "7");
    // A press elsewhere takes what the field holds.
    click(&mut rt, "j/value/2");
    assert_eq!(source(&rt), ORDER.replace("2048", "7"));
    let open = rt.state.state.tree().len();
    twice(&mut rt, "j/name/2");
    assert_eq!(focused(&mut rt), "Name");
    assert_eq!(rt.state.state.tree().len(), open);
    press(&mut rt, Key::Escape);
}

#[test]
fn je8_a_long_text_opens_in_the_dialog() {
    let mut rt = run(app("{\"a\": \"one\\ntwo\"}"), view);
    go(&mut rt, "$.a");
    press(&mut rt, Key::Enter);
    assert!(rt.find("j/long").is_some());
    letters(&mut rt, "new");
    press(&mut rt, Key::Enter);
    letters(&mut rt, "text");
    assert_eq!(rt.state.events, 0);
    click(&mut rt, "j/long/save");
    assert_eq!(source(&rt), "{\"a\": \"new\\ntext\"}");
    assert_eq!(rt.find("j/long"), None);
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Escape);
    assert_eq!(rt.find("j/long"), None);
    assert_eq!(rt.state.events, 1);
}

#[test]
fn je9_a_locked_tree_says_why() {
    let mut rt = run(app(ORDER), view);
    go(&mut rt, "$.order");
    press(&mut rt, Key::Enter);
    rt.state.locked = true;
    settle(&mut rt);
    assert_eq!(rt.find("j/field"), None);
    assert!(status(&mut rt).unwrap().starts_with("The text has"));
    rt.state.locked = false;
    settle(&mut rt);
    assert_eq!(rt.find("j/field"), None, "it does not come back");
    rt.state.locked = true;
    go(&mut rt, "$.customer.name");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Delete);
    assert_eq!(rt.state.events, 0);
    press(&mut rt, Key::Up);
    assert_eq!(path(&rt), "$.customer");
}

#[test]
fn je10_a_host_that_refuses_keeps_its_data() {
    let mut rt = run(app(ORDER), view);
    rt.state.takes = false;
    go(&mut rt, "$.customer");
    press(&mut rt, Key::Insert);
    assert_eq!((rt.state.events, source(&rt).as_str()), (1, ORDER));
    assert_eq!(rt.find("j/field"), None);
}

/// Drags one row over another, down to a share of its height.
fn drag(rt: &mut Runtime<App>, from: usize, to: usize, share: f32) {
    let (x, y) = rt.find(&format!("j/name/{from}")).unwrap();
    let [left, top, _, high] = rect(rt, &format!("j/value/{to}"));
    rt.pointer_down(x, y);
    rt.pointer_move(x + 9.0, y + 9.0);
    settle(rt);
    rt.pointer_move(left + 90.0, top + high * share);
    settle(rt);
}

#[test]
fn je11_the_mouse_drags_an_entry() {
    let mut rt = run(app("{\"a\": [1, 2], \"b\": 3, \"c\": {}}"), view);
    let count = rt.state.state.tree().document().len();
    assert_eq!(count, 6);
    drag(&mut rt, 4, 1, 0.5);
    assert!(rt.find("j/drop/inside/1").is_some());
    assert!(rt.find("j/drag").is_some() || has(&mut rt, "b"));
    let [left, top, _, _] = rect(&rt, "j/value/1");
    rt.pointer_up(left + 90.0, top + 12.0);
    settle(&mut rt);
    assert_eq!(source(&rt), "{\"a\": [1, 2, 3], \"c\": {}}");
    // Not into itself.
    let events = rt.state.events;
    drag(&mut rt, 1, 2, 0.1);
    assert_eq!(rt.find("j/drop/before/2"), None);
    press(&mut rt, Key::Escape);
    rt.pointer_up(0.0, 0.0);
    settle(&mut rt);
    assert_eq!(rt.state.events, events);
}

#[test]
fn je12_a_finger_is_enough() {
    viewer::a_finger_is_enough(app(ORDER), view);
    let mut rt = run(app(ORDER), view);
    viewer::no_control_is_too_close(&mut rt);
}

#[test]
fn je13_undo_goes_back_step_by_step() {
    let mut state = app("[0]").state;
    for _ in 0..120 {
        let document = state.tree().document();
        let text = format!("{}", document.raw(1).parse::<u32>().unwrap() + 1);
        let change = rune_kit_extended::model::viewers::JsonChange::Value { value: 1, text };
        let edit = document.change(&change, &JsonLimits::default()).unwrap();
        assert!(state.take(&JsonTreeEvent::Edit(edit.clone())));
        assert!(!state.take(&JsonTreeEvent::Edit(edit)), "nothing changes");
    }
    assert_eq!(state.steps(), [100, 0]);
    while state.take(&JsonTreeEvent::Undo) {}
    assert_eq!(state.tree().document().source(), "[20]");
    assert_eq!(state.steps(), [0, 100]);
    assert!(state.take(&JsonTreeEvent::Redo));
    state.show(JsonDocument::parse("{}", &JsonLimits::default()).unwrap());
    assert_eq!(state.steps(), [0, 0]);
    assert_eq!(state.tree().document().kind(0), Some(JsonKind::Object));
}

#[test]
fn je14_pictures() {
    let wide = |rt: &mut Runtime<App>| go(rt, "$.lines[0].item");
    viewer::pictures("json-edit", "rows", || app(ORDER), view, wide);
    viewer::pictures(
        "json-edit",
        "field",
        || app(ORDER),
        view,
        |rt| {
            go(rt, "$.lines[0].amount");
            press(rt, Key::Enter);
            letters(rt, "12.");
            press(rt, Key::Enter);
        },
    );
    viewer::pictures(
        "json-edit",
        "menu",
        || app(ORDER),
        view,
        |rt| {
            go(rt, "$.customer.name");
            click(rt, "j/more");
        },
    );
    viewer::pictures(
        "json-edit",
        "drag",
        || app(ORDER),
        view,
        |rt| {
            go(rt, "$.order");
            drag(rt, 1, 4, 0.1);
        },
    );
    let long = || app("{\"text\": \"First line\\nSecond line\"}");
    viewer::pictures("json-edit", "dialog", long, view, |rt| {
        go(rt, "$.text");
        press(rt, Key::Enter);
    });
}

fn many() -> App {
    let entries: Vec<String> = (0..300).map(|at| format!("\"n{at}\": {at}")).collect();
    app(&format!("{{{}}}", entries.join(", ")))
}

#[test]
fn je15_a_drag_scrolls_at_the_edge() {
    let mut rt = run(many(), view);
    let [x, y, _, h] = rect(&rt, "j/tree");
    let (from, at) = rt.find("j/name/1").unwrap();
    rt.pointer_down(from, at);
    rt.pointer_move(from + 9.0, at + 9.0);
    settle(&mut rt);
    rt.pointer_move(x + 90.0, y + h - 6.0);
    for _ in 0..400 {
        rt.frame(1.0 / 30.0);
    }
    assert!(rt.find("j/value/300").is_some(), "the end is reached");
    rt.pointer_up(x + 90.0, y + h - 6.0);
    settle(&mut rt);
    assert_eq!(rt.state.events, 1);
    let after = source(&rt);
    assert!(after.starts_with("{\"n1\": 1, \"n2\""), "{}", &after[..40]);
    assert!(
        after.find("\"n0\":") > after.find("\"n290\":"),
        "it is far down"
    );
}

#[test]
fn je16_a_field_out_of_view_keeps_its_text() {
    let mut rt = run(many(), view);
    go(&mut rt, "$.n1");
    press(&mut rt, Key::Enter);
    letters(&mut rt, "77");
    let [x, y, _, _] = rect(&rt, "j/tree");
    rt.wheel(x + 200.0, y + 200.0, -4_000.0);
    settle(&mut rt);
    settle(&mut rt);
    assert_eq!(rt.find("j/field"), None, "the row is out of view");
    assert_eq!(rt.state.events, 0);
    rt.wheel(x + 200.0, y + 200.0, 9_000.0);
    settle(&mut rt);
    settle(&mut rt);
    assert!(rt.find("j/field").is_some());
    letters(&mut rt, "8");
    press(&mut rt, Key::Enter);
    assert!(
        source(&rt).contains("\"n1\": 778"),
        "{}",
        &source(&rt)[..40]
    );
}

const FEW: &str = r#"{"a": 1, "b": 2, "c": null, "d": {"x": 5}, "e": 6}"#;

/// A field with a change in it, at the first entry.
fn typed() -> Runtime<App> {
    let mut rt = run(app(FEW), view);
    go(&mut rt, "$.a");
    press(&mut rt, Key::Enter);
    letters(&mut rt, "77");
    rt
}

/// `JST-064`: what the field holds is taken first, and then the press does what it does.
#[test]
fn je17_a_press_elsewhere_comes_after_the_edit() {
    let mut rt = typed();
    click(&mut rt, "j/name/2");
    assert_eq!((path(&rt).as_str(), rt.state.events), ("$.b", 1));
    press(&mut rt, Key::Delete);
    assert!(
        source(&rt).starts_with("{\"a\": 77, \"c\""),
        "{}",
        source(&rt)
    );

    let mut rt = typed();
    let [x, y, _, high] = rect(&rt, "j/value/2");
    rt.secondary_down(x + 90.0, y + high / 2.0);
    rt.secondary_up(x + 90.0, y + high / 2.0);
    settle(&mut rt);
    assert_eq!((path(&rt).as_str(), rt.state.events), ("$.b", 1));
    assert!(rt.find("j/menu/remove").is_some());

    let mut rt = typed();
    drag(&mut rt, 2, 6, 0.9);
    let [x, y, _, high] = rect(&rt, "j/value/6");
    rt.pointer_up(x + 90.0, y + high * 0.9);
    settle(&mut rt);
    assert_eq!(rt.state.events, 2);
    assert!(
        source(&rt).starts_with("{\"a\": 77, \"c\""),
        "{}",
        source(&rt)
    );
    assert!(source(&rt).contains("\"b\": 2"));

    let mut rt = typed();
    click(&mut rt, "j/value/4");
    assert_eq!((path(&rt).as_str(), rt.state.events), ("$.d", 1));
}

/// A press elsewhere takes the field also while its row is out of view, and keys go to the tree then.
#[test]
fn je18_a_field_out_of_view_ends_with_a_press_elsewhere() {
    for search in [false, true] {
        let mut rt = run(many(), view);
        go(&mut rt, "$.n1");
        press(&mut rt, Key::Enter);
        letters(&mut rt, "77");
        let [x, y, _, _] = rect(&rt, "j/tree");
        rt.wheel(x + 200.0, y + 200.0, -4_000.0);
        settle(&mut rt);
        settle(&mut rt);
        assert_eq!(rt.find("j/field"), None);
        if search {
            click(&mut rt, "j/search");
            assert_eq!(rt.state.events, 1);
            continue;
        }
        rt.pointer_down(x + 200.0, y + 200.0);
        rt.pointer_up(x + 200.0, y + 200.0);
        settle(&mut rt);
        assert_eq!(rt.state.events, 1);
        assert!(source(&rt).contains("\"n1\": 77,"));
        let here = path(&rt);
        assert_ne!(here, "$.n1");
        press(&mut rt, Key::Down);
        assert_ne!(path(&rt), here);
        press(&mut rt, Key::Delete);
        assert_eq!(rt.state.events, 2);
    }
}
