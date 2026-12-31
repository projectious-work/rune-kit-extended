//! A form with rows that the user adds, removes and orders (`form-groups`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{
    FieldKind, FieldSpec, FieldValue, FormEvent, FormOutput, FormState, GroupSpec, ROW_LIMIT, Rule,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::messages::InputMessages;
use rune_kit_extended::view::patterns::{Form, FormEdits};
use serde_json::Value;

struct App {
    kit: Kit,
    form: FormState,
    edits: FormEdits,
    enabled: bool,
    outputs: Vec<FormOutput>,
}

fn app(min: usize, max: usize) -> App {
    let field = |id: &str, label: &str, kind| FieldSpec::new(id, label, kind);
    let lines = GroupSpec::new(
        "lines",
        "Invoice lines",
        "Line",
        vec![
            field("what", "Description", FieldKind::Text).rule(Rule::Required),
            field("day", "Delivered on", FieldKind::Date),
        ],
    );
    let parts = vec![
        field("to", "Customer", FieldKind::Text).into(),
        lines.rows(min, max).into(),
    ];
    let form = FormState::with_parts(parts).unwrap();
    App {
        kit: Kit::neutral(false),
        edits: FormEdits::new(&form),
        form,
        enabled: true,
        outputs: Vec::new(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let mut form = Form::new("f", &app.form, &app.edits);
    if app.enabled {
        form = form.on_event(
            |app: &mut App| &mut app.edits,
            |app, event, _| {
                let outputs = app.form.apply(event);
                app.outputs.extend(outputs);
            },
        );
    }
    let page = col()
        .w_full()
        .h_full()
        .padding(16.0)
        .fill(app.kit.c.bg_base)
        .child(form.build_in(&app.kit, &mut layer));
    rune_kit::root(page, layer)
}

fn run_at(app: App, width: f32) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (width, 1200.0), Env::new(false, 1.0));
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
        fields.iter().any(own) || children.any(|c| walk(c, text))
    }
    let tree = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    walk(&tree, text)
}

fn focused(rt: &Runtime<App>) -> String {
    let elements = rt.elements();
    let at = elements.iter().find(|e| e.focused);
    at.map(|e| match e.key.as_deref() {
        // Rune Kit names the inside of a text field so.
        None | Some("input") => e.path.clone(),
        Some(key) => key.to_owned(),
    })
    .unwrap_or_default()
}

fn rows(rt: &Runtime<App>) -> Vec<u64> {
    rt.state.form.group("lines").unwrap().rows().to_vec()
}

fn place(rt: &Runtime<App>, key: &str) -> (f32, f32, f32, f32) {
    let elements = rt.elements();
    let at = elements.iter().find(|e| e.key.as_deref() == Some(key));
    let [x, y, w, h] = at.unwrap_or_else(|| panic!("no {key}")).rect;
    (x, y, w, h)
}

/// `FJ1`: an invoice with two lines is filled by keyboard and submitted.
#[test]
fn fj1_rows_are_filled_by_keyboard() {
    let mut rt = run(app(0, 9));
    assert!(says(&mut rt, "Invoice lines"));
    click(&mut rt, "f/group/lines/add");
    assert_eq!(rows(&rt), [1]);
    assert!(
        focused(&rt).contains("lines%252F1%252Fwhat"),
        "{}",
        focused(&rt)
    );
    type_text(&mut rt, "Bolts");
    press(&mut rt, Key::Tab);
    type_text(&mut rt, "20261229");
    for _ in 0..2 {
        press(&mut rt, Key::Tab);
    }
    assert_eq!(focused(&rt), "f/group/lines/add");
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "Nuts");
    click(&mut rt, "f/submit");
    assert!(matches!(
        rt.state.outputs.last(),
        Some(FormOutput::Submitted(_))
    ));
    let values = rt.state.form.row_values("lines");
    let text = |value: &str| FieldValue::Text(value.into());
    assert_eq!(values[0][0], (Id::new("what"), text("Bolts")));
    assert_eq!(values[0][1], (Id::new("day"), text("2026-12-29")));
    assert_eq!(values[1][0], (Id::new("what"), text("Nuts")));
}

/// `FGR-020`: moving keeps the focus on the row, and at the end it goes to the button back.
#[test]
fn fgr020_moving_keeps_the_focus_and_the_text() {
    let mut rt = run(app(3, 9));
    click(&mut rt, "f/field/lines%2F1%2Fwhat/input");
    type_text(&mut rt, "Bolts");
    let before = place(&rt, "f/field/lines%2F1%2Fwhat/input");
    click(&mut rt, "f/group/lines/row/1/down");
    assert_eq!(rows(&rt), [2, 1, 3]);
    assert_eq!(focused(&rt), "f/group/lines/row/1/down");
    press(&mut rt, Key::Enter);
    assert_eq!(rows(&rt), [2, 3, 1]);
    assert_eq!(focused(&rt), "f/group/lines/row/1/up");
    let after = place(&rt, "f/field/lines%2F1%2Fwhat/input");
    assert!(after.1 > before.1);
    let value = rt.state.form.field("lines/1/what").unwrap().value();
    assert_eq!(*value, FieldValue::Text("Bolts".into()));
    click(&mut rt, "f/group/lines/row/1/down");
    assert_eq!(rows(&rt), [2, 3, 1], "the last row has no place below");
}

/// `FGR-021`: after a removal the focus is on the next row, then on the button that adds.
#[test]
fn fgr021_removing_moves_the_focus() {
    let mut rt = run(app(0, 9));
    for _ in 0..3 {
        click(&mut rt, "f/group/lines/add");
    }
    click(&mut rt, "f/group/lines/row/2/remove");
    assert_eq!(focused(&rt), "f/group/lines/row/3/remove");
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&rt), "f/group/lines/row/1/remove");
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&rt), "f/group/lines/add");
    assert!(rows(&rt).is_empty());
    assert!(says(&mut rt, "No entries yet"));
}

/// `FGR-022`: the limits show, and the edits of a removed row are gone.
#[test]
fn fgr022_limits_and_edits() {
    let mut rt = run(app(1, 2));
    click(&mut rt, "f/group/lines/row/1/remove");
    assert_eq!(rows(&rt), [1]);
    click(&mut rt, "f/group/lines/add");
    assert!(says(&mut rt, "No more than 2 entries"));
    click(&mut rt, "f/group/lines/add");
    assert_eq!(rows(&rt), [1, 2]);
    type_text(&mut rt, "secret");
    click(&mut rt, "f/group/lines/row/2/remove");
    let app = &mut rt.state;
    app.edits.sync(&app.form);
    let edits = format!("{:?}", app.edits);
    assert!(!edits.contains("lines/2"), "{edits}");
}

/// `FGR-023`: an error in a row gets the focus, and the row carries its name.
#[test]
fn fgr023_an_error_in_a_row_gets_the_focus() {
    let mut rt = run(app(2, 9));
    click(&mut rt, "f/field/lines%2F1%2Fwhat/input");
    type_text(&mut rt, "Bolts");
    press(&mut rt, Key::Enter);
    assert!(focused(&rt).contains("lines%252F2%252Fwhat"));
    assert!(says(&mut rt, "Line 2"));
    assert!(says(&mut rt, "Remove Line 2"));
}

/// `FGR-024`: beside each other on a wide page, below each other on a phone, inside the page.
#[test]
fn fgr024_fields_wrap_on_a_phone() {
    let fields = ["f/field/lines%2F1%2Fwhat", "f/field/lines%2F1%2Fday"];
    let wide = run(app(1, 9));
    let [a, b] = fields.map(|f| place(&wide, f));
    assert!(b.0 > a.0 && (a.1 - b.1).abs() < 1.0, "{a:?} {b:?}");
    let mut touch = app(1, 9);
    touch.kit = Kit::neutral(false).with_touch_controls(true);
    let narrow = run_at(touch, 390.0);
    let [a, b] = fields.map(|f| place(&narrow, f));
    assert!(b.1 > a.1 && a.0 + a.2 <= 390.0, "{a:?} {b:?}");
    for button in ["up", "down", "remove"] {
        let at = place(&narrow, &format!("f/group/lines/row/1/{button}"));
        assert!(at.2 >= 44.0 && at.3 >= 44.0, "{button} {at:?}");
    }
}

/// `FGR-025`: a form without a handler takes nothing, and the texts can be German.
#[test]
fn fgr025_without_a_handler_and_in_german() {
    let mut own = app(1, 9);
    own.enabled = false;
    own.kit = Kit::neutral(false).with_ext(InputMessages::german());
    let mut rt = run(own);
    for button in ["add", "row/1/remove", "row/1/down"] {
        click(&mut rt, &format!("f/group/lines/{button}"));
    }
    assert_eq!(rows(&rt), [1]);
    assert!(says(&mut rt, "Line hinzufügen"));
    let event = FormEvent::RowAdded(Id::new("lines"));
    rt.state.form.apply(event);
    settle(&mut rt);
    assert!(says(&mut rt, "Line 2 nach oben"));
}

/// `FGR-009`: a key is applied in far less than a picture takes, here in a debug build.
#[test]
#[allow(clippy::disallowed_methods, reason = "the test measures the time")]
fn fgr009_the_most_rows_stay_quick() {
    let mut form = app(ROW_LIMIT, ROW_LIMIT).form;
    let last = Id::new(format!("lines/{ROW_LIMIT}/what"));
    let value = FieldValue::Text("Bolts".into());
    let start = std::time::Instant::now();
    let _ = form.apply(FormEvent::Changed(last.clone(), value.clone()));
    assert!(start.elapsed().as_millis() < 50);
    assert_eq!(
        form.field(last.as_str()).map(|f| f.value().clone()),
        Some(value)
    );
}
