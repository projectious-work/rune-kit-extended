//! `property-inspector@v1`, the model (`PRP-001` to `PRP-007`, `PRP-027`).

use std::collections::BTreeSet;
use std::sync::Arc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{
    ChangeKind, FieldError, FieldKind, FieldValue, Problem, Property, PropertyChange,
    PropertyGroup, PropertyObject, PropertySheet, Reading, Rule, Setting,
};

use crate::common::id;
use crate::forms_and_validation::{choice, options, text};

pub fn flag(on: bool) -> FieldValue {
    FieldValue::Flag(on)
}

/// Two groups, one within the other, with a setting of each kind and one that is read only.
pub fn sheet() -> PropertySheet {
    let name = Setting::new("name", "Name", FieldKind::Text)
        .default(text("New"))
        .rule(Rule::MinLength(2))
        .help("How the shape is called");
    let locked = Setting::new("locked", "Locked", FieldKind::Flag);
    let owner = Setting::new("owner", "Owner", FieldKind::Text).read_only();
    let sizes = options(&[("s", "Small"), ("l", "Large")]);
    let size = Setting::new("size", "Size", FieldKind::Choice(sizes)).default(choice("s"));
    let note = Setting::new("note", "Note", FieldKind::Lines);
    let look = PropertyGroup::new("look", "Look", vec![size.into(), note.into()]);
    let general = vec![name.into(), locked.into(), owner.into(), look.into()];
    PropertySheet::new(vec![
        PropertyGroup::new("general", "General", general).into(),
        PropertyGroup::new(
            "more",
            "More",
            vec![Setting::new("extra", "Extra", FieldKind::Text).into()],
        )
        .into(),
    ])
    .expect("a sheet")
}

pub fn one() -> PropertySheet {
    let mut sheet = sheet();
    sheet.set_objects(vec![PropertyObject::new("a")]).unwrap();
    sheet
}

/// Two objects that differ in the name only; both have the large size.
pub fn two() -> PropertySheet {
    let mut sheet = sheet();
    let object = |id: &str, name: &str| {
        PropertyObject::new(id)
            .value("name", text(name))
            .value("size", choice("l"))
    };
    sheet
        .set_objects(vec![object("a", "Alpha"), object("b", "Beta")])
        .unwrap();
    sheet
}

/// Object, setting, old and new value of each change.
pub fn told(change: &PropertyChange) -> Vec<(&str, &str, &FieldValue, &FieldValue)> {
    let all = change.changes.iter();
    all.map(|c| (c.object.as_str(), c.setting.as_str(), &c.before, &c.after))
        .collect()
}

/// `PRP-001`: identities twice, a rule for an unknown setting, a default of another kind.
#[test]
fn prp001_wrong_sheets_are_refused() {
    let plain = |id: &str| Setting::new(id, "Label", FieldKind::Text);
    let group = |id: &str, inside: Setting| PropertyGroup::new(id, "Group", vec![inside.into()]);
    let code = |all: Vec<Property>| PropertySheet::new(all).err().map(|e| e.code());
    assert_eq!(
        code(vec![plain("a").into(), plain("a").into()]),
        Some("duplicate_id")
    );
    assert_eq!(
        code(vec![group("a", plain("a")).into()]),
        Some("duplicate_id")
    );
    let deep = vec![group("g", plain("x")).into(), group("h", plain("x")).into()];
    assert_eq!(code(deep), Some("duplicate_id"));
    let same = |other: &str| plain("a").rule(Rule::SameAs(id(other)));
    assert_eq!(code(vec![same("b").into()]), Some("unknown_id"));
    assert_eq!(code(vec![same("b").into(), plain("b").into()]), None);
    assert_eq!(
        code(vec![plain("a").default(flag(true)).into()]),
        Some("unknown_id")
    );
    let kinds = || FieldKind::Choice(options(&[("s", "Small")]));
    let size = |value| Setting::new("size", "Size", kinds()).default(value);
    assert_eq!(code(vec![size(choice("s")).into()]), None);
    assert_eq!(code(vec![size(choice("xl")).into()]), Some("unknown_id"));
    let mut sheet = sheet();
    let twice = vec![PropertyObject::new("a"), PropertyObject::new("a")];
    assert_eq!(
        sheet.set_objects(twice).err().map(|e| e.code()),
        Some("duplicate_id")
    );
}

/// `PRP-002`: the value of the object, else the default; different ones read as mixed.
#[test]
fn prp002_values_of_the_objects() {
    let same = |value| Some(Reading::Same(value));
    let sheet = one();
    assert_eq!(sheet.value("name").cloned(), same(text("New")));
    assert_eq!(sheet.value("locked").cloned(), same(flag(false)));
    assert_eq!(sheet.value("nothing"), None);
    let sheet = two();
    assert_eq!(sheet.value("name").cloned(), Some(Reading::Mixed));
    assert_eq!(sheet.value("size").cloned(), same(choice("l")));
    // One has the default by holding nothing, the other by holding the same value.
    let mut sheet = self::sheet();
    let objects = vec![
        PropertyObject::new("a"),
        PropertyObject::new("b").value("name", text("New")),
    ];
    sheet.set_objects(objects).unwrap();
    assert_eq!(sheet.value("name").cloned(), same(text("New")));
    assert!(!sheet.changed("name"));
}

/// `PRP-003`: one object that differs is enough; a group counts all settings below it.
#[test]
fn prp003_changed_settings_are_counted() {
    let mut sheet = one();
    assert_eq!(sheet.changed_count("general"), 0);
    let objects = vec![
        PropertyObject::new("a"),
        PropertyObject::new("b")
            .value("name", text("Other"))
            .value("size", choice("l")),
    ];
    sheet.set_objects(objects).unwrap();
    assert!(sheet.changed("name") && sheet.changed("size") && !sheet.changed("locked"));
    assert_eq!(sheet.changed_count("look"), 1);
    assert_eq!(sheet.changed_count("general"), 2, "with the group inside");
    assert_eq!(sheet.changed_count("more"), 0);
}

/// `PRP-004`: a wrong kind is unreadable, a broken rule is invalid; rules see the same object.
#[test]
fn prp004_wrong_values_are_reported() {
    let mut sheet = sheet();
    let object = PropertyObject::new("a")
        .value("name", text("x"))
        .value("locked", text("yes"))
        .value("size", choice("xl"));
    sheet.set_objects(vec![object]).unwrap();
    let short = Problem::Invalid(FieldError::TooShort { min: 2 });
    assert_eq!(sheet.problem("name"), Some(&short));
    assert_eq!(sheet.problem("locked"), Some(&Problem::Unreadable));
    assert_eq!(sheet.problem("size"), Some(&Problem::Unreadable));
    assert_eq!(sheet.problem("note"), None);
    let pair = vec![
        Setting::new("a", "A", FieldKind::Text).into(),
        Setting::new("b", "B", FieldKind::Text)
            .rule(Rule::SameAs(id("a")))
            .into(),
    ];
    let mut sheet = PropertySheet::new(pair).unwrap();
    let object = |id: &str, a: &str, b: &str| {
        PropertyObject::new(id)
            .value("a", text(a))
            .value("b", text(b))
    };
    // Each object agrees with itself, not with the other.
    sheet
        .set_objects(vec![object("x", "1", "1"), object("y", "2", "2")])
        .unwrap();
    assert_eq!(sheet.problem("b"), None);
    sheet
        .set_objects(vec![object("x", "1", "1"), object("y", "2", "1")])
        .unwrap();
    assert!(matches!(
        sheet.problem("b"),
        Some(Problem::Invalid(FieldError::Differs { .. }))
    ));
}

/// `PRP-004`: a rejection stays until the value or the selection changes.
#[test]
fn prp004_a_rejection_ends_with_the_next_value() {
    let rejected = || {
        let mut sheet = one();
        sheet.reject("name", "The server has it").unwrap();
        let problem = Problem::Invalid(FieldError::Rejected("The server has it".to_owned()));
        assert_eq!(sheet.problem("name"), Some(&problem));
        sheet
    };
    let is_there = |sheet: &PropertySheet| sheet.problem("name").is_some();
    let edit = |sheet: &mut PropertySheet, setting: &str, value| {
        let change = sheet.propose_edit(setting, value).unwrap().unwrap();
        sheet.apply(&change);
    };
    let mut sheet = rejected();
    edit(&mut sheet, "locked", flag(true));
    assert!(is_there(&sheet), "another setting changed");
    edit(&mut sheet, "name", text("Other"));
    assert!(!is_there(&sheet), "changed by a change");
    let mut sheet = rejected();
    sheet
        .set_objects(vec![PropertyObject::new("a").value("locked", flag(true))])
        .unwrap();
    assert!(is_there(&sheet), "the same object with the same name");
    sheet
        .set_objects(vec![PropertyObject::new("a").value("name", text("Host"))])
        .unwrap();
    assert!(!is_there(&sheet), "changed by new values of the host");
    let mut sheet = rejected();
    sheet.set_objects(vec![PropertyObject::new("b")]).unwrap();
    assert!(!is_there(&sheet), "another selection");
    let error = rejected().reject("nothing", "x").err();
    assert_eq!(error.map(|e| e.code()), Some("unknown_id"));
}

/// `PRP-005`: a proposal names each object that changes; one broken rule prevents it.
#[test]
fn prp005_an_edit_names_old_and_new_values() {
    let sheet = two();
    let change = sheet.propose_edit("name", text("Beta")).unwrap().unwrap();
    assert_eq!(change.kind, ChangeKind::Edit);
    assert_eq!(
        told(&change),
        [("a", "name", &text("Alpha"), &text("Beta"))]
    );
    assert_eq!(
        sheet.propose_edit("size", choice("l")),
        Ok(None),
        "nothing differs"
    );
    let short = FieldError::TooShort { min: 2 };
    assert_eq!(sheet.propose_edit("name", text("x")), Err(short));
    assert_eq!(
        sheet.value("name"),
        Some(&Reading::Mixed),
        "a proposal changes nothing"
    );
    // A rule that only the second object breaks.
    let rule = Rule::Custom(
        "only-a".to_owned(),
        Arc::new(|value, all| {
            let same = all.get("other").is_some_and(|other| other == value);
            same.then(|| "as the other one".to_owned())
        }),
    );
    let mut sheet = PropertySheet::new(vec![
        Setting::new("name", "Name", FieldKind::Text)
            .rule(rule)
            .into(),
        Setting::new("other", "Other", FieldKind::Text).into(),
    ])
    .unwrap();
    let object = |id: &str, other: &str| PropertyObject::new(id).value("other", text(other));
    sheet
        .set_objects(vec![object("a", "1"), object("b", "2")])
        .unwrap();
    assert!(sheet.propose_edit("name", text("2")).is_err());
    assert!(sheet.propose_edit("name", text("3")).is_ok());
}

/// `PRP-006`, PJ2: a reset takes back all changed settings below it in one change, but no
/// read-only ones.
#[test]
fn prp006_a_reset_spares_read_only_settings() {
    let mut sheet = sheet();
    let object = PropertyObject::new("a")
        .value("name", text("Other"))
        .value("owner", text("Ada"))
        .value("size", choice("l"));
    sheet.set_objects(vec![object]).unwrap();
    assert!(sheet.resettable("general") && sheet.resettable("name"));
    assert!(!sheet.resettable("owner") && !sheet.resettable("locked") && !sheet.resettable("more"));
    assert_eq!(sheet.propose_reset("owner"), None);
    assert_eq!(sheet.propose_reset("more"), None);
    let change = sheet.propose_reset("general").unwrap();
    assert_eq!(change.kind, ChangeKind::Reset);
    let all = [
        ("a", "name", &text("Other"), &text("New")),
        ("a", "size", &choice("l"), &choice("s")),
    ];
    assert_eq!(told(&change), all);
    let change = sheet.propose_reset("size").unwrap();
    assert_eq!(told(&change), all[1..]);
}

/// `PRP-007`: a change and its inverse restore every value, also an unreadable one; what is not
/// there is skipped.
#[test]
fn prp007_an_inverse_restores_every_value() {
    let mut sheet = sheet();
    let object = PropertyObject::new("a").value("locked", text("yes"));
    sheet
        .set_objects(vec![object, PropertyObject::new("b")])
        .unwrap();
    let before = sheet.objects().to_vec();
    let change = sheet.propose_edit("locked", flag(true)).unwrap().unwrap();
    sheet.apply(&change);
    assert_eq!(sheet.value("locked"), Some(&Reading::Same(flag(true))));
    sheet.apply(&change.inverse());
    assert_eq!(sheet.problem("locked"), Some(&Problem::Unreadable));
    assert!(sheet.changed("locked") && !sheet.changed("name"));
    let held = sheet.objects()[0].values.get(&id("locked")).cloned();
    assert_eq!(held, before[0].values.get(&id("locked")).cloned());
    // Of this change only the part for "a" and "name" can be applied.
    let mut change = sheet.propose_edit("name", text("Other")).unwrap().unwrap();
    change.changes[1].object = id("gone");
    let mut strange = change.changes[0].clone();
    strange.setting = id("nothing");
    change.changes.push(strange);
    sheet.apply(&change);
    assert_eq!(sheet.value("name"), Some(&Reading::Mixed));
    assert_eq!(sheet.objects().len(), 2);
}

fn shown(sheet: &PropertySheet, folded: &[&str], query: &str) -> Vec<String> {
    let folded: BTreeSet<Id> = folded.iter().map(|f| id(f)).collect();
    let all = sheet.rows(&folded, query);
    all.iter()
        .map(|at| sheet.nodes()[*at].id().as_str().to_owned())
        .collect()
}

/// `PRP-027`: each word in the label, the help or the label of a group above; folded groups open.
#[test]
fn prp027_a_search_finds_settings() {
    let sheet = one();
    let all = [
        "general", "name", "locked", "owner", "look", "size", "note", "more", "extra",
    ];
    assert_eq!(shown(&sheet, &[], ""), all);
    assert_eq!(
        shown(&sheet, &["look"], "")[3..],
        ["owner", "look", "more", "extra"]
    );
    assert_eq!(
        shown(&sheet, &["general"], ""),
        ["general", "more", "extra"]
    );
    assert_eq!(
        shown(&sheet, &["general", "look"], "SIZE"),
        ["general", "look", "size"]
    );
    assert_eq!(
        shown(&sheet, &[], "called shape"),
        ["general", "name"],
        "by the help"
    );
    let look = ["general", "look", "size", "note"];
    assert_eq!(shown(&sheet, &[], "look"), look, "by the group above");
    assert_eq!(
        shown(&sheet, &[], "general no"),
        ["general", "look", "note"]
    );
    assert!(shown(&sheet, &[], "size name").is_empty());
}

/// The catalog: depth, names and stamps, which are equal between copies only.
#[test]
fn prp026_stamps_tell_sheets_and_selections_apart() {
    let mut sheet = one();
    let depths: Vec<_> = sheet.nodes().iter().map(|n| n.depth()).collect();
    assert_eq!(depths, [0, 1, 1, 1, 1, 2, 2, 0, 1]);
    assert_eq!(sheet.label("look"), Some("Look"));
    assert!(sheet.setting_at(0).is_none() && sheet.setting_at(1).is_some());
    assert!(sheet.setting("owner").is_some_and(Setting::is_read_only));
    let copy = sheet.clone();
    assert!(copy.instance() == sheet.instance() && copy.selection() == sheet.selection());
    assert!(one().instance() != sheet.instance());
    sheet.set_objects(vec![PropertyObject::new("b")]).unwrap();
    assert!(copy.instance() == sheet.instance());
    assert!(copy.selection() != sheet.selection());
}
