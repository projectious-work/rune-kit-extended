//! The stories of conditions and rules (`rule-editor`). They are only shown: a story has no host.

use rune::{El, col};
use rune_kit::Kit;

use super::{Story, page};
use crate::model::base::{Id, Join};
use crate::model::form::{
    Conditions, Fact, FactField, FactKind, FieldTest, Number, TestGroup, TestOp, TestPart,
};
use crate::model::rule::{
    Rule, RuleAction, RuleBranch, RuleCall, RuleCatalog, RuleDeed, RuleField, RuleStep,
    RuleTrigger, Setting,
};
use crate::view::patterns::{ConditionEditor, ConditionEditorState};
use crate::view::rules::{RuleEditor, RuleEditorState, RuleLine};

pub(super) fn stories() -> Vec<Story> {
    vec![
        Story {
            id: "rules.conditions.default",
            component: "ConditionEditor",
            variant: "default",
            states: &["a value that is missing"],
            feature: "conditions",
            fixture: "fixed texts",
            seed: 0,
            controls: &["Tab", "Enter", "Space", "Up", "Down"],
            expected: &[
                ("group", "Conditions"),
                ("group", "Order value is at least 100"),
                ("button", "Add condition"),
            ],
            build: |kit| page(kit, conditions(kit)),
        },
        Story {
            id: "rules.editor.default",
            component: "RuleEditor",
            variant: "default",
            states: &["a field that is missing", "a rule on one line"],
            feature: "rule-editor",
            fixture: "fixed texts",
            seed: 0,
            controls: &["Tab", "Enter", "Space", "Up", "Down", "Escape"],
            expected: &[
                ("group", "Rule"),
                ("group", "Step 1: Send an email"),
                ("button", "Options for Step 1: Send an email"),
            ],
            build: |kit| page(kit, rule(kit)),
        },
    ]
}

fn tests() -> Conditions {
    let test = |number, field: &str, op, value| {
        TestPart::Test(FieldTest {
            number,
            field: Id::new(field),
            op,
            value,
        })
    };
    let hundred = Some(Fact::Number(Number::whole(100)));
    let parts = vec![
        test(1, "total", TestOp::AtLeast, hundred),
        test(2, "city", TestOp::Contains, None),
    ];
    let root = TestGroup {
        number: 0,
        join: Join::All,
        parts,
    };
    Conditions::new(root).unwrap_or_default()
}

fn values() -> [FactField; 2] {
    [
        FactField::new("total", "Order value", FactKind::Number),
        FactField::new("city", "City", FactKind::Text),
    ]
}

fn conditions(kit: &Kit) -> El {
    struct Host(Conditions, ConditionEditorState);
    let host = Host(tests(), ConditionEditorState::default());
    let mut layer = Vec::new();
    let editor = ConditionEditor::new(
        "story-conditions",
        |h: &Host| h.0.clone(),
        |h: &Host| &h.1,
        |h: &mut Host| &mut h.1,
    );
    let editor = editor.fields(values()).build(&host, kit, &mut layer);
    col().w(560.0).child(editor)
}

fn rule(kit: &Kit) -> El {
    struct Host(Rule, RuleCatalog, RuleEditorState);
    let [total, city] = values();
    let order = RuleTrigger::new("order", "an order arrives");
    let mail = RuleAction::new("mail", "send an email");
    let to = RuleField::new("to", "Recipient", FactKind::Text);
    let text = RuleField::new("text", "Text", FactKind::Lines);
    let catalog = RuleCatalog::new(
        vec![order.value(total).value(city)],
        vec![mail.field(to).field(text)],
    );
    let hello = Setting::Fixed(Fact::Text("Thank you for your order.".into()));
    let step = RuleStep {
        number: 1,
        deed: RuleDeed::Act(RuleCall::new("mail").with("text", hello)),
    };
    let body = RuleBranch {
        conditions: tests(),
        then: vec![step],
        otherwise: Vec::new(),
    };
    let rule = Rule::new(Some(RuleCall::new("order")), body);
    let host = Host(
        rule.unwrap_or_default(),
        catalog.unwrap_or_default(),
        RuleEditorState::default(),
    );
    let mut layer = Vec::new();
    let editor = RuleEditor::new(
        "story-rule",
        |h: &Host| &h.0,
        |h: &Host| &h.1,
        |h: &Host| &h.2,
        |h: &mut Host| &mut h.2,
    );
    col()
        .w(560.0)
        .gap(crate::view::tokens::measures(kit).space.group)
        .child(RuleLine::new(&host.0, &host.1).build(kit))
        .child(editor.build(&host, kit, &mut layer))
}
