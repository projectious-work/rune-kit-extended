//! `form-groups@v1`.

use rune_kit_extended::model::base::Applied;
use rune_kit_extended::model::form::{
    CheckResult, Condition, FieldError, FieldKind, FieldSpec, FieldValue, FormEvent, FormOutput,
    FormPart, FormState, GroupSpec, ROW_LIMIT, Rule,
};
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::messages::InputMessages;

use crate::common::{
    focus_in, has_state, id, is_there, keyed, light, like, only_replaced, outside, replaced,
    says_like, tab_into, told, window, words,
};
use crate::form_view::{App, show, view};
use crate::forms_and_validation::text;
use crate::support::{click, press, rect, settle, type_text};

fn plain(name: &str) -> FieldSpec {
    FieldSpec::new(name, name.to_uppercase(), FieldKind::Text)
}

fn lines(fields: Vec<FieldSpec>) -> GroupSpec {
    GroupSpec::new("g", "Lines", "Line", fields)
}

fn form(parts: Vec<FormPart>) -> FormState {
    FormState::with_parts(parts).expect("a form")
}

fn code(parts: Vec<FormPart>) -> &'static str {
    FormState::with_parts(parts).expect_err("refused").code()
}

fn rows(state: &FormState, group: &str) -> Vec<u64> {
    state.group(group).expect("a group").rows().to_vec()
}

fn add(state: &mut FormState, group: &str) -> u64 {
    let before = rows(state, group);
    state.apply(FormEvent::RowAdded(id(group)));
    let after = rows(state, group);
    let new = after.iter().find(|row| !before.contains(row));
    *new.expect("a new row")
}

fn remove(state: &mut FormState, row: u64) -> Vec<FormOutput> {
    let group = id("g");
    state.apply(FormEvent::RowRemoved { group, row })
}

fn change(state: &mut FormState, name: &str, value: &str) -> Vec<FormOutput> {
    state.apply(FormEvent::Changed(id(name), text(value)))
}

fn sent(out: &[FormOutput]) -> Option<Vec<String>> {
    out.iter().find_map(|o| match o {
        FormOutput::Submitted(all) => Some(
            all.iter()
                .map(|(name, _)| name.as_str().to_owned())
                .collect(),
        ),
        _ => None,
    })
}

fn given(values: &[&str]) -> Vec<Vec<(rune_kit_extended::model::base::Id, FieldValue)>> {
    values.iter().map(|v| vec![(id("a"), text(v))]).collect()
}

/// `FGR-001`: the least number of rows at the place of the group, or the rows of the host.
#[test]
fn fgr001_a_group_starts_with_its_least_rows_in_its_place() {
    let group = lines(vec![plain("a"), plain("b")]).rows(2, 5);
    let mut state = form(vec![
        plain("first").into(),
        group.into(),
        plain("last").into(),
    ]);
    let numbers = rows(&state, "g");
    assert_eq!(numbers.len(), 2);
    let names: Vec<_> = state
        .fields()
        .iter()
        .map(|f| f.spec().id.as_str().to_owned())
        .collect();
    let (one, two) = (numbers[0], numbers[1]);
    let expected = [
        "first".to_owned(),
        format!("g/{one}/a"),
        format!("g/{one}/b"),
        format!("g/{two}/a"),
        format!("g/{two}/b"),
        "last".to_owned(),
    ];
    assert_eq!(names, expected);
    state.set_rows("g", given(&["1", "2", "3"])).unwrap();
    let values = state.row_values("g");
    assert_eq!(values.len(), 3);
    assert!(
        values[2].contains(&(id("a"), text("3"))),
        "{}",
        values.len()
    );
    assert!(rows(&form(vec![lines(vec![plain("a")]).into()]), "g").is_empty());
}

/// `FGR-002`: a number is never given again, and it stands in the identity of the field.
#[test]
fn fgr002_a_row_number_is_never_given_again() {
    let mut state = form(vec![lines(vec![plain("a")]).into()]);
    let (one, two) = (add(&mut state, "g"), add(&mut state, "g"));
    assert_ne!(one, two);
    remove(&mut state, two);
    let next = state.group("g").unwrap().next_row();
    let three = add(&mut state, "g");
    assert_eq!(three, next);
    assert!(three != one && three != two);
    let field = state.field(&format!("g/{three}/a")).expect("the new field");
    assert_eq!(field.group_row(), Some((&id("g"), three)));
    assert_eq!(field.short_id(), &id("a"));
    assert!(state.field(&format!("g/{two}/a")).is_none());
}

/// `FGR-003`: a rule in a row finds the field of its row before the one of the form with the same
/// name, and falls back to the form.
#[test]
fn fgr003_short_names_look_in_the_row_first() {
    let group = lines(vec![
        plain("x"),
        plain("same").rule(Rule::SameAs(id("x"))),
        plain("only").rule(Rule::SameAs(id("outer"))),
        plain("seen").visible_if(Condition::Is(id("x"), text("in"))),
        plain("own").rule(Rule::custom("reads", |_, all| {
            Some(format!("{} {}", all.text("x"), all.text("outer")))
        })),
    ]);
    let mut state = form(vec![
        plain("x").into(),
        plain("outer").into(),
        group.rows(2, 4).into(),
    ]);
    let numbers = rows(&state, "g");
    let name = |row: usize, field: &str| format!("g/{}/{field}", numbers[row]);
    change(&mut state, "x", "out");
    change(&mut state, "outer", "far");
    change(&mut state, &name(0, "x"), "in");
    change(&mut state, &name(1, "x"), "other");
    change(&mut state, &name(0, "same"), "in");
    change(&mut state, &name(1, "same"), "in");
    change(&mut state, &name(0, "only"), "far");
    change(&mut state, &name(0, "own"), "!");
    assert_eq!(state.error(&name(0, "same")), None);
    assert!(state.error(&name(1, "same")).is_some());
    assert_eq!(state.error(&name(0, "only")), None);
    assert!(state.field(&name(0, "seen")).unwrap().visible());
    assert!(!state.field(&name(1, "seen")).unwrap().visible());
    let read = FieldError::Custom("in far".to_owned());
    assert_eq!(state.error(&name(0, "own")), Some(read));
}

/// `FGR-003`: a custom rule of the form reads all rows of a group.
#[test]
fn fgr003_a_rule_of_the_form_reads_all_rows() {
    let sum = Rule::custom("sum", |_, all| {
        let rows = all.rows("g");
        let words: Vec<_> = rows.iter().map(|row| row.text("a").to_owned()).collect();
        Some(words.join("+"))
    });
    let mut state = form(vec![
        lines(vec![plain("a")]).into(),
        plain("total").rule(sum).into(),
    ]);
    state.set_rows("g", given(&["2", "3", "5"])).unwrap();
    change(&mut state, "total", "10");
    let read = FieldError::Custom("2+3+5".to_owned());
    assert_eq!(state.error("total"), Some(read));
}

/// `FGR-004`: the fields of a new row are quiet, also after a failed submit, but count.
#[test]
fn fgr004_a_new_row_is_quiet_but_counts() {
    let must = plain("a").rule(Rule::Required);
    let mut state = form(vec![lines(vec![must]).rows(1, 5).into()]);
    let first = rows(&state, "g")[0];
    state.apply(FormEvent::Submit);
    assert!(state.shown_error(&format!("g/{first}/a")).is_some());
    let second = add(&mut state, "g");
    let name = format!("g/{second}/a");
    assert_eq!(state.shown_error(&name), None);
    change(&mut state, &format!("g/{first}/a"), "done");
    let out = state.apply(FormEvent::Submit);
    assert!(out.contains(&FormOutput::Invalid { field: id(&name) }));
    assert_eq!(state.shown_error(&name), Some(FieldError::Required));
    let third = add(&mut state, "g");
    let name = format!("g/{third}/a");
    assert_eq!(state.shown_error(&name), None);
    state.apply(FormEvent::Left(id(&name)));
    assert_eq!(state.shown_error(&name), Some(FieldError::Required));
}

/// `FGR-005`: removing a row cancels its open check, and the late answer changes nothing.
#[test]
fn fgr005_removing_a_row_cancels_its_checks() {
    let mut state = form(vec![lines(vec![plain("a").checked()]).rows(2, 5).into()]);
    let row = rows(&state, "g")[0];
    let name = format!("g/{row}/a");
    change(&mut state, &name, "anna");
    let out = state.apply(FormEvent::Left(id(&name)));
    let asked = out.iter().find_map(|o| match o {
        FormOutput::CheckNeeded { request_id, .. } => Some(*request_id),
        _ => None,
    });
    let request_id = asked.expect("a check");
    // The least number of rows is two, so a third one is needed to remove one.
    add(&mut state, "g");
    let out = remove(&mut state, row);
    assert!(out.contains(&FormOutput::Cancelled { request_id }));
    let late = CheckResult::Invalid("no".to_owned());
    assert_eq!(state.answer(request_id, late), Applied::Stale);
    assert!(
        state
            .fields()
            .iter()
            .all(|f| state.error(f.spec().id.as_str()).is_none())
    );
}

/// `FGR-006`: a reset returns to the rows of the host; `set_initial` refuses a field of a row.
#[test]
fn fgr006_a_reset_returns_to_the_rows_of_the_host() {
    let mut state = form(vec![lines(vec![plain("a")]).rows(1, 5).into()]);
    state.set_rows("g", given(&["1", "2"])).unwrap();
    let first = rows(&state, "g")[0];
    change(&mut state, &format!("g/{first}/a"), "9");
    add(&mut state, "g");
    state.reset();
    let values: Vec<_> = state.row_values("g").into_iter().flatten().collect();
    assert_eq!(values, [(id("a"), text("1")), (id("a"), text("2"))]);
    let first = rows(&state, "g")[0];
    assert!(
        state
            .set_initial(&format!("g/{first}/a"), text("7"))
            .is_err()
    );
}

/// `FGR-007`: a hidden group has no values, no errors and takes no rows, but keeps its rows.
#[test]
fn fgr007_a_hidden_group_is_silent_and_kept() {
    let must = plain("a").rule(Rule::Required);
    let group = lines(vec![must])
        .rows(1, 5)
        .visible_if(Condition::Is(id("on"), text("yes")));
    let mut state = form(vec![plain("on").into(), group.into()]);
    change(&mut state, "on", "yes");
    add(&mut state, "g");
    let numbers = rows(&state, "g");
    let name = format!("g/{}/a", numbers[0]);
    change(&mut state, &name, "kept");
    assert!(state.group("g").unwrap().visible());
    change(&mut state, "on", "no");
    let now = state.group("g").unwrap();
    assert!(!now.visible() && !now.can_add());
    assert_eq!(state.error(&format!("g/{}/a", numbers[1])), None);
    state.apply(FormEvent::RowAdded(id("g")));
    let out = state.apply(FormEvent::Submit);
    assert_eq!(sent(&out), Some(vec!["on".to_owned()]));
    change(&mut state, "on", "yes");
    assert_eq!(rows(&state, "g"), numbers);
    assert_eq!(state.field(&name).unwrap().value(), &text("kept"));
}

/// `FGR-008`: the rows of one group leave another alone.
#[test]
fn fgr008_groups_do_not_touch_each_other() {
    let other = GroupSpec::new("h", "Others", "Other", vec![plain("a")]).rows(2, 5);
    let mut state = form(vec![
        lines(vec![plain("a")]).rows(2, 5).into(),
        other.into(),
    ]);
    let numbers = rows(&state, "h");
    change(&mut state, &format!("h/{}/a", numbers[0]), "kept");
    let before = state.row_values("h");
    let new = add(&mut state, "g");
    let group = id("g");
    state.apply(FormEvent::RowMoved {
        group,
        row: new,
        by: -1,
    });
    remove(&mut state, new);
    state.set_rows("g", given(&["1", "2", "3"])).unwrap();
    assert_eq!(
        (rows(&state, "h"), state.row_values("h")),
        (numbers, before)
    );
}

/// `FGR-009`: no group gets more than 500 rows, whatever the host asks for.
#[test]
fn fgr009_a_group_has_at_most_500_rows() {
    assert_eq!(ROW_LIMIT, 500);
    let mut state = form(vec![lines(vec![plain("a")]).rows(0, 9_000).into()]);
    state.set_rows("g", given(&["v"; 499])).unwrap();
    assert!(state.group("g").unwrap().can_add());
    add(&mut state, "g");
    assert!(!state.group("g").unwrap().can_add());
    state.apply(FormEvent::RowAdded(id("g")));
    assert_eq!(rows(&state, "g").len(), 500);
    let _ = state.set_rows("g", given(&["v"; 501]));
    assert!(rows(&state, "g").len() <= 500);
    if let Ok(state) = FormState::with_parts(vec![lines(vec![plain("a")]).rows(501, 900).into()]) {
        assert!(rows(&state, "g").len() <= 500);
    }
}

/// `FGR-009`: the group keeps to its own least and most rows; without `rows()` these are 0 and 100.
#[test]
fn fgr009_a_group_keeps_its_own_bounds() {
    let spec = lines(vec![plain("a")]);
    assert_eq!((spec.min, spec.max), (0, 100));
    let mut state = form(vec![spec.rows(1, 2).into()]);
    assert!(!state.group("g").unwrap().can_remove());
    let row = rows(&state, "g")[0];
    remove(&mut state, row);
    assert_eq!(rows(&state, "g"), [row]);
    add(&mut state, "g");
    assert!(!state.group("g").unwrap().can_add());
    state.apply(FormEvent::RowAdded(id("g")));
    assert_eq!(rows(&state, "g").len(), 2);
}

/// `FGR-009`: identities twice, with a slash, or of nothing are refused.
#[test]
fn fgr009_wrong_identities_are_refused() {
    let a = || plain("a");
    assert_eq!(code(vec![lines(vec![a(), a()]).into()]), "duplicate_id");
    assert_eq!(
        code(vec![plain("g").into(), lines(vec![a()]).into()]),
        "duplicate_id"
    );
    assert_eq!(
        code(vec![lines(vec![a()]).into(), lines(vec![a()]).into()]),
        "duplicate_id"
    );
    assert!(FormState::with_parts(vec![lines(vec![plain("a/b")]).into()]).is_err());
    let slash = GroupSpec::new("g/h", "Lines", "Line", vec![a()]);
    assert!(FormState::with_parts(vec![slash.into()]).is_err());
    let rule = a().rule(Rule::SameAs(id("nobody")));
    assert_eq!(code(vec![lines(vec![rule]).into()]), "unknown_id");
    let on = Condition::Is(id("nobody"), text("x"));
    assert_eq!(
        code(vec![lines(vec![a()]).visible_if(on).into()]),
        "unknown_id"
    );
    let mut state = form(vec![lines(vec![a()]).rows(1, 3).into()]);
    assert!(state.set_rows("nobody", given(&["1"])).is_err());
    let wrong = vec![vec![(id("zz"), text("1"))]];
    assert!(state.set_rows("g", wrong).is_err());
    let before = rows(&state, "g");
    add(&mut state, "g");
    let now = rows(&state, "g");
    remove(&mut state, 99_999);
    assert_eq!(rows(&state, "g"), now);
    assert_eq!(now.len(), before.len() + 1);
}

/// An invoice: a title and lines of text, amount and price, of which the price is needed.
fn invoice(least: usize, most: usize) -> App {
    let price = FieldSpec::new("price", "Price", FieldKind::Text).rule(Rule::Required);
    let fields = vec![
        FieldSpec::new("what", "What", FieldKind::Text),
        FieldSpec::new("count", "Count", FieldKind::Text),
        price,
    ];
    App::new(form(vec![
        FieldSpec::new("title", "Title", FieldKind::Text).into(),
        lines(fields).rows(least, most).into(),
    ]))
}

const ADD: &str = "f/group/g/add";

fn row_key(row: u64, rest: &str) -> String {
    format!("f/group/g/row/{row}{rest}")
}

fn order(rt: &Runtime<App>) -> Vec<u64> {
    rows(&rt.state.form, "g")
}

fn told_like(rt: &mut Runtime<App>, text: &str) -> bool {
    told(rt).iter().any(|t| like(text, t))
}

/// `FGR-020`, `FGR-021`, journey 1: add, move and remove a line, all by keyboard.
#[test]
fn fgr020_journey_1_an_invoice_by_keyboard() {
    let texts = InputMessages::default();
    let mut rt = show(invoice(1, 5));
    let first = order(&rt)[0];
    tab_into(&mut rt, &format!("f/field/g%2F{first}%2Fwhat"));
    type_text(&mut rt, "Screws");
    let what = |app: &App, row: u64| app.value(&format!("g/{row}/what")).clone();
    assert_eq!(what(&rt.state, first), text("Screws"));
    tab_into(&mut rt, ADD);
    told(&mut rt);
    press(&mut rt, Key::Enter);
    let second = order(&rt)[1];
    assert!(
        focus_in(&rt, &format!("f/field/g%2F{second}%2Fwhat")),
        "the first field"
    );
    type_text(&mut rt, "Nails");
    assert_eq!(what(&rt.state, second), text("Nails"));
    tab_into(&mut rt, &row_key(second, "/up"));
    told(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(order(&rt), [second, first]);
    assert!(told_like(&mut rt, &texts.group_moved));
    assert!(
        focus_in(&rt, &row_key(second, "/down")),
        "first place: the button back"
    );
    press(&mut rt, Key::Enter);
    assert_eq!(order(&rt), [first, second]);
    assert!(
        focus_in(&rt, &row_key(second, "/up")),
        "last place: the button back"
    );
    tab_into(&mut rt, &row_key(second, "/remove"));
    told(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(order(&rt), [first]);
    assert!(told_like(&mut rt, &texts.group_removed));
    assert!(focus_in(&rt, &row_key(first, "")), "the row before");
}

/// `FGR-020`: between other rows the focus stays on the button.
#[test]
fn fgr020_the_focus_stays_on_the_button() {
    let mut rt = show(invoice(4, 6));
    let [one, two, three, four] = order(&rt)[..] else {
        panic!("four rows")
    };
    tab_into(&mut rt, &row_key(four, "/up"));
    press(&mut rt, Key::Enter);
    assert_eq!(order(&rt), [one, two, four, three]);
    assert!(focus_in(&rt, &row_key(four, "/up")));
    press(&mut rt, Key::Enter);
    assert_eq!(order(&rt), [one, four, two, three]);
    assert!(focus_in(&rt, &row_key(four, "/up")));
}

/// `FGR-021`: after a removal the focus goes to the next row, else the one before, else to add.
#[test]
fn fgr021_the_focus_after_a_removal() {
    let mut app = invoice(0, 5);
    app.form.set_rows("g", vec![Vec::new(); 3]).unwrap();
    app.edits.sync(&app.form);
    let mut rt = show(app);
    let [one, two, three] = order(&rt)[..] else {
        panic!("three rows")
    };
    click(&mut rt, &row_key(two, "/remove"));
    assert!(focus_in(&rt, &row_key(three, "")), "the next row");
    click(&mut rt, &row_key(three, "/remove"));
    assert!(focus_in(&rt, &row_key(one, "")), "the row before");
    click(&mut rt, &row_key(one, "/remove"));
    assert!(focus_in(&rt, ADD));
}

/// `FGR-021`: adding is announced and leads to the first field of the new row.
#[test]
fn fgr021_adding_is_announced_and_leads_to_the_first_field() {
    let mut rt = show(invoice(0, 5));
    crate::common::announced(&mut rt);
    click(&mut rt, ADD);
    let row = order(&rt)[0];
    assert!(focus_in(&rt, &format!("f/field/g%2F{row}%2Fwhat")));
    assert!(!crate::common::announced(&mut rt).is_empty());
}

fn offers(rt: &mut Runtime<App>, key: &str) -> bool {
    is_there(rt, key) && !has_state(&keyed(rt, key), "disabled")
}

/// `FGR-022`: at the most rows the group says so and offers no more, at the least no removal.
#[test]
fn fgr022_the_bounds_are_said_and_kept() {
    let full = InputMessages::default().group_full;
    let mut rt = show(invoice(1, 2));
    let first = order(&rt)[0];
    assert!(!offers(&mut rt, &row_key(first, "/remove")));
    assert!(offers(&mut rt, ADD) && !says_like(&mut rt, &full));
    click(&mut rt, ADD);
    assert!(!offers(&mut rt, ADD) && says_like(&mut rt, &full));
    assert!(offers(&mut rt, &row_key(first, "/remove")));
}

/// `FGR-023`, journey 2: the submit leads to the empty price of the second line, a named row.
#[test]
fn fgr023_journey_2_an_error_in_a_row() {
    let mut app = invoice(2, 5);
    let [one, two] = rows(&app.form, "g")[..] else {
        panic!("two rows")
    };
    app.form.set(&format!("g/{one}/price"), text("3"));
    app.edits.sync(&app.form);
    let mut rt = show(app);
    click(&mut rt, "f/submit");
    assert!(focus_in(&rt, &format!("f/field/g%2F{two}%2Fprice")));
    let names: Vec<_> = [one, two]
        .iter()
        .map(|row| {
            let node = keyed(&mut rt, &row_key(*row, ""));
            assert_eq!(node["role"], "group");
            words(&node["name"])
        })
        .collect();
    assert!(names.iter().all(|n| n.contains("Line")), "{names:?}");
    assert_ne!(names[0], names[1], "each row has its own name");
}

/// `FGR-024`, journey 3: beside each other where there is room, below each other on a phone.
#[test]
fn fgr024_journey_3_the_fields_of_a_row_fit_the_width() {
    let places = |width: f32| {
        let mut app = invoice(1, 5);
        app.height = 1_000.0;
        let rt = window(app, view, (width, 1_000.0));
        let row = order(&rt)[0];
        let at = ["what", "count", "price"];
        let at = at.map(|name| rect(&rt, &format!("f/field/g%2F{row}%2F{name}/input")));
        (at, outside(&rt, width))
    };
    let ([what, count, price], _) = places(1_200.0);
    assert!(what[0] + what[2] <= count[0] && count[0] + count[2] <= price[0]);
    assert!((what[1] - price[1]).abs() < 1.0);
    let ([what, count, price], beyond) = places(390.0);
    assert!(what[1] + what[3] <= count[1] && count[1] + count[3] <= price[1]);
    assert!(beyond.is_empty(), "{beyond:?}");
}

/// `FGR-025`: without a handler the fields of a row take no input either.
#[test]
fn fgr025_without_a_handler_the_fields_take_nothing() {
    let mut app = invoice(1, 5);
    app.handler = false;
    let mut rt = show(app);
    let row = order(&rt)[0];
    for name in ["what", "price"] {
        let before = rt.state.value(&format!("g/{row}/{name}")).clone();
        let at = rect(&rt, &format!("f/field/g%2F{row}%2F{name}/input"));
        crate::common::click_at(&mut rt, crate::common::middle(at));
        type_text(&mut rt, "Screws");
        crate::common::paste(&mut rt, "Nails");
        assert_eq!(rt.state.value(&format!("g/{row}/{name}")), &before);
        for word in ["Screws", "Nails"] {
            assert!(!crate::common::says(&mut rt, word), "{name}: {word}");
        }
    }
    assert!(rt.state.events.is_empty());
}

/// `FGR-025`: without a handler nothing is offered.
#[test]
fn fgr025_without_a_handler_the_group_takes_nothing() {
    let mut app = invoice(0, 5);
    app.form.set_rows("g", vec![Vec::new(); 2]).unwrap();
    app.edits.sync(&app.form);
    app.handler = false;
    let mut rt = show(app);
    let first = order(&rt)[0];
    for key in [
        ADD.to_owned(),
        row_key(first, "/up"),
        row_key(first, "/down"),
        row_key(first, "/remove"),
    ] {
        assert!(!offers(&mut rt, &key), "{key}");
    }
}

/// `FGR-025`: the texts of the group come from `InputMessages`.
#[test]
fn fgr025_the_texts_come_from_the_messages() {
    let mut texts = InputMessages::default();
    let old = replaced!(
        texts,
        group_add,
        group_down,
        group_empty,
        group_full,
        group_moved,
        group_remove,
        group_removed,
        group_row,
        group_up,
    );
    let mut app = invoice(0, 2);
    app.kit = light().with_ext(texts);
    let mut rt = show(app);
    only_replaced(&mut rt, &old);
    for _ in 0..2 {
        click(&mut rt, ADD);
    }
    only_replaced(&mut rt, &old);
    let row = order(&rt)[1];
    click(&mut rt, &row_key(row, "/up"));
    settle(&mut rt);
    let words = told(&mut rt);
    for text in &old {
        assert!(!words.iter().any(|t| like(text, t)), "{text}: {words:?}");
    }
}
