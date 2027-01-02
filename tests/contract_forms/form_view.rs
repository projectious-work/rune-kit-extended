//! `forms-and-validation@v2`, the view (`FRM-030` to `FRM-035`, `FRM-050` to `FRM-056`).

use std::cell::Cell;

use rune_kit_extended::model::form::{
    CheckResult, Condition, FieldError, FieldKind, FieldSpec, FieldValue, FormEvent, FormOutput,
    FormState, Rule,
};
use rune_kit_extended::rune::{Cx, El, Key, Runtime, ScrollSpec, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::{DateStyle, InputMessages, Messages};
use rune_kit_extended::view::patterns::{Form, FormEdits};

use crate::common::{
    click_node, drawn, focus_in, has_state, id, is_there, keyed, light, only_replaced, page,
    part_of, replaced, said, says, says_like, space, tab_into, text_rect, window, words,
};
use crate::forms_and_validation::{choice, options, text};
use crate::support::{click, names, press, rect, settle, type_text};

const SIZE: (f32, f32) = (900.0, 1400.0);

pub struct App {
    pub form: FormState,
    pub edits: FormEdits,
    pub events: Vec<FormEvent>,
    pub outputs: Vec<FormOutput>,
    /// Whether the host applies what the view reports.
    pub applies: bool,
    pub handler: bool,
    pub kit: Kit,
    pub over: Cell<usize>,
    pub height: f32,
}

impl App {
    pub fn new(form: FormState) -> Self {
        Self {
            edits: FormEdits::new(&form),
            form,
            events: Vec::new(),
            outputs: Vec::new(),
            applies: true,
            handler: true,
            kit: light(),
            over: Cell::new(0),
            height: SIZE.1,
        }
    }

    fn of(specs: Vec<FieldSpec>) -> Self {
        Self::new(FormState::new(specs).expect("a form"))
    }

    pub fn sent(&self) -> Option<Vec<(String, FieldValue)>> {
        self.outputs.iter().rev().find_map(|o| match o {
            FormOutput::Submitted(all) => Some(
                all.iter()
                    .map(|(name, value)| (name.as_str().to_owned(), value.clone()))
                    .collect(),
            ),
            _ => None,
        })
    }

    pub fn value(&self, name: &str) -> &FieldValue {
        self.form.field(name).expect("a field").value()
    }
}

pub fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut form = Form::new("f", &app.form, &app.edits).submit_label("Send it");
    if app.handler {
        form = form.on_event(
            |app: &mut App| &mut app.edits,
            |app: &mut App, event, _| {
                app.events.push(event.clone());
                if app.applies {
                    let out = app.form.apply(event);
                    app.outputs.extend(out);
                }
            },
        );
    }
    let mut layer = Vec::new();
    let body = form.build_in(&app.kit, &mut layer);
    app.over.set(layer.len());
    let scroller = col()
        .key("scroller")
        .w_full()
        .h(app.height)
        .scroll(ScrollSpec::default());
    page(scroller.child(body), layer)
}

pub fn show(app: App) -> Runtime<App> {
    window(app, view, SIZE)
}

fn plain(name: &str, label: &str) -> FieldSpec {
    FieldSpec::new(name, label, FieldKind::Text)
}

fn countries() -> FieldKind {
    FieldKind::List(options(&[
        ("de", "Germany"),
        ("fr", "France"),
        ("it", "Italy"),
    ]))
}

/// Presses a part of a date and types into it.
fn fill_part(rt: &mut Runtime<App>, name: &str, digits: &str) {
    let part = part_of(rt, name);
    click_node(rt, &part);
    type_text(rt, digits);
}

/// `FRM-030`: the visible fields stand below each other in order with their labels.
#[test]
fn frm030_visible_fields_are_drawn_in_order() {
    let hidden = Condition::Is(id("z"), text("show"));
    let mut rt = show(App::of(vec![
        plain("z", "Zeta"),
        plain("gone", "Ghost").visible_if(hidden),
        plain("m", "Mu"),
        plain("a", "Alpha"),
    ]));
    let tops: Vec<f32> = ["z", "m", "a"]
        .iter()
        .map(|name| rect(&rt, &format!("f/field/{name}/input"))[1])
        .collect();
    assert!(tops[0] < tops[1] && tops[1] < tops[2], "{tops:?}");
    for label in ["Zeta", "Mu", "Alpha"] {
        assert!(drawn(&mut rt).iter().any(|t| t.contains(label)), "{label}");
    }
    assert!(!says(&mut rt, "Ghost") && !is_there(&rt, "f/field/gone/input"));
}

/// `FRM-030`: a text marks the required field, and only that one.
#[test]
fn frm030_required_fields_are_marked_by_text() {
    let mark = Messages::default().form_required_label;
    let marked = |spec: FieldSpec| {
        let mut rt = show(App::of(vec![spec]));
        let all = drawn(&mut rt);
        all.iter()
            .any(|t| crate::common::like(&mark, t) && !t.trim().is_empty())
    };
    assert!(marked(plain("a", "Alpha").rule(Rule::Required)));
    assert!(!marked(plain("a", "Alpha")));
}

/// `FRM-031`, FJ1.1: the error is part of the description of the control; a text field is invalid.
#[test]
fn frm031_fj1_the_error_describes_the_control() {
    let mut rt = show(App::of(vec![
        plain("a", "Alpha").rule(Rule::MinLength(3)),
        plain("b", "Beta"),
    ]));
    click(&mut rt, "f/field/a/input");
    type_text(&mut rt, "ab");
    assert!(!has_state(&keyed(&mut rt, "f/field/a/input"), "invalid"));
    press(&mut rt, Key::Tab);
    let wanted = Messages::default().form_too_short;
    let node = keyed(&mut rt, "f/field/a/input");
    let described = words(&node["description"]);
    assert!(crate::common::like(&wanted, &described), "{node}");
    assert!(described.contains('3'), "{node}");
    assert!(has_state(&node, "invalid"));
    let (field, error) = (
        rect(&rt, "f/field/a/input"),
        rt.elements()
            .into_iter()
            .find(|e| {
                e.text
                    .as_deref()
                    .is_some_and(|t| crate::common::like(&wanted, t))
            })
            .expect("the error is drawn")
            .rect,
    );
    assert!(error[1] >= field[1] + field[3] - 1.0, "under the field");
    // FJ1.2: corrected while typing, the error goes.
    click(&mut rt, "f/field/a/input");
    press(&mut rt, Key::End);
    type_text(&mut rt, "c");
    let node = keyed(&mut rt, "f/field/a/input");
    assert!(!has_state(&node, "invalid"));
    assert!(!crate::common::like(&wanted, &words(&node["description"])));
}

/// `FRM-031`: the error of a choice describes its control, too.
#[test]
fn frm031_the_error_of_a_choice_describes_it() {
    let kinds = FieldKind::Choice(options(&[("x", "One"), ("y", "Two")]));
    let pick = FieldSpec::new("pick", "Pick", kinds).rule(Rule::Required);
    let mut rt = show(App::of(vec![pick]));
    click(&mut rt, "f/submit");
    let node = keyed(&mut rt, "f/field/pick/input");
    let wanted = Messages::default().form_required;
    assert!(
        crate::common::like(&wanted, &words(&node["description"])),
        "{node}"
    );
}

/// `FRM-032`, FJ1.3: a submit moves the focus to the first invalid field and brings it into view.
#[test]
fn frm032_fj1_a_submit_goes_to_the_first_invalid_field() {
    let mut specs = vec![plain("a", "Alpha"), plain("b", "Beta").rule(Rule::Required)];
    specs.extend((0..12).map(|n| plain(&format!("x{n}"), &format!("More {n}"))));
    specs.push(plain("last", "Last").rule(Rule::Required));
    let mut app = App::of(specs);
    app.height = 260.0;
    let mut rt = show(app);
    tab_into(&mut rt, "f/submit");
    let top = |rt: &Runtime<App>| rect(rt, "f/field/b/input")[1];
    assert!(top(&rt) < 0.0, "scrolled away: {}", top(&rt));
    press(&mut rt, Key::Enter);
    assert!(focus_in(&rt, "f/field/b/input"));
    let [_, y, _, height] = rect(&rt, "f/field/b/input");
    assert!(y >= 0.0 && y + height <= 260.0, "{y} {height}");
    assert!(rt.state.sent().is_none());
}

/// `FRM-033`: one event for each action, and a host that ignores it sees no change.
#[test]
fn frm033_one_event_for_each_action_and_no_change_by_the_view() {
    let kinds = FieldKind::Choice(options(&[("x", "One"), ("y", "Two")]));
    let mut app = App::of(vec![
        plain("a", "Alpha"),
        FieldSpec::new("flag", "Flag", FieldKind::Flag),
        FieldSpec::new("pick", "Pick", kinds),
    ]);
    app.applies = false;
    let mut rt = show(app);
    click(&mut rt, "f/field/a/input");
    assert!(rt.state.events.is_empty());
    type_text(&mut rt, "h");
    let typed = FormEvent::Changed(id("a"), text("h"));
    assert_eq!(rt.state.events, [typed]);
    rt.state.events.clear();
    press(&mut rt, Key::Tab);
    assert_eq!(rt.state.events, [FormEvent::Left(id("a"))]);
    rt.state.events.clear();
    space(&mut rt);
    let set = FormEvent::Changed(id("flag"), FieldValue::Flag(true));
    assert_eq!(rt.state.events, [set]);
    click(&mut rt, "f/field/pick/option/y");
    let chosen = FormEvent::Changed(id("pick"), choice("y"));
    let count = rt.state.events.iter().filter(|e| **e == chosen).count();
    assert_eq!(count, 1);
    rt.state.events.clear();
    click(&mut rt, "f/submit");
    let submits = |app: &App| {
        app.events
            .iter()
            .filter(|e| **e == FormEvent::Submit)
            .count()
    };
    assert_eq!(submits(&rt.state), 1);
    assert_eq!(rt.state.value("a"), &text(""));
    assert_eq!(rt.state.value("flag"), &FieldValue::Flag(false));
    assert_eq!(rt.state.value("pick"), &FieldValue::Choice(None));
}

/// `FRM-034`, FJ5: Tab through the fields, choose with Space, submit with Enter.
#[test]
fn frm034_fj5_keyboard_only() {
    let kinds = FieldKind::Choice(options(&[("x", "One"), ("y", "Two")]));
    let mut rt = show(App::of(vec![
        FieldSpec::new("pick", "Pick", kinds),
        FieldSpec::new("flag", "Flag", FieldKind::Flag),
        plain("a", "Alpha"),
    ]));
    press(&mut rt, Key::Tab);
    assert!(focus_in(&rt, "f/field/pick"), "the first field");
    space(&mut rt);
    assert_eq!(rt.state.value("pick"), &choice("x"));
    tab_into(&mut rt, "f/field/flag");
    space(&mut rt);
    tab_into(&mut rt, "f/field/a");
    type_text(&mut rt, "typed");
    press(&mut rt, Key::Enter);
    let sent = rt.state.sent().expect("Enter submits");
    let expected = [
        ("pick", choice("x")),
        ("flag", FieldValue::Flag(true)),
        ("a", text("typed")),
    ];
    assert_eq!(sent, expected.map(|(name, value)| (name.to_owned(), value)));
}

/// `FRM-034`: the submit button works with the keyboard, too.
#[test]
fn frm034_the_submit_button_works_by_keyboard() {
    for by_space in [false, true] {
        let mut rt = show(App::of(vec![plain("a", "Alpha")]));
        tab_into(&mut rt, "f/submit");
        if by_space {
            space(&mut rt);
        } else {
            press(&mut rt, Key::Enter);
        }
        assert!(rt.state.sent().is_some(), "Space: {by_space}");
    }
}

fn every_kind() -> Vec<FieldSpec> {
    vec![
        plain("a", "1").rule(Rule::Required),
        plain("b", "2").rule(Rule::MinLength(5)),
        plain("c", "3").rule(Rule::MaxLength(1)),
        plain("d", "4").rule(Rule::Email),
        plain("e", "5").rule(Rule::SameAs(id("a"))),
        plain("g", "6").checked(),
        plain("h", "7").checked(),
        FieldSpec::new("l", "8", countries()),
        FieldSpec::new("m", "9", countries()).rule(Rule::Required),
        FieldSpec::new("o", "10", FieldKind::Date),
    ]
}

/// `FRM-035`, `FRM-053`: no text of the library is left when the host replaces both types of texts.
#[test]
fn frm035_every_text_comes_from_the_messages() {
    let mut texts = Messages::default();
    let mut old = replaced!(
        texts,
        form,
        form_submit,
        form_required,
        form_required_label,
        form_too_short,
        form_too_long,
        form_email,
        form_differs,
        form_checking,
        form_check_failed,
    );
    let mut inputs = InputMessages::default();
    old.extend(replaced!(
        inputs,
        list_none,
        list_placeholder,
        date_calendar,
        date_choose,
        date_day,
        date_month,
        date_year,
        date_empty,
        date_incomplete,
    ));
    let mut app = App::of(every_kind());
    app.kit = light().with_ext(texts).with_ext(inputs);
    for name in ["b", "c", "d", "e", "g", "h"] {
        app.form.set(name, text("zz"));
    }
    app.form.set("o", text("2026-02-31"));
    for name in ["g", "h"] {
        let _ = app.form.apply(FormEvent::Left(id(name)));
    }
    let asked = app.form.apply(FormEvent::Submit);
    assert!(!asked.is_empty());
    app.edits.sync(&app.form);
    let mut rt = show(app);
    only_replaced(&mut rt, &old);
    click(&mut rt, "f/field/l/input");
    only_replaced(&mut rt, &old);
}

/// `FRM-006`, FJ3: one request, its late answer changes nothing, and the next one is shown.
#[test]
fn frm006_fj3_a_check_by_the_server() {
    let mut rt = show(App::of(vec![
        plain("user", "User").checked(),
        plain("b", "Beta"),
    ]));
    click(&mut rt, "f/field/user/input");
    type_text(&mut rt, "anna");
    press(&mut rt, Key::Tab);
    let requests = |app: &App| -> Vec<_> {
        let all = app.outputs.iter();
        all.filter_map(|o| match o {
            FormOutput::CheckNeeded { request_id, .. } => Some(*request_id),
            _ => None,
        })
        .collect()
    };
    assert_eq!(requests(&rt.state).len(), 1);
    click(&mut rt, "f/field/user/input");
    press(&mut rt, Key::End);
    type_text(&mut rt, "b");
    let first = requests(&rt.state)[0];
    let cancelled = FormOutput::Cancelled { request_id: first };
    assert!(rt.state.outputs.contains(&cancelled));
    let _ = rt
        .state
        .form
        .answer(first, CheckResult::Invalid("late".to_owned()));
    settle(&mut rt);
    assert!(!says(&mut rt, "late"));
    press(&mut rt, Key::Tab);
    let second = requests(&rt.state)[1];
    let taken = CheckResult::Invalid("already taken".to_owned());
    let _ = rt.state.form.answer(second, taken);
    settle(&mut rt);
    assert!(says(&mut rt, "already taken"));
    // FJ3.4: a rejection is shown and the typed text stays.
    rt.state.form.reject("b", "refused by us").unwrap();
    settle(&mut rt);
    assert!(says(&mut rt, "refused by us"));
    assert_eq!(rt.state.value("user"), &text("annab"));
}

/// `FRM-050`, `FRM-051`, `FRM-052`, `FRM-055`, FJ6.1: date, list and lines without a pointer.
#[test]
fn frm051_fj6_the_new_kinds_by_keyboard() {
    let mut rt = show(App::of(vec![
        FieldSpec::new("day", "Due", FieldKind::Date),
        FieldSpec::new("land", "Country", countries()),
        FieldSpec::new("note", "Note", FieldKind::Lines),
        plain("end", "End"),
    ]));
    let parts = InputMessages::default();
    for (name, digits) in [
        (&parts.date_year, "2026"),
        (&parts.date_month, "12"),
        (&parts.date_day, "29"),
    ] {
        // Tab or the typing itself leads from part to part; the contract does not say which.
        for _ in 0..8 {
            if has_state(&part_of(&mut rt, name), "focused") {
                break;
            }
            press(&mut rt, Key::Tab);
        }
        type_text(&mut rt, digits);
    }
    assert_eq!(rt.state.value("day"), &text("2026-12-29"));
    tab_into(&mut rt, "f/field/land");
    press(&mut rt, Key::Enter);
    assert!(is_there(&rt, "f/field/land/option/fr"), "the list is open");
    for _ in 0..6 {
        let node = names_of_active(&mut rt);
        if node.contains("France") {
            break;
        }
        press(&mut rt, Key::Down);
    }
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.value("land"), &choice("fr"));
    tab_into(&mut rt, "f/field/note");
    type_text(&mut rt, "one");
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "two");
    assert_eq!(rt.state.value("note"), &text("one\ntwo"));
    assert!(rt.state.sent().is_none(), "Enter began a line");
    tab_into(&mut rt, "f/field/end");
    press(&mut rt, Key::Enter);
    assert!(rt.state.sent().is_some());
}

/// The name of the option that the arrows have reached: the active descendant or the focus.
fn names_of_active(rt: &mut Runtime<App>) -> String {
    let all = crate::support::nodes(rt);
    let active = all
        .iter()
        .find_map(|n| n["activeDescendant"].as_str().map(str::to_owned));
    let found = all.iter().find(|n| match &active {
        Some(key) => n["key"] == key.as_str(),
        None => has_state(n, "focused"),
    });
    found.map_or_else(String::new, |n| words(&n["name"]))
}

/// `FRM-050`, FJ6.2: a half date says so, and what was typed stays.
#[test]
fn frm050_fj6_a_half_date_says_so_and_stays() {
    let mut rt = show(App::of(vec![
        FieldSpec::new("day", "Due", FieldKind::Date),
        plain("end", "End"),
    ]));
    let texts = InputMessages::default();
    fill_part(&mut rt, &texts.date_day, "27");
    click(&mut rt, "f/field/end/input");
    assert_eq!(
        rt.state.form.shown_error("day"),
        Some(FieldError::IncompleteDate)
    );
    assert!(says_like(&mut rt, &texts.date_incomplete));
    assert!(drawn(&mut rt).iter().any(|t| t == "27"));
    fill_part(&mut rt, &texts.date_month, "02");
    fill_part(&mut rt, &texts.date_year, "2026");
    assert_eq!(rt.state.value("day"), &text("2026-02-27"));
    assert_eq!(rt.state.form.error("day"), None);
}

/// `FRM-051`: the calendar opens at the field, wherever that stands, and a day is chosen by pointer.
#[test]
fn frm051_a_day_is_chosen_in_the_calendar() {
    let mut gaps = Vec::new();
    for above in [0, 3] {
        let mut fields: Vec<_> = (0..above)
            .map(|at| plain(&format!("x{at}"), "Other"))
            .collect();
        fields.push(FieldSpec::new("day", "Due", FieldKind::Date));
        let mut app = App::of(fields);
        app.form.set("day", text("2026-12-15"));
        app.edits.sync(&app.form);
        let mut rt = show(app);
        assert!(!drawn(&mut rt).iter().any(|t| t == "20"));
        let all = crate::support::nodes(&mut rt);
        let inside = rect(&rt, "f/field/day");
        let opener = all.iter().find(|n| {
            let at = crate::common::bounds(n);
            n["role"] == "button" && at[1] >= inside[1] && at[1] <= inside[1] + inside[3]
        });
        let opener = opener.expect("a button that opens the calendar").clone();
        click_node(&mut rt, &opener);
        // December 2026 has one 20th, and no day of a month beside it can be a 20th in the same
        // view.
        let day = text_rect(&mut rt, "20");
        gaps.push([day[0] - inside[0], day[1] - inside[1]]);
        crate::common::click_at(&mut rt, crate::common::middle(day));
        assert_eq!(rt.state.value("day"), &text("2026-12-20"));
    }
    // The window is high enough for the calendar below both places.
    let [first, lower] = [gaps[0], gaps[1]];
    assert!((first[0] - lower[0]).abs() < 1.0, "{gaps:?}");
    assert!((first[1] - lower[1]).abs() < 1.0, "{gaps:?}");
    assert!(first[1].abs() < 400.0, "{gaps:?}");
}

/// `FRM-052`: the list opens with its options, and one is taken.
#[test]
fn frm052_a_list_opens_and_takes_an_option() {
    let mut rt = show(App::of(vec![FieldSpec::new(
        "land",
        "Country",
        countries(),
    )]));
    assert!(!is_there(&rt, "f/field/land/option/it"), "closed");
    click(&mut rt, "f/field/land/input");
    for (name, label) in [("de", "Germany"), ("fr", "France"), ("it", "Italy")] {
        assert!(is_there(&rt, &format!("f/field/land/option/{name}")));
        assert!(names(&mut rt, "list-box-option").iter().any(|n| n == label));
    }
    click(&mut rt, "f/field/land/option/it");
    assert_eq!(rt.state.value("land"), &choice("it"));
    assert!(!is_there(&rt, "f/field/land/option/de"), "closed again");
    assert!(says(&mut rt, "Italy"));
}

/// `FRM-052`: only a field that is not required offers to take the choice back.
#[test]
fn frm052_an_optional_list_gives_the_choice_back() {
    let none = InputMessages::default().list_none;
    let open = |spec: FieldSpec| {
        let mut app = App::of(vec![spec]);
        app.form.set("land", choice("fr"));
        app.edits.sync(&app.form);
        let mut rt = show(app);
        click(&mut rt, "f/field/land/input");
        rt
    };
    let mut rt = open(FieldSpec::new("land", "Country", countries()).rule(Rule::Required));
    assert!(!said(&mut rt).contains(&none));
    let mut rt = open(FieldSpec::new("land", "Country", countries()));
    let option = crate::support::node(&mut rt, "list-box-option", &none);
    click_node(&mut rt, &option);
    assert_eq!(rt.state.value("land"), &FieldValue::Choice(None));
}

/// `FRM-053`: order and separator of a date come from `DateStyle`.
#[test]
fn frm053_the_date_style_gives_order_and_separator() {
    let texts = InputMessages::default();
    let show_date = |kit: Kit| {
        let mut app = App::of(vec![FieldSpec::new("day", "Due", FieldKind::Date)]);
        app.form.set("day", text("2026-12-29"));
        app.edits.sync(&app.form);
        app.kit = kit;
        let mut rt = show(app);
        let mut left = |name: &str| crate::common::bounds(&part_of(&mut rt, name))[0];
        let at = [
            left(&texts.date_year),
            left(&texts.date_month),
            left(&texts.date_day),
        ];
        (at, drawn(&mut rt))
    };
    let ([year, month, day], signs) = show_date(light());
    assert!(year < month && month < day, "2026-12-29");
    let has = |signs: &[String], sign: char| signs.iter().any(|t| t.contains(sign));
    assert!(has(&signs, '-') && !has(&signs, '.'), "{signs:?}");
    let ([year, month, day], signs) = show_date(light().with_ext(DateStyle::german()));
    assert!(day < month && month < year, "29.12.2026");
    assert!(has(&signs, '.') && !has(&signs, '-'), "{signs:?}");
}

/// `FRM-054`: without a handler no field takes input, and nothing opens.
#[test]
fn frm054_without_a_handler_nothing_opens_and_nothing_is_taken() {
    let mut app = App::of(vec![
        plain("a", "Alpha"),
        FieldSpec::new("land", "Country", countries()),
        FieldSpec::new("day", "Due", FieldKind::Date),
        FieldSpec::new("note", "Note", FieldKind::Lines),
        FieldSpec::new("flag", "Flag", FieldKind::Flag),
    ]);
    app.handler = false;
    let mut rt = show(app);
    for name in ["a", "land", "day", "note", "flag"] {
        let at = rect(&rt, &format!("f/field/{name}/input"));
        crate::common::click_at(&mut rt, crate::common::middle(at));
        type_text(&mut rt, "7");
        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Down);
    }
    assert!(!is_there(&rt, "f/field/land/option/de"));
    assert!(!drawn(&mut rt).iter().any(|t| t == "28"), "no calendar");
    assert!(!said(&mut rt).iter().any(|t| t == "7"));
    assert_eq!(rt.state.over.get(), 0);
    let node = keyed(&mut rt, "f/field/a/input");
    assert!(has_state(&node, "disabled") || has_state(&node, "read-only"));
}

/// `FRM-055`: Enter begins a new line in a field of several lines and does not submit.
#[test]
fn frm055_enter_begins_a_new_line() {
    let mut rt = show(App::of(vec![FieldSpec::new(
        "note",
        "Note",
        FieldKind::Lines,
    )]));
    click(&mut rt, "f/field/note/input");
    type_text(&mut rt, "a");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "b");
    assert_eq!(rt.state.value("note"), &text("a\n\nb"));
    assert!(!rt.state.events.contains(&FormEvent::Submit));
}

/// `FRM-056`: an open list goes to the layer of the host and is not cut off by a low page.
#[test]
fn frm056_an_open_list_lies_in_the_layer_of_the_host() {
    let mut app = App::of(vec![FieldSpec::new("land", "Country", countries())]);
    app.height = 120.0;
    let mut rt = show(app);
    assert_eq!(rt.state.over.get(), 0);
    click(&mut rt, "f/field/land/input");
    assert!(rt.state.over.get() > 0);
    let all = rt.elements();
    let last = all
        .iter()
        .find(|e| e.key.as_deref() == Some("f/field/land/option/it"))
        .expect("the last option");
    assert!(last.visible[3] >= last.rect[3] - 0.5, "{:?}", last.visible);
}
