//! The editor for conditions on values of the host (`rule-editor`, RUL-010 to RUL-022), without a
//! window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "conditions", feature = "data-grid"))]

#[path = "support/table.rs"]
#[allow(dead_code)]
mod table;

use rune_kit_extended::model::base::{Id, Join};
use rune_kit_extended::model::form::{
    ChoiceOption, Conditions, Fact, FactField, FactKind, FieldTest, Number, TestGroup, TestOp,
    TestPart,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::messages::german;
use rune_kit_extended::view::patterns::{
    ConditionEditor, ConditionEditorState, ConditionEvent, condition_words,
};
use table::{PLAIN, click, picture, press, says, settle};

struct App {
    kit: Kit,
    conditions: Conditions,
    editor: ConditionEditorState,
    fields: Vec<FactField>,
    /// What was proposed, and whether it went on with the change before.
    told: Vec<(Conditions, bool)>,
    /// Whether the host takes no change.
    refuses: bool,
    wide: f32,
}

fn fields() -> Vec<FactField> {
    let option = |id: &str, label: &str| ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    };
    let ways = vec![option("post", "By post"), option("shop", "In the shop")];
    vec![
        FactField::new("city", "City", FactKind::Text),
        FactField::new("total", "Total", FactKind::Number),
        FactField::new("day", "Order day", FactKind::Day),
        FactField::new("paid", "Paid", FactKind::Flag),
        FactField::new("way", "Delivery", FactKind::Choice(ways)),
    ]
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let editor = ConditionEditor::new(
        "c",
        |a: &App| a.conditions.clone(),
        |a: &App| &a.editor,
        |a: &mut App| &mut a.editor,
    )
    .fields(app.fields.clone())
    .on_event(|a: &mut App, event, _| {
        let ConditionEvent::Changed { conditions, joins } = event else {
            return;
        };
        a.told.push((conditions.clone(), joins));
        if !a.refuses {
            a.conditions = conditions;
        }
    })
    .build(app, &app.kit, &mut layer);
    let page = col()
        .size(app.wide, 700.0)
        .padding(16.0)
        .fill(app.kit.c.page)
        .child(editor);
    rune_kit::root(page, layer)
}

fn run(conditions: Conditions) -> Runtime<App> {
    run_in(conditions, Kit::neutral(false), 700.0)
}

fn run_in(conditions: Conditions, kit: Kit, wide: f32) -> Runtime<App> {
    let app = App {
        kit,
        conditions,
        editor: ConditionEditorState::default(),
        fields: fields(),
        told: Vec::new(),
        refuses: false,
        wide,
    };
    let mut rt = Runtime::new(app, view, (wide, 700.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn enter(rt: &mut Runtime<App>, text: &str) {
    for c in text.chars() {
        press(rt, Key::Text(c.to_string()), PLAIN);
    }
}

fn choose(rt: &mut Runtime<App>, select: &str, option: &str) {
    click(rt, &format!("{select}-trigger"));
    click(rt, &format!("{select}-option-{option}"));
}

fn test(number: u32, field: &str, op: TestOp, value: Option<Fact>) -> TestPart {
    TestPart::Test(FieldTest {
        number,
        field: Id::new(field),
        op,
        value,
    })
}

fn all(parts: Vec<TestPart>) -> Conditions {
    Conditions::new(TestGroup {
        parts,
        ..TestGroup::default()
    })
    .unwrap()
}

fn words(rt: &Runtime<App>) -> String {
    let app = &rt.state;
    condition_words(&app.conditions, &app.fields, &app.kit)
}

fn focused(rt: &Runtime<App>) -> String {
    let elements = rt.elements();
    let at = elements.iter().find(|e| e.focused);
    at.and_then(|e| e.key.clone()).unwrap_or_default()
}

#[test]
fn rul010_conditions_are_built_by_pointer_and_words() {
    let mut rt = run(Conditions::default());
    assert_eq!(words(&rt), "No conditions");
    click(&mut rt, "c/0/add");
    assert_eq!(focused(&rt), "c/1/field-trigger");
    assert!(says(&mut rt, "Enter a value"));
    choose(&mut rt, "c/1/field", "total");
    click(&mut rt, "c/1/value");
    enter(&mut rt, "1,250.50");
    assert_eq!(words(&rt), "Total is 1,250.5");
    assert!(says(&mut rt, "1,250.50"), "the field keeps what was typed");
    assert!(!says(&mut rt, "Enter a value"));
    click(&mut rt, "c/0/add-group");
    click(&mut rt, "c/2/add");
    choose(&mut rt, "c/3/field", "way");
    choose(&mut rt, "c/3/value", "post");
    click(&mut rt, "c/2/add");
    choose(&mut rt, "c/4/field", "paid");
    choose(&mut rt, "c/4/value", "false");
    assert_eq!(
        words(&rt),
        "Total is 1,250.5 and (Delivery is By post or Paid is no)"
    );
    click(&mut rt, "c/2/remove");
    assert_eq!(words(&rt), "Total is 1,250.5");
    assert_eq!(focused(&rt), "c/0/add");
}

#[test]
fn rul011_the_keyboard_alone_builds_conditions() {
    let mut rt = run(Conditions::default());
    press(&mut rt, Key::Tab, PLAIN);
    press(&mut rt, Key::Enter, PLAIN);
    // The first field and the usual comparison are there; then comes the value.
    press(&mut rt, Key::Tab, PLAIN);
    press(&mut rt, Key::Enter, PLAIN);
    for _ in 0..2 {
        press(&mut rt, Key::Down, PLAIN);
    }
    press(&mut rt, Key::Enter, PLAIN);
    press(&mut rt, Key::Tab, PLAIN);
    enter(&mut rt, "on");
    assert_eq!(words(&rt), "City contains on");
}

#[test]
fn rul020_typing_is_one_step_and_a_refused_change_goes_back() {
    let bonn = Some(Fact::Text("Bonn".into()));
    let mut rt = run(all(vec![
        test(1, "city", TestOp::Is, bonn),
        test(2, "total", TestOp::AtLeast, None),
    ]));
    click(&mut rt, "c/1/value");
    press(&mut rt, Key::End, PLAIN);
    enter(&mut rt, "as");
    click(&mut rt, "c/2/value");
    enter(&mut rt, "7");
    let joins: Vec<bool> = rt.state.told.iter().map(|(_, joins)| *joins).collect();
    assert_eq!(joins, [false, true, false]);
    rt.state.refuses = true;
    click(&mut rt, "c/1/value");
    press(&mut rt, Key::End, PLAIN);
    enter(&mut rt, "x");
    assert_eq!(words(&rt), "City is Bonnas and Total is at least 7");
    assert!(
        !says(&mut rt, "Bonnasx"),
        "the field shows what the host has"
    );
}

#[test]
fn rul020_the_first_letter_in_an_empty_field_begins_the_step() {
    let mut rt = run(Conditions::default());
    click(&mut rt, "c/0/add");
    click(&mut rt, "c/1/value");
    enter(&mut rt, "Ada");
    let joins: Vec<bool> = rt.state.told.iter().map(|(_, joins)| *joins).collect();
    assert_eq!(joins, [false, false, true, true]);
}

#[test]
fn rul021_another_field_begins_without_what_was_typed() {
    let mut rt = run(all(vec![test(1, "total", TestOp::AtLeast, None)]));
    click(&mut rt, "c/1/value");
    enter(&mut rt, "abc");
    assert!(says(&mut rt, "abc"));
    choose(&mut rt, "c/1/field", "city");
    assert!(!says(&mut rt, "abc"));
    choose(&mut rt, "c/1/field", "total");
    assert!(!says(&mut rt, "abc"));
}

#[test]
fn rul021_what_is_no_value_stays_in_its_field() {
    let ten = Some(Fact::Number(Number::whole(10)));
    let mut rt = run(all(vec![
        test(1, "total", TestOp::AtLeast, ten),
        test(2, "day", TestOp::AtMost, None),
    ]));
    click(&mut rt, "c/1/value");
    press(&mut rt, Key::End, PLAIN);
    enter(&mut rt, "x");
    assert!(says(&mut rt, "10x") && says(&mut rt, "Enter a number"));
    let now = rt.state.conditions.root().test(1).unwrap();
    assert_eq!(now.value, None, "the host never gets what is no number");
    press(&mut rt, Key::Backspace, PLAIN);
    assert_eq!(rt.state.conditions.root().test(1).unwrap().value, {
        Some(Fact::Number(Number::whole(10)))
    });
    click(&mut rt, "c/2/value-year");
    enter(&mut rt, "2026");
    assert!(says(&mut rt, "Enter a complete date"));
    enter(&mut rt, "0305");
    assert_eq!(
        words(&rt),
        "Total is at least 10 and Order day is on or before 5 Mar 2026"
    );
    assert!(!says(&mut rt, "Enter a complete date"));
}

#[test]
fn rul012_a_mistake_stands_at_its_place() {
    let gone = Some(Fact::Text("gold".into()));
    let train = Some(Fact::Choice(Id::new("train")));
    let mut rt = run(all(vec![
        test(1, "tier", TestOp::Is, gone),
        test(2, "way", TestOp::Is, train),
        test(3, "paid", TestOp::AtLeast, None),
    ]));
    assert!(says(&mut rt, "The field “tier” no longer exists"));
    assert!(says(&mut rt, "train (no longer exists)"));
    assert!(says(&mut rt, "This field cannot be compared like this"));
    assert!(rt.state.told.is_empty(), "looking changes nothing");
    picture(&mut rt, (700, 700), "conditions-mistakes.png");
    choose(&mut rt, "c/1/field", "city");
    assert!(words(&rt).starts_with("City is gold"));
    choose(&mut rt, "c/3/operator", "is");
    assert!(words(&rt).ends_with("Paid is yes"), "{}", words(&rt));
}

#[test]
fn rul023_the_editor_speaks_german_and_fits_a_phone() {
    let price = Some(Fact::Number(Number::parse("1234.5").unwrap()));
    let inner = TestGroup {
        number: 2,
        join: Join::Any,
        parts: vec![
            test(3, "city", TestOp::ContainsNot, None),
            test(
                4,
                "day",
                TestOp::AtLeast,
                Some(Fact::Day("2026-03-05".into())),
            ),
        ],
    };
    let parts = vec![
        test(1, "total", TestOp::AtMost, price),
        TestPart::Group(inner),
    ];
    for (dark, name) in [(false, "light"), (true, "dark")] {
        let kit = german(Kit::neutral(dark)).with_touch_controls(true);
        let mut rt = run_in(all(parts.clone()), kit, 360.0);
        assert!(words(&rt).starts_with("Total ist höchstens 1.234,5 und (City enthält nicht …"));
        for info in rt.elements() {
            let key = info.key.clone().unwrap_or_default();
            if key.starts_with("c/") {
                assert!(
                    info.rect[0] >= 0.0 && info.rect[0] + info.rect[2] <= 360.0,
                    "{key} is cut off"
                );
            }
        }
        picture(&mut rt, (360, 700), &format!("conditions-phone-{name}.png"));
    }
}
