//! Tests of designs (`FDS-001` to `FDS-017`).

use std::collections::BTreeMap;

use super::*;
use crate::model::form::{
    Fact, FieldError, FieldTest, FormEvent, FormOutput, FormState, Number, TestGroup, TestOp,
    TestPart,
};

fn field(id: &str, kind: DesignKind) -> DesignField {
    DesignField::new(id, id.to_uppercase(), kind)
}

/// Two pages: a name, a choice, a number and a day; then a group with two fields.
fn design() -> FormDesign {
    let pets = field("pet", DesignKind::Choice).options(&[("cat", "Cat"), ("dog", "Dog")]);
    let first = DesignSection::new(
        "who",
        "About you",
        vec![
            field("name", DesignKind::Text)
                .required()
                .limits("2", "5")
                .into(),
            pets.into(),
            field("age", DesignKind::Number).limits("18", "99.5").into(),
            field("day", DesignKind::Date)
                .limits("2027-01-01", "2027-01-31")
                .into(),
        ],
    );
    let children = vec![
        field("child", DesignKind::Text),
        field("born", DesignKind::Date),
    ];
    let group = DesignGroup::new("children", "Children", "Child", children);
    let second = DesignSection::new("more", "", vec![group.into()]);
    FormDesign::new(
        "Survey",
        vec![
            DesignPage::new("one", "First", vec![first]),
            DesignPage::new("two", "Second", vec![second]),
        ],
    )
    .unwrap()
}

fn text(value: &str) -> FieldValue {
    FieldValue::Text(value.into())
}

fn id(id: &str) -> Id {
    Id::new(id)
}

fn edited(design: &FormDesign, id: &str, edit: impl FnOnce(&mut DesignField)) -> DesignChange {
    let mut field = design.field(&Id::new(id)).unwrap().clone();
    edit(&mut field);
    DesignChange::Edited(DesignNode::Field(field))
}

/// `FDS-001`, `FDS-002`.
#[test]
fn fds001_a_design_is_written_and_read_again() {
    let mut design = design();
    let change = edited(&design, "name", |f| {
        f.start = Some(text("Ada"));
        f.help = "As in your passport".into();
        f.wide = true;
    });
    design.apply(change).unwrap();
    let read = FormDesign::from_json(&design.to_json()).unwrap();
    assert_eq!(read, design);
    assert_eq!(read.to_json(), design.to_json());
}

/// `FDS-003`: what a newer release stored survives a change of this one.
#[test]
fn fds003_unknown_settings_and_kinds_survive() {
    let stored = r#"{"schema_version": 7, "title": "T", "theme": {"color": [1, 2]}, "pages": [
        {"id": "p", "icon": "star", "sections": [{"id": "s", "fold": true, "parts": [
            {"id": "a", "kind": "text", "label": "A", "mask": "99"},
            {"id": "b", "kind": "rating", "label": "B", "options": {"stars": 5}, "required": "maybe"},
            {"id": "c", "kind": "list", "label": "C", "options": [{"id": "x", "label": "X", "image": "x.png"}]},
            {"id": "g", "kind": "group", "label": "G", "sum": "a", "fields": [{"id": "d", "kind": "flag", "odd": 1}]}
        ]}]}]}"#;
    let mut design = FormDesign::from_json(stored).unwrap();
    assert_eq!(
        design.field(&id("b")).unwrap().kind,
        DesignKind::Other("rating".into())
    );
    design
        .apply(edited(&design, "a", |f| f.label = "Other".into()))
        .unwrap();
    let to = DesignPlace::inside(id("s"), 0);
    design
        .apply(DesignChange::Moved { id: id("b"), to })
        .unwrap();
    let out: Value = serde_json::from_str(&design.to_json()).unwrap();
    assert_eq!(out["schema_version"], 7);
    assert_eq!(out["theme"]["color"][1], 2);
    let section = &out["pages"][0]["sections"][0];
    assert_eq!(
        (&out["pages"][0]["icon"], &section["fold"]),
        (&"star".into(), &true.into())
    );
    let parts = &section["parts"];
    assert_eq!(parts[0]["options"]["stars"], 5);
    assert_eq!(parts[0]["required"], "maybe");
    assert_eq!(
        (&parts[1]["mask"], &parts[1]["label"]),
        (&"99".into(), &"Other".into())
    );
    assert_eq!(parts[2]["options"][0]["image"], "x.png");
    assert_eq!(
        (&parts[3]["sum"], &parts[3]["fields"][0]["odd"]),
        (&"a".into(), &1.into())
    );
    // The form leaves the unknown field out.
    assert!(design.form_state().unwrap().field("b").is_none());
    assert_eq!(design.problems()[0].fault, DesignFault::OtherKind);
}

/// `FDS-004`: strange data is refused, not guessed at.
#[test]
fn fds004_strange_data_is_refused() {
    let code = |text: &str| FormDesign::from_json(text).unwrap_err().code();
    assert_eq!(code(""), "invalid_domain");
    assert_eq!(code("[]"), "invalid_domain");
    assert_eq!(code("{}"), "invalid_domain", "no version");
    assert_eq!(
        code(r#"{"schema_version": 1, "pages": 3}"#),
        "invalid_domain"
    );
    let pages = |pages: String| format!(r#"{{"schema_version": 1, "pages": [{pages}]}}"#);
    assert_eq!(
        code(&pages(r#"{"id": "a"}, {"id": "a"}"#.into())),
        "duplicate_id"
    );
    assert_eq!(code(&pages(r#"{"id": "a/b"}"#.into())), "duplicate_id");
    assert_eq!(
        code(&pages(r#"{"title": "no id"}"#.into())),
        "invalid_domain"
    );
    let many: Vec<String> = (0..51).map(|n| format!(r#"{{"id": "{n}"}}"#)).collect();
    assert_eq!(code(&pages(many.join(","))), "limit_exceeded");
    let long = "x".repeat(DESIGN_TEXT + 1);
    assert_eq!(
        code(&pages(format!(r#"{{"id": "a", "title": "{long}"}}"#))),
        "limit_exceeded"
    );
    assert_eq!(code(&"[".repeat(100_000)), "invalid_domain");
    // What can be made can also be read, so the whole has a limit too.
    let text = "x".repeat(DESIGN_TEXT);
    let fields = (0..DESIGN_PARTS).map(|at| {
        let field = DesignField::new(format!("f{at}"), &text, DesignKind::Text);
        field.help(&text).limits(&text, "").into()
    });
    let section = DesignSection::new("s", "", fields.collect());
    let all = FormDesign::new("", vec![DesignPage::new("p", "", vec![section])]);
    assert_eq!(all.unwrap_err().code(), "limit_exceeded");
}

/// `FDS-005`, `FDS-006`: each change gives the one that undoes it, and that gives the change again.
#[test]
fn fds005_every_change_can_be_undone_and_redone() {
    let start = design();
    let page = DesignPage::new("new", "New", vec![DesignSection::new("s", "", Vec::new())]);
    let changes = [
        DesignChange::Titled("Other".into()),
        DesignChange::Inserted {
            node: DesignNode::Page(page),
            to: DesignPlace::page(1),
        },
        DesignChange::Inserted {
            node: DesignNode::Field(field("x", DesignKind::Flag)),
            to: DesignPlace::inside(id("children"), 1),
        },
        DesignChange::Removed(id("one")),
        DesignChange::Removed(id("born")),
        DesignChange::Moved {
            id: id("name"),
            to: DesignPlace::inside(id("who"), 3),
        },
        DesignChange::Moved {
            id: id("age"),
            to: DesignPlace::inside(id("children"), 0),
        },
        DesignChange::Moved {
            id: id("who"),
            to: DesignPlace::inside(id("two"), 1),
        },
        DesignChange::Moved {
            id: id("two"),
            to: DesignPlace::page(0),
        },
        edited(&start, "pet", |f| f.options.clear()),
    ];
    for change in changes {
        let mut design = start.clone();
        let undo = design.apply(change.clone()).unwrap();
        let after = design.clone();
        assert_ne!(design, start, "{change:?}");
        let redo = design.apply(undo).unwrap();
        assert_eq!(design, start, "{change:?}");
        design.apply(redo).unwrap();
        assert_eq!(design, after, "{change:?}");
    }
}

/// `FDS-007`: what does not fit changes nothing.
#[test]
fn fds007_a_change_that_does_not_fit_changes_nothing() {
    let start = design();
    let group = DesignNode::Group(DesignGroup::new("g", "G", "", Vec::new()));
    let inserted = |node: &DesignNode, to| DesignChange::Inserted {
        node: node.clone(),
        to,
    };
    let twice = DesignNode::Field(field("name", DesignKind::Text));
    let wrong = [
        (
            inserted(&group, DesignPlace::inside(id("children"), 0)),
            "unknown_id",
        ),
        (inserted(&group, DesignPlace::page(0)), "unknown_id"),
        (
            inserted(&group, DesignPlace::inside(id("who"), 9)),
            "out_of_order",
        ),
        (
            inserted(&twice, DesignPlace::inside(id("more"), 0)),
            "duplicate_id",
        ),
        (DesignChange::Removed(id("nothing")), "unknown_id"),
        (
            DesignChange::Moved {
                id: id("children"),
                to: DesignPlace::inside(id("children"), 0),
            },
            "unknown_id",
        ),
        (
            DesignChange::Edited(DesignNode::Field(field("who", DesignKind::Text))),
            "unknown_id",
        ),
    ];
    for (change, code) in wrong {
        let mut design = start.clone();
        assert_eq!(
            design.apply(change.clone()).unwrap_err().code(),
            code,
            "{change:?}"
        );
        assert_eq!(design, start);
    }
}

/// `FDS-008`: a new field never gets the identity, and so the answers, of a removed one.
#[test]
fn fds008_identities_never_come_back() {
    let mut design = FormDesign::empty("");
    let to = || DesignPlace::inside(Id::new("section-2"), 0);
    let add = |design: &mut FormDesign| {
        let id = design.new_id("field");
        let node = DesignNode::Field(DesignField::new(id.as_str(), "", DesignKind::Text));
        design
            .apply(DesignChange::Inserted { node, to: to() })
            .unwrap();
        id
    };
    let first = add(&mut design);
    design.apply(DesignChange::Removed(first.clone())).unwrap();
    let mut design = FormDesign::from_json(&design.to_json()).unwrap();
    assert_ne!(add(&mut design), first);
}

/// `FDS-010`, `FDS-011`: the form has the rules, limits and start values of the design.
#[test]
fn fds010_the_form_follows_the_design() {
    let mut design = design();
    design
        .apply(edited(&design, "age", |f| f.start = Some(text("30"))))
        .unwrap();
    design
        .apply(edited(&design, "child", |f| f.start = Some(text("Kim"))))
        .unwrap();
    let mut form: FormState = design.form_state().unwrap();
    assert_eq!(form.field("age").unwrap().value(), &text("30"));
    form.apply(FormEvent::RowAdded(id("children")));
    assert_eq!(form.row_fields("children", 1)[0].value(), &text("Kim"));
    let mut error = |field: &str, value: &str| {
        form.set(field, text(value));
        form.error(field)
    };
    assert_eq!(error("name", ""), Some(FieldError::Required));
    assert_eq!(error("name", "A"), Some(FieldError::TooShort { min: 2 }));
    assert_eq!(
        error("name", "Babbage"),
        Some(FieldError::TooLong { max: 5 })
    );
    assert_eq!(error("name", "Ada"), None);
    assert!(matches!(
        error("age", "17.9"),
        Some(FieldError::TooSmall { .. })
    ));
    assert!(matches!(
        error("age", "99.51"),
        Some(FieldError::TooLarge { .. })
    ));
    assert_eq!(error("age", "?1,5"), Some(FieldError::NotNumber));
    assert_eq!(error("age", "99.50"), None);
    assert!(matches!(
        error("day", "2026-12-31"),
        Some(FieldError::TooEarly { .. })
    ));
    assert!(matches!(
        error("day", "2027-02-01"),
        Some(FieldError::TooLate { .. })
    ));
    assert_eq!(error("day", "2027-01-31"), None);
    let out = form.apply(FormEvent::Submit);
    assert!(matches!(&out[..], [FormOutput::Submitted(values)] if values.len() == 6));
    let layout = design.layout();
    assert_eq!(layout.pages.len(), 2);
    assert_eq!(layout.pages[0].sections[0].parts.len(), 4);
}

/// `FDS-012`: what does not work is named at its place.
#[test]
fn fds012_problems_are_named() {
    let faults = |edit: fn(&mut DesignField), of: &str| -> Vec<DesignFault> {
        let mut design = design();
        design.apply(edited(&design, of, edit)).unwrap();
        design.form_state().unwrap();
        let problems = design.problems();
        assert!(problems.iter().all(|problem| problem.at == id(of)));
        problems.iter().map(|problem| problem.fault).collect()
    };
    assert_eq!(design().problems(), []);
    assert_eq!(
        faults(|f| f.label = " ".into(), "name"),
        [DesignFault::NoLabel]
    );
    assert_eq!(
        faults(|f| f.options.clear(), "pet"),
        [DesignFault::NoOptions]
    );
    assert_eq!(
        faults(|f| f.options[0].label.clear(), "pet"),
        [DesignFault::EmptyOption]
    );
    assert_eq!(
        faults(|f| f.options[0].label = "Dog".into(), "pet"),
        [DesignFault::SameOption]
    );
    assert_eq!(
        faults(|f| f.least = "many".into(), "age"),
        [DesignFault::LimitUnread]
    );
    assert_eq!(
        faults(|f| f.least = "100".into(), "age"),
        [DesignFault::LimitsCrossed]
    );
    assert_eq!(
        faults(|f| f.start = Some(text("7")), "age"),
        [DesignFault::StartRefused]
    );
    let gone = Some(FieldValue::Choice(Some(Id::new("cow"))));
    let mut design = design();
    design
        .apply(edited(&design, "pet", |f| f.start = gone))
        .unwrap();
    assert_eq!(design.problems()[0].fault, DesignFault::StartRefused);
    assert_eq!(
        design.form_state().unwrap().field("pet").unwrap().value(),
        &FieldValue::Choice(None)
    );
}

/// `FDS-014`, `FDS-015`: a change says what it does to answers that are there.
#[test]
fn fds014_changes_name_the_answers_that_they_harm() {
    let design = design();
    let answers = ["name", "pet", "age", "child"].map(|f| (id(f), 3));
    let answers: BTreeMap<Id, usize> = answers.into_iter().chain([(id("day"), 0)]).collect();
    let harm = |change: DesignChange| -> Vec<(String, AnswerHarm)> {
        let all = design.answered(&change, &answers).into_iter();
        all.map(|a| (a.field.to_string(), a.harm)).collect()
    };
    let one = |field: &str, harm| vec![(field.to_owned(), harm)];
    assert_eq!(harm(DesignChange::Removed(id("day"))), []);
    assert_eq!(harm(DesignChange::Removed(id("one"))).len(), 3);
    assert_eq!(
        harm(DesignChange::Removed(id("children"))),
        one("child", AnswerHarm::Removed)
    );
    let into = |inside: &str| DesignChange::Moved {
        id: id("name"),
        to: DesignPlace::inside(id(inside), 0),
    };
    assert_eq!(harm(into("children")), one("name", AnswerHarm::Regrouped));
    assert_eq!(harm(into("more")), []);
    let edit = |of: &str, f: fn(&mut DesignField)| harm(edited(&design, of, f));
    assert_eq!(edit("name", |f| f.label = "N".into()), []);
    assert_eq!(edit("name", |f| f.kind = DesignKind::Lines), []);
    assert_eq!(
        edit("name", |f| f.kind = DesignKind::Number),
        one("name", AnswerHarm::OtherKind)
    );
    assert_eq!(
        edit("name", |f| f.kind = DesignKind::Email),
        one("name", AnswerHarm::OtherKind)
    );
    assert_eq!(edit("age", |f| f.kind = DesignKind::Text), []);
    let gone = AnswerHarm::OptionsGone(vec!["Dog".into()]);
    assert_eq!(edit("pet", |f| _ = f.options.pop()), one("pet", gone));
    assert_eq!(edit("pet", |f| f.options[1].label = "Hound".into()), []);
    assert_eq!(
        edit("age", |f| f.required = true),
        one("age", AnswerHarm::Stricter)
    );
    assert_eq!(edit("age", |f| f.least = "9".into()), []);
    assert_eq!(
        edit("age", |f| f.least = "20".into()),
        one("age", AnswerHarm::Stricter)
    );
    assert_eq!(edit("age", |f| f.most = "100".into()), []);
    assert_eq!(
        edit("age", |f| f.most = "50".into()),
        one("age", AnswerHarm::Stricter)
    );
    assert!(AnswerHarm::Removed.loses_answers() && !AnswerHarm::Stricter.loses_answers());
}

fn only_if(field: &str, op: TestOp, value: Option<Fact>) -> Conditions {
    let test = FieldTest {
        number: 1,
        field: id(field),
        op,
        value,
    };
    let root = TestGroup {
        parts: vec![TestPart::Test(test)],
        ..TestGroup::default()
    };
    Conditions::new(root).unwrap()
}

/// `FDS-016`: the form shows a field only while its condition holds, in the rows of a group too.
#[test]
fn fds016_conditions_decide_what_the_form_shows() {
    let mut design = design();
    let adult = Some(Fact::Number(Number::parse("21").unwrap()));
    let condition = only_if("age", TestOp::AtLeast, adult);
    design
        .apply(edited(&design, "day", |f| f.shown_if = condition))
        .unwrap();
    let named = only_if("child", TestOp::Present, None);
    design
        .apply(edited(&design, "born", |f| f.shown_if = named))
        .unwrap();
    assert_eq!(design.problems(), []);
    assert_eq!(FormDesign::from_json(&design.to_json()).unwrap(), design);
    let mut form = design.form_state().unwrap();
    assert!(!form.field("day").unwrap().visible());
    form.set("age", text("20.9"));
    assert!(!form.field("day").unwrap().visible());
    form.set("age", text("21.0"));
    assert!(form.field("day").unwrap().visible());
    form.apply(FormEvent::RowAdded(id("children")));
    form.apply(FormEvent::RowAdded(id("children")));
    form.set("children/2/child", text("Kim"));
    let shown = |row| form.row_fields("children", row)[1].visible();
    assert_eq!((shown(1), shown(2)), (false, true));
}

/// `FDS-016`: a test of an option that is gone holds for nothing, also not as the opposite.
#[test]
fn fds016_a_test_of_an_option_that_is_gone_never_holds() {
    let shown = |option: &str| {
        let mut design = design();
        let other = only_if("pet", TestOp::IsNot, Some(Fact::Choice(id(option))));
        design
            .apply(edited(&design, "day", |f| f.shown_if = other))
            .unwrap();
        let mut form = design.form_state().unwrap();
        form.set("pet", FieldValue::Choice(Some(id("cat"))));
        form.field("day").unwrap().visible()
    };
    assert_eq!(
        (shown("dog"), shown("cat"), shown("gone")),
        (true, false, false)
    );
}

/// `FDS-013`, `FDS-017`: a condition names only what stands before it, and a copy of a group names its
/// own fields.
#[test]
fn fds013_conditions_name_what_stands_before_them() {
    let mut design = design();
    let facts = |of: &str| -> Vec<String> {
        let facts = design.facts_for(&id(of));
        facts.into_iter().map(|fact| fact.id.to_string()).collect()
    };
    assert_eq!(facts("name"), [""; 0]);
    assert_eq!(facts("age"), ["name", "pet"]);
    assert_eq!(facts("born"), ["name", "pet", "age", "day", "child"]);
    let named = only_if("child", TestOp::Present, None);
    design
        .apply(edited(&design, "born", |f| f.shown_if = named.clone()))
        .unwrap();
    design
        .apply(edited(&design, "name", |f| f.shown_if = named))
        .unwrap();
    let problems = design.problems();
    assert_eq!(problems.len(), 1);
    assert_eq!(
        (&problems[0].at, problems[0].fault),
        (&id("name"), DesignFault::Condition)
    );
    let DesignNode::Group(copy) = design.node(&id("children")).unwrap().copied(&design) else {
        panic!("no group");
    };
    assert_eq!(
        copy.fields[1].shown_if.root().tests()[0].field,
        copy.fields[0].id
    );
    let to = DesignPlace::inside(id("more"), 1);
    design
        .apply(DesignChange::Inserted {
            node: DesignNode::Group(copy),
            to,
        })
        .unwrap();
}

/// `FDS-003`: a condition that this release cannot read is named and written again.
#[test]
fn fds003_a_newer_condition_survives() {
    let stored = r#"{"schema_version": 1, "pages": [{"id": "p", "sections": [{"id": "s", "parts": [
        {"id": "a", "kind": "text", "label": "A", "shown_if": {"schema_version": 99, "moon": "full"}}
    ]}]}]}"#;
    let design = FormDesign::from_json(stored).unwrap();
    assert_eq!(design.problems()[0].fault, DesignFault::Condition);
    assert!(design.to_json().contains("moon"));
}

/// `FDS-009`: the keys lead through every place, also into a group and to another page, and back.
#[test]
fn fds009_a_field_steps_through_all_places() {
    let mut design = design();
    let walk = |design: &mut FormDesign, forward: bool| -> Vec<String> {
        let mut out = Vec::new();
        while let Some(to) = design.next_place(&id("day"), forward) {
            out.push(format!("{} {}", to.inside.as_ref().unwrap(), to.at));
            design
                .apply(DesignChange::Moved { id: id("day"), to })
                .unwrap();
        }
        out
    };
    let there = walk(&mut design, true);
    assert_eq!(
        there,
        ["more 0", "children 0", "children 1", "children 2", "more 1"]
    );
    let back = walk(&mut design, false);
    assert_eq!(back.len(), 8);
    assert_eq!(back.last().unwrap(), "who 0");
    assert_eq!(
        design.next_place(&id("children"), false),
        Some(DesignPlace::inside(id("who"), 4))
    );
    assert_eq!(
        design.next_place(&id("who"), true),
        Some(DesignPlace::inside(id("two"), 0))
    );
    assert_eq!(design.next_place(&id("two"), true), None);
}

/// `FDS-003`: a setting that a newer release writes in another way is kept and named, until the user
/// sets another one.
#[test]
fn fds003_a_setting_written_in_another_way_survives() {
    let field =
        r#"{"id":"a","kind":"list","label":"A","least":1,"required":"if","start":["o"],"wide":2}"#;
    let group = r#"{"id":"g","kind":"group","label":"G","item":"I","min":"few","max":5}"#;
    let text = format!(
        r#"{{"schema_version":1,"next":9,"pages":[{{"id":"p","sections":[{{"id":"s","columns":3,"parts":[{field},{group}]}}]}}]}}"#
    );
    let mut design = FormDesign::from_json(&text).unwrap();
    let pages =
        |text: &str| serde_json::from_str::<serde_json::Value>(text).unwrap()["pages"].clone();
    assert_eq!(pages(&design.to_json()), pages(&text));
    let newer = |design: &FormDesign| {
        let all = design.problems().into_iter();
        let newer = all.filter(|p| p.fault == DesignFault::NewerSetting);
        newer.map(|p| p.at.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(newer(&design), ["a", "g"]);
    let mut section = design.sections().next().unwrap().clone();
    section.two_columns = true;
    design
        .apply(DesignChange::Edited(DesignNode::Section(section)))
        .unwrap();
    let change = edited(&design, "a", |field| {
        field.required = true;
        field.help = "Help".into();
    });
    design.apply(change).unwrap();
    let written = pages(&design.to_json());
    let section = &written[0]["sections"][0];
    assert_eq!(section["columns"], 2);
    assert_eq!(section["parts"][0]["required"], true);
    assert_eq!(section["parts"][0]["start"], serde_json::json!(["o"]));
}

/// `FDS-002`, `FDS-003`: a setting that the user replaces is no longer one of a newer release, and an
/// undo brings it back.
#[test]
fn fds003_a_replaced_setting_is_gone_until_the_undo() {
    let field = r#"{"id":"a","kind":"number","label":"A","least":1,"required":"if"}"#;
    let group =
        r#"{"id":"g","kind":"group","label":"G","min":"few","max":5,"shown_if":{"future":[1]}}"#;
    let text = format!(
        r#"{{"schema_version":1,"next":9,"pages":[{{"id":"p","sections":[{{"id":"s","columns":3,"parts":[{field},{group}]}}]}}]}}"#
    );
    let first = FormDesign::from_json(&text).unwrap();
    let mut design = first.clone();
    let mut section = design.sections().next().unwrap().clone();
    section.two_columns = true;
    for part in &mut section.parts {
        match part {
            DesignPart::Field(field) => (field.required, field.least) = (true, "2".into()),
            DesignPart::Group(group) => {
                group.min = 1;
                group.shown_if = only_if("a", TestOp::Present, None);
            }
        }
    }
    let edit = DesignChange::Edited(DesignNode::Section(section));
    let undo = design.apply(edit).unwrap();
    let again = FormDesign::from_json(&design.to_json()).unwrap();
    assert_eq!(again, design);
    let newer = |design: &FormDesign| {
        let all = design.problems().into_iter();
        all.filter(|p| matches!(p.fault, DesignFault::NewerSetting | DesignFault::Condition))
            .count()
    };
    assert_eq!((newer(&first), newer(&design)), (3, 0));
    let off = edited(&design, "a", |field| field.required = false);
    design.apply(off).unwrap();
    assert!(!design.to_json().contains(r#""if""#));
    design.apply(undo).unwrap();
    assert_eq!(design, first);
}

/// `FDS-008`: an identity with a number beyond all others leaves room for more.
#[test]
fn fds008_a_number_without_end_does_not_stop_new_identities() {
    let last = u64::MAX;
    let text = format!(
        r#"{{"schema_version":1,"next":{last},"pages":[{{"id":"page-{last}","sections":[{{"id":"s","parts":[]}}]}}]}}"#
    );
    let mut design = FormDesign::from_json(&text).unwrap();
    for at in 0..3 {
        let id = design.new_id("field");
        let to = DesignPlace::inside(Id::new("s"), at);
        let node = DesignNode::Field(field(id.as_str(), DesignKind::Text));
        design.apply(DesignChange::Inserted { node, to }).unwrap();
    }
    assert_eq!(design.fields().count(), 3);
}

/// `FDS-009`, `FDS-014`: a field with answers goes past a group and keeps them.
#[test]
fn fds009_a_way_past_groups() {
    let inner = field("inner", DesignKind::Text);
    let group = DesignGroup::new("g", "G", "I", vec![inner]);
    let parts = vec![
        field("a", DesignKind::Text).into(),
        group.into(),
        field("b", DesignKind::Text).into(),
    ];
    let section = DesignSection::new("s", "", parts);
    let design = FormDesign::new("", vec![DesignPage::new("p", "", vec![section])]).unwrap();
    let inside = |id: &str, at| Some(DesignPlace::inside(Id::new(id), at));
    assert_eq!(design.next_place(&id("a"), true), inside("g", 0));
    assert_eq!(design.next_place_beside(&id("a"), true), inside("s", 1));
    assert_eq!(design.next_place_beside(&id("b"), false), inside("s", 1));
    assert_eq!(design.next_place_beside(&id("inner"), true), None);
    let (to, group) = design.across(&id("b")).unwrap();
    assert_eq!((Some(to), group.is_some()), (inside("g", 1), true));
    let (to, group) = design.across(&id("inner")).unwrap();
    assert_eq!((Some(to), group.is_some()), (inside("s", 2), false));
}
