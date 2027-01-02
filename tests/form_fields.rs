//! The fields for several lines, a list that opens and a date (`forms-and-validation@v2`), without
//! a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{
    ChoiceOption, FieldError, FieldKind, FieldSpec, FieldValue, FormEvent, FormOutput, FormState,
    Rule,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, el};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::messages::{DateStyle, InputMessages};
use rune_kit_extended::view::patterns::{Form, FormEdits};
use serde_json::Value;

struct App {
    kit: Kit,
    form: FormState,
    edits: FormEdits,
    enabled: bool,
    events: Vec<FormEvent>,
    outputs: Vec<FormOutput>,
}

fn option(id: &str, label: &str) -> ChoiceOption {
    ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    }
}

fn countries() -> FieldKind {
    FieldKind::List(vec![
        option("at", "Austria"),
        option("ch", "Switzerland"),
        option("de/by", "Bavaria"),
    ])
}

fn app(required: bool) -> App {
    let field = |id: &str, label: &str, kind| {
        let spec = FieldSpec::new(id, label, kind);
        if required {
            spec.rule(Rule::Required)
        } else {
            spec
        }
    };
    let form = FormState::new(vec![
        field("start", "Start", FieldKind::Date),
        field("country", "Country", countries()),
        field("note", "Note", FieldKind::Lines),
    ])
    .unwrap();
    App {
        kit: Kit::neutral(false),
        edits: FormEdits::new(&form),
        form,
        enabled: true,
        events: Vec::new(),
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
                app.events.push(event.clone());
                let outputs = app.form.apply(event);
                app.outputs.extend(outputs);
            },
        );
    }
    let page = col()
        .size(600.0, 700.0)
        .padding(16.0)
        .fill(app.kit.c.bg_base)
        .child(el().size(10.0, 10.0).focusable(true).key("before"))
        .child(form.build_in(&app.kit, &mut layer));
    rune_kit::root(page, layer)
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (600.0, 700.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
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

fn nodes(rt: &mut Runtime<App>) -> Vec<Value> {
    fn walk(value: &Value, out: &mut Vec<Value>) {
        out.push(value.clone());
        for child in value["children"].as_array().into_iter().flatten() {
            walk(child, out);
        }
    }
    let tree = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, &mut out);
    out
}

fn says(rt: &mut Runtime<App>, text: &str) -> bool {
    nodes(rt).iter().any(|n| {
        ["name", "description", "value"]
            .iter()
            .any(|f| n[f].as_str().is_some_and(|t| t.contains(text)))
    })
}

fn focused(rt: &Runtime<App>) -> String {
    let elements = rt.elements();
    let at = elements.iter().find(|e| e.focused);
    at.map(|e| e.key.clone().unwrap_or_else(|| e.path.clone()))
        .unwrap_or_default()
}

fn value(rt: &Runtime<App>, id: &str) -> FieldValue {
    rt.state.form.field(id).unwrap().value().clone()
}

fn text(value: &str) -> FieldValue {
    FieldValue::Text(value.into())
}

fn chosen(id: &str) -> FieldValue {
    FieldValue::Choice(Some(Id::new(id)))
}

fn error(rt: &Runtime<App>, id: &str) -> Option<FieldError> {
    rt.state.form.shown_error(id)
}

fn tab(rt: &mut Runtime<App>, times: usize) {
    for _ in 0..times {
        press(rt, Key::Tab);
    }
}

#[test]
fn fj6_a_form_with_the_new_fields_is_filled_by_keyboard() {
    let mut rt = run(app(true));
    click(&mut rt, "f/submit");
    assert_eq!(
        focused(&rt),
        "f/field/start/date-year",
        "the first invalid field"
    );
    type_text(&mut rt, "20261229");
    assert_eq!(value(&rt, "start"), text("2026-12-29"));
    tab(&mut rt, 2);
    assert_eq!(focused(&rt), "f/field/country/list-trigger");
    assert_eq!(
        rt.state.events.last(),
        Some(&FormEvent::Left(Id::new("start")))
    );
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_eq!(value(&rt, "country"), chosen("ch"));
    assert_eq!(focused(&rt), "f/field/country/list-trigger");
    tab(&mut rt, 1);
    type_text(&mut rt, "one");
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "two");
    let FieldValue::Text(note) = value(&rt, "note") else {
        panic!()
    };
    assert_eq!(note, "one\ntwo", "Enter breaks the line");
    tab(&mut rt, 1);
    press(&mut rt, Key::Enter);
    let Some(FormOutput::Submitted(values)) = rt.state.outputs.last() else {
        panic!("{:?}", rt.state.outputs);
    };
    assert_eq!(values.len(), 3);
}

#[test]
fn frm050_an_incomplete_date_is_an_error_and_is_kept() {
    let mut rt = run(app(false));
    click(&mut rt, "f/field/start/date-year");
    type_text(&mut rt, "2026");
    assert_eq!(error(&rt, "start"), None, "not while typing");
    click(&mut rt, "f/field/note/input");
    assert_eq!(error(&rt, "start"), Some(FieldError::IncompleteDate));
    assert!(says(&mut rt, "Enter a complete date"));
    click(&mut rt, "f/submit");
    assert!(
        matches!(rt.state.outputs.last(), Some(FormOutput::Invalid { field }) if field.as_str() == "start")
    );
    rt.state.edits.sync(&rt.state.form);
    settle(&mut rt);
    assert!(says(&mut rt, "2026"), "the year that was typed stays");
    let _ = rt.state.form.reset();
    rt.state.edits.sync(&rt.state.form);
    settle(&mut rt);
    assert!(!says(&mut rt, "2026"), "a reset empties the field");
    assert_eq!(error(&rt, "start"), None);
}

#[test]
fn frm051_a_day_is_chosen_in_the_calendar() {
    let mut app = app(true);
    app.form.set_initial("start", text("2026-12-29")).unwrap();
    app.edits.sync(&app.form);
    let mut rt = run(app);
    click(&mut rt, "f/field/start/date-picker");
    assert!(says(&mut rt, "December 2026"));
    assert!(
        !rt.state.events.contains(&FormEvent::Left(Id::new("start"))),
        "the calendar belongs to the field"
    );
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Enter);
    assert_eq!(value(&rt, "start"), text("2026-12-28"));
    assert_eq!(focused(&rt), "f/field/start/date-picker");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Escape);
    assert_eq!(
        value(&rt, "start"),
        text("2026-12-28"),
        "Escape changes nothing"
    );
}

#[test]
fn frm052_a_choice_that_is_not_required_can_be_taken_back() {
    let mut rt = run(app(false));
    click(&mut rt, "f/field/country/list-trigger");
    let option = |id: &str| format!("f/field/country/list-option-{id}");
    click(&mut rt, &option("de%2Fby"));
    assert_eq!(value(&rt, "country"), chosen("de/by"));
    click(&mut rt, "f/field/country/list-trigger");
    click(&mut rt, &option("none/"));
    assert_eq!(value(&rt, "country"), FieldValue::Choice(None));
    let mut required = run(crate::app(true));
    click(&mut required, "f/field/country/list-trigger");
    assert!(!says(&mut required, "No choice"));
}

#[test]
fn frm053_dates_and_texts_follow_the_language_of_the_host() {
    let mut app = app(false);
    app.kit = app
        .kit
        .with_ext(DateStyle::german())
        .with_ext(InputMessages::german());
    let mut rt = run(app);
    let shown = rt
        .elements()
        .iter()
        .any(|e| e.accessible_name.as_deref() == Some("Auswählen …"));
    assert!(shown);
    click(&mut rt, "f/field/start/date-day");
    type_text(&mut rt, "29122026");
    assert_eq!(
        value(&rt, "start"),
        text("2026-12-29"),
        "the value stays ISO"
    );
    click(&mut rt, "f/field/start/date-picker");
    assert!(says(&mut rt, "Dezember 2026"));
    assert!(says(&mut rt, "Dienstag, 29. Dezember 2026"));
}

#[test]
fn frm054_without_a_handler_nothing_can_be_changed() {
    let mut app = app(false);
    app.enabled = false;
    let mut rt = run(app);
    for key in ["date-year", "date-picker"] {
        rt.click(&format!("f/field/start/{key}"));
    }
    rt.click("f/field/country/list-trigger");
    settle(&mut rt);
    type_text(&mut rt, "2");
    assert!(rt.state.events.is_empty());
    assert!(!says(&mut rt, "Switzerland"));
}

#[test]
fn frm031_an_error_belongs_to_its_control() {
    let mut rt = run(app(true));
    click(&mut rt, "f/submit");
    let all = nodes(&mut rt);
    let described = all.iter().filter(|n| {
        n["description"]
            .as_str()
            .is_some_and(|d| d.contains("This field is required"))
    });
    let names: Vec<_> = described.map(|n| n["name"].clone()).collect();
    for name in ["Start (required)", "Country (required)", "Note (required)"] {
        assert!(names.contains(&name.into()), "{name} in {names:?}");
    }
}

#[test]
fn frm040_the_debug_output_names_fields_only() {
    let mut rt = run(app(false));
    click(&mut rt, "f/field/note/input");
    type_text(&mut rt, "private");
    let shown = format!("{:?} {:?}", rt.state.edits, rt.state.form);
    assert!(shown.contains("note") && !shown.contains("private"));
}

/// Help that wraps keeps its lines apart.
#[test]
fn the_lines_of_a_long_help_stand_apart() {
    let high = |times: usize| {
        let help = "Words that help the user. ".repeat(times);
        let spec = FieldSpec::new("name", "Name", FieldKind::Text).help(help);
        let form = FormState::new(vec![spec]).unwrap();
        let mut app = app(false);
        app.edits = FormEdits::new(&form);
        app.form = form;
        let rt = run(app);
        let all = rt.elements();
        let help = all.iter().find(|e| e.key.as_deref() == Some("prefix"));
        help.unwrap().rect[3]
    };
    let (one, more) = (high(1), high(8));
    let lines = (more / one).round();
    assert!(lines >= 2.0 && one >= 15.0, "{one} {more}");
}
