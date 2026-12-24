//! Forms and validation (`forms-and-validation@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use std::path::Path;

use rune_kit_extended::model::base::{Applied, Id, RequestId};
use rune_kit_extended::model::form::{
    CheckResult, ChoiceOption, Condition, FieldKind, FieldSpec, FieldValue, FormEvent, FormOutput,
    FormState, Rule,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{Form, FormEdits};
use serde_json::Value;

const SIZE: (u32, u32) = (840, 1400);

/// The host: it owns the form and the edits and records what it has to do.
struct App {
    kit: Kit,
    form: FormState,
    edits: FormEdits,
    events: Vec<FormEvent>,
    outputs: Vec<FormOutput>,
}

fn specs() -> Vec<FieldSpec> {
    let option = |id: &str, label: &str| ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    };
    let account = FieldKind::Choice(vec![
        option("private", "Private"),
        option("company", "Company"),
    ]);
    let company = Condition::Is(Id::new("account"), chosen("company"));
    vec![
        FieldSpec::new("user", "User name", FieldKind::Text)
            .rule(Rule::Required)
            .rule(Rule::MinLength(3))
            .checked()
            .help("Others see this name."),
        FieldSpec::new("account", "Account", account).rule(Rule::Required),
        FieldSpec::new("company", "Company name", FieldKind::Text)
            .rule(Rule::Required)
            .visible_if(company),
        FieldSpec::new("password", "Password", FieldKind::Secret)
            .rule(Rule::Required)
            .rule(Rule::MinLength(8)),
        FieldSpec::new("again", "Repeat password", FieldKind::Secret)
            .rule(Rule::Required)
            .rule(Rule::SameAs(Id::new("password"))),
        FieldSpec::new("terms", "Accept the terms", FieldKind::Flag).rule(Rule::Required),
    ]
}

fn chosen(id: &str) -> FieldValue {
    FieldValue::Choice(Some(Id::new(id)))
}

fn app() -> App {
    let form = FormState::new(specs()).unwrap();
    let edits = FormEdits::new(&form);
    App {
        kit: Kit::neutral(false),
        form,
        edits,
        events: Vec::new(),
        outputs: Vec::new(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let form = Form::new("f", &app.form, &app.edits)
        .on_event(
            |app: &mut App| &mut app.edits,
            |app, event, _| {
                app.events.push(event.clone());
                let outputs = app.form.apply(event);
                app.outputs.extend(outputs);
            },
        )
        .build(&app.kit);
    col()
        .fill(app.kit.c.bg_base)
        .padding(24.0)
        .size(SIZE.0 as f32 / 2.0, SIZE.1 as f32 / 2.0)
        .child(form)
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (420.0, 700.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn type_text(rt: &mut Runtime<App>, text: &str) {
    for c in text.chars() {
        press(rt, Key::Text(c.to_string()));
    }
}

fn outputs(rt: &mut Runtime<App>) -> Vec<FormOutput> {
    std::mem::take(&mut rt.state.outputs)
}

fn events(rt: &mut Runtime<App>) -> Vec<FormEvent> {
    std::mem::take(&mut rt.state.events)
}

fn request(out: &[FormOutput]) -> RequestId {
    out.iter()
        .find_map(|o| match o {
            FormOutput::CheckNeeded { request_id, .. } => Some(*request_id),
            _ => None,
        })
        .unwrap()
}

/// Every node of the accessibility tree.
fn nodes(rt: &mut Runtime<App>) -> Vec<Value> {
    fn walk(value: &Value, out: &mut Vec<Value>) {
        match value {
            Value::Object(map) => {
                if map.contains_key("role") {
                    out.push(value.clone());
                }
                map.values().for_each(|v| walk(v, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, &mut out);
    out
}

/// The node with the focus, without its children.
fn focused(rt: &mut Runtime<App>) -> Value {
    let all = nodes(rt);
    let found = all.iter().find(|n| {
        n["states"]
            .as_array()
            .is_some_and(|s| s.iter().any(|s| s == "focused"))
    });
    let mut node = found.cloned().unwrap_or(Value::Null);
    if let Some(map) = node.as_object_mut() {
        map.remove("children");
    }
    node
}

/// The control with this name, not the group around it.
fn named(rt: &mut Runtime<App>, name: &str) -> Value {
    let all = nodes(rt);
    let found = all
        .iter()
        .find(|n| n["name"] == name && n["role"] != "group");
    let mut node = found
        .unwrap_or_else(|| panic!("{name} in {all:#?}"))
        .clone();
    if let Some(map) = node.as_object_mut() {
        map.remove("children");
    }
    node
}

fn description(rt: &mut Runtime<App>, name: &str) -> String {
    named(rt, name)["description"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

fn has_name(rt: &mut Runtime<App>, name: &str) -> bool {
    nodes(rt).iter().any(|n| n["name"] == name)
}

fn text_of(rt: &Runtime<App>, id: &str) -> FieldValue {
    rt.state.form.field(id).unwrap().value().clone()
}

const USER: &str = "User name (required)";
const PASSWORD: &str = "Password (required)";

#[test]
fn fj1_errors_follow_the_input_and_are_linked_to_the_field() {
    let mut rt = run(app());
    click(&mut rt, "f/field/user/input");
    type_text(&mut rt, "ab");
    let changed: Vec<_> = events(&mut rt);
    assert_eq!(changed.len(), 2, "one event for each keystroke");
    assert!(!description(&mut rt, USER).contains("at least"));
    press(&mut rt, Key::Tab);
    assert_eq!(events(&mut rt), [FormEvent::Left(Id::new("user"))]);
    assert!(rt.state.form.field("user").unwrap().touched());
    let user = named(&mut rt, USER);
    assert!(description(&mut rt, USER).contains("Enter at least 3 characters"));
    assert!(user.to_string().contains("invalid"), "{user}");
    click(&mut rt, "f/field/user/input");
    press(&mut rt, Key::End);
    type_text(&mut rt, "c");
    assert!(!description(&mut rt, USER).contains("at least"));
}

#[test]
fn fj1_submit_focuses_the_first_invalid_field_and_keeps_the_input() {
    let mut rt = run(app());
    click(&mut rt, "f/field/password/input");
    type_text(&mut rt, "long enough");
    let _ = events(&mut rt);
    let _ = outputs(&mut rt);
    click(&mut rt, "f/submit");
    let first = FormOutput::Invalid {
        field: Id::new("user"),
    };
    assert!(outputs(&mut rt).contains(&first));
    assert_eq!(focused(&mut rt)["name"], USER);
    assert!(description(&mut rt, USER).contains("This field is required"));
    assert_eq!(
        text_of(&rt, "password"),
        FieldValue::Text("long enough".into())
    );
}

#[test]
fn fj1_enter_submits_and_focuses_a_later_field() {
    let mut rt = run(app());
    let _ = rt.state.form.set("user", FieldValue::Text("anna".into()));
    let _ = rt.state.form.set("account", chosen("private"));
    rt.state.edits.sync(&rt.state.form);
    settle(&mut rt);
    click(&mut rt, "f/field/user/input");
    press(&mut rt, Key::Enter);
    assert!(events(&mut rt).contains(&FormEvent::Submit));
    assert_eq!(focused(&mut rt)["name"], PASSWORD);
}

#[test]
fn fj2_a_conditional_field_appears_and_goes() {
    let mut rt = run(app());
    assert!(!has_name(&mut rt, "Company name (required)"));
    click(&mut rt, "f/field/account/option/company");
    assert_eq!(
        events(&mut rt),
        [FormEvent::Changed(Id::new("account"), chosen("company"))]
    );
    assert!(has_name(&mut rt, "Company name (required)"));
    click(&mut rt, "f/field/account/option/private");
    assert!(!has_name(&mut rt, "Company name (required)"));
}

#[test]
fn fj3_checks_by_the_host() {
    let mut rt = run(app());
    click(&mut rt, "f/field/user/input");
    type_text(&mut rt, "anna");
    press(&mut rt, Key::Tab);
    let first = request(&outputs(&mut rt));
    assert!(has_name(&mut rt, "Checking…"));
    click(&mut rt, "f/field/user/input");
    press(&mut rt, Key::End);
    type_text(&mut rt, "s");
    let cancelled = FormOutput::Cancelled { request_id: first };
    assert!(outputs(&mut rt).contains(&cancelled));
    let taken = CheckResult::Invalid("This name is taken".into());
    assert_eq!(rt.state.form.answer(first, taken.clone()), Applied::Stale);
    press(&mut rt, Key::Tab);
    let second = request(&outputs(&mut rt));
    assert_eq!(rt.state.form.answer(second, taken), Applied::Accepted);
    settle(&mut rt);
    assert!(description(&mut rt, USER).contains("This name is taken"));
    assert!(!has_name(&mut rt, "Checking…"));
    click(&mut rt, "f/submit");
    assert_eq!(focused(&mut rt)["name"], USER);
}

#[test]
fn fj4_fj5_a_form_filled_and_submitted_by_keyboard() {
    let mut rt = run(app());
    click(&mut rt, "f/field/user/input");
    type_text(&mut rt, "anna");
    press(&mut rt, Key::Tab);
    let id = request(&outputs(&mut rt));
    assert_eq!(
        rt.state.form.answer(id, CheckResult::Valid),
        Applied::Accepted
    );
    settle(&mut rt);
    let space = || Key::Text(" ".into());
    press(&mut rt, space());
    assert_eq!(text_of(&rt, "account"), chosen("private"));
    press(&mut rt, Key::Tab);
    type_text(&mut rt, "secret-word");
    press(&mut rt, Key::Tab);
    type_text(&mut rt, "secret-wort");
    press(&mut rt, Key::Tab);
    assert!(description(&mut rt, "Repeat password (required)").contains("does not match Password"));
    press(&mut rt, space());
    assert_eq!(text_of(&rt, "terms"), FieldValue::Flag(true));
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&mut rt)["name"], "Repeat password (required)");
    for _ in 0..4 {
        press(&mut rt, Key::Backspace);
    }
    press(&mut rt, Key::End);
    for _ in 0..11 {
        press(&mut rt, Key::Backspace);
    }
    type_text(&mut rt, "secret-word");
    press(&mut rt, Key::Enter);
    let out = outputs(&mut rt);
    let submitted = out.iter().find_map(|o| match o {
        FormOutput::Submitted(values) => Some(values.len()),
        _ => None,
    });
    assert_eq!(submitted, Some(5), "{out:?}");
}

#[test]
fn frm023_frm031_the_host_rejects_and_choices_and_flags_are_described() {
    let mut rt = run(app());
    click(&mut rt, "f/submit");
    let all = nodes(&mut rt);
    let described = |role: &str| {
        all.iter().any(|n| {
            n["role"] == role
                && n["description"]
                    .as_str()
                    .is_some_and(|d| d.contains("required"))
        })
    };
    assert!(described("radio-group"), "{all:#?}");
    assert!(described("check-box"), "{all:#?}");
    let _ = rt.state.form.set("user", FieldValue::Text("anna".into()));
    rt.state.edits.sync(&rt.state.form);
    rt.state.form.reject("user", "The server said no").unwrap();
    settle(&mut rt);
    assert!(description(&mut rt, USER).contains("The server said no"));
    assert_eq!(text_of(&rt, "user"), FieldValue::Text("anna".into()));
}

#[test]
fn frm035_texts_come_from_messages() {
    let mut app = app();
    let messages = Messages {
        form_submit: "Absenden".into(),
        form_required: "Bitte ausfüllen".into(),
        ..Messages::default()
    };
    app.kit = Kit::neutral(false).with_ext(messages);
    let mut rt = run(app);
    click(&mut rt, "f/submit");
    assert!(has_name(&mut rt, "Absenden"));
    assert!(description(&mut rt, USER).contains("Bitte ausfüllen"));
}

fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        SIZE,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(folder: &Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn pictures_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/forms-and-validation");
    for (name, dark) in [("light", false), ("dark", true)] {
        let mut app = app();
        app.kit = Kit::neutral(dark);
        let _ = app.form.set("user", FieldValue::Text("anna".into()));
        let _ = app.form.set("account", chosen("company"));
        let _ = app.form.set("password", FieldValue::Text("short".into()));
        app.edits.sync(&app.form);
        let mut rt = Runtime::new(app, view, (420.0, 700.0), Env::new(dark, 2.0));
        settle(&mut rt);
        click(&mut rt, "f/submit");
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
        let out = picture(&mut rt);
        let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &out);
        save(&folder, &format!("{name}.png"), &png.unwrap());
    }
}

#[test]
fn a_slow_press_on_submit_survives_the_error_that_leaving_a_field_adds() {
    let mut rt = run(app());
    click(&mut rt, "f/field/user/input");
    type_text(&mut rt, "ab");
    let button = named(&mut rt, "Submit");
    let at = |i: usize| button["bounds"][i].as_f64().unwrap() as f32;
    let (x, y) = (at(0) + at(2) / 2.0, at(1) + at(3) / 2.0);
    let _ = events(&mut rt);
    rt.pointer_down(x, y);
    settle(&mut rt);
    rt.pointer_up(x, y);
    settle(&mut rt);
    let seen = events(&mut rt);
    assert!(seen.contains(&FormEvent::Submit), "{seen:?}");
}

// The catalogue test needs every feature; this checks the story of the form with fewer.
#[cfg(feature = "stories")]
#[test]
fn the_story_of_the_form_holds_what_it_says() {
    use rune_kit_extended::view::stories::{Story, stories};

    fn draw(story: &Story, _: &mut Cx<Story>) -> El {
        (story.build)(&Kit::neutral(false))
    }
    let story = stories()
        .into_iter()
        .find(|s| s.id == "patterns.form.invalid")
        .unwrap();
    let mut rt = Runtime::new(story, draw, (420.0, 700.0), Env::new(false, 1.0));
    rt.frame(1.0 / 60.0);
    let tree = rt.accessibility_json().to_string();
    for (role, name) in story.expected {
        assert!(tree.contains(&format!("\"{name}\"")), "{name}: {tree}");
        assert!(tree.contains(&format!("\"{role}\"")), "{role}: {tree}");
    }
    assert!(tree.contains("This field is required"), "{tree}");
}

#[test]
fn frm040_typed_text_stays_out_of_the_debug_output() {
    let mut app = app();
    let word = "correct horse";
    let typed = |id: &str| FormEvent::Changed(Id::new(id), FieldValue::Text(word.into()));
    app.events = vec![typed("password"), typed("user")];
    for event in app.events.clone() {
        app.outputs.extend(app.form.apply(event));
    }
    app.outputs
        .extend(app.form.apply(FormEvent::Left(Id::new("user"))));
    app.edits.sync(&app.form);
    let printed = format!(
        "{:?} {:?} {:?} {:?}",
        app.form, app.edits, app.events, app.outputs
    );
    assert!(printed.contains("CheckNeeded") && printed.contains("password"));
    assert!(!printed.contains(word), "{printed}");
}

#[test]
fn fields_and_options_with_any_identity_have_their_own_keys() {
    let option = |id: &str| ChoiceOption {
        id: Id::new(id),
        label: id.into(),
    };
    let choice = FieldKind::Choice(vec![option("input"), option("b")]);
    let specs = vec![
        FieldSpec::new("submit", "Send copy", FieldKind::Flag),
        FieldSpec::new("a", "Choice", choice),
        FieldSpec::new("a/b", "Text", FieldKind::Text),
    ];
    let mut app = app();
    app.form = FormState::new(specs).unwrap();
    app.edits = FormEdits::new(&app.form);
    let rt = run(app);
    let mut seen = std::collections::BTreeSet::new();
    let keys = rt.elements().into_iter().filter_map(|e| e.key);
    let twice: Vec<_> = keys
        .filter(|k| k.starts_with("f/") && !seen.insert(k.clone()))
        .collect();
    assert_eq!(twice, Vec::<String>::new());
}
