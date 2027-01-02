//! Property inspector (`property-inspector@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{
    ChangeKind, ChoiceOption, FieldKind, FieldValue, PropertyChange, PropertyGroup, PropertyObject,
    PropertySheet, Reading, Rule, Setting,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, row, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::patterns::{
    PropertyInspector, PropertyInspectorEvent, PropertyInspectorState,
};
use rune_kit_extended::view::tokens::Design;
use serde_json::Value;

/// The host: it owns the sheet and the state and records the events.
struct App {
    kit: Kit,
    sheet: PropertySheet,
    state: PropertyInspectorState,
    events: Vec<PropertyInspectorEvent>,
    /// Whether the host applies what is proposed.
    applies: bool,
    listens: bool,
    size: (f32, f32),
}

fn text_value(text: &str) -> FieldValue {
    FieldValue::Text(text.into())
}

fn chosen(id: &str) -> FieldValue {
    FieldValue::Choice(Some(Id::new(id)))
}

fn sheet() -> PropertySheet {
    let option = |id: &str, label: &str| ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    };
    let align = FieldKind::Choice(vec![option("left", "Left"), option("right", "Right")]);
    let name = Setting::new("name", "Name", FieldKind::Text)
        .rule(Rule::Required)
        .rule(Rule::MaxLength(12))
        .help("Shown in the list.");
    let visible = Setting::new("visible", "Visible", FieldKind::Flag);
    let width = Setting::new("width", "Width", FieldKind::Text).default(text_value("120"));
    let align = Setting::new("align", "Alignment", align).default(chosen("left"));
    let unit = Setting::new("unit", "Unit", FieldKind::Text)
        .default(text_value("pt"))
        .read_only();
    let token = Setting::new("token", "Token", FieldKind::Secret);
    let size = PropertyGroup::new("size", "Size", vec![width.into(), unit.into()]);
    let layout = PropertyGroup::new("layout", "Layout", vec![size.into(), align.into()]);
    let general = PropertyGroup::new(
        "general",
        "General",
        vec![name.into(), visible.into(), token.into()],
    );
    PropertySheet::new(vec![general.into(), layout.into()]).unwrap()
}

fn object(id: &str, name: &str) -> PropertyObject {
    PropertyObject::new(id).value("name", text_value(name))
}

fn app_with(objects: Vec<PropertyObject>) -> App {
    let mut sheet = sheet();
    sheet.set_objects(objects).unwrap();
    App {
        kit: Kit::neutral(false),
        sheet,
        state: PropertyInspectorState::new("p"),
        events: Vec::new(),
        applies: true,
        listens: true,
        size: (640.0, 640.0),
    }
}

fn app() -> App {
    app_with(vec![object("a", "Header")])
}

/// The inspector stands in a page beside other elements.
fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut inspector = PropertyInspector::new(
        |app: &App| &app.state,
        |app: &mut App| &mut app.state,
        |app: &App| &app.sheet,
    );
    if app.listens {
        inspector = inspector.on_event(|app, event, _| {
            if let PropertyInspectorEvent::Changed(change) = &event
                && app.applies
            {
                app.sheet.apply(change);
            }
            app.events.push(event);
        });
    }
    let side = col()
        .key("side")
        .w(140.0)
        .child(text("Canvas").key("canvas").color(app.kit.c.text_base));
    let panel = col()
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .self_stretch()
        .child(inspector.build(app, &app.kit));
    row()
        .fill(app.kit.c.bg_base)
        .padding(16.0)
        .gap(16.0)
        .size(app.size.0, app.size.1)
        .children([side, panel])
}

fn run(app: App) -> Runtime<App> {
    let size = app.size;
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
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

fn press_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    press_with(rt, key, Mods::default());
}

fn type_text(rt: &mut Runtime<App>, text: &str) {
    for c in text.chars() {
        press(rt, Key::Text(c.to_string()));
    }
}

/// Selects the whole text of the focused field and types over it.
fn replace(rt: &mut Runtime<App>, text: &str) {
    for mods in [
        Mods {
            ctrl: true,
            ..Mods::default()
        },
        Mods {
            cmd: true,
            ..Mods::default()
        },
    ] {
        press_with(rt, Key::Command('a'), mods);
    }
    press(rt, Key::Backspace);
    type_text(rt, text);
}

/// The changes reported since the last call.
fn changes(rt: &mut Runtime<App>) -> Vec<PropertyChange> {
    std::mem::take(&mut rt.state.events)
        .into_iter()
        .filter_map(|event| match event {
            PropertyInspectorEvent::Changed(change) => Some(change),
            _ => None,
        })
        .collect()
}

/// Every change as "object.setting before>after".
fn told(change: &PropertyChange) -> Vec<String> {
    let value = |v: &FieldValue| match v {
        FieldValue::Text(text) => text.clone(),
        FieldValue::Flag(set) => set.to_string(),
        FieldValue::Choice(id) => id.as_ref().map_or_else(String::new, ToString::to_string),
        _ => "another value".into(),
    };
    let one = change.changes.iter().map(|c| {
        let (before, after) = (value(&c.before), value(&c.after));
        format!("{}.{} {before}>{after}", c.object, c.setting)
    });
    one.collect()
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

fn without_children(mut node: Value) -> Value {
    if let Some(map) = node.as_object_mut() {
        map.remove("children");
    }
    node
}

/// The control with this name, not a group around it.
fn named(rt: &mut Runtime<App>, name: &str) -> Value {
    let all = nodes(rt);
    let found = all
        .iter()
        .find(|n| n["name"] == name && n["role"] != "group" && n["role"] != "label");
    without_children(
        found
            .unwrap_or_else(|| panic!("{name} in {all:#?}"))
            .clone(),
    )
}

fn has_name(rt: &mut Runtime<App>, name: &str) -> bool {
    nodes(rt).iter().any(|n| n["name"] == name)
}

fn shown(rt: &mut Runtime<App>, name: &str) -> String {
    named(rt, name)["value"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

fn description(rt: &mut Runtime<App>, name: &str) -> String {
    named(rt, name)["description"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

fn focused(rt: &mut Runtime<App>) -> String {
    let all = nodes(rt);
    let found = all.into_iter().find(|n| {
        n["states"]
            .as_array()
            .is_some_and(|s| s.iter().any(|s| s == "focused"))
    });
    found.map_or_else(String::new, |n| n["name"].as_str().unwrap_or("").to_owned())
}

/// Presses Tab until the control with this name has the focus.
fn tab_to(rt: &mut Runtime<App>, name: &str) {
    for _ in 0..200 {
        press(rt, Key::Tab);
        if focused(rt) == name {
            return;
        }
    }
    panic!("Tab does not reach {name}");
}

fn read(rt: &Runtime<App>, setting: &str) -> Reading {
    rt.state.sheet.value(setting).unwrap().clone()
}

/// `PRP-024`.
#[test]
fn pj1_an_edit_is_one_change_that_the_host_can_undo() {
    let mut rt = run(app());
    assert_eq!(shown(&mut rt, "Name"), "Header");
    click(&mut rt, "p/input/width");
    replace(&mut rt, "300");
    assert_eq!(changes(&mut rt), [], "nothing while typing");
    press(&mut rt, Key::Enter);
    let done = changes(&mut rt);
    assert_eq!(done.len(), 1);
    assert_eq!(told(&done[0]), ["a.width 120>300"]);
    assert_eq!(shown(&mut rt, "Width"), "300");
    assert!(description(&mut rt, "Width").contains("Changed from the default"));
    assert!(has_name(&mut rt, "Reset Width"));
    // Leaving the field after Enter proposes nothing more.
    press(&mut rt, Key::Tab);
    assert_eq!(changes(&mut rt), []);
    rt.state.sheet.apply(&done[0].inverse());
    settle(&mut rt);
    assert_eq!(shown(&mut rt, "Width"), "120");
    assert!(!has_name(&mut rt, "Reset Width"));
    // Leaving a field proposes what was typed.
    click(&mut rt, "p/input/width");
    replace(&mut rt, "90");
    click(&mut rt, "p/input/name");
    assert_eq!(told(&changes(&mut rt)[0]), ["a.width 120>90"]);
}

#[test]
fn prp025_the_view_draws_the_value_of_a_host_that_refuses() {
    let mut app = app();
    app.applies = false;
    let mut rt = run(app);
    click(&mut rt, "p/input/width");
    replace(&mut rt, "7");
    press(&mut rt, Key::Enter);
    assert_eq!(changes(&mut rt).len(), 1);
    assert_eq!(shown(&mut rt, "Width"), "120");
    press(&mut rt, Key::Tab);
    assert_eq!(changes(&mut rt), []);
    click(&mut rt, "p/input/visible");
    assert_eq!(told(&changes(&mut rt)[0]), ["a.visible false>true"]);
    assert_eq!(read(&rt, "visible"), Reading::Same(FieldValue::Flag(false)));
}

/// `PRP-003`.
#[test]
fn pj2_reset_of_a_setting_and_of_a_group() {
    let changed = object("a", "Header")
        .value("width", text_value("300"))
        .value("unit", text_value("mm"))
        .value("align", chosen("right"))
        .value("visible", FieldValue::Flag(true));
    let mut rt = run(app_with(vec![changed]));
    assert!(!has_name(&mut rt, "Reset Unit"), "read only");
    assert!(has_name(&mut rt, "2 changed"), "width and unit");
    click(&mut rt, "p/reset/align");
    let done = changes(&mut rt);
    assert_eq!((done.len(), done[0].kind), (1, ChangeKind::Reset));
    assert_eq!(told(&done[0]), ["a.align right>left"]);
    assert_eq!(focused(&mut rt), "Left", "the focus stays with the setting");
    click(&mut rt, "p/reset/layout");
    let done = changes(&mut rt);
    assert_eq!(done.len(), 1);
    assert_eq!(told(&done[0]), ["a.width 300>120"]);
    assert_eq!(read(&rt, "unit"), Reading::Same(text_value("mm")));
    assert!(!has_name(&mut rt, "Reset Layout"), "only read only is left");
    assert!(has_name(&mut rt, "Reset Name"));
    // By keyboard.
    tab_to(&mut rt, "Reset Visible");
    press(&mut rt, Key::Enter);
    assert_eq!(told(&changes(&mut rt)[0]), ["a.visible true>false"]);
    assert_eq!(focused(&mut rt), "Visible");
}

/// `PRP-003`, `PRP-022`.
#[test]
fn pj3_several_objects_with_mixed_values() {
    let second = object("b", "Footer").value("visible", FieldValue::Flag(true));
    let mut rt = run(app_with(vec![object("a", "Header"), second]));
    assert_eq!(shown(&mut rt, "Name"), "");
    assert!(description(&mut rt, "Name").contains("Mixed values"));
    assert!(description(&mut rt, "Visible").contains("Mixed values"));
    let states = named(&mut rt, "Visible")["states"].to_string();
    assert!(states.contains("mixed"), "{states}");
    click(&mut rt, "p/input/name");
    press(&mut rt, Key::Tab);
    assert_eq!(
        changes(&mut rt),
        [],
        "an untouched mixed field proposes nothing"
    );
    click(&mut rt, "p/input/name");
    type_text(&mut rt, "Box");
    press(&mut rt, Key::Enter);
    let done = changes(&mut rt);
    assert_eq!(told(&done[0]), ["a.name Header>Box", "b.name Footer>Box"]);
    assert_eq!(shown(&mut rt, "Name"), "Box");
    click(&mut rt, "p/input/visible");
    let done = changes(&mut rt);
    assert_eq!(told(&done[0]), ["a.visible false>true"]);
    assert!(!description(&mut rt, "Visible").contains("Mixed values"));
}

/// `PRP-024`.
#[test]
fn pj4_invalid_values_are_shown_and_never_proposed() {
    let mut rt = run(app());
    click(&mut rt, "p/input/name");
    replace(&mut rt, "A name that is too long");
    press(&mut rt, Key::Enter);
    assert_eq!(changes(&mut rt), []);
    assert!(has_name(&mut rt, "Enter at most 12 characters"));
    assert!(description(&mut rt, "Name").contains("at most 12"));
    assert!(
        named(&mut rt, "Name")["states"]
            .to_string()
            .contains("invalid")
    );
    assert_eq!(shown(&mut rt, "Name"), "A name that is too long");
    press(&mut rt, Key::Tab);
    assert_eq!(shown(&mut rt, "Name"), "A name that is too long");
    click(&mut rt, "p/input/name");
    press(&mut rt, Key::Escape);
    assert_eq!(shown(&mut rt, "Name"), "Header");
    assert!(!has_name(&mut rt, "Enter at most 12 characters"));
    assert_eq!(changes(&mut rt), []);
    // A wrong value of the host.
    let wrong = PropertyObject::new("a").value("align", chosen("middle"));
    rt.state.sheet.set_objects(vec![wrong]).unwrap();
    settle(&mut rt);
    assert!(has_name(&mut rt, "This value cannot be shown"));
    assert!(has_name(&mut rt, "This field is required"));
    assert!(
        !named(&mut rt, "Left")["states"]
            .to_string()
            .contains("\"checked\"")
    );
}

#[test]
fn prp023_read_only_settings_and_an_inspector_without_a_handler() {
    let mut rt = run(app());
    click(&mut rt, "p/input/unit");
    assert_eq!(focused(&mut rt), "Unit");
    type_text(&mut rt, "x");
    press(&mut rt, Key::Enter);
    assert_eq!(shown(&mut rt, "Unit"), "pt");
    assert_eq!(changes(&mut rt), []);
    assert!(description(&mut rt, "Unit").contains("Read only"));

    let mut silent = app();
    silent.listens = false;
    let mut rt = run(silent);
    click(&mut rt, "p/input/name");
    type_text(&mut rt, "x");
    assert_eq!(shown(&mut rt, "Name"), "Header");
    rt.click("p/input/visible");
    settle(&mut rt);
    assert_eq!(read(&rt, "visible"), Reading::Same(FieldValue::Flag(false)));
}

/// `PRP-029`.
#[test]
fn pj5_keyboard_folding_and_search() {
    let mut rt = run(app());
    tab_to(&mut rt, "Layout");
    press(&mut rt, Key::Left);
    assert!(rt.state.state.is_folded("layout"));
    assert!(!has_name(&mut rt, "Width"));
    assert_eq!(focused(&mut rt), "Layout");
    press(&mut rt, Key::Enter);
    assert!(has_name(&mut rt, "Width"));
    press(&mut rt, Key::Text(" ".into()));
    assert!(!has_name(&mut rt, "Width"));
    let folds: Vec<_> = std::mem::take(&mut rt.state.events)
        .into_iter()
        .map(|e| match e {
            PropertyInspectorEvent::Folded { group, folded } => format!("{group} {folded}"),
            other => format!("{other:?}"),
        })
        .collect();
    assert_eq!(folds, ["layout true", "layout false", "layout true"]);
    click(&mut rt, "p/search");
    type_text(&mut rt, "wid");
    assert!(has_name(&mut rt, "Width"), "a search opens folded groups");
    assert!(!has_name(&mut rt, "Name"));
    let searched = PropertyInspectorEvent::Searched("wid".into());
    assert_eq!(rt.state.events.last(), Some(&searched));
    type_text(&mut rt, "zz");
    assert!(has_name(&mut rt, "No results"));
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.state.query(), "");
    assert!(has_name(&mut rt, "Name"));
    assert!(!has_name(&mut rt, "Width"), "folded as before");
    rt.state.events.clear();
    tab_to(&mut rt, "Visible");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(told(&changes(&mut rt)[0]), ["a.visible false>true"]);
    tab_to(&mut rt, "Layout");
    press(&mut rt, Key::Right);
    tab_to(&mut rt, "Left");
    press(&mut rt, Key::Down);
    assert_eq!(told(&changes(&mut rt)[0]), ["a.align left>right"]);
}

/// `PRP-028`.
#[test]
fn pj6_only_the_rows_in_view_are_built() {
    let sheet_of = |groups: usize| {
        let groups = (0..groups).map(|g| {
            let settings = (0..100).map(|s| {
                let id = format!("s{g}-{s}");
                Setting::new(id.clone(), format!("Setting {g}.{s}"), FieldKind::Text).into()
            });
            PropertyGroup::new(format!("g{g}"), format!("Group {g}"), settings.collect()).into()
        });
        let mut long = PropertySheet::new(groups.collect()).unwrap();
        long.set_objects(vec![PropertyObject::new("a")]).unwrap();
        App {
            sheet: long,
            ..app()
        }
    };
    // What a frame lays out and draws is the same for ten times as many settings.
    let short = run(sheet_of(5));
    let mut rt = run(sheet_of(50));
    assert_eq!(rt.elements().len(), short.elements().len());
    assert_eq!(rt.instances.len(), short.instances.len());
    let fields = |rt: &mut Runtime<App>| {
        nodes(rt)
            .iter()
            .filter(|n| {
                n["name"]
                    .as_str()
                    .is_some_and(|n| n.starts_with("Setting "))
            })
            .filter(|n| n["role"] != "label" && n["role"] != "group")
            .count()
    };
    let built = fields(&mut rt);
    assert!(built > 5 && built < 100, "{built} of 5000");
    click(&mut rt, "p/input/s0-0");
    for _ in 0..80 {
        press(&mut rt, Key::Tab);
    }
    assert_eq!(focused(&mut rt), "Setting 0.80");
    click(&mut rt, "p/search");
    type_text(&mut rt, "49.99");
    assert!(has_name(&mut rt, "Setting 49.99"));
    assert_eq!(fields(&mut rt), 1);
}

#[test]
fn pj7_typed_text_is_not_written_to_another_selection() {
    let mut rt = run(app());
    click(&mut rt, "p/input/name");
    replace(&mut rt, "Mine");
    rt.state
        .sheet
        .set_objects(vec![object("b", "Other")])
        .unwrap();
    settle(&mut rt);
    assert_eq!(shown(&mut rt, "Name"), "Other");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Tab);
    assert_eq!(changes(&mut rt), []);
    assert_eq!(read(&rt, "name"), Reading::Same(text_value("Other")));
    rt.state.sheet.set_objects(Vec::new()).unwrap();
    settle(&mut rt);
    assert!(has_name(&mut rt, "Nothing is selected"));
}

#[test]
fn prp030_secret_and_typed_text_stay_out_of_debug_output() {
    let mut rt = run(app());
    click(&mut rt, "p/input/token");
    type_text(&mut rt, "hunter2");
    assert!(!format!("{:?}", rt.state.state).contains("hunter2"));
    press(&mut rt, Key::Enter);
    let done = changes(&mut rt);
    assert!(!format!("{done:?}{:?}", rt.state.sheet).contains("hunter2"));
    assert_ne!(shown(&mut rt, "Token"), "hunter2");
}

/// The picture as RGBA bytes.
fn picture(rt: &mut Runtime<App>, size: (u32, u32)) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        size,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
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
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/property-inspector");
    for (dark, width, name) in [
        (false, 600.0, "light"),
        (true, 600.0, "dark"),
        (false, 460.0, "narrow"),
    ] {
        let second = object("b", "Footer")
            .value("width", text_value("240"))
            .value("align", chosen("right"));
        let first = object("a", "Header").value("visible", FieldValue::Flag(true));
        let mut app = app_with(vec![first, second]);
        let kit = Kit::neutral(dark);
        let layer = kit.ext::<Design>().into_owned();
        app.kit = layer.apply(kit);
        app.size = (width, 600.0);
        let mut rt = Runtime::new(app, view, (width, 600.0), Env::new(dark, 2.0));
        settle(&mut rt);
        click(&mut rt, "p/input/width");
        replace(&mut rt, "1234567890123");
        press(&mut rt, Key::Enter);
        click(&mut rt, "p/input/name");
        type_text(&mut rt, "A name that is too long");
        press(&mut rt, Key::Enter);
        tab_to(&mut rt, "Size");
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
        let size = (width as u32 * 2, 1200);
        let pixels = picture(&mut rt, size);
        let image = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels);
        save(&folder, &format!("{name}.png"), &image.unwrap());
    }
}

#[test]
fn prp026_typed_text_and_rows_do_not_pass_to_a_sheet_that_replaces_this_one() {
    let mut rt = run(app());
    click(&mut rt, "p/input/name");
    replace(&mut rt, "Mine");
    // Another sheet with an object of the same identity and other settings.
    let name = Setting::new("name", "Name", FieldKind::Text);
    let colour = Setting::new("colour", "Colour", FieldKind::Text);
    let mut other = PropertySheet::new(vec![colour.into(), name.into()]).unwrap();
    other.set_objects(vec![object("a", "Other")]).unwrap();
    rt.state.sheet = other;
    settle(&mut rt);
    assert_eq!(shown(&mut rt, "Name"), "Other");
    assert!(has_name(&mut rt, "Colour"), "the rows of the new sheet");
    assert!(!has_name(&mut rt, "Width"));
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Tab);
    assert_eq!(changes(&mut rt), []);
}

/// A sheet with a choice whose rule refuses one option.
fn picky(objects: Vec<PropertyObject>) -> App {
    let option = |id: &str, label: &str| ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    };
    let side = FieldKind::Choice(vec![
        option("left", "Left"),
        option("right", "Right"),
        option("center", "Center"),
    ]);
    let side = Setting::new("side", "Side", side)
        .default(chosen("left"))
        .rule(Rule::custom("side", |value, _| {
            (*value == chosen("right")).then(|| "Not on the right".into())
        }));
    let mut app = app();
    app.sheet = PropertySheet::new(vec![side.into()]).unwrap();
    app.sheet.set_objects(objects).unwrap();
    app
}

/// `PRP-022`.
#[test]
fn prp020_an_error_of_a_choice_ends_with_the_value_it_was_about() {
    let holding = |side: &str| vec![PropertyObject::new("a").value("side", chosen(side))];
    let mut rt = run(picky(holding("left")));
    click(&mut rt, "p/input/side/right");
    assert!(has_name(&mut rt, "Not on the right"));
    assert_eq!(changes(&mut rt), []);
    // The same value again keeps the error.
    rt.state.sheet.set_objects(holding("left")).unwrap();
    settle(&mut rt);
    assert!(has_name(&mut rt, "Not on the right"));
    for side in ["center", "left"] {
        rt.state.sheet.set_objects(holding(side)).unwrap();
        settle(&mut rt);
        assert!(!has_name(&mut rt, "Not on the right"), "{side}");
    }
}

/// `PRP-022`.
#[test]
fn prp021_a_mixed_text_can_be_set_to_nothing() {
    let notes = Setting::new("notes", "Notes", FieldKind::Text);
    let mut app = app();
    app.sheet = PropertySheet::new(vec![notes.into()]).unwrap();
    let holding = |id: &str, text: &str| PropertyObject::new(id).value("notes", text_value(text));
    app.sheet
        .set_objects(vec![holding("a", "x"), holding("b", "y")])
        .unwrap();
    let mut rt = run(app);
    click(&mut rt, "p/input/notes");
    type_text(&mut rt, "z");
    press(&mut rt, Key::Backspace);
    press(&mut rt, Key::Enter);
    let done = changes(&mut rt);
    assert_eq!(done.len(), 1);
    assert_eq!(told(&done[0]), ["a.notes x>", "b.notes y>"]);
}

/// Every element key that starts so; a key twice is one element that cannot be told from another.
fn doubled(rt: &Runtime<App>, start: &str) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    let keys = rt.elements().into_iter().filter_map(|e| e.key);
    keys.filter(|k| k.starts_with(start) && !seen.insert(k.clone()))
        .collect()
}

#[test]
fn settings_and_options_with_slashes_have_their_own_keys() {
    let option = ChoiceOption {
        id: Id::new("b"),
        label: "B".into(),
    };
    let first = Setting::new("a", "First", FieldKind::Choice(vec![option]));
    let second = Setting::new("a/b", "Second", FieldKind::Text);
    let mut app = app();
    app.sheet = PropertySheet::new(vec![first.into(), second.into()]).unwrap();
    app.sheet
        .set_objects(vec![PropertyObject::new("o")])
        .unwrap();
    let rt = run(app);
    assert_eq!(doubled(&rt, "p/"), Vec::<String>::new());
}

/// The longer German word of the reset button stays clear of the label (`german-texts@v1`).
#[test]
fn a_longer_word_of_the_reset_button_goes_below_the_label() {
    use rune_kit_extended::view::messages::german;

    for (kit, below) in [
        (Kit::neutral(false), false),
        (german(Kit::neutral(false)), true),
    ] {
        let wide = object("a", "Header").value("width", text_value("90"));
        let mut app = app_with(vec![wide]);
        app.kit = kit;
        let rt = run(app);
        let rect = |start: &str| {
            let all = rt.elements();
            let found = all.iter().find(|e| {
                e.key
                    .as_deref()
                    .is_some_and(|k| k.contains(start) && k.contains("width"))
            });
            found.unwrap().rect
        };
        let (label, button) = (rect("/label/"), rect("/reset/"));
        let [x, y, w, h] = label;
        let apart = button[0] >= x + w || button[1] >= y + h;
        assert!(apart, "{label:?} {button:?}");
        assert_eq!(button[1] >= y + h, below, "{label:?} {button:?}");
    }
}
