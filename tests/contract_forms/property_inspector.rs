//! `property-inspector@v1`, the view (`PRP-004`, `PRP-020` to `PRP-030`) and its journeys PJ1 to
//! PJ7.

use rune_kit_extended::model::form::{
    ChangeKind, FieldKind, PropertyChange, PropertyGroup, PropertyObject, PropertySheet, Reading,
    Setting,
};
use rune_kit_extended::rune::{Cx, El, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{
    PropertyInspector, PropertyInspectorEvent, PropertyInspectorState,
};

use crate::common::{
    bounds, drawn, has_state, is_there, keyed, light, like, masked, only_replaced, page, replaced,
    says, says_like, space, tab_into, text_rect, window, words,
};
use crate::forms_and_validation::{choice, text};
use crate::property_models::{flag, one, sheet, told, two};
use crate::support::{click, press, rect, settle, type_text};

struct App {
    state: PropertyInspectorState,
    sheet: PropertySheet,
    changes: Vec<PropertyChange>,
    others: Vec<PropertyInspectorEvent>,
    applies: bool,
    handler: bool,
    kit: Kit,
}

impl App {
    fn new(sheet: PropertySheet) -> Self {
        Self {
            state: PropertyInspectorState::new("p"),
            sheet,
            changes: Vec::new(),
            others: Vec::new(),
            applies: true,
            handler: true,
            kit: light(),
        }
    }
}

const SIZE: (f32, f32) = (600.0, 800.0);

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut inspector = PropertyInspector::new(
        |app: &App| &app.state,
        |app: &mut App| &mut app.state,
        |app: &App| &app.sheet,
    );
    if app.handler {
        inspector = inspector.on_event(|app: &mut App, event, _| match event {
            PropertyInspectorEvent::Changed(change) => {
                if app.applies {
                    app.sheet.apply(&change);
                }
                app.changes.push(change);
            }
            other => app.others.push(other),
        });
    }
    let body = inspector.build(app, &app.kit);
    let frame = col().w_full().h(SIZE.1).child(body);
    page(frame, Vec::new())
}

fn show(app: App) -> Runtime<App> {
    window(app, view, SIZE)
}

fn value(rt: &mut Runtime<App>, key: &str) -> String {
    words(&keyed(rt, key)["value"])
}

/// Empties a text field that has the focus and types.
fn retype(rt: &mut Runtime<App>, new: &str) {
    crate::common::command(rt, 'a');
    press(rt, Key::Backspace);
    type_text(rt, new);
}

/// `PRP-021`, `PRP-024`, `PRP-025`, PJ1: a name is typed, applied and taken back.
#[test]
fn prp024_pj1_edit_and_undo() {
    let mut rt = show(App::new(one()));
    let mark = Messages::default().property_changed;
    assert!(!is_there(&rt, "p/reset/name"));
    click(&mut rt, "p/input/name");
    retype(&mut rt, "Star");
    assert!(rt.state.changes.is_empty(), "not while typing");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.changes.len(), 1);
    let change = rt.state.changes[0].clone();
    assert_eq!(change.kind, ChangeKind::Edit);
    assert_eq!(told(&change), [("a", "name", &text("New"), &text("Star"))]);
    assert_eq!(value(&mut rt, "p/input/name"), "Star");
    assert!(is_there(&rt, "p/reset/name"), "a reset is offered");
    assert!(says_like(&mut rt, &mark), "told to assistive technology");
    press(&mut rt, Key::Tab);
    assert_eq!(rt.state.changes.len(), 1, "told once");
    rt.state.sheet.apply(&change.inverse());
    settle(&mut rt);
    assert_eq!(value(&mut rt, "p/input/name"), "New");
    assert!(!is_there(&rt, "p/reset/name"));
}

/// `PRP-024`: leaving the field proposes, too; Escape brings back the value.
#[test]
fn prp024_leaving_and_escape() {
    let mut rt = show(App::new(one()));
    click(&mut rt, "p/input/name");
    retype(&mut rt, "Star");
    press(&mut rt, Key::Escape);
    assert_eq!(value(&mut rt, "p/input/name"), "New");
    press(&mut rt, Key::Tab);
    assert!(rt.state.changes.is_empty());
    click(&mut rt, "p/input/name");
    retype(&mut rt, "Moon");
    press(&mut rt, Key::Tab);
    assert_eq!(rt.state.changes.len(), 1);
    assert_eq!(
        rt.state.sheet.value("name"),
        Some(&Reading::Same(text("Moon")))
    );
}

/// `PRP-025`: the view changes no sheet; after a proposal it draws the value of the host.
#[test]
fn prp025_the_value_of_the_host_is_drawn() {
    let mut app = App::new(one());
    app.applies = false;
    let mut rt = show(app);
    click(&mut rt, "p/input/name");
    retype(&mut rt, "Star");
    press(&mut rt, Key::Enter);
    click(&mut rt, "p/input/locked");
    assert_eq!(rt.state.changes.len(), 2);
    assert_eq!(
        rt.state.sheet.value("name"),
        Some(&Reading::Same(text("New")))
    );
    assert_eq!(value(&mut rt, "p/input/name"), "New");
    assert!(!has_state(&keyed(&mut rt, "p/input/locked"), "checked"));
}

/// `PRP-006`, `PRP-021`, PJ2: one setting, then a group; the read-only one stays.
#[test]
fn prp021_pj2_reset() {
    let mut sheet = sheet();
    let object = PropertyObject::new("a")
        .value("name", text("Star"))
        .value("locked", flag(true))
        .value("owner", text("Ada"))
        .value("size", choice("l"));
    sheet.set_objects(vec![object]).unwrap();
    let mut rt = show(App::new(sheet));
    // Four settings differ from their default, the read-only one as well (`PRP-003`).
    let count = Messages::default().property_changed_count;
    let counted = |rt: &mut Runtime<App>, number: &str| {
        let all = crate::common::said(rt);
        all.iter().any(|t| like(&count, t) && t.contains(number))
            || drawn(rt).iter().any(|t| t == number)
    };
    assert!(counted(&mut rt, "4"));
    assert!(!is_there(&rt, "p/reset/owner"));
    click(&mut rt, "p/reset/size");
    assert_eq!(rt.state.changes.len(), 1);
    assert_eq!(
        told(&rt.state.changes[0]),
        [("a", "size", &choice("l"), &choice("s"))]
    );
    assert!(counted(&mut rt, "3"));
    click(&mut rt, "p/reset/general");
    assert_eq!(rt.state.changes.len(), 2);
    assert_eq!(rt.state.changes[1].kind, ChangeKind::Reset);
    assert_eq!(rt.state.changes[1].changes.len(), 2);
    assert_eq!(
        rt.state.sheet.value("owner"),
        Some(&Reading::Same(text("Ada")))
    );
    assert!(
        !is_there(&rt, "p/reset/general"),
        "nothing is left to reset"
    );
}

/// `PRP-022`, PJ3: a mixed name shows no value; leaving proposes nothing, typing all objects.
#[test]
fn prp022_pj3_several_objects() {
    let mut rt = show(App::new(two()));
    let node = keyed(&mut rt, "p/input/name");
    assert_eq!(words(&node["value"]), "", "{node}");
    assert!(says_like(&mut rt, &Messages::default().property_mixed));
    assert!(!says(&mut rt, "Alpha") && !says(&mut rt, "Beta"));
    click(&mut rt, "p/input/name");
    press(&mut rt, Key::Tab);
    assert!(rt.state.changes.is_empty());
    click(&mut rt, "p/input/name");
    type_text(&mut rt, "Both");
    press(&mut rt, Key::Enter);
    let both = text("Both");
    let all = [
        ("a", "name", &text("Alpha"), &both),
        ("b", "name", &text("Beta"), &both),
    ];
    assert_eq!(told(&rt.state.changes[0]), all);
    assert_eq!(value(&mut rt, "p/input/name"), "Both");
}

/// `PRP-022`: after typing into a mixed text, the empty text is a value.
#[test]
fn prp022_an_emptied_mixed_text_is_a_value() {
    let mut sheet = sheet();
    let object = |id: &str, extra: &str| PropertyObject::new(id).value("extra", text(extra));
    sheet
        .set_objects(vec![object("a", "1"), object("b", "2")])
        .unwrap();
    let mut rt = show(App::new(sheet));
    click(&mut rt, "p/input/extra");
    type_text(&mut rt, "x");
    press(&mut rt, Key::Backspace);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.changes.len(), 1);
    assert_eq!(
        rt.state.sheet.value("extra"),
        Some(&Reading::Same(text("")))
    );
}

/// `PRP-022`: mixed flags and choices show no value and take one for all.
#[test]
fn prp022_mixed_flags_and_choices() {
    let mut sheet = sheet();
    let object = PropertyObject::new("a")
        .value("locked", flag(true))
        .value("size", choice("l"));
    sheet
        .set_objects(vec![object, PropertyObject::new("b")])
        .unwrap();
    let mut rt = show(App::new(sheet));
    let locked = keyed(&mut rt, "p/input/locked");
    // Each of the two says that its values are mixed; a flag may do so by its state.
    let mixed = Messages::default().property_mixed;
    let all = crate::support::nodes(&mut rt);
    let says_so = |row: [f32; 4]| {
        let here = all.iter().filter(|n| {
            let middle = bounds(n)[1] + bounds(n)[3] / 2.0;
            middle >= row[1] - 2.0 && middle <= row[1] + row[3] + 2.0
        });
        here.flat_map(|n| ["name", "description", "value"].map(|field| words(&n[field])))
            .any(|text| like(&mixed, &text))
    };
    assert!(
        has_state(&locked, "mixed") || says_so(bounds(&locked)),
        "{locked}"
    );
    let size = bounds(&keyed(&mut rt, "p/input/size/s"));
    assert!(says_so(size), "the choice says nothing of mixed values");
    for option in ["s", "l"] {
        let node = keyed(&mut rt, &format!("p/input/size/{option}"));
        assert!(
            !has_state(&node, "checked") && !has_state(&node, "selected"),
            "{node}"
        );
    }
    click(&mut rt, "p/input/size/l");
    assert_eq!(
        told(&rt.state.changes[0]),
        [("b", "size", &choice("s"), &choice("l"))]
    );
    click(&mut rt, "p/input/locked");
    assert!(matches!(
        rt.state.sheet.value("locked"),
        Some(Reading::Same(_))
    ));
}

/// `PRP-004`, `PRP-024`, PJ4: a typed value that breaks a rule stays with its error.
#[test]
fn prp024_pj4_invalid_values() {
    let short = Messages::default().form_too_short;
    let mut rt = show(App::new(one()));
    click(&mut rt, "p/input/name");
    retype(&mut rt, "x");
    press(&mut rt, Key::Enter);
    assert!(rt.state.changes.is_empty());
    assert_eq!(value(&mut rt, "p/input/name"), "x");
    assert!(has_state(&keyed(&mut rt, "p/input/name"), "invalid"));
    assert!(says_like(&mut rt, &short));
    press(&mut rt, Key::Escape);
    assert_eq!(value(&mut rt, "p/input/name"), "New");
    assert!(!says_like(&mut rt, &short));
    // A wrong value of the host, and a rejection.
    let object = PropertyObject::new("a")
        .value("name", text("y"))
        .value("locked", text("yes"));
    rt.state.sheet.set_objects(vec![object]).unwrap();
    settle(&mut rt);
    assert!(says_like(&mut rt, &short));
    assert!(says_like(&mut rt, &Messages::default().property_invalid));
    rt.state
        .sheet
        .reject("extra", "The server says no")
        .unwrap();
    settle(&mut rt);
    assert!(says(&mut rt, "The server says no"));
}

/// `PRP-027`, `PRP-029`, PJ5: fold, search, check box and choice with the keyboard only.
#[test]
fn prp029_pj5_keyboard_only() {
    let mut rt = show(App::new(one()));
    tab_into(&mut rt, "p/group/general");
    press(&mut rt, Key::Left);
    assert!(rt.state.state.is_folded("general"));
    assert!(!is_there(&rt, "p/input/name") && is_there(&rt, "p/input/extra"));
    assert!(matches!(
        rt.state.others.last(),
        Some(PropertyInspectorEvent::Folded { group, folded: true }) if group.as_str() == "general"
    ));
    press(&mut rt, Key::Right);
    assert!(is_there(&rt, "p/input/name"));
    press(&mut rt, Key::Enter);
    assert!(rt.state.state.is_folded("general"));
    space(&mut rt);
    assert!(!rt.state.state.is_folded("general"));
    press(&mut rt, Key::Left);
    tab_into(&mut rt, "p/search");
    type_text(&mut rt, "lock");
    assert_eq!(rt.state.state.query(), "lock");
    let last = rt.state.others.last();
    assert!(matches!(last, Some(PropertyInspectorEvent::Searched(q)) if q == "lock"));
    assert!(is_there(&rt, "p/input/locked"), "its group is unfolded");
    assert!(!is_there(&rt, "p/input/name"));
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.state.query(), "");
    assert!(!is_there(&rt, "p/input/locked"), "folded as before");
    tab_into(&mut rt, "p/group/general");
    press(&mut rt, Key::Right);
    tab_into(&mut rt, "p/input/locked");
    space(&mut rt);
    assert_eq!(
        rt.state.sheet.value("locked"),
        Some(&Reading::Same(flag(true)))
    );
    tab_into(&mut rt, "p/input/size");
    press(&mut rt, Key::Down);
    let choices = rt.state.changes.len();
    if choices == 1 {
        // The arrow only moved the focus; Space chooses.
        space(&mut rt);
    }
    assert_eq!(
        rt.state.sheet.value("size"),
        Some(&Reading::Same(choice("l")))
    );
}

fn long() -> PropertySheet {
    let all = (0..5_000)
        .map(|at| Setting::new(format!("s{at}"), format!("Setting {at}"), FieldKind::Text).into());
    let group = PropertyGroup::new("all", "All", all.collect());
    let mut sheet = PropertySheet::new(vec![group.into()]).unwrap();
    sheet.set_objects(vec![PropertyObject::new("a")]).unwrap();
    sheet
}

/// `PRP-028`, `PRP-029`, PJ6: of 5,000 settings only the rows in view; Tab reaches further ones.
#[test]
fn prp028_pj6_a_long_list() {
    let mut rt = show(App::new(long()));
    let built = drawn(&mut rt)
        .iter()
        .filter(|t| t.starts_with("Setting "))
        .count();
    // 800 points have at most 100 rows of 8; as many again may stand ready.
    assert!((1..=200).contains(&built), "{built}");
    // The list shows fewer than 60 settings; each has one stop.
    assert!(!is_there(&rt, "p/input/s300"));
    click(&mut rt, "p/input/s0");
    let mut reached = 0;
    for _ in 0..120 {
        press(&mut rt, Key::Tab);
        let all = rt.elements();
        let focus = all.iter().find(|e| e.focused).expect("a focus");
        let key = focus.key.clone().unwrap_or_else(|| focus.path.clone());
        if let Some(at) = key
            .rsplit("p/input/s")
            .next()
            .and_then(|n| n.parse::<u32>().ok())
        {
            reached = reached.max(at);
            let [_, top, _, height] = focus.rect;
            assert!(
                top >= -1.0 && top + height <= SIZE.1 + 1.0,
                "in view: {key}"
            );
        }
    }
    assert!(reached >= 100, "{reached}");
}

/// `PRP-026`, PJ7: text for one object is dropped when the host selects another.
#[test]
fn prp026_pj7_another_selection() {
    let mut rt = show(App::new(one()));
    click(&mut rt, "p/input/name");
    retype(&mut rt, "Star");
    let other = PropertyObject::new("b").value("name", text("Bee"));
    rt.state.sheet.set_objects(vec![other]).unwrap();
    settle(&mut rt);
    assert_eq!(value(&mut rt, "p/input/name"), "Bee");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Tab);
    assert!(rt.state.changes.is_empty());
}

/// `PRP-020`: headings and settings with their labels, indented by depth.
#[test]
fn prp020_settings_are_indented_by_depth() {
    let mut rt = show(App::new(one()));
    for label in [
        "General", "Name", "Locked", "Owner", "Look", "Size", "Note", "More",
    ] {
        assert!(drawn(&mut rt).iter().any(|t| t == label), "{label}");
    }
    let left = |rt: &mut Runtime<App>, label: &str| text_rect(rt, label)[0];
    let (general, look) = (left(&mut rt, "General"), left(&mut rt, "Look"));
    let (name, size) = (left(&mut rt, "Name"), left(&mut rt, "Size"));
    assert!(
        look > general && size > name,
        "{general} {look}, {name} {size}"
    );
    assert_eq!(keyed(&mut rt, "p/input/locked")["role"], "check-box");
    assert!(has_state(&keyed(&mut rt, "p/group/general"), "expanded"));
    // The choice is drawn with its options.
    assert!(says(&mut rt, "Small") && says(&mut rt, "Large"));
    assert!(rect(&rt, "p/input/note")[3] >= rect(&rt, "p/input/name")[3]);
}

/// `PRP-023`, `PRP-030`: read-only settings are marked and reached, but propose nothing; without
/// a handler all are.
#[test]
fn prp023_read_only_settings() {
    let mark = Messages::default().property_read_only;
    for handler in [true, false] {
        let mut app = App::new(one());
        app.handler = handler;
        let mut rt = show(app);
        assert!(says_like(&mut rt, &mark));
        let all: &[&str] = if handler {
            &["owner"]
        } else {
            &["name", "owner", "locked", "extra"]
        };
        for name in all {
            tab_into(&mut rt, &format!("p/input/{name}"));
            type_text(&mut rt, "xyz ");
            press(&mut rt, Key::Enter);
        }
        press(&mut rt, Key::Tab);
        assert!(rt.state.changes.is_empty());
        assert_eq!(value(&mut rt, "p/input/owner"), "");
        assert_eq!(value(&mut rt, "p/input/name"), "New");
    }
}

/// `PRP-022`: the error of a refused choice ends when the value of the sheet changes.
#[test]
fn prp022_the_error_of_a_refused_choice_ends() {
    use rune_kit_extended::model::form::Rule;
    use std::sync::Arc;
    let sizes = crate::forms_and_validation::options(&[("s", "Small"), ("l", "Large")]);
    let rule = Rule::Custom(
        "no-large".to_owned(),
        Arc::new(|value, _| (*value == choice("l")).then(|| "Too large here".to_owned())),
    );
    let size = Setting::new("size", "Size", FieldKind::Choice(sizes)).rule(rule);
    let mut sheet = PropertySheet::new(vec![size.into()]).unwrap();
    sheet.set_objects(vec![PropertyObject::new("a")]).unwrap();
    let mut rt = show(App::new(sheet));
    click(&mut rt, "p/input/size/l");
    assert!(rt.state.changes.is_empty());
    assert!(says(&mut rt, "Too large here"));
    let object = PropertyObject::new("a").value("size", choice("s"));
    rt.state.sheet.set_objects(vec![object]).unwrap();
    settle(&mut rt);
    assert!(!says(&mut rt, "Too large here"));
}

/// `PRP-030`: every text comes from `Messages`.
#[test]
fn prp030_texts_come_from_the_messages() {
    let mut texts = Messages::default();
    let before = replaced!(
        texts,
        property_changed,
        property_changed_count,
        property_inspector,
        property_invalid,
        property_mixed,
        property_no_selection,
        property_read_only,
        property_reset,
        property_reset_of,
        property_search,
        form_too_short
    );
    let mut wrong = sheet();
    let object = |id: &str, name: &str| {
        PropertyObject::new(id)
            .value("name", text(name))
            .value("locked", text("yes"))
    };
    wrong
        .set_objects(vec![object("a", "x"), object("b", "Beta")])
        .unwrap();
    for (sheet, wanted) in [
        (two(), "property_mixed"),
        (sheet(), "empty"),
        (wrong, "wrong"),
    ] {
        let mut app = App::new(sheet);
        app.kit = light().with_ext(texts.clone());
        let mut rt = show(app);
        only_replaced(&mut rt, &before);
        if wanted == "property_mixed" {
            let mixed = masked(&Messages::default().property_mixed);
            assert!(says_like(&mut rt, &mixed));
        }
    }
}

/// The state: the host sets the search and folds groups; an identity is escaped in its key.
#[test]
fn prp029_the_host_sets_the_state() {
    let plain = |id: &str| Setting::new(id, "Strange", FieldKind::Text).into();
    let mut sheet = PropertySheet::new(vec![plain("a/b%c"), plain("other")]).unwrap();
    sheet.set_objects(vec![PropertyObject::new("a")]).unwrap();
    let rt = show(App::new(sheet));
    assert!(is_there(&rt, "p/input/a%2Fb%25c"));
    let mut app = App::new(one());
    app.state.set_folded("general", true);
    let rt = show(app);
    assert!(!is_there(&rt, "p/input/name"));
    let mut app = App::new(one());
    app.state.set_query("size");
    let rt = show(app);
    assert!(is_there(&rt, "p/input/size") && !is_there(&rt, "p/input/name"));
}
