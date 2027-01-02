//! Pages, sections, two columns and number fields of a form, which a design makes (`form-designer`),
//! without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{
    FieldError, FieldKind, FieldSpec, FieldValue, FormLayout, FormOutput, FormPage, FormSection,
    FormState, Number, Rule,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::messages::german;
use rune_kit_extended::view::patterns::{Form, FormEdits};

struct App {
    kit: Kit,
    form: FormState,
    edits: FormEdits,
    layout: FormLayout,
    outputs: Vec<FormOutput>,
}

fn ids(names: &[&str]) -> Vec<Id> {
    names.iter().map(|name| Id::new(*name)).collect()
}

fn app(kit: Kit) -> App {
    let field = FieldSpec::new;
    let range = Rule::Range(Some(Number::whole(1)), Some(Number::whole(1_000)));
    let form = FormState::new(vec![
        field("name", "Name", FieldKind::Text).rule(Rule::Required),
        field("city", "City", FieldKind::Text),
        field("amount", "Amount", FieldKind::Number).rule(range),
        field("note", "Note", FieldKind::Lines),
        field("rest", "Not in the arrangement", FieldKind::Text),
    ])
    .unwrap();
    let first = FormSection::new("Person", ids(&["name", "city", "amount"]));
    let first = first.two_columns(ids(&["amount"]));
    let layout = FormLayout::new(vec![
        FormPage::new("First", vec![first]),
        // A page without anything to show is none.
        FormPage::new("Empty", vec![FormSection::new("Nothing", Vec::new())]),
        FormPage::new("Second", vec![FormSection::new("", ids(&["note"]))]),
    ]);
    App {
        kit,
        edits: FormEdits::new(&form),
        form,
        layout,
        outputs: Vec::new(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let form = Form::new("f", &app.form, &app.edits)
        .layout(&app.layout)
        .on_event(
            |app: &mut App| &mut app.edits,
            |app, event, _| {
                let outputs = app.form.apply(event);
                app.outputs.extend(outputs);
            },
        )
        .build_in(&app.kit, &mut layer);
    let page = col().w_full().h_full().padding(16.0).child(form);
    rune_kit::root(page, layer)
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..12 {
        rt.frame(1.0 / 60.0);
    }
}

fn run(app: App, width: f32) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (width, 900.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn place(rt: &Runtime<App>, key: &str) -> Option<[f32; 4]> {
    let elements = rt.elements();
    let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
    found.map(|e| e.rect)
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn write(rt: &mut Runtime<App>, text: &str) {
    for letter in text.chars() {
        let key = Key::Text(letter.to_string());
        let mods = Mods::default();
        rt.key(KeyEvent { key, mods });
        settle(rt);
    }
}

fn focus_is_in(rt: &Runtime<App>, key: &str) -> bool {
    // A path writes the strokes of a key as `%2F`.
    let part = key.replace('/', "%2F");
    let elements = rt.elements();
    elements.iter().any(|e| e.focused && e.path.contains(&part))
}

fn value(rt: &Runtime<App>, name: &str) -> FieldValue {
    rt.state.form.field(name).unwrap().value().clone()
}

/// `FDS-020`, `FDS-021`: a page turns only once its fields are right, and what was typed stays.
#[test]
fn fds020_a_form_turns_its_pages() {
    let mut rt = run(app(Kit::neutral(false)), 700.0);
    assert!(place(&rt, "f/field/name").is_some());
    assert!(place(&rt, "f/field/note").is_none());
    assert!(
        place(&rt, "f/submit").is_none(),
        "only the last page submits"
    );
    assert!(place(&rt, "f/back").is_none());

    // The name is missing: the page stays and the focus is in the field.
    click(&mut rt, "f/next");
    assert!(place(&rt, "f/field/note").is_none());
    assert!(focus_is_in(&rt, "f/field/name"));
    write(&mut rt, "Mira");
    click(&mut rt, "f/next");
    assert!(place(&rt, "f/field/note").is_some());
    assert!(focus_is_in(&rt, "f/field/note"), "the first field there");
    // What the arrangement does not name stands at the end.
    assert!(place(&rt, "f/field/rest").is_some());
    assert!(rt.state.outputs.is_empty());

    click(&mut rt, "f/back");
    assert_eq!(value(&rt, "name"), FieldValue::Text("Mira".into()));
    click(&mut rt, "f/next");
    click(&mut rt, "f/submit");
    let submitted = |o: &FormOutput| matches!(o, FormOutput::Submitted(_));
    assert!(rt.state.outputs.iter().any(submitted));
}

/// `FDS-021`: a field that stops the last page leads back to its own.
#[test]
fn fds021_submit_finds_an_error_on_another_page() {
    let mut app = app(Kit::neutral(false));
    app.edits.set_page(2);
    let mut rt = run(app, 700.0);
    click(&mut rt, "f/submit");
    settle(&mut rt);
    assert!(focus_is_in(&rt, "f/field/name"));
    assert_eq!(rt.state.edits.page(), 0);
}

/// `FDS-022`: two columns where there is room, one where there is none.
#[test]
fn fds022_two_columns_where_there_is_room() {
    let rt = run(app(Kit::neutral(false)), 700.0);
    let at = |rt: &Runtime<App>, key: &str| place(rt, key).unwrap();
    let (name, city) = (at(&rt, "f/field/name"), at(&rt, "f/field/city"));
    assert!((name[1] - city[1]).abs() < 1.0 && city[0] > name[0] + name[2]);
    let wide = at(&rt, "f/field/amount");
    assert!(wide[1] > name[1] && (wide[0] - name[0]).abs() < 1.0);

    let rt = run(app(Kit::neutral(false)), 360.0);
    let (name, city) = (at(&rt, "f/field/name"), at(&rt, "f/field/city"));
    assert!(city[1] > name[1] + name[3] && (name[0] - city[0]).abs() < 1.0);
    assert!(city[0] + city[2] <= 360.0);
}

/// `FDS-023`: a number is typed as the user writes it and kept in one form; its limits count.
#[test]
fn fds023_a_number_field_reads_the_separators_of_the_user() {
    let mut rt = run(app(german(Kit::neutral(false))), 700.0);
    click(&mut rt, "f/field/amount");
    write(&mut rt, "12,5");
    assert_eq!(value(&rt, "amount"), FieldValue::Text("12.5".into()));
    write(&mut rt, "x");
    click(&mut rt, "f/field/city");
    let error = rt.state.form.shown_error("amount");
    assert_eq!(error, Some(FieldError::NotNumber));
}
