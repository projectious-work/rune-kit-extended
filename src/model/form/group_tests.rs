//! Tests of repeated groups (`form-groups`).

use crate::model::base::{Applied, Id, ModelError};
use crate::model::form::{
    CheckResult, Condition, FieldError, FieldKind, FieldSpec, FieldState, FieldValue, FormEvent,
    FormOutput, FormPart, FormState, GroupSpec, ROW_LIMIT, Rule, Values,
};

fn text(value: &str) -> FieldValue {
    FieldValue::Text(value.into())
}

fn field(id: &str) -> FieldSpec {
    FieldSpec::new(id, id.to_uppercase(), FieldKind::Text)
}

fn lines() -> GroupSpec {
    GroupSpec::new(
        "lines",
        "Lines",
        "Line",
        vec![
            field("name").rule(Rule::Required),
            field("free"),
            field("why").visible_if(Condition::Is(Id::new("free"), text("yes"))),
        ],
    )
}

fn form(group: GroupSpec) -> Result<FormState, ModelError> {
    FormState::with_parts(vec![field("to").into(), group.into(), field("note").into()])
}

fn ids(form: &FormState) -> Vec<String> {
    let ids = form.fields().iter().map(|f| f.spec().id.to_string());
    ids.collect()
}

fn add(form: &mut FormState) -> Vec<FormOutput> {
    form.apply(FormEvent::RowAdded(Id::new("lines")))
}

fn change(form: &mut FormState, id: &str, value: &str) -> Vec<FormOutput> {
    form.apply(FormEvent::Changed(Id::new(id), text(value)))
}

fn moved(form: &mut FormState, row: u64, by: isize) {
    let group = Id::new("lines");
    form.apply(FormEvent::RowMoved { group, row, by });
}

fn removed(form: &mut FormState, row: u64) -> Vec<FormOutput> {
    let group = Id::new("lines");
    form.apply(FormEvent::RowRemoved { group, row })
}

fn rows(form: &FormState) -> Vec<u64> {
    form.group("lines").unwrap().rows().to_vec()
}

/// `FGR-001`, `FGR-002`: rows start at the least number, stand in their place in the form and take
/// numbers that never come back.
#[test]
fn fgr001_rows_are_added_removed_and_moved() {
    let mut form = form(lines().rows(1, 3)).unwrap();
    assert_eq!(
        ids(&form),
        ["to", "lines/1/name", "lines/1/free", "lines/1/why", "note"]
    );
    add(&mut form);
    add(&mut form);
    add(&mut form);
    assert_eq!(rows(&form), [1, 2, 3], "no more than the most");
    change(&mut form, "lines/2/name", "two");
    moved(&mut form, 2, 1);
    assert_eq!(rows(&form), [1, 3, 2]);
    assert_eq!(form.fields()[7].value(), &text("two"));
    assert_eq!(form.fields()[10].spec().id, Id::new("note"));
    moved(&mut form, 2, isize::MIN);
    assert_eq!(rows(&form), [2, 1, 3]);
    moved(&mut form, 2, isize::MAX);
    moved(&mut form, 9, 1);
    assert_eq!(rows(&form), [1, 3, 2]);
    removed(&mut form, 3);
    removed(&mut form, 3);
    assert_eq!(rows(&form), [1, 2]);
    add(&mut form);
    assert_eq!(rows(&form), [1, 2, 4], "a number never comes back");
    for row in [1, 2, 4] {
        removed(&mut form, row);
    }
    assert_eq!(rows(&form), [4], "no fewer than the least");
    assert_eq!(ids(&form)[4], "note");
}

/// `FGR-003`: rules, conditions and functions of a row see the fields of their row first, then
/// those of the form.
#[test]
fn fgr003_a_row_sees_its_own_fields() {
    let same = |values: &Values<'_>| values.get("free") == values.get("to");
    let group = GroupSpec::new(
        "lines",
        "Lines",
        "Line",
        vec![
            field("free"),
            field("again").rule(Rule::SameAs(Id::new("free"))),
            field("to-again").rule(Rule::SameAs(Id::new("to"))),
            field("seen").visible_if(Condition::custom("same", same)),
        ],
    );
    let mut form = form(group.rows(2, 2)).unwrap();
    change(&mut form, "to", "x");
    change(&mut form, "lines/2/free", "x");
    let seen = |form: &FormState, id: &str| form.field(id).unwrap().visible();
    assert!(!seen(&form, "lines/1/seen"));
    assert!(seen(&form, "lines/2/seen"));
    change(&mut form, "lines/2/again", "y");
    let other = Id::new("lines/2/free");
    assert_eq!(
        form.error("lines/2/again"),
        Some(FieldError::Differs { other })
    );
    change(&mut form, "lines/1/to-again", "y");
    let other = Id::new("to");
    assert_eq!(
        form.error("lines/1/to-again"),
        Some(FieldError::Differs { other })
    );
}

/// `FGR-003`: a rule of the form adds the rows up.
#[test]
fn fgr003_a_rule_adds_rows_up() {
    let total = |_: &FieldValue, values: &Values<'_>| {
        let rows = values.rows("lines");
        let names = rows.iter().filter_map(|row| match row.get("name") {
            Some(FieldValue::Text(name)) => Some(name.len()),
            _ => None,
        });
        let sum: usize = names.sum();
        (sum > 3).then(|| format!("{sum} letters in {} rows", rows.len()))
    };
    let note = field("note").rule(Rule::custom("total", total));
    let parts = vec![FormPart::Group(lines().rows(2, 9)), note.into()];
    let mut form = FormState::with_parts(parts).unwrap();
    change(&mut form, "note", "!");
    change(&mut form, "lines/1/name", "ab");
    assert_eq!(form.error("note"), None);
    change(&mut form, "lines/2/name", "cd");
    let said = FieldError::Custom("4 letters in 2 rows".into());
    assert_eq!(form.error("note"), Some(said));
}

/// `FGR-004`: a new row after a failed submit shows no error at once, but stops the next submit.
#[test]
fn fgr004_errors_of_a_new_row_wait() {
    let mut form = form(lines().rows(1, 5)).unwrap();
    form.apply(FormEvent::Submit);
    assert_eq!(form.shown_error("lines/1/name"), Some(FieldError::Required));
    add(&mut form);
    assert_eq!(form.shown_error("lines/2/name"), None);
    change(&mut form, "lines/1/name", "a");
    let field = Id::new("lines/2/name");
    let out = form.apply(FormEvent::Submit);
    assert_eq!(out, [FormOutput::Invalid { field }]);
    assert_eq!(form.first_invalid(), Some(&Id::new("lines/2/name")));
    assert_eq!(form.shown_error("lines/2/name"), Some(FieldError::Required));
}

/// `FGR-005`: the check of a removed row is taken back.
#[test]
fn fgr005_removing_a_row_cancels_its_check() {
    let mut spec = lines();
    spec.fields[0] = field("name").checked();
    let mut form = form(spec.rows(0, 5)).unwrap();
    add(&mut form);
    change(&mut form, "lines/1/name", "a");
    let out = form.apply(FormEvent::Left(Id::new("lines/1/name")));
    let [FormOutput::CheckNeeded { request_id, .. }] = out.as_slice() else {
        panic!("{out:?}");
    };
    let request_id = *request_id;
    let out = removed(&mut form, 1);
    assert_eq!(out, [FormOutput::Cancelled { request_id }]);
    let result = CheckResult::Invalid("taken".into());
    assert_eq!(form.answer(request_id, result), Applied::Stale);
    assert!(form.fields().iter().all(|f| !f.is_checking()));
}

/// `FGR-006`: the host sets the first rows, and a reset returns to them.
#[test]
fn fgr006_first_rows_and_reset() {
    let mut form = form(lines().rows(1, 3)).unwrap();
    let name = |name: &str| vec![(Id::new("name"), text(name))];
    form.set_rows("lines", vec![name("a"), name("b")]).unwrap();
    assert_eq!(rows(&form), [2, 3]);
    let values = |form: &FormState| -> Vec<FieldValue> {
        let rows = form.row_values("lines");
        rows.into_iter().map(|row| row[0].1.clone()).collect()
    };
    assert_eq!(values(&form), [text("a"), text("b")]);
    let first = &form.row_values("lines")[0];
    assert_eq!(first.len(), 2, "the hidden field is not there: {first:?}");
    removed(&mut form, 2);
    change(&mut form, "lines/3/name", "c");
    assert_eq!(values(&form), [text("c")]);
    form.reset();
    assert_eq!(values(&form), [text("a"), text("b")]);
    assert!(form.fields().iter().all(|f| !f.touched()));

    let before = rows(&form);
    let unknown = form.set_rows("lines", vec![vec![(Id::new("x"), text(""))]]);
    assert_eq!(unknown, Err(ModelError::UnknownId { id: Id::new("x") }));
    let flag = vec![(Id::new("name"), FieldValue::Flag(true))];
    assert!(form.set_rows("lines", vec![flag]).is_err());
    assert!(form.set_rows("lines", Vec::new()).is_err());
    assert!(form.set_rows("lines", vec![Vec::new(); 4]).is_err());
    assert!(form.set_rows("other", Vec::new()).is_err());
    let own = form.set_initial("lines/4/name", text("z"));
    assert!(own.is_err());
    assert_eq!(rows(&form), before);
}

/// `FGR-007`: a hidden group has no values, no errors and takes no rows.
#[test]
fn fgr007_a_group_hides_with_its_condition() {
    let when = Condition::Is(Id::new("to"), text("x"));
    let mut form = form(lines().rows(1, 5).visible_if(when)).unwrap();
    assert!(!form.group("lines").unwrap().visible());
    assert_eq!(form.first_invalid(), None);
    add(&mut form);
    removed(&mut form, 1);
    assert_eq!(rows(&form), [1]);
    assert!(form.row_values("lines").is_empty());
    change(&mut form, "to", "x");
    assert!(form.group("lines").unwrap().visible());
    assert_eq!(form.first_invalid(), Some(&Id::new("lines/1/name")));
}

/// `FGR-008`: two groups beside each other do not mix their rows.
#[test]
fn fgr008_groups_beside_each_other() {
    let other = GroupSpec::new("other", "Other", "Entry", vec![field("name")]);
    let parts = vec![
        lines().rows(0, 5).into(),
        other.rows(1, 5).into(),
        field("end").into(),
    ];
    let mut form = FormState::with_parts(parts).unwrap();
    assert!(form.row_fields("lines", 1).is_empty());
    form.apply(FormEvent::RowAdded(Id::new("other")));
    add(&mut form);
    let names: Vec<&Id> = form.fields().iter().map(FieldState::short_id).collect();
    let names: Vec<&str> = names.iter().map(|id| id.as_str()).collect();
    assert_eq!(names, ["name", "free", "why", "name", "name", "end"]);
    let own = form.row_fields("other", 2);
    assert_eq!(own.len(), 1);
    assert_eq!(own[0].group_row(), Some((&Id::new("other"), 2)));
}

/// `FGR-009`: what cannot work is refused.
#[test]
fn fgr009_refused_descriptions() {
    let after = Condition::Is(Id::new("note"), text("x"));
    let refused = [
        lines().rows(2, 1),
        lines().rows(0, ROW_LIMIT + 1),
        lines().visible_if(after.clone()),
        GroupSpec::new("to", "", "", Vec::new()),
        GroupSpec::new("lines", "", "", vec![field("a"), field("a")]),
        GroupSpec::new("lines", "", "", vec![field("a").visible_if(after)]),
        GroupSpec::new(
            "lines",
            "",
            "",
            vec![field("a").rule(Rule::SameAs(Id::new("b")))],
        ),
    ];
    for group in refused {
        assert!(form(group.clone()).is_err(), "{group:?}");
    }
    let clash = vec![field("lines/1/name").into(), lines().into()];
    assert!(FormState::with_parts(clash).is_err());
    // A field of the form cannot name one of a row: which row would it be?
    let outside = field("x").rule(Rule::SameAs(Id::new("free")));
    assert!(FormState::with_parts(vec![lines().into(), outside.into()]).is_err());
}

/// `FGR-009`: the most rows stay quick enough to use.
#[test]
#[allow(clippy::disallowed_methods, reason = "the test measures the time")]
fn fgr009_the_most_rows() {
    let mut form = form(lines().rows(ROW_LIMIT, ROW_LIMIT)).unwrap();
    assert_eq!(form.fields().len(), ROW_LIMIT * 3 + 2);
    // A key is applied in far less than a picture takes, here in a debug build.
    let start = std::time::Instant::now();
    let last = Id::new(format!("lines/{ROW_LIMIT}/what"));
    let _ = form.apply(FormEvent::Changed(last, text("Bolts")));
    assert!(start.elapsed().as_millis() < 50);
    add(&mut form);
    moved(&mut form, 1, isize::MAX);
    assert_eq!(rows(&form).last(), Some(&1));
    assert_eq!(rows(&form).len(), ROW_LIMIT);
}
