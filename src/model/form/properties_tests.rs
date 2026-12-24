use std::collections::BTreeSet;

use super::*;

fn text(value: &str) -> FieldValue {
    FieldValue::Text(value.into())
}

fn id(value: &str) -> Id {
    Id::new(value)
}

fn properties() -> Vec<Property> {
    let name = Setting::new("name", "Name", FieldKind::Text).rule(Rule::Required);
    let low = Setting::new("low", "Low", FieldKind::Text).default(text("a"));
    let high = Setting::new("high", "High", FieldKind::Text)
        .default(text("b"))
        .rule(Rule::custom("above", |value, values| {
            let FieldValue::Text(high) = value else {
                return None;
            };
            (high.as_str() < values.text("low")).then(|| "below low".into())
        }));
    let fixed = Setting::new("kind", "Kind", FieldKind::Text).read_only();
    let limits = PropertyGroup::new("limits", "Limits", vec![low.into(), high.into()]);
    let outer = PropertyGroup::new("general", "General", vec![name.into(), limits.into()]);
    vec![outer.into(), fixed.into()]
}

fn two() -> PropertySheet {
    let mut sheet = PropertySheet::new(properties()).unwrap();
    let a = PropertyObject::new("a")
        .value("name", text("Ada"))
        .value("kind", text("box"));
    let b = PropertyObject::new("b")
        .value("name", text("Bob"))
        .value("low", text("c"))
        .value("kind", text("box"));
    sheet.set_objects(vec![a, b]).unwrap();
    sheet
}

#[test]
fn prp001_identities_and_defaults_are_checked() {
    let one = || Setting::new("x", "X", FieldKind::Flag);
    let twice = PropertySheet::new(vec![one().into(), one().into()]);
    assert_eq!(twice.unwrap_err().code(), "duplicate_id");
    let group = PropertyGroup::new("x", "X", vec![one().into()]);
    let same = PropertySheet::new(vec![group.into()]);
    assert_eq!(same.unwrap_err().code(), "duplicate_id");
    let other = one().rule(Rule::SameAs(id("nowhere")));
    let unknown = PropertySheet::new(vec![other.into()]);
    assert_eq!(unknown.unwrap_err().code(), "unknown_id");
    let wrong = one().default(text("no"));
    let unfit = PropertySheet::new(vec![wrong.into()]);
    assert_eq!(unfit.unwrap_err().code(), "unknown_id");
    let mut sheet = two();
    let again = vec![PropertyObject::new("a"), PropertyObject::new("a")];
    assert_eq!(sheet.set_objects(again).unwrap_err().code(), "duplicate_id");
    assert_eq!(sheet.objects().len(), 2);
}

#[test]
fn prp002_003_readings_and_counts() {
    let sheet = two();
    assert_eq!(sheet.value("name"), Some(&Reading::Mixed));
    assert_eq!(sheet.value("high"), Some(&Reading::Same(text("b"))));
    assert_eq!(sheet.changed_count("general"), 2);
    assert_eq!(sheet.changed_count("limits"), 1);
    assert!(sheet.changed("kind") && !sheet.changed("high"));
    let mut none = sheet.clone();
    none.set_objects(Vec::new()).unwrap();
    assert_eq!(none.value("name"), None);
    assert_eq!(none.changed_count("general"), 0);
}

#[test]
fn prp004_problems_read_the_other_settings_of_the_object() {
    let mut sheet = two();
    // "b" is below the "c" of the second object only.
    let below = Problem::Invalid(FieldError::Custom("below low".into()));
    assert_eq!(sheet.problem("high"), Some(&below));
    assert_eq!(sheet.problem("name"), None);
    let wrong = PropertyObject::new("a").value("name", FieldValue::Flag(true));
    sheet.set_objects(vec![wrong]).unwrap();
    assert_eq!(sheet.problem("name"), Some(&Problem::Unreadable));
    sheet.reject("low", "taken").unwrap();
    let refused = Problem::Invalid(FieldError::Rejected("taken".into()));
    assert_eq!(sheet.problem("low"), Some(&refused));
    sheet.set_objects(vec![PropertyObject::new("z")]).unwrap();
    assert_eq!(sheet.problem("low"), None);
    assert!(sheet.reject("nowhere", "x").is_err());
}

#[test]
fn prp005_007_edits_name_old_and_new_and_can_be_undone() {
    let mut sheet = two();
    let change = sheet.propose_edit("name", text("Cy")).unwrap().unwrap();
    let before: Vec<_> = change.changes.iter().map(|c| c.before.clone()).collect();
    assert_eq!(before, [text("Ada"), text("Bob")]);
    sheet.apply(&change);
    assert_eq!(sheet.value("name"), Some(&Reading::Same(text("Cy"))));
    sheet.apply(&change.inverse());
    assert_eq!(sheet.value("name"), Some(&Reading::Mixed));
    // Only the object that differs is named.
    let one = sheet.propose_edit("name", text("Ada")).unwrap().unwrap();
    assert_eq!(one.changes.len(), 1);
    assert_eq!(
        sheet.propose_edit("name", text("")),
        Err(FieldError::Required)
    );
    // Fails for the second object only, so nothing is proposed.
    assert!(sheet.propose_edit("high", text("bb")).is_err());
    assert_eq!(sheet.propose_edit("kind", text("x")), Ok(None));
    assert_eq!(sheet.propose_edit("name", FieldValue::Flag(true)), Ok(None));
    assert_eq!(
        sheet
            .propose_edit("low", text("a"))
            .unwrap()
            .unwrap()
            .changes
            .len(),
        1
    );
}

#[test]
fn prp006_reset_of_a_group_spares_read_only_settings() {
    let mut sheet = two();
    let change = sheet.propose_reset("general").unwrap();
    assert_eq!(change.kind, ChangeKind::Reset);
    assert_eq!(change.changes.len(), 3);
    assert!(sheet.resettable("general") && sheet.changed("kind") && !sheet.resettable("kind"));
    sheet.apply(&change);
    assert!(!sheet.changed("general") && !sheet.resettable("general"));
    assert_eq!(sheet.propose_reset("general"), None);
    assert_eq!(sheet.propose_reset("kind"), None);
    assert_eq!(sheet.propose_reset("nowhere"), None);
}

#[test]
fn prp027_rows_follow_folding_and_search() {
    let sheet = two();
    let ids = |folded: &[&str], query: &str| {
        let folded: BTreeSet<Id> = folded.iter().map(|f| id(f)).collect();
        let rows = sheet.rows(&folded, query);
        rows.iter()
            .map(|&i| sheet.nodes()[i].id().to_string())
            .collect::<Vec<_>>()
    };
    let all = ["general", "name", "limits", "low", "high", "kind"];
    assert_eq!(ids(&[], ""), all);
    assert_eq!(ids(&["limits"], ""), ["general", "name", "limits", "kind"]);
    assert_eq!(ids(&["general"], "  "), ["general", "kind"]);
    assert_eq!(ids(&["general"], "HIGH"), ["general", "limits", "high"]);
    assert_eq!(ids(&[], "limits lo"), ["general", "limits", "low"]);
    assert!(ids(&[], "zebra").is_empty());
}

#[test]
fn prp004_a_rejection_ends_with_the_value_that_it_was_about() {
    let refused = Problem::Invalid(FieldError::Rejected("taken".into()));
    let object = |id: &str, name: &str| PropertyObject::new(id).value("name", text(name));
    let mut sheet = two();
    sheet.reject("name", "taken").unwrap();
    let selection = sheet.selection();
    // The same values, in another order.
    let same = vec![
        object("b", "Bob").value("low", text("c")),
        object("a", "Ada"),
    ];
    sheet.set_objects(same).unwrap();
    assert_eq!(sheet.problem("name"), Some(&refused));
    // Another setting changes.
    let other = vec![object("a", "Ada"), object("b", "Bob")];
    sheet.set_objects(other).unwrap();
    assert_eq!(sheet.problem("name"), Some(&refused));
    let replaced = vec![object("a", "Ada"), object("b", "Ben")];
    sheet.set_objects(replaced).unwrap();
    assert_eq!(sheet.problem("name"), None);
    assert_eq!(sheet.selection(), selection, "the same selection");
}

#[test]
fn prp007_the_inverse_restores_a_value_that_did_not_fit_its_kind() {
    let mut sheet = PropertySheet::new(properties()).unwrap();
    let wrong = PropertyObject::new("a").value("name", FieldValue::Flag(true));
    sheet.set_objects(vec![wrong]).unwrap();
    let change = sheet.propose_edit("name", text("Cy")).unwrap().unwrap();
    sheet.apply(&change);
    assert_eq!(sheet.problem("name"), None);
    sheet.apply(&change.inverse());
    let held = Reading::Same(FieldValue::Flag(true));
    assert_eq!(sheet.value("name"), Some(&held));
    assert_eq!(sheet.problem("name"), Some(&Problem::Unreadable));
}

#[test]
fn prp026_a_sheet_that_replaces_another_has_stamps_of_its_own() {
    let (first, second) = (two(), two());
    assert_ne!(first.instance(), second.instance());
    assert_ne!(first.selection(), second.selection());
    let (mut left, mut right) = (first.clone(), first.clone());
    assert_eq!(left.selection(), first.selection(), "a copy is the same");
    // Two copies that select something else differ from each other.
    left.set_objects(vec![PropertyObject::new("x")]).unwrap();
    right.set_objects(vec![PropertyObject::new("y")]).unwrap();
    assert_ne!(left.selection(), right.selection());
    assert_ne!(left.selection(), first.selection());
    assert_eq!(left.instance(), first.instance(), "the same settings");
}
