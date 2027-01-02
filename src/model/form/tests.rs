//! Unit tests of the form model.

use super::{CheckResult, FormEvent, FormOutput, FormState};
use crate::model::base::{Applied, Id, ModelError, RequestId};
use crate::model::form::{
    ChoiceOption, Condition, FieldError, FieldKind, FieldSpec, FieldValue, Rule,
};

fn text(value: &str) -> FieldValue {
    FieldValue::Text(value.into())
}

fn choice(value: &str) -> FieldValue {
    FieldValue::Choice(Some(Id::new(value)))
}

fn kind_of_account() -> FieldKind {
    let option = |id: &str| ChoiceOption {
        id: Id::new(id),
        label: id.into(),
    };
    FieldKind::Choice(vec![option("private"), option("company")])
}

fn form() -> FormState {
    let specs = vec![
        FieldSpec::new("name", "Name", FieldKind::Text)
            .rule(Rule::Required)
            .rule(Rule::MinLength(3))
            .checked(),
        FieldSpec::new("kind", "Kind", kind_of_account()),
        FieldSpec::new("company", "Company", FieldKind::Text)
            .rule(Rule::Required)
            .checked()
            .visible_if(Condition::Is(Id::new("kind"), choice("company"))),
        FieldSpec::new("vat", "VAT", FieldKind::Text)
            .visible_if(Condition::IsNot(Id::new("company"), text(""))),
        FieldSpec::new("secret", "Password", FieldKind::Secret),
        FieldSpec::new("again", "Repeat", FieldKind::Secret).rule(Rule::SameAs(Id::new("secret"))),
    ];
    FormState::new(specs).unwrap()
}

fn change(form: &mut FormState, id: &str, value: FieldValue) -> Vec<FormOutput> {
    form.apply(FormEvent::Changed(Id::new(id), value))
}

fn leave(form: &mut FormState, id: &str) -> Vec<FormOutput> {
    form.apply(FormEvent::Left(Id::new(id)))
}

fn request(out: &[FormOutput]) -> RequestId {
    match out.first() {
        Some(FormOutput::CheckNeeded { request_id, .. }) => *request_id,
        other => panic!("no request: {other:?}"),
    }
}

#[test]
fn frm001_bad_definitions_are_refused() {
    let field = |id: &str| FieldSpec::new(id, id, FieldKind::Text);
    let new = |specs| FormState::new(specs).map(|_| ()).unwrap_err().code();
    assert_eq!(new(vec![field("a"), field("a")]), "duplicate_id");
    let unknown = field("a").rule(Rule::SameAs(Id::new("b")));
    assert_eq!(new(vec![unknown]), "unknown_id");
    let later = field("a").visible_if(Condition::Is(Id::new("b"), text("x")));
    assert_eq!(new(vec![later, field("b")]), "out_of_order");
    let own = field("a").visible_if(Condition::Is(Id::new("a"), text("x")));
    assert_eq!(new(vec![own]), "out_of_order");
    let mut ok = FormState::new(vec![field("a")]).unwrap();
    let missing = ok.reject("z", "no");
    assert_eq!(missing, Err(ModelError::UnknownId { id: Id::new("z") }));
    assert!(ok.set_initial("a", FieldValue::Flag(true)).is_err());
}

#[test]
fn frm002_003_006_touched_changed_and_shown_errors() {
    let mut form = form();
    assert_eq!(form.error("name"), Some(FieldError::Required));
    assert_eq!(form.shown_error("name"), None);
    let _ = change(&mut form, "name", text("ab"));
    assert!(form.field("name").unwrap().changed());
    assert!(!form.field("name").unwrap().touched());
    assert_eq!(form.shown_error("name"), None);
    assert!(leave(&mut form, "name").is_empty());
    let short = Some(FieldError::TooShort { min: 3 });
    assert_eq!(form.shown_error("name"), short);
    let _ = change(&mut form, "name", text("abc"));
    assert_eq!(form.shown_error("name"), None);
    let _ = change(&mut form, "name", text(""));
    assert_eq!(form.shown_error("name"), Some(FieldError::Required));
}

#[test]
fn frm004_005_hidden_fields_do_not_count() {
    let mut form = form();
    assert!(!form.field("company").unwrap().visible());
    assert!(!form.field("vat").unwrap().visible());
    assert_eq!(form.error("company"), None);
    let _ = change(&mut form, "kind", choice("company"));
    assert!(form.field("company").unwrap().visible());
    assert!(!form.field("vat").unwrap().visible(), "company is empty");
    let _ = change(&mut form, "company", text("Acme"));
    assert!(form.field("vat").unwrap().visible());
    let _ = change(&mut form, "kind", choice("private"));
    assert!(!form.field("vat").unwrap().visible(), "company is hidden");
    assert_eq!(form.field("company").unwrap().value(), &text("Acme"));
    let _ = change(&mut form, "kind", choice("nothing"));
    assert_eq!(form.field("kind").unwrap().value(), &choice("private"));
}

#[test]
fn frm010_to_013_checks_follow_the_value() {
    let mut form = form();
    let _ = change(&mut form, "name", text("ann"));
    let first = request(&leave(&mut form, "name"));
    assert!(leave(&mut form, "name").is_empty(), "already asked");
    let out = change(&mut form, "name", text("anna"));
    let cancelled = FormOutput::Cancelled { request_id: first };
    assert_eq!(out, vec![cancelled]);
    let second = request(&leave(&mut form, "name"));
    assert!(second > first);
    let taken = CheckResult::Invalid("taken".into());
    assert_eq!(form.answer(first, taken.clone()), Applied::Stale);
    assert!(form.field("name").unwrap().is_checking());
    assert_eq!(form.answer(second, taken), Applied::Accepted);
    let error = Some(FieldError::Rejected("taken".into()));
    assert_eq!(form.shown_error("name"), error);
    assert!(leave(&mut form, "name").is_empty());
    let _ = change(&mut form, "name", text("anne"));
    let third = request(&leave(&mut form, "name"));
    let down = CheckResult::Failed("offline".into());
    assert_eq!(form.answer(third, down), Applied::Accepted);
    assert_eq!(form.first_invalid().map(Id::as_str), None);
    assert!(request(&leave(&mut form, "name")) > third);
}

#[test]
fn frm011_hiding_a_field_cancels_its_check() {
    let mut form = form();
    let _ = change(&mut form, "kind", choice("company"));
    let _ = change(&mut form, "company", text("Acme"));
    let id = request(&leave(&mut form, "company"));
    let out = change(&mut form, "kind", choice("private"));
    assert_eq!(out, vec![FormOutput::Cancelled { request_id: id }]);
    assert_eq!(form.answer(id, CheckResult::Valid), Applied::Stale);
}

#[test]
fn frm020_to_023_submit() {
    let mut form = form();
    let out = form.apply(FormEvent::Submit);
    let invalid = |id: &str| vec![FormOutput::Invalid { field: Id::new(id) }];
    assert_eq!(out, invalid("name"));
    assert_eq!(form.shown_error("name"), Some(FieldError::Required));
    let _ = change(&mut form, "name", text("anna"));
    let _ = change(&mut form, "secret", text("one"));
    let _ = change(&mut form, "again", text("two"));
    assert_eq!(form.apply(FormEvent::Submit), invalid("again"));
    let _ = change(&mut form, "again", text("one"));
    let out = form.apply(FormEvent::Submit);
    let id = request(&out);
    let waiting = FormOutput::Waiting {
        field: Id::new("name"),
    };
    assert_eq!(out.get(1), Some(&waiting));
    assert_eq!(form.apply(FormEvent::Submit), vec![waiting]);
    assert_eq!(form.answer(id, CheckResult::Valid), Applied::Accepted);
    let out = form.apply(FormEvent::Submit);
    let Some(FormOutput::Submitted(values)) = out.first() else {
        panic!("{out:?}");
    };
    let names: Vec<_> = values.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(names, ["name", "kind", "secret", "again"]);
    form.reject("name", "gone").unwrap();
    assert_eq!(form.field("name").unwrap().value(), &text("anna"));
    assert_eq!(form.apply(FormEvent::Submit), invalid("name"));
    let _ = change(&mut form, "name", text("anne"));
    assert_eq!(form.shown_error("name"), None);
}

#[test]
fn reset_returns_to_the_initial_values() {
    let mut form = form();
    form.set_initial("name", text("start")).unwrap();
    let _ = form.set("name", text("other"));
    assert!(!form.field("name").unwrap().touched());
    let id = request(&leave(&mut form, "name"));
    assert_eq!(form.reset(), vec![FormOutput::Cancelled { request_id: id }]);
    assert_eq!(form.field("name").unwrap().value(), &text("start"));
    assert!(!form.field("name").unwrap().changed());
}

#[test]
fn rules_read_text_by_characters_and_shape() {
    let rule = |rule: Rule, value: &str| {
        let spec = FieldSpec::new("a", "A", FieldKind::Text).rule(rule);
        let mut form = FormState::new(vec![spec]).unwrap();
        let _ = form.set("a", text(value));
        form.error("a")
    };
    assert_eq!(rule(Rule::MaxLength(2), "éé"), None);
    assert!(rule(Rule::MaxLength(2), "abc").is_some());
    assert_eq!(rule(Rule::Email, "a@b.de"), None);
    for bad in ["a", "a@b", "@b.de", "a@.de", "a b@c.de", "a@b@c.de"] {
        assert_eq!(rule(Rule::Email, bad), Some(FieldError::Email), "{bad}");
    }
    let even = Rule::custom("even", |_, values| {
        (values.text("a").len() % 2 == 1).then(|| "odd".into())
    });
    assert_eq!(rule(even, "a"), Some(FieldError::Custom("odd".into())));
}

#[cfg(any(
    feature = "charts-base",
    feature = "data-grid-base",
    feature = "planning-base"
))]
#[test]
fn date_rules_compare_dates() {
    let specs = vec![
        FieldSpec::new("from", "From", FieldKind::Text).rule(Rule::Date),
        FieldSpec::new("to", "To", FieldKind::Text).rule(Rule::NotBefore(Id::new("from"))),
    ];
    let mut form = FormState::new(specs).unwrap();
    let _ = form.set("from", text("2026-03-02"));
    let _ = form.set("to", text("2026-03-01"));
    let before = FieldError::DateBefore {
        other: Id::new("from"),
    };
    assert_eq!(form.error("to"), Some(before));
    let _ = form.set("to", text("2026-03-02"));
    assert_eq!(form.error("to"), None);
    let _ = form.set("to", text("2.3.2026"));
    assert_eq!(form.error("to"), Some(FieldError::Date));
}

#[test]
fn set_initial_reports_that_an_open_check_is_void() {
    let mut form = form();
    let _ = form.set("name", text("other"));
    let id = request(&leave(&mut form, "name"));
    let told = format!("{:?}", form.set_initial("name", text("start")));
    let cancelled = format!("{:?}", FormOutput::Cancelled { request_id: id });
    assert!(told.contains(&cancelled), "{told}");
}

#[test]
fn frm050_only_whole_days_of_the_calendar_are_dates() {
    let mut form = FormState::new(vec![FieldSpec::new("day", "Day", FieldKind::Date)]).unwrap();
    for (day, good) in [
        ("", true),
        ("2026-12-29", true),
        ("2024-02-29", true),
        ("2000-02-29", true),
        ("2026-02-29", false),
        ("1900-02-29", false),
        ("2026-04-31", false),
        ("2026-13-01", false),
        ("2026-00-10", false),
        ("2026-01-00", false),
        ("2026-1-1", false),
        ("2026-12-?", false),
        ("2026/12/29", false),
        ("２026-12-2", false),
        ("tomorrow", false),
    ] {
        let _ = form.set("day", text(day));
        let wanted = (!good).then_some(FieldError::IncompleteDate);
        assert_eq!(form.error("day"), wanted, "{day}");
    }
}

#[test]
fn frm052_a_list_takes_its_options_only() {
    let option = ChoiceOption {
        id: Id::new("a"),
        label: "A".into(),
    };
    let spec = FieldSpec::new("list", "List", FieldKind::List(vec![option]));
    let mut form = FormState::new(vec![spec]).unwrap();
    let _ = change(&mut form, "list", choice("b"));
    assert_eq!(
        form.field("list").unwrap().value(),
        &FieldValue::Choice(None)
    );
    let _ = change(&mut form, "list", choice("a"));
    assert!(form.field("list").unwrap().touched());
}
