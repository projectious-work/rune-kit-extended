//! The editor for rules (`rule-editor`, RUL-040 to RUL-060), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "rule-editor", feature = "data-grid"))]

#[path = "support/table.rs"]
#[allow(dead_code)]
mod table;

use rune_kit_extended::model::base::{Id, Join, Loadable};
use rune_kit_extended::model::form::{
    ChoiceOption, Conditions, Fact, FactAnswer, FactField, FactKind, FieldTest, Number, TestGroup,
    TestOp, TestPart,
};
use rune_kit_extended::model::rule::{
    BRANCH_DEPTH, Rule, RuleAction, RuleBranch, RuleCall, RuleCatalog, RuleDeed, RuleField,
    RulePlace, RuleProblem, RuleStep, RuleTrigger, Setting, StepOutcome, TestOutcome, TextPiece,
    Trial, TrialExample,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::messages::german;
use rune_kit_extended::view::rules::{
    RuleEditor, RuleEditorState, RuleEvent, RuleLine, rule_words,
};
use table::{PLAIN, click, picture, press, says, settle};

struct App {
    kit: Kit,
    rule: Rule,
    catalog: RuleCatalog,
    editor: RuleEditorState,
    /// Whether each change went on with the one before.
    joins: Vec<bool>,
    tried: Vec<String>,
    trial: Option<Loadable<Trial>>,
    problems: Vec<RuleProblem>,
    fixed: bool,
    size: (f32, f32),
}

fn option(id: &str, label: &str) -> ChoiceOption {
    ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    }
}

fn catalog() -> RuleCatalog {
    let shops = FactKind::Choice(vec![option("web", "Web shop"), option("bonn", "Bonn")]);
    let order = RuleTrigger::new("order", "an order arrives")
        .field(RuleField::new("shop", "Shop", shops).optional())
        .value(FactField::new("name", "Customer", FactKind::Text))
        .value(FactField::new("total", "Total", FactKind::Number))
        .value(FactField::new("paid", "Paid", FactKind::Flag));
    let late = RuleTrigger::new("late", "a delivery is late")
        .value(FactField::new("name", "Customer", FactKind::Text))
        .value(FactField::new("days", "Days late", FactKind::Number));
    let mail = RuleAction::new("mail", "send an email")
        .field(RuleField::new("to", "To", FactKind::Text).help("A name or an address"))
        .field(RuleField::new("text", "Text", FactKind::Lines).optional());
    let credit = RuleAction::new("credit", "add a credit").field(RuleField::new(
        "amount",
        "Amount",
        FactKind::Number,
    ));
    let stop = RuleAction::new("stop", "stop");
    RuleCatalog::new(vec![order, late], vec![mail, credit, stop]).unwrap()
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let editor = RuleEditor::new(
        "r",
        |a: &App| &a.rule,
        |a: &App| &a.catalog,
        |a: &App| &a.editor,
        |a: &mut App| &mut a.editor,
    )
    .problems(app.problems.clone())
    .trial(
        [
            TrialExample::new("ada", "Order of Ada"),
            TrialExample::new("bob", "Order of Bob"),
        ],
        app.trial.clone(),
    );
    let editor = if app.fixed {
        editor
    } else {
        editor.on_event(|a: &mut App, event, _| match event {
            RuleEvent::Changed { rule, joins } => {
                a.joins.push(joins);
                a.rule = rule;
            }
            RuleEvent::TrialRequested { example } => a.tried.push(example.to_string()),
            _ => {}
        })
    };
    let page = col()
        .size(app.size.0, app.size.1)
        .padding(16.0)
        .gap(16.0)
        .fill(app.kit.c.page)
        .child(RuleLine::new(&app.rule, &app.catalog).build(&app.kit))
        .child(editor.build(app, &app.kit, &mut layer));
    rune_kit::root(page, layer)
}

fn start(rule: Rule, change: impl FnOnce(&mut App)) -> Runtime<App> {
    let mut app = App {
        kit: Kit::neutral(false),
        rule,
        catalog: catalog(),
        editor: RuleEditorState::default(),
        joins: Vec::new(),
        tried: Vec::new(),
        trial: None,
        problems: Vec::new(),
        fixed: false,
        size: (700.0, 1700.0),
    };
    change(&mut app);
    let size = app.size;
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn run(rule: Rule) -> Runtime<App> {
    start(rule, |_| {})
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

/// Opens a menu and picks an entry.
fn pick(rt: &mut Runtime<App>, menu: &str, entry: &str) {
    click(rt, menu);
    click(rt, &format!("{menu}/{entry}"));
}

fn words(rt: &Runtime<App>) -> String {
    rule_words(&rt.state.rule, &rt.state.catalog, &rt.state.kit)
}

fn focused(rt: &Runtime<App>) -> String {
    let elements = rt.elements();
    let at = elements.iter().find(|e| e.focused);
    at.and_then(|e| e.key.clone()).unwrap_or_default()
}

fn act(number: u32, call: RuleCall) -> RuleStep {
    RuleStep {
        number,
        deed: RuleDeed::Act(call),
    }
}

fn stop(number: u32) -> RuleStep {
    act(number, RuleCall::new("stop"))
}

fn test(number: u32, field: &str, op: TestOp, value: Fact) -> TestPart {
    TestPart::Test(FieldTest {
        number,
        field: Id::new(field),
        op,
        value: Some(value),
    })
}

fn when(parts: Vec<TestPart>) -> Conditions {
    Conditions::new(TestGroup {
        number: 0,
        join: Join::All,
        parts,
    })
    .unwrap()
}

fn order(body: RuleBranch) -> Rule {
    Rule::new(Some(RuleCall::new("order")), body).unwrap()
}

/// If the total is at least 100, an email and a branch; otherwise stop.
fn sample() -> Rule {
    let hundred = Fact::Number(Number::whole(100));
    let hello = vec![
        TextPiece::Words("Thank you, ".into()),
        TextPiece::Value(Id::new("name")),
        TextPiece::Words("!".into()),
    ];
    let mail = RuleCall::new("mail")
        .with("to", Setting::From(Id::new("name")))
        .with("text", Setting::Mixed(hello));
    let credit =
        RuleCall::new("credit").with("amount", Setting::Fixed(Fact::Number(Number::whole(5))));
    let inner = RuleBranch {
        conditions: when(vec![test(1, "paid", TestOp::Is, Fact::Flag(true))]),
        then: vec![act(3, credit)],
        otherwise: vec![],
    };
    order(RuleBranch {
        conditions: when(vec![test(1, "total", TestOp::AtLeast, hundred)]),
        then: vec![
            act(1, mail),
            RuleStep {
                number: 2,
                deed: RuleDeed::Branch(inner),
            },
        ],
        otherwise: vec![stop(4)],
    })
}

/// The numbers of the steps: `1 2[3|]|4`.
fn steps(rt: &Runtime<App>) -> String {
    fn list(steps: &[RuleStep]) -> String {
        let steps = steps.iter().map(|step| match &step.deed {
            RuleDeed::Act(_) => step.number.to_string(),
            RuleDeed::Branch(b) => {
                format!("{}[{}|{}]", step.number, list(&b.then), list(&b.otherwise))
            }
            _ => unreachable!(),
        });
        steps.collect::<Vec<_>>().join(" ")
    }
    let body = rt.state.rule.body();
    format!("{}|{}", list(&body.then), list(&body.otherwise))
}

/// What a host does for a trial run.
fn try_rule(rule: &Rule, example: &str, paid: bool, total: i64) -> Trial {
    fn walk(number: u32, branch: &RuleBranch, paid: bool, total: i64, trial: &mut Trial) {
        let fields = catalog().values_for(trial.rule());
        let fact = |id: &Id| match id.as_str() {
            "paid" => FactAnswer::Value(Fact::Flag(paid)),
            "total" => FactAnswer::Value(Fact::Number(Number::whole(total))),
            _ => FactAnswer::Unknown,
        };
        let (held, tests) = branch.conditions.outcomes(&fields, fact);
        for test in branch.conditions.root().tests() {
            let was = match test.field.as_str() {
                "total" => Some(total.to_string()),
                _ => None,
            };
            let held = tests.contains(&(test.number, true));
            trial.test(number, test.number, TestOutcome { held, was });
        }
        trial.branch(number, held);
        for step in if held {
            &branch.then
        } else {
            &branch.otherwise
        } {
            match &step.deed {
                RuleDeed::Branch(inner) => walk(step.number, inner, paid, total, trial),
                RuleDeed::Act(call) if call.kind.as_str() == "credit" => {
                    let why = StepOutcome::Fails("The customer has no account.".into());
                    trial.step(step.number, why);
                }
                RuleDeed::Act(call) => {
                    let does = StepOutcome::Would(format!("{} for Ada", call.kind));
                    trial.step(step.number, does);
                }
                _ => unreachable!(),
            }
        }
    }
    let mut trial = Trial::new(rule.clone(), Id::new(example));
    walk(0, rule.body(), paid, total, &mut trial);
    trial
}

#[test]
fn rul040_a_rule_is_built_and_reads_as_a_sentence() {
    let mut rt = run(Rule::default());
    assert_eq!(words(&rt), "When …, then do nothing");
    assert!(
        says(&mut rt, "Choose what starts the rule.") && says(&mut rt, "Add at least one action.")
    );
    choose(&mut rt, "r/trigger", "order");
    choose(&mut rt, "r/trigger/field/shop", "bonn");
    click(&mut rt, "r/0/if/0/add");
    choose(&mut rt, "r/0/if/1/field", "total");
    choose(&mut rt, "r/0/if/1/operator", "at_least");
    click(&mut rt, "r/0/if/1/value");
    enter(&mut rt, "100");
    pick(&mut rt, "r/0/then/add", "mail");
    assert_eq!(focused(&rt), "r/1/more");
    click(&mut rt, "r/1/field/to");
    enter(&mut rt, "ada@example.org");
    pick(&mut rt, "r/0/otherwise/add", "stop");
    assert_eq!(
        words(&rt),
        "When an order arrives (Shop: Bonn), if Total is at least 100, \
         then send an email (To: ada@example.org), otherwise stop"
    );
    assert_eq!(rt.state.rule.problems(&rt.state.catalog), []);
}

#[test]
fn rul041_a_value_of_the_trigger_goes_into_a_text() {
    let body = RuleBranch {
        then: vec![act(1, RuleCall::new("mail"))],
        ..RuleBranch::default()
    };
    let mut rt = run(order(body));
    let text = |rt: &Runtime<App>| {
        let Some(RuleDeed::Act(call)) = rt.state.rule.step(1).map(|s| s.deed.clone()) else {
            panic!("no action");
        };
        call.values.get(&Id::new("text")).cloned()
    };
    click(&mut rt, "r/1/field/text");
    enter(&mut rt, "Hi !");
    press(&mut rt, Key::Left, PLAIN);
    pick(&mut rt, "r/1/field/text/insert", "name");
    let words = |w: &str| TextPiece::Words(w.into());
    let name = || TextPiece::Value(Id::new("name"));
    let wanted = Setting::Mixed(vec![words("Hi "), name(), words("!")]);
    assert_eq!(text(&rt), Some(wanted));
    assert!(says(&mut rt, "Hi {Customer}!"));
    // The cursor stands behind the value, and the same can be typed.
    enter(&mut rt, " {Total} {{");
    let wanted = vec![
        words("Hi "),
        name(),
        words(" "),
        TextPiece::Value(Id::new("total")),
        words(" {!"),
    ];
    assert_eq!(text(&rt), Some(Setting::Mixed(wanted)));
    assert!(
        says(&mut rt, "Hi {Customer} {Total} {{!"),
        "what is typed stays"
    );
}

#[test]
fn rul042_a_value_of_the_trigger_goes_into_a_number() {
    let body = RuleBranch {
        then: vec![act(1, RuleCall::new("credit"))],
        ..RuleBranch::default()
    };
    let mut rt = run(order(body));
    click(&mut rt, "r/1/field/amount/insert");
    let keys: Vec<_> = rt.elements().into_iter().filter_map(|e| e.key).collect();
    let fits = |id: &str| keys.contains(&format!("r/1/field/amount/insert/{id}"));
    assert!(
        fits("total") && !fits("name") && !fits("paid"),
        "only a number fits"
    );
    click(&mut rt, "r/1/field/amount/insert/total");
    assert!(
        words(&rt).ends_with("then add a credit (Amount: {Total})"),
        "{}",
        words(&rt)
    );
    assert_eq!(focused(&rt), "r/1/field/amount/clear");
    click(&mut rt, "r/1/field/amount/clear");
    assert!(words(&rt).ends_with("then add a credit"));
    click(&mut rt, "r/1/field/amount");
    enter(&mut rt, "1x");
    assert!(says(&mut rt, "Enter a number"));
}

#[test]
fn rul043_the_keyboard_moves_copies_and_removes_steps() {
    let mut rt = run(sample());
    let keys = |rt: &mut Runtime<App>, downs: usize| {
        press(rt, Key::Enter, PLAIN);
        for _ in 0..downs {
            press(rt, Key::Down, PLAIN);
        }
        press(rt, Key::Enter, PLAIN);
    };
    click(&mut rt, "r/1/more");
    press(&mut rt, Key::Escape, PLAIN);
    assert_eq!(focused(&rt), "r/1/more");
    // The first step cannot go up, so the menu starts at "Move down".
    for wanted in ["2[1 3|]|4", "2[3 1|]|4", "2[3|1]|4", "2[3|] 1|4"] {
        press(&mut rt, Key::Enter, PLAIN);
        click(&mut rt, "r/1/more/down");
        assert_eq!(steps(&rt), wanted);
        assert_eq!(focused(&rt), "r/1/more");
    }
    keys(&mut rt, 0);
    assert_eq!(steps(&rt), "2[3|1]|4", "the first entry moves up");
    click(&mut rt, "r/2/more");
    click(&mut rt, "r/2/more/copy");
    assert_eq!(steps(&rt), "2[3|1] 5[6|7]|4");
    assert_eq!(focused(&rt), "r/5/more");
    pick(&mut rt, "r/5/more", "remove");
    assert_eq!(steps(&rt), "2[3|1]|4");
    assert_eq!(focused(&rt), "r/0/then/add");
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap_or_else(|| panic!("no {key}")).rect
}

fn carry(rt: &mut Runtime<App>, step: u32, to: (f32, f32)) {
    let [x, y, _, h] = rect(rt, &format!("r/{step}/handle"));
    let from = (x + 30.0, y + h / 2.0);
    rt.pointer_down(from.0, from.1);
    for part in 1_u8..=8 {
        let way = f32::from(part) / 8.0;
        rt.pointer_move(
            from.0 + (to.0 - from.0) * way,
            from.1 + (to.1 - from.1) * way,
        );
        rt.frame(1.0 / 60.0);
    }
    settle(rt);
}

#[test]
fn rul044_the_pointer_carries_a_step_to_another_list() {
    let mut rt = run(sample());
    let [x, y, _, _] = rect(&rt, "r/3/line");
    carry(&mut rt, 4, (x + 30.0, y + 4.0));
    assert!(rt.app_drag_preview_rect().is_some(), "the step floats");
    picture(&mut rt, (700, 1700), "rules-carried.png");
    rt.pointer_up(x + 30.0, y + 4.0);
    settle(&mut rt);
    assert_eq!(steps(&rt), "1 2[4 3|]|");
    // A branch does not go into itself.
    let [x, y, _, _] = rect(&rt, "r/3/line");
    carry(&mut rt, 2, (x + 30.0, y + 4.0));
    rt.pointer_up(x + 30.0, y + 4.0);
    settle(&mut rt);
    assert_eq!(steps(&rt), "1 2[4 3|]|");
    // Below all steps of a list.
    let [x, y, _, _] = rect(&rt, "r/0/otherwise/add");
    carry(&mut rt, 1, (x + 10.0, y + 4.0));
    rt.pointer_up(x + 10.0, y + 4.0);
    settle(&mut rt);
    assert_eq!(steps(&rt), "2[4 3|]|1");
}

#[test]
fn rul045_mistakes_stand_at_their_place() {
    let mut rt = start(sample(), |app| {
        let late = app.catalog.trigger(&Id::new("late")).unwrap().clone();
        let actions = app.catalog.actions().to_vec();
        app.catalog = RuleCatalog::new(vec![late], vec![actions[0].clone()]).unwrap();
        let place = RulePlace::StepField(1, Id::new("to"));
        app.problems = vec![RuleProblem::host(place, "This customer takes no emails.")];
    });
    for wanted in [
        "This trigger no longer exists. Choose another one.",
        "The field “total” no longer exists. Choose another one.",
        "The value “name” no longer exists. Choose another one.",
        "This customer takes no emails.",
        "This action no longer exists. Remove the step.",
    ] {
        assert!(says(&mut rt, wanted), "{wanted}");
    }
    picture(&mut rt, (700, 1700), "rules-mistakes.png");
    // Another trigger brings the customer again.
    choose(&mut rt, "r/trigger", "late");
    assert!(!says(
        &mut rt,
        "The value “name” no longer exists. Choose another one."
    ));
}

#[test]
fn rul046_typing_is_one_step() {
    let mut rt = run(sample());
    click(&mut rt, "r/1/field/text");
    press(&mut rt, Key::End, PLAIN);
    enter(&mut rt, "ab");
    click(&mut rt, "r/3/field/amount");
    enter(&mut rt, "0");
    assert_eq!(rt.state.joins, [false, true, false]);
}

#[test]
fn rul047_without_a_handler_the_rule_is_only_shown() {
    let mut rt = start(sample(), |app| app.fixed = true);
    click(&mut rt, "r/1/more");
    click(&mut rt, "r/0/then/add");
    click(&mut rt, "r/1/field/to");
    enter(&mut rt, "x");
    assert_eq!(rt.state.rule, sample());
    assert!(!says(&mut rt, "Duplicate"));
}

#[test]
fn rul050_a_trial_says_what_would_happen() {
    let mut rt = run(sample());
    choose(&mut rt, "r/trial/example", "ada");
    assert_eq!(rt.state.tried, ["ada"]);
    rt.state.trial = Some(Loadable::Loading);
    settle(&mut rt);
    assert!(says(&mut rt, "The rule is being tried…"));
    rt.state.trial = Some(Loadable::Ready(try_rule(&sample(), "ada", true, 250)));
    settle(&mut rt);
    for wanted in [
        "Holds: the value is 250",
        "Would: mail for Ada",
        "Could not: The customer has no account.",
        "Would not be carried out",
        "One action would be carried out. Could not be carried out: 1",
    ] {
        assert!(says(&mut rt, wanted), "{wanted}");
    }
    picture(&mut rt, (700, 1700), "rules-trial.png");
    // Another rule or example is not what was tried.
    pick(&mut rt, "r/4/more", "remove");
    assert!(says(
        &mut rt,
        "The rule has changed since the last trial run."
    ));
    assert!(!says(&mut rt, "Would: mail for Ada"));
    click(&mut rt, "r/trial/run");
    assert_eq!(rt.state.tried, ["ada", "ada"]);
    let now = rt.state.rule.clone();
    rt.state.trial = Some(Loadable::Ready(try_rule(&now, "ada", true, 20)));
    settle(&mut rt);
    assert!(says(&mut rt, "Does not hold: the value is 20"));
    assert!(says(&mut rt, "No action would be carried out."));
}

#[test]
fn rul054_the_editor_speaks_german_and_fits_a_phone() {
    for (dark, name) in [(false, "light"), (true, "dark")] {
        let mut rt = start(sample(), |app| {
            app.kit = german(Kit::neutral(dark)).with_touch_controls(true);
            app.size = (360.0, 2000.0);
        });
        assert!(words(&rt).contains(", falls gilt: Total ist mindestens 100, dann: "));
        for info in rt.elements() {
            let key = info.key.clone().unwrap_or_default();
            if key.starts_with("r/") {
                let [x, _, w, _] = info.rect;
                assert!(x >= 0.0 && x + w <= 360.0, "{key} is cut off");
            }
        }
        picture(&mut rt, (360, 2000), &format!("rules-phone-{name}.png"));
    }
}

#[test]
fn rul055_a_catalog_without_triggers_starts_with_the_conditions() {
    let mut rt = start(Rule::default(), |app| {
        let actions = app.catalog.actions().to_vec();
        let city = FactField::new("city", "City", FactKind::Text);
        let catalog = RuleCatalog::new(vec![], actions).unwrap();
        app.catalog = catalog.with_values(vec![city]).unwrap();
    });
    assert!(!says(&mut rt, "When"));
    pick(&mut rt, "r/0/then/add", "stop");
    assert_eq!(words(&rt), "Always stop");
    click(&mut rt, "r/0/if/0/add");
    click(&mut rt, "r/0/if/1/value");
    enter(&mut rt, "Bonn");
    assert_eq!(words(&rt), "If City is Bonn, then stop");
}

/// `RUL-054`: a rule with groups in branches in branches, as deep as the limits allow together.
#[test]
fn rul054_what_lies_deep_stays_within_its_card_on_a_phone() {
    let test = |number| {
        TestPart::Test(FieldTest {
            number,
            field: Id::new("total"),
            op: TestOp::AtLeast,
            value: Some(Fact::Number(Number::whole(100))),
        })
    };
    let group = |number, inner: Option<TestPart>| TestGroup {
        number,
        join: Join::Any,
        parts: [test(number + 1), test(number + 2)]
            .into_iter()
            .chain(inner)
            .collect(),
    };
    let inner = TestPart::Group(group(4, Some(TestPart::Group(group(7, None)))));
    let conditions = Conditions::new(group(0, Some(inner))).unwrap();
    let mut body = RuleBranch {
        then: vec![act(1, RuleCall::new("mail"))],
        ..RuleBranch::default()
    };
    for number in 2..=u32::try_from(BRANCH_DEPTH).unwrap() {
        body.conditions = conditions.clone();
        let deed = RuleDeed::Branch(body);
        body = RuleBranch {
            then: vec![RuleStep { number, deed }],
            ..RuleBranch::default()
        };
    }
    let mut rt = start(order(body), |app| {
        app.kit = german(Kit::neutral(false)).with_touch_controls(true);
        app.size = (360.0, 6000.0);
    });
    picture(&mut rt, (360, 6000), "rules-deep.png");
    let all = rt.elements();
    let is_frame = |key: &str| key.ends_with("/step") || key.ends_with("/group");
    let frames = all
        .iter()
        .filter(|e| e.key.as_deref().is_some_and(is_frame));
    let mut checked = 0;
    for frame in frames {
        let [x, _, w, _] = frame.rect;
        let within = format!("{}/", frame.path);
        for part in all.iter().filter(|e| e.path.starts_with(&within)) {
            let [at, _, wide, _] = part.rect;
            let name = part.key.as_ref().unwrap_or(&part.path);
            assert!(
                at >= x && at + wide <= x + w + 0.1,
                "{name} leaves {:?}",
                frame.key
            );
            checked += 1;
        }
    }
    assert!(checked > 100, "{checked}");
    for number in 1..=u32::try_from(BRANCH_DEPTH).unwrap() {
        let rect = |part: &str| {
            let key = format!("r/{number}/{part}");
            all.iter()
                .find(|e| e.key.as_ref() == Some(&key))
                .unwrap()
                .rect
        };
        let (name, more) = (rect("handle"), rect("more"));
        assert!(name[0] + name[2] <= more[0], "step {number}");
    }
}

/// Braces in a field of the trigger are words, because nothing comes before it.
#[test]
fn rul034_a_field_of_the_trigger_names_no_value() {
    let mut rt = start(Rule::default(), |app| {
        let order = RuleTrigger::new("order", "an order arrives")
            .field(RuleField::new("shop", "Shop", FactKind::Text))
            .value(FactField::new("name", "Customer", FactKind::Text));
        app.catalog = RuleCatalog::new(vec![order], vec![RuleAction::new("stop", "stop")]).unwrap();
    });
    choose(&mut rt, "r/trigger", "order");
    click(&mut rt, "r/trigger/field/shop");
    enter(&mut rt, "{Customer}");
    pick(&mut rt, "r/0/then/add", "stop");
    let shop = rt.state.rule.trigger().unwrap().values[&Id::new("shop")].clone();
    assert_eq!(shop, Setting::Fixed(Fact::Text("{Customer}".into())));
    assert_eq!(rt.state.rule.problems(&rt.state.catalog), []);
}
