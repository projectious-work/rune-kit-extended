//! `forms-and-validation@v2`, the model (`FRM-001` to `FRM-023`, `FRM-040`, `FRM-050`).

use rune_kit_extended::model::base::{Applied, ModelError, RequestId};
use rune_kit_extended::model::form::{
    CheckResult, ChoiceOption, Condition, FieldError, FieldKind, FieldSpec, FieldValue, FormEvent,
    FormOutput, FormState, Rule,
};
use rune_kit_extended::view::patterns::FormEdits;

use crate::common::id;

pub fn text(value: &str) -> FieldValue {
    FieldValue::Text(value.to_owned())
}

pub fn choice(value: &str) -> FieldValue {
    FieldValue::Choice(Some(id(value)))
}

pub fn options(names: &[(&str, &str)]) -> Vec<ChoiceOption> {
    let all = names.iter();
    all.map(|(name, label)| ChoiceOption {
        id: id(name),
        label: (*label).to_owned(),
    })
    .collect()
}

fn plain(name: &str) -> FieldSpec {
    FieldSpec::new(name, name.to_uppercase(), FieldKind::Text)
}

fn form(specs: Vec<FieldSpec>) -> FormState {
    FormState::new(specs).expect("a form")
}

fn code(specs: Vec<FieldSpec>) -> &'static str {
    FormState::new(specs).expect_err("refused").code()
}

fn change(state: &mut FormState, name: &str, value: FieldValue) -> Vec<FormOutput> {
    state.apply(FormEvent::Changed(id(name), value))
}

fn leave(state: &mut FormState, name: &str) -> Vec<FormOutput> {
    state.apply(FormEvent::Left(id(name)))
}

fn is_visible(state: &FormState, name: &str) -> bool {
    state.field(name).expect("a field").visible()
}

/// The identity of the only request among the outputs.
fn request(outputs: &[FormOutput]) -> RequestId {
    let mut all = outputs.iter().filter_map(|o| match o {
        FormOutput::CheckNeeded { request_id, .. } => Some(*request_id),
        _ => None,
    });
    let first = all.next().unwrap_or_else(|| panic!("no check"));
    assert!(all.next().is_none(), "one request only");
    first
}

fn asks(outputs: &[FormOutput]) -> bool {
    outputs
        .iter()
        .any(|o| matches!(o, FormOutput::CheckNeeded { .. }))
}

fn cancels(outputs: &[FormOutput], which: RequestId) -> bool {
    outputs
        .iter()
        .any(|o| matches!(o, FormOutput::Cancelled { request_id } if *request_id == which))
}

fn submitted(outputs: &[FormOutput]) -> Option<Vec<(String, FieldValue)>> {
    outputs.iter().find_map(|o| match o {
        FormOutput::Submitted(all) => Some(
            all.iter()
                .map(|(name, value)| (name.as_str().to_owned(), value.clone()))
                .collect(),
        ),
        _ => None,
    })
}

fn first_invalid(outputs: &[FormOutput]) -> Option<String> {
    outputs.iter().find_map(|o| match o {
        FormOutput::Invalid { field } => Some(field.as_str().to_owned()),
        _ => None,
    })
}

/// A kind, private or company, and a company name that is needed for a company.
fn conditional() -> FormState {
    let kinds = options(&[("private", "Private"), ("company", "Company")]);
    form(vec![
        FieldSpec::new("kind", "Kind", FieldKind::Choice(kinds)),
        plain("firm")
            .rule(Rule::Required)
            .visible_if(Condition::Is(id("kind"), choice("company"))),
    ])
}

/// `FRM-001`: a field identity twice.
#[test]
fn frm001_a_field_identity_twice_is_refused() {
    assert_eq!(
        FormState::new(vec![plain("a"), plain("b"), plain("a")]).err(),
        Some(ModelError::DuplicateId { id: id("a") })
    );
}

/// `FRM-001`: a condition or a rule that names an unknown field.
#[test]
fn frm001_unknown_names_in_conditions_and_rules_are_refused() {
    let is = Condition::Is(id("no"), text("x"));
    let is_not = Condition::IsNot(id("no"), text("x"));
    assert_eq!(code(vec![plain("a").visible_if(is)]), "unknown_id");
    assert_eq!(code(vec![plain("a").visible_if(is_not)]), "unknown_id");
    assert_eq!(
        code(vec![plain("a").rule(Rule::SameAs(id("no")))]),
        "unknown_id"
    );
    let end = FieldSpec::new("end", "End", FieldKind::Date).rule(Rule::NotBefore(id("no")));
    assert_eq!(code(vec![end]), "unknown_id");
}

/// `FRM-001`: a condition on its own or a later field; one on an earlier field is fine, and a rule
/// may name a later field.
#[test]
fn frm001_a_condition_looks_back_only() {
    let on = |name: &str| Condition::Is(id(name), text("x"));
    assert_eq!(code(vec![plain("a").visible_if(on("a"))]), "out_of_order");
    assert_eq!(
        code(vec![plain("a").visible_if(on("b")), plain("b")]),
        "out_of_order"
    );
    assert!(FormState::new(vec![plain("a"), plain("b").visible_if(on("a"))]).is_ok());
    let rule = plain("a").rule(Rule::SameAs(id("b")));
    assert!(FormState::new(vec![rule, plain("b")]).is_ok());
}

/// `FRM-002`, FJ1.1: a field is touched when the user leaves it or makes a choice, and changed
/// while its value differs from the first one.
#[test]
fn frm002_touched_and_changed_are_reported() {
    let kinds = options(&[("x", "X"), ("y", "Y")]);
    let mut state = form(vec![
        plain("a"),
        plain("b"),
        FieldSpec::new("c", "C", FieldKind::Choice(kinds)),
    ]);
    state.set_initial("a", text("old")).unwrap();
    let at = |s: &FormState, name: &str| {
        let field = s.field(name).unwrap();
        (field.touched(), field.changed())
    };
    assert_eq!(at(&state, "a"), (false, false));
    change(&mut state, "a", text("new"));
    assert_eq!(at(&state, "a"), (false, true), "typing does not touch");
    change(&mut state, "a", text("old"));
    assert_eq!(at(&state, "a"), (false, false), "the first value is back");
    leave(&mut state, "a");
    assert_eq!(at(&state, "a"), (true, false));
    change(&mut state, "c", choice("x"));
    assert_eq!(at(&state, "c"), (true, true), "a choice touches");
    assert_eq!(at(&state, "b"), (false, false));
}

/// `FRM-003`, FJ1.2: the first rule that fails gives the error, always for the value of now.
#[test]
fn frm003_the_first_failing_rule_gives_the_error() {
    let rules = plain("a")
        .rule(Rule::Required)
        .rule(Rule::MinLength(3))
        .rule(Rule::Email)
        .rule(Rule::MaxLength(7));
    let mut state = form(vec![rules]);
    let mut error = |value: &str| {
        state.set("a", text(value));
        state.error("a")
    };
    assert_eq!(error(""), Some(FieldError::Required));
    assert_eq!(error("ab"), Some(FieldError::TooShort { min: 3 }));
    assert_eq!(error("abc"), Some(FieldError::Email), "3 are enough");
    assert_eq!(error("a@bc.de"), None, "7 signs are allowed");
    assert_eq!(error("a@bcd.de"), Some(FieldError::TooLong { max: 7 }));
}

/// `FRM-003`: an empty text or choice fails only `Required`.
#[test]
fn frm003_nothing_entered_fails_only_required() {
    let never = || Rule::custom("never", |_, _| Some("no".to_owned()));
    let kinds = options(&[("x", "X")]);
    let pick = FieldSpec::new("pick", "Pick", FieldKind::Choice(kinds)).rule(never());
    let mail = plain("mail").rule(Rule::MinLength(3)).rule(Rule::Email);
    let mut state = form(vec![mail.rule(never()), pick]);
    assert_eq!(state.error("mail"), None);
    assert_eq!(state.error("pick"), None);
    change(&mut state, "pick", choice("x"));
    assert_eq!(
        state.error("pick"),
        Some(FieldError::Custom("no".to_owned()))
    );
}

/// `FRM-004`, FJ2: a hidden field has no error and is not submitted, but keeps its value.
#[test]
fn frm004_fj2_a_conditional_field_comes_and_goes() {
    let mut state = conditional();
    assert!(!is_visible(&state, "firm"));
    change(&mut state, "kind", choice("company"));
    assert!(is_visible(&state, "firm"));
    assert_eq!(state.error("firm"), Some(FieldError::Required));
    change(&mut state, "firm", text("Gears"));
    change(&mut state, "kind", choice("private"));
    assert!(!is_visible(&state, "firm"));
    assert_eq!(state.error("firm"), None);
    assert_eq!(state.field("firm").unwrap().value(), &text("Gears"));
    let sent = submitted(&state.apply(FormEvent::Submit));
    assert_eq!(sent, Some(vec![("kind".to_owned(), choice("private"))]));
    change(&mut state, "kind", choice("company"));
    assert_eq!(state.field("firm").unwrap().value(), &text("Gears"));
}

/// `FRM-004`: the empty hidden field does not block the submit, and it is not checked.
#[test]
fn frm004_a_hidden_field_is_not_checked() {
    let only = Condition::Is(id("a"), text("show"));
    let name = plain("name").rule(Rule::Required).checked();
    let mut state = form(vec![plain("a"), name.visible_if(only)]);
    change(&mut state, "name", text("taken"));
    change(&mut state, "a", text("other"));
    let out = state.apply(FormEvent::Submit);
    assert!(!asks(&out));
    assert!(submitted(&out).is_some());
    assert!(!asks(&leave(&mut state, "name")));
}

/// `FRM-004`: no condition holds on a hidden field, neither `Is` nor `IsNot`.
#[test]
fn frm004_conditions_on_hidden_fields_do_not_hold() {
    let mut state = form(vec![
        plain("a"),
        plain("b").visible_if(Condition::Is(id("a"), text("1"))),
        plain("is").visible_if(Condition::Is(id("b"), text("2"))),
        plain("not").visible_if(Condition::IsNot(id("b"), text("2"))),
    ]);
    change(&mut state, "a", text("1"));
    change(&mut state, "b", text("2"));
    assert!(is_visible(&state, "is") && !is_visible(&state, "not"));
    change(&mut state, "b", text("3"));
    assert!(!is_visible(&state, "is") && is_visible(&state, "not"));
    change(&mut state, "b", text("2"));
    change(&mut state, "a", text("0"));
    assert!(!is_visible(&state, "is") && !is_visible(&state, "not"));
}

/// `FRM-005`, FJ4: a repeated password that differs, and an end before the start.
#[test]
fn frm005_fj4_cross_field_rules() {
    let mut state = form(vec![
        FieldSpec::new("one", "One", FieldKind::Secret),
        FieldSpec::new("two", "Two", FieldKind::Secret).rule(Rule::SameAs(id("one"))),
        FieldSpec::new("from", "From", FieldKind::Date),
        FieldSpec::new("to", "To", FieldKind::Date).rule(Rule::NotBefore(id("from"))),
    ]);
    change(&mut state, "one", text("abc"));
    change(&mut state, "two", text("abd"));
    let differs = FieldError::Differs { other: id("one") };
    assert_eq!(state.error("two"), Some(differs));
    change(&mut state, "one", text("abd"));
    assert_eq!(state.error("two"), None, "read from the values of now");
    change(&mut state, "from", text("2026-03-02"));
    change(&mut state, "to", text("2026-03-01"));
    let before = FieldError::DateBefore { other: id("from") };
    assert_eq!(state.error("to"), Some(before));
    change(&mut state, "to", text("2026-03-02"));
    assert_eq!(state.error("to"), None, "the same day is not before");
}

/// `FRM-005`: the rule passes while its other field is hidden.
#[test]
fn frm005_a_rule_on_a_hidden_field_passes() {
    let shown = || Condition::Is(id("a"), text("1"));
    let mut state = form(vec![
        plain("a"),
        plain("one").visible_if(shown()),
        plain("two").rule(Rule::SameAs(id("one"))),
        FieldSpec::new("from", "From", FieldKind::Date).visible_if(shown()),
        FieldSpec::new("to", "To", FieldKind::Date).rule(Rule::NotBefore(id("from"))),
    ]);
    change(&mut state, "a", text("1"));
    change(&mut state, "one", text("x"));
    change(&mut state, "two", text("y"));
    change(&mut state, "from", text("2026-03-02"));
    change(&mut state, "to", text("2026-03-01"));
    assert!(state.error("two").is_some() && state.error("to").is_some());
    change(&mut state, "a", text("0"));
    assert_eq!((state.error("two"), state.error("to")), (None, None));
}

/// `FRM-006`: the error of a rule is shown once the field is touched or a submit was tried.
#[test]
fn frm006_an_error_of_a_rule_waits_for_leaving_or_a_submit() {
    let must = |name: &str| plain(name).rule(Rule::Required);
    let mut state = form(vec![must("a"), must("b")]);
    assert_eq!(state.error("a"), Some(FieldError::Required));
    assert_eq!(state.shown_error("a"), None);
    leave(&mut state, "a");
    assert_eq!(state.shown_error("a"), Some(FieldError::Required));
    assert_eq!(state.shown_error("b"), None);
    state.apply(FormEvent::Submit);
    assert_eq!(state.shown_error("b"), Some(FieldError::Required));
}

/// `FRM-006`, FJ3.3: the answer of a check and a rejection are shown at once.
#[test]
fn frm006_answers_and_rejections_are_shown_at_once() {
    let mut state = form(vec![plain("a").checked(), plain("b")]);
    change(&mut state, "a", text("anna"));
    let asked = request(&leave(&mut state, "a"));
    let taken = CheckResult::Invalid("taken".to_owned());
    assert_eq!(state.answer(asked, taken), Applied::Accepted);
    // The contract names no variant for the answer `Invalid`, only that its text is shown.
    let shown = state.shown_error("a");
    assert!(
        matches!(&shown, Some(FieldError::Custom(t) | FieldError::Rejected(t)) if t == "taken"),
        "{shown:?}"
    );
    state.reject("b", "not you").unwrap();
    assert!(!state.field("b").unwrap().touched());
    assert_eq!(
        state.shown_error("b"),
        Some(FieldError::Rejected("not you".to_owned()))
    );
}

/// `FRM-007`: a change of another kind or of an unknown field changes nothing.
#[test]
fn frm007_a_change_that_does_not_fit_changes_nothing() {
    let kinds = options(&[("x", "X")]);
    let mut state = form(vec![
        plain("a"),
        FieldSpec::new("flag", "Flag", FieldKind::Flag),
        FieldSpec::new("pick", "Pick", FieldKind::Choice(kinds)),
    ]);
    state.set("a", text("kept"));
    let values = |s: &FormState| -> Vec<FieldValue> {
        s.fields().iter().map(|f| f.value().clone()).collect()
    };
    let before = values(&state);
    for (name, value) in [
        ("a", FieldValue::Flag(true)),
        ("a", choice("x")),
        ("flag", text("true")),
        ("pick", text("x")),
        ("pick", choice("unknown")),
        ("nobody", text("x")),
    ] {
        assert!(change(&mut state, name, value).is_empty(), "{name}");
        assert_eq!(values(&state), before, "{name}");
    }
}

/// `FRM-010`, FJ3.1: leaving asks once, if there is a value whose rules pass.
#[test]
fn frm010_fj3_leaving_asks_for_a_check_once() {
    let mut state = form(vec![plain("a").rule(Rule::MinLength(3)).checked()]);
    assert!(!asks(&leave(&mut state, "a")), "empty");
    change(&mut state, "a", text("an"));
    assert!(!asks(&leave(&mut state, "a")), "a rule fails");
    change(&mut state, "a", text("anna"));
    let out = leave(&mut state, "a");
    let first = request(&out);
    assert!(out.contains(&FormOutput::CheckNeeded {
        request_id: first,
        field: id("a"),
        value: text("anna"),
    }));
    assert!(state.field("a").unwrap().is_checking());
    assert!(!asks(&leave(&mut state, "a")), "the request is open");
    assert_eq!(state.answer(first, CheckResult::Valid), Applied::Accepted);
    assert!(!state.field("a").unwrap().is_checking());
    assert!(!asks(&leave(&mut state, "a")), "the answer is there");
    change(&mut state, "a", text("berta"));
    let second = request(&leave(&mut state, "a"));
    assert!(second.0 > first.0, "identities increase");
}

/// `FRM-010`: a choice and a submit ask, too; a standing rejection prevents it.
#[test]
fn frm010_a_choice_and_a_submit_ask() {
    let kinds = options(&[("x", "X")]);
    let pick = FieldSpec::new("pick", "Pick", FieldKind::Choice(kinds)).checked();
    let mut state = form(vec![pick]);
    request(&change(&mut state, "pick", choice("x")));

    let mut state = form(vec![plain("a").checked()]);
    change(&mut state, "a", text("anna"));
    request(&state.apply(FormEvent::Submit));

    let mut state = form(vec![plain("a").checked()]);
    change(&mut state, "a", text("anna"));
    state.reject("a", "no").unwrap();
    assert!(!asks(&leave(&mut state, "a")));
    assert!(!asks(&state.apply(FormEvent::Submit)));
}

/// `FRM-011`, `FRM-012`, FJ3.2: a change cancels the open request, and its late answer is stale.
#[test]
fn frm011_fj3_a_change_cancels_the_open_request() {
    let mut state = form(vec![plain("a").checked()]);
    change(&mut state, "a", text("anna"));
    let asked = request(&leave(&mut state, "a"));
    let out = change(&mut state, "a", text("annab"));
    assert!(cancels(&out, asked), "{out:?}");
    let late = CheckResult::Invalid("taken".to_owned());
    assert_eq!(state.answer(asked, late), Applied::Stale);
    assert_eq!(state.shown_error("a"), None);
}

/// `FRM-011`: hiding the field cancels its request.
#[test]
fn frm011_hiding_cancels_the_open_request() {
    let shown = Condition::Is(id("a"), text("1"));
    let mut state = form(vec![plain("a"), plain("b").checked().visible_if(shown)]);
    change(&mut state, "a", text("1"));
    change(&mut state, "b", text("anna"));
    let asked = request(&leave(&mut state, "b"));
    assert!(cancels(&change(&mut state, "a", text("0")), asked));
}

/// `FRM-012`: unknown and answered identities are stale and change nothing.
#[test]
fn frm012_an_answer_that_nobody_waits_for_is_stale() {
    let mut state = form(vec![plain("a").checked()]);
    change(&mut state, "a", text("anna"));
    let asked = request(&leave(&mut state, "a"));
    let no = || CheckResult::Invalid("no".to_owned());
    assert_eq!(state.answer(RequestId(asked.0 + 7), no()), Applied::Stale);
    assert!(state.field("a").unwrap().is_checking());
    assert_eq!(state.answer(asked, CheckResult::Valid), Applied::Accepted);
    assert_eq!(state.answer(asked, no()), Applied::Stale, "twice");
    assert_eq!(state.error("a"), None);
}

/// `FRM-013`: after `Failed`, the next leave or submit asks again.
#[test]
fn frm013_a_failed_check_is_asked_again() {
    let mut state = form(vec![plain("a").checked()]);
    let down = || CheckResult::Failed("offline".to_owned());
    change(&mut state, "a", text("anna"));
    let first = request(&leave(&mut state, "a"));
    assert_eq!(state.answer(first, down()), Applied::Accepted);
    assert_eq!(
        state.shown_error("a"),
        Some(FieldError::CheckFailed("offline".to_owned()))
    );
    let second = request(&leave(&mut state, "a"));
    assert!(second.0 > first.0);
    assert_eq!(state.answer(second, down()), Applied::Accepted);
    let third = request(&state.apply(FormEvent::Submit));
    assert!(third.0 > second.0);
}

/// `FRM-020`, FJ1.3: a submit names the first invalid field in order and sends nothing.
#[test]
fn frm020_a_submit_names_the_first_invalid_field() {
    let must = |name: &str| plain(name).rule(Rule::Required);
    let mut state = form(vec![plain("a"), must("b"), must("c")]);
    change(&mut state, "a", text("typed"));
    let out = state.apply(FormEvent::Submit);
    assert_eq!(first_invalid(&out).as_deref(), Some("b"));
    assert_eq!(submitted(&out), None);
    assert_eq!(state.first_invalid(), Some(&id("b")));
}

/// `FRM-021`: a submit waits for a check that it needs or that is open.
#[test]
fn frm021_a_submit_waits_for_checks() {
    let mut state = form(vec![plain("a").checked()]);
    change(&mut state, "a", text("anna"));
    for _ in 0..2 {
        let out = state.apply(FormEvent::Submit);
        assert!(out.contains(&FormOutput::Waiting { field: id("a") }));
        assert_eq!(submitted(&out), None);
    }
}

/// `FRM-022`: the values of the visible fields come in order.
#[test]
fn frm022_a_submit_gives_the_visible_values_in_order() {
    let kinds = options(&[("x", "X")]);
    let mut state = form(vec![
        plain("z"),
        FieldSpec::new("flag", "Flag", FieldKind::Flag),
        plain("gone").visible_if(Condition::Is(id("z"), text("no"))),
        FieldSpec::new("pick", "Pick", FieldKind::List(kinds)),
        plain("a"),
    ]);
    change(&mut state, "a", text("last"));
    change(&mut state, "flag", FieldValue::Flag(true));
    change(&mut state, "pick", choice("x"));
    change(&mut state, "z", text("first"));
    let sent = submitted(&state.apply(FormEvent::Submit)).expect("submitted");
    let expected = [
        ("z", text("first")),
        ("flag", FieldValue::Flag(true)),
        ("pick", choice("x")),
        ("a", text("last")),
    ];
    assert_eq!(sent, expected.map(|(name, value)| (name.to_owned(), value)));
}

/// `FRM-023`, FJ3.4: nothing typed is lost, and a rejection is shown until the value changes.
#[test]
fn frm023_fj3_submits_and_rejections_keep_the_values() {
    let mut state = form(vec![plain("a"), plain("b").rule(Rule::Required)]);
    change(&mut state, "a", text("one"));
    state.apply(FormEvent::Submit);
    assert_eq!(state.field("a").unwrap().value(), &text("one"));
    change(&mut state, "b", text("two"));
    assert!(submitted(&state.apply(FormEvent::Submit)).is_some());
    state.reject("a", "in use").unwrap();
    let values: Vec<_> = state.fields().iter().map(|f| f.value().clone()).collect();
    assert_eq!(values, [text("one"), text("two")]);
    change(&mut state, "b", text("three"));
    leave(&mut state, "a");
    let rejected = FieldError::Rejected("in use".to_owned());
    assert_eq!(state.shown_error("a"), Some(rejected));
    change(&mut state, "a", text("one more"));
    assert_eq!(state.shown_error("a"), None);
}

/// `FRM-040`: no typed text stands in the debug output of a form, its events and its outputs.
#[test]
fn frm040_debug_output_names_no_typed_text() {
    const SECRET: &str = "hunter-4711";
    let mut state = form(vec![
        FieldSpec::new("a", "A", FieldKind::Secret).checked(),
        FieldSpec::new("b", "B", FieldKind::Lines),
    ]);
    state.set_initial("b", text(SECRET)).unwrap();
    let event = FormEvent::Changed(id("a"), text(SECRET));
    let mut all = vec![format!("{event:?}"), format!("{:?}", text(SECRET))];
    state.apply(event);
    let out = leave(&mut state, "a");
    let asked = request(&out);
    all.push(format!("{out:?}"));
    assert_eq!(state.answer(asked, CheckResult::Valid), Applied::Accepted);
    all.push(format!("{:?}", state.apply(FormEvent::Submit)));
    all.push(format!("{state:?} {state:#?}"));
    all.push(format!("{:?}", state.field("a")));
    all.push(format!("{:?}", FormEdits::new(&state)));
    for shown in all {
        assert!(!shown.contains(SECRET), "{shown}");
    }
}

/// `FRM-050`: only whole days of the calendar pass. 2024 is a leap year, 2026 and 1900 are not.
#[test]
fn frm050_only_days_of_the_calendar_pass() {
    let mut state = form(vec![FieldSpec::new("day", "Day", FieldKind::Date)]);
    for good in ["", "2026-12-29", "2024-02-29", "2000-02-29"] {
        state.set("day", text(good));
        assert_eq!(state.error("day"), None, "{good}");
    }
    for bad in [
        "2026-02-29",
        "1900-02-29",
        "2026-04-31",
        "2026-13-01",
        "2026-00-10",
        "2026-01-00",
        "2026-01",
        "2026",
    ] {
        change(&mut state, "day", text(bad));
        assert_eq!(
            state.error("day"),
            Some(FieldError::IncompleteDate),
            "{bad}"
        );
        assert_eq!(state.field("day").unwrap().value(), &text(bad), "kept");
        let out = state.apply(FormEvent::Submit);
        assert_eq!(submitted(&out), None, "{bad}");
    }
}

/// `FRM-050`: an empty date fails only `Required`.
#[test]
fn frm050_an_empty_date_fails_only_required() {
    let day = FieldSpec::new("day", "Day", FieldKind::Date).rule(Rule::Required);
    assert_eq!(form(vec![day]).error("day"), Some(FieldError::Required));
}

/// `FRM-052`: a list takes only its options.
#[test]
fn frm052_a_list_takes_only_its_options() {
    let kinds = options(&[("de", "Germany"), ("fr", "France")]);
    let mut state = form(vec![FieldSpec::new("land", "Land", FieldKind::List(kinds))]);
    change(&mut state, "land", choice("fr"));
    change(&mut state, "land", choice("xx"));
    assert_eq!(state.field("land").unwrap().value(), &choice("fr"));
    change(&mut state, "land", FieldValue::Choice(None));
    assert_eq!(
        state.field("land").unwrap().value(),
        &FieldValue::Choice(None)
    );
}
