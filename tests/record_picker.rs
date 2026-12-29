//! The list with columns to choose a record from (`record-picker`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use std::rc::Rc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{Record, RecordColumn, RecordList};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::messages::InputMessages;
use rune_kit_extended::view::patterns::{RecordDraft, RecordEvent, RecordPicker};
use serde_json::Value;

struct App {
    kit: Kit,
    list: Rc<RecordList>,
    draft: RecordDraft,
    chosen: Option<Id>,
    required: bool,
    enabled: bool,
    status: Option<&'static str>,
    events: Vec<RecordEvent>,
}

fn columns() -> Vec<RecordColumn> {
    vec![
        RecordColumn::new("Name").share(2.0),
        RecordColumn::new("City"),
        RecordColumn::new("Number").at_end(),
    ]
}

fn app(extra: usize) -> App {
    let mut records = vec![
        Record::new("a/1", ["Müller GmbH", "Köln", "4711"]),
        Record::new("b", ["Müller AG", "Bern", "4712"]),
        Record::new("c", ["Kölner Rad", "Bonn", "4713"]),
    ];
    records[2].disabled = true;
    records.extend((0..extra).map(|i| {
        Record::new(
            format!("x{i}"),
            [format!("Kunde {i}"), "Ulm".into(), i.to_string()],
        )
    }));
    App {
        kit: Kit::neutral(false),
        list: Rc::new(RecordList::new(columns(), records).unwrap()),
        draft: RecordDraft::default(),
        chosen: None,
        required: false,
        enabled: true,
        status: None,
        events: Vec::new(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let mut picker = RecordPicker::new("p", "Customer", &app.list, &app.draft)
        .chosen(app.chosen.as_ref())
        .status(app.status);
    if app.required {
        picker = picker.required();
    }
    if app.enabled {
        picker = picker.on_event(
            |app: &mut App| &mut app.draft,
            |app, event, _| {
                if let RecordEvent::Chose(id) = &event {
                    app.chosen.clone_from(id);
                }
                app.events.push(event);
            },
        );
    }
    let page = col()
        .w_full()
        .h_full()
        .padding(16.0)
        .fill(app.kit.c.bg_base)
        .child(picker.build(&app.kit, &mut layer));
    rune_kit::root(page, layer)
}

fn run_at(app: App, width: f32) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (width, 700.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn run(app: App) -> Runtime<App> {
    run_at(app, 700.0)
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    let mods = Mods::default();
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn type_text(rt: &mut Runtime<App>, text: &str) {
    for c in text.chars() {
        press(rt, Key::Text(c.to_string()));
    }
}

fn says(rt: &mut Runtime<App>, text: &str) -> bool {
    fn walk(value: &Value, text: &str) -> bool {
        let fields = ["name", "description", "value"];
        let own = |f: &&str| value[*f].as_str().is_some_and(|t| t.contains(text));
        let mut children = value["children"].as_array().into_iter().flatten();
        fields.iter().any(|f| own(&f)) || children.any(|c| walk(c, text))
    }
    let tree = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    walk(&tree, text)
}

fn focused(rt: &Runtime<App>) -> String {
    let elements = rt.elements();
    let at = elements.iter().find(|e| e.focused);
    at.map(|e| format!("{} {}", e.path, e.key.clone().unwrap_or_default()))
        .unwrap_or_default()
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    let elements = rt.elements();
    let at = elements.iter().find(|e| e.key.as_deref() == Some(key));
    at.unwrap_or_else(|| panic!("no {key}")).rect
}

fn shown(rt: &Runtime<App>) -> Vec<String> {
    let keys = rt.elements().into_iter().filter_map(|e| e.key);
    let mut keys: Vec<_> = keys.filter(|k| k.starts_with("p/record/")).collect();
    keys.dedup();
    keys
}

/// `RPJ1`: a customer is found by name and city and taken, all by keyboard.
#[test]
fn rpj1_a_record_is_found_by_two_values() {
    let mut rt = run(app(0));
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Enter);
    assert!(rt.state.draft.is_open());
    assert!(says(&mut rt, "3 of 3"));
    type_text(&mut rt, "müller köln");
    assert_eq!(rt.state.draft.query(), "müller köln");
    assert_eq!(shown(&rt), ["p/record/a%2F1"]);
    assert!(says(&mut rt, "City: Köln, Number: 4711"));
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.chosen, Some(Id::new("a/1")));
    assert!(!rt.state.draft.is_open());
    assert_eq!(rt.state.draft.query(), "");
    assert!(focused(&rt).contains("p-trigger"), "{}", focused(&rt));
    assert!(says(&mut rt, "Müller GmbH, Köln"));
}

/// `RPK-020`: the arrow keys move, Escape closes without a choice, a disabled record stays.
#[test]
fn rpk020_keys_move_and_escape_closes() {
    let mut rt = run(app(200));
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.chosen, None, "it is disabled");
    assert!(rt.state.draft.is_open());
    for _ in 0..10 {
        press(&mut rt, Key::PageDown);
    }
    let rows = shown(&rt);
    assert!(
        rows.len() < 40,
        "only rows in view are built: {}",
        rows.len()
    );
    assert!(rows.contains(&"p/record/x69".into()), "{rows:?}");
    press(&mut rt, Key::Escape);
    assert!(!rt.state.draft.is_open());
    assert_eq!(rt.state.chosen, None);
    assert!(focused(&rt).contains("p-trigger"), "{}", focused(&rt));
}

/// `RPK-021`: pointer, and taking the choice back if the field is not required.
#[test]
fn rpk021_pointer_and_clearing() {
    let mut rt = run(app(0));
    let trigger = "p-value-trigger";
    click(&mut rt, trigger);
    click(&mut rt, "p/record/c");
    assert_eq!(rt.state.chosen, None);
    click(&mut rt, "p/record/b");
    assert_eq!(rt.state.chosen, Some(Id::new("b")));
    click(&mut rt, trigger);
    click(&mut rt, "p/record/b");
    let chose = |e: &&RecordEvent| matches!(e, RecordEvent::Chose(_));
    assert_eq!(rt.state.events.iter().filter(chose).count(), 1);
    click(&mut rt, "p/clear");
    assert_eq!(rt.state.chosen, None);
    let mut own = app(0);
    own.required = true;
    own.chosen = Some(Id::new("b"));
    let rt = run(own);
    assert!(
        rt.elements()
            .iter()
            .all(|e| e.key.as_deref() != Some("p/clear"))
    );
}

/// `RPK-022`: the host searches itself and says how it goes.
#[test]
fn rpk022_the_host_searches() {
    let mut rt = run(app(0));
    click(&mut rt, "p-value-trigger");
    type_text(&mut rt, "z");
    assert_eq!(rt.state.events, [RecordEvent::Searched("z".into())]);
    assert!(says(&mut rt, "Nothing found"));
    rt.state.status = Some("Searching…");
    settle(&mut rt);
    assert!(says(&mut rt, "Searching…"));
    let found = vec![Record::new("z", ["Zander", "Kiel", "9"])];
    let found = RecordList::new(columns(), found)
        .unwrap()
        .found_by_host(500);
    rt.state.list = Rc::new(found);
    rt.state.status = None;
    settle(&mut rt);
    assert!(says(&mut rt, "1 of 500"));
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.chosen, Some(Id::new("z")));
}

/// `RPK-023`: on a phone the values stack, the list stays in the window and rows can be touched.
#[test]
fn rpk023_on_a_phone() {
    let mut own = app(0);
    own.kit = Kit::neutral(false)
        .with_touch_controls(true)
        .with_ext(InputMessages::german());
    let mut rt = run_at(own, 300.0);
    click(&mut rt, "p-value-trigger");
    let [x, _, w, h] = rect(&rt, "p/record/b");
    assert!(x >= 0.0 && x + w <= 300.0 && h >= 44.0, "{x} {w} {h}");
    assert!(says(&mut rt, "3 von 3"));
    let mut wide = run(app(0));
    click(&mut wide, "p-value-trigger");
    let [x, _, w, _] = rect(&wide, "p/record/b");
    assert!(x >= 0.0 && x + w <= 700.0);
}

/// `RPK-024`: without a handler nothing opens.
#[test]
fn rpk024_without_a_handler() {
    let mut own = app(0);
    own.enabled = false;
    let mut rt = run(own);
    click(&mut rt, "p-value-trigger");
    assert!(shown(&rt).is_empty());
    assert!(!format!("{:?}", rt.state.draft).contains("open: true"));
}
