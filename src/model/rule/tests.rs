use super::*;
use crate::model::base::Join;
use crate::model::form::{FactField, FactKind, FieldTest, TestFault, TestGroup, TestOp, TestPart};

fn act(number: u32, kind: &str) -> RuleStep {
    RuleStep {
        number,
        deed: RuleDeed::Act(RuleCall::new(kind)),
    }
}

fn paid(field: &str) -> Conditions {
    let test = FieldTest {
        number: 1,
        field: Id::new(field),
        op: TestOp::Is,
        value: Some(Fact::Flag(true)),
    };
    Conditions::new(TestGroup {
        number: 0,
        join: Join::All,
        parts: vec![TestPart::Test(test)],
    })
    .unwrap()
}

fn branch(number: u32, then: Vec<RuleStep>, otherwise: Vec<RuleStep>) -> RuleStep {
    let branch = RuleBranch {
        conditions: paid("paid"),
        then,
        otherwise,
    };
    RuleStep {
        number,
        deed: RuleDeed::Branch(branch),
    }
}

fn rule(then: Vec<RuleStep>, otherwise: Vec<RuleStep>) -> Rule {
    let body = RuleBranch {
        conditions: paid("paid"),
        then,
        otherwise,
    };
    Rule::new(Some(RuleCall::new("order")), body).unwrap()
}

/// The steps in one line: `1 2[3|4] | 5`.
fn order(rule: &Rule) -> String {
    fn list(steps: &[RuleStep]) -> String {
        let steps = steps.iter().map(|step| match &step.deed {
            RuleDeed::Act(_) => step.number.to_string(),
            RuleDeed::Branch(b) => {
                format!("{}[{}|{}]", step.number, list(&b.then), list(&b.otherwise))
            }
        });
        steps.collect::<Vec<_>>().join(" ")
    }
    format!(
        "{}|{}",
        list(&rule.body().then),
        list(&rule.body().otherwise)
    )
}

fn catalog() -> RuleCatalog {
    let order = RuleTrigger::new("order", "an order arrives")
        .field(RuleField::new("shop", "Shop", FactKind::Text).optional())
        .value(FactField::new("paid", "Paid", FactKind::Flag))
        .value(FactField::new("total", "Total", FactKind::Number))
        .value(FactField::new("name", "Name", FactKind::Text));
    let mail = RuleAction::new("mail", "send an email")
        .field(RuleField::new("to", "To", FactKind::Text))
        .field(RuleField::new("copies", "Copies", FactKind::Number).optional());
    RuleCatalog::new(vec![order], vec![mail, RuleAction::new("stop", "stop")]).unwrap()
}

fn faults(rule: &Rule) -> Vec<(RulePlace, RuleFault)> {
    let found = rule.problems(&catalog());
    found.into_iter().map(|p| (p.place, p.fault)).collect()
}

#[test]
fn rul030_a_rule_has_limits_and_numbers_of_its_own() {
    let code = |body: RuleBranch| Rule::new(None, body).unwrap_err().code();
    let of = |then| RuleBranch {
        then,
        ..RuleBranch::default()
    };
    assert!(Rule::new(None, of((1..=100).map(|n| act(n, "a")).collect())).is_ok());
    let many = of((1..=101).map(|n| act(n, "a")).collect());
    assert_eq!(code(many), "limit_exceeded");
    assert_eq!(code(of(vec![act(1, "a"), act(1, "a")])), "duplicate_id");
    assert_eq!(code(of(vec![act(0, "a")])), "duplicate_id");
    let nested = |depth: u32| {
        let inner = branch(depth, vec![], vec![]);
        of(vec![
            (2..depth)
                .rev()
                .fold(inner, |inner, n| branch(n, vec![inner], vec![])),
        ])
    };
    assert!(Rule::new(None, nested(5)).is_ok());
    assert_eq!(code(nested(6)), "limit_exceeded");
    let long = |n: usize| Setting::Fixed(Fact::Text("x".repeat(n)));
    let call = |n| RuleStep {
        number: 1,
        deed: RuleDeed::Act(RuleCall::new("a").with("f", long(n))),
    };
    assert!(Rule::new(None, of(vec![call(10_000)])).is_ok());
    assert_eq!(code(of(vec![call(10_001)])), "limit_exceeded");
    let all = (1..=21).map(|number| RuleStep {
        number,
        ..call(9_900)
    });
    assert_eq!(code(of(all.collect())), "limit_exceeded");
}

#[test]
fn rul032_steps_move_through_the_whole_rule() {
    let mut now = rule(
        vec![act(1, "a"), branch(2, vec![act(3, "a")], vec![])],
        vec![],
    );
    // Down with step 1: into the branch, past its step, to otherwise, out of it, and to the end.
    let way = ["2[1 3|]|", "2[3 1|]|", "2[3|1]|", "2[3|] 1|", "2[3|]|1"];
    for wanted in way {
        let to = now.beside(1, false).unwrap();
        now = now.with_moved(1, to).unwrap();
        assert_eq!(order(&now), wanted);
    }
    assert_eq!(now.beside(1, false), None);
    for wanted in way.iter().rev().skip(1) {
        let to = now.beside(1, true).unwrap();
        now = now.with_moved(1, to).unwrap();
        assert_eq!(order(&now), *wanted);
    }
    let to = now.beside(1, true).unwrap();
    assert_eq!(order(&now.with_moved(1, to).unwrap()), "1 2[3|]|");
}

#[test]
fn rul043_a_branch_passes_one_in_which_it_would_lie_too_deep() {
    let most = 29 + u32::try_from(BRANCH_DEPTH).unwrap() - 1;
    let tall = (30..most).fold(branch(29, vec![], vec![]), |below, n| {
        branch(n, vec![below], vec![])
    });
    let now = rule(vec![branch(1, vec![], vec![]), tall, act(2, "a")], vec![]);
    let number = most - 1;
    let up = now.beside(number, true).unwrap();
    let now = now.with_moved(number, up).unwrap();
    assert!(
        order(&now).starts_with(&format!("{number}[")),
        "{}",
        order(&now)
    );
    let down = now.beside(number, false).unwrap();
    let now = now.with_moved(number, down).unwrap();
    assert!(
        order(&now).starts_with(&format!("1[|] {number}[")),
        "{}",
        order(&now)
    );
}

#[test]
fn rul032_a_step_goes_to_a_place_but_not_into_itself() {
    let now = rule(
        vec![
            act(1, "a"),
            act(2, "a"),
            branch(3, vec![act(4, "a")], vec![]),
        ],
        vec![],
    );
    let place = |branch, arm, at| StepPlace { branch, arm, at };
    let moved = |number, to| now.with_moved(number, to).map(|rule| order(&rule));
    assert_eq!(moved(1, place(0, Arm::Then, 2)).unwrap(), "2 1 3[4|]|");
    assert_eq!(moved(4, place(0, Arm::Then, 0)).unwrap(), "4 1 2 3[|]|");
    assert_eq!(moved(3, place(0, Arm::Otherwise, 9)).unwrap(), "1 2|3[4|]");
    assert_eq!(moved(3, place(3, Arm::Then, 0)), None);
    // Both gaps beside a step are where it is.
    assert_eq!(moved(1, place(0, Arm::Then, 0)), None);
    assert_eq!(moved(1, place(0, Arm::Then, 1)), None);
    assert_eq!(moved(9, place(0, Arm::Then, 0)), None);
}

#[test]
fn rul033_a_copy_has_numbers_of_its_own() {
    let now = rule(
        vec![branch(2, vec![act(3, "a")], vec![act(4, "b")]), act(5, "a")],
        vec![],
    );
    let (copied, number) = now.with_copy(2).unwrap();
    assert_eq!((order(&copied).as_str(), number), ("2[3|4] 6[7|8] 5|", 6));
    assert_eq!(copied.without(6).unwrap(), now);
}

#[test]
fn rul034_a_text_with_values_reads_back_as_it_was() {
    let values = [
        FactField::new("name", "Name", FactKind::Text),
        FactField::new("a", "Same", FactKind::Text),
        FactField::new("b", "Same", FactKind::Text),
        FactField::new("odd", "{odd}", FactKind::Text),
    ];
    let lost = Id::new("gone");
    let names = Names::new(&values, [&lost]);
    let words = |w: &str| TextPiece::Words(w.into());
    let value = |v: &str| TextPiece::Value(Id::new(v));
    let hello = [
        words("Hello "),
        value("name"),
        words("!"),
        value("b"),
        value("gone"),
    ];
    assert_eq!(names.write(&hello), "Hello {Name}!{b}{gone}");
    // Words that look like a value stay words.
    for pieces in [
        hello.to_vec(),
        vec![words("{Name} "), value("name")],
        vec![words("{"), value("name"), words("{{x}} {"), value("odd")],
        vec![words("{{{Name}{"), value("a")],
        vec![value("gone"), words("}{other}{")],
    ] {
        let text = names.write(&pieces);
        assert_eq!(names.read(&text), Some(Setting::Mixed(pieces)), "{text}");
    }
    for plain in ["{Name}", "{{", "{", "}{", "{x}", "a {{Name}} b"] {
        let fixed = Setting::Fixed(Fact::Text(plain.into()));
        let text = names.write(&pieces_of(Some(&fixed)));
        assert_eq!(names.read(&text), Some(fixed), "{text}");
    }
    assert_eq!(names.read(""), None);
    // A value alone is the same whether it was typed or chosen.
    assert_eq!(names.read("{Name}"), Some(Setting::From(Id::new("name"))));
}

#[test]
fn rul035_problems_stand_at_their_place() {
    let text = |t: &str| Setting::Fixed(Fact::Text(t.into()));
    let mail = |call: RuleCall| RuleDeed::Act(call);
    let step = |number, call| RuleStep {
        number,
        deed: mail(call),
    };
    let value = |id: &str| Setting::From(Id::new(id));
    let good = RuleCall::new("mail")
        .with("to", value("name"))
        .with("copies", value("total"));
    assert_eq!(faults(&rule(vec![step(1, good)], vec![])), []);
    let body = RuleBranch {
        conditions: paid("lost"),
        then: vec![
            step(1, RuleCall::new("mail")),
            step(2, RuleCall::new("mail").with("to", value("lost"))),
            step(
                3,
                RuleCall::new("mail")
                    .with("to", text("x"))
                    .with("copies", value("name")),
            ),
            step(4, RuleCall::new("stop").with("old", text("x"))),
            step(5, RuleCall::new("fax")),
            branch(6, vec![], vec![]),
            RuleStep {
                number: 7,
                deed: RuleDeed::Branch(RuleBranch {
                    otherwise: vec![act(8, "stop")],
                    ..RuleBranch::default()
                }),
            },
        ],
        otherwise: vec![],
    };
    let found = Rule::new(None, body).unwrap();
    let found = found.problems(&{
        // Without a trigger there is no value of one; the other branch tests what is always there.
        let always = vec![FactField::new("paid", "Paid", FactKind::Flag)];
        let bare = RuleCatalog::new(
            vec![RuleTrigger::new("order", "an order arrives")],
            catalog().actions().to_vec(),
        );
        bare.unwrap().with_values(always).unwrap()
    });
    let found: Vec<_> = found.into_iter().map(|p| (p.place, p.fault)).collect();
    let lost = || Id::new("lost");
    let field = |n, id: &str| RulePlace::StepField(n, Id::new(id));
    assert_eq!(
        found,
        [
            (RulePlace::Trigger, RuleFault::NoTrigger),
            (
                RulePlace::Test { branch: 0, test: 1 },
                RuleFault::Test(TestFault::UnknownField)
            ),
            (field(1, "to"), RuleFault::Required),
            (field(2, "to"), RuleFault::UnknownValue(lost())),
            (field(3, "copies"), RuleFault::UnknownValue(Id::new("name"))),
            (field(4, "old"), RuleFault::UnknownField),
            (RulePlace::Step(5), RuleFault::UnknownAction),
            (RulePlace::Branch(6), RuleFault::NoSteps),
            (RulePlace::Branch(7), RuleFault::NeverReached),
        ]
    );
    let wrong = RuleCall::new("mail")
        .with("to", text("x"))
        .with("copies", value("name"));
    let unfit = rule(vec![step(1, wrong)], vec![]);
    assert_eq!(
        faults(&unfit),
        [(field(1, "copies"), RuleFault::UnfitValue)]
    );
    let gone = Rule::new(Some(RuleCall::new("gone")), RuleBranch::default()).unwrap();
    assert_eq!(
        faults(&gone)[0],
        (RulePlace::Trigger, RuleFault::UnknownTrigger)
    );
}

#[test]
fn rul031_a_catalog_has_no_identity_twice() {
    let twin = || RuleTrigger::new("order", "an order arrives");
    let twins = RuleCatalog::new(vec![twin(), twin()], vec![]);
    assert_eq!(twins.unwrap_err().code(), "duplicate_id");
    let day = || FactField::new("day", "Day", FactKind::Day);
    let both = RuleCatalog::new(vec![twin().value(day())], vec![]).unwrap();
    assert_eq!(
        both.with_values(vec![day()]).unwrap_err().code(),
        "duplicate_id"
    );
}

#[cfg(feature = "serde")]
#[test]
fn rul036_a_stored_rule_comes_back_the_same() {
    let words = TextPiece::Words("Hello ".into());
    let call = RuleCall::new("mail")
        .with("to", Setting::From(Id::new("name")))
        .with(
            "text",
            Setting::Mixed(vec![words, TextPiece::Value(Id::new("name"))]),
        )
        .with("copies", Setting::Fixed(Fact::Flag(true)));
    let step = RuleStep {
        number: 7,
        deed: RuleDeed::Act(call),
    };
    let all = rule(
        vec![step, branch(2, vec![act(3, "stop")], vec![])],
        vec![act(4, "stop")],
    );
    let stored = serde_json::to_string(&all).unwrap();
    assert_eq!(serde_json::from_str::<Rule>(&stored).unwrap(), all);
    for (from, to) in [
        (r#""schema_version":1"#, r#""schema_version":2"#),
        (r#""number":7"#, r#""number":2"#),
        (r#""from":"name""#, r#""sum":"name""#),
        (r#""then""#, r#""soon""#),
    ] {
        let other = stored.replacen(from, to, 1);
        assert_ne!(other, stored);
        assert!(serde_json::from_str::<Rule>(&other).is_err(), "{to}");
    }
    let empty = serde_json::to_string(&Rule::default()).unwrap();
    assert_eq!(
        serde_json::from_str::<Rule>(&empty).unwrap(),
        Rule::default()
    );
}
