//! The page `rules`: rules of a made-up shop, and a group of customers by conditions alone
//! (`rule-editor`). The gallery is the host: it keeps the rules, takes changes back and computes the
//! trial run. It carries out nothing.

use rune::{El, col, row};
use rune_kit_extended::model::base::{Id, Join, Loadable, ModelError};
use rune_kit_extended::model::form::{
    ChoiceOption, Conditions, Fact, FactAnswer, FactField, FactKind, FieldTest, Number, TestGroup,
    TestOp, TestPart,
};
use rune_kit_extended::model::rule::{
    Rule, RuleAction, RuleBranch, RuleCall, RuleCatalog, RuleDeed, RuleField, RuleStep,
    RuleTrigger, Setting, StepOutcome, TestOutcome, TextPiece, Trial, TrialExample,
};
use rune_kit_extended::rune_kit::{Button, Kit, SegmentedControl};
use rune_kit_extended::view::patterns::{
    ConditionEditor, ConditionEditorState, ConditionEvent, condition_words,
};
use rune_kit_extended::view::rules::{RuleEditor, RuleEditorState, RuleEvent, RuleLine};

use super::patterns::{note, section, words};
use super::{Gallery, layout, space};

const WIDTH: f32 = 520.0;
/// The rules that the user can choose: the key and the name.
const RULES: [(&str, &str); 3] = [
    ("large", "Large orders"),
    ("late", "Late deliveries"),
    ("old", "Old rule"),
];
/// The orders to try a rule with: the key, the name, the customer, the total, and whether it is paid.
const ORDERS: [(&str, &str, &str, i64, bool); 3] = [
    ("1041", "Order 1041, Ada Park", "Ada Park", 1_250, true),
    ("1042", "Order 1042, Ben Okafor", "Ben Okafor", 640, false),
    ("1043", "Order 1043, Cleo Marsh", "Cleo Marsh", 45, true),
];
/// The customers: the name, the city, the orders of this year, and how they hear from the shop.
const CUSTOMERS: [(&str, &str, i64, &str); 6] = [
    ("Ada Park", "Bonn", 14, "mail"),
    ("Ben Okafor", "Ulm", 3, "post"),
    ("Cleo Marsh", "Bonn", 1, "post"),
    ("Dora Lind", "Kiel", 9, "mail"),
    ("Emil Roth", "Ulm", 12, "mail"),
    ("Faye Stone", "Bonn", 6, "none"),
];

/// The state of the page.
pub struct Rules {
    catalog: RuleCatalog,
    rules: Vec<Rule>,
    chosen: usize,
    editor: RuleEditorState,
    /// The chosen rule before each of its changes.
    before: Vec<Rule>,
    trial: Option<Loadable<Trial>>,
    group: Conditions,
    group_editor: ConditionEditorState,
}

fn option(id: &str, label: &str) -> ChoiceOption {
    ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    }
}

fn catalog() -> Result<RuleCatalog, ModelError> {
    let customer = || FactField::new("customer", "Customer", FactKind::Text);
    let total = || FactField::new("total", "Total", FactKind::Number);
    let people = vec![option("ines", "Ines"), option("jon", "Jon")];
    let order = RuleTrigger::new("order", "an order arrives")
        .value(customer())
        .value(total())
        .value(FactField::new("paid", "Paid", FactKind::Flag));
    let late = RuleTrigger::new("late", "a delivery is late")
        .field(RuleField::new(
            "days",
            "By at least this many days",
            FactKind::Number,
        ))
        .value(customer())
        .value(total())
        .value(FactField::new("due", "Promised day", FactKind::Day));
    RuleCatalog::new(
        vec![order, late],
        vec![
            RuleAction::new("mail", "send an email")
                .field(RuleField::new("to", "To", FactKind::Text))
                .field(RuleField::new("text", "Text", FactKind::Lines)),
            RuleAction::new("task", "give someone a task")
                .field(RuleField::new("who", "Person", FactKind::Choice(people)))
                .field(RuleField::new("what", "Task", FactKind::Text))
                .field(RuleField::new("until", "Until", FactKind::Day).optional()),
            RuleAction::new("credit", "add a credit").field(
                RuleField::new("amount", "Amount", FactKind::Number)
                    .help("In euros, for the next order"),
            ),
            RuleAction::new("hold", "hold the order back"),
        ],
    )
}

fn test(number: u32, field: &str, op: TestOp, value: Fact) -> TestPart {
    TestPart::Test(FieldTest {
        number,
        field: Id::new(field),
        op,
        value: Some(value),
    })
}

fn all(parts: Vec<TestPart>) -> Result<Conditions, ModelError> {
    Conditions::new(TestGroup {
        number: 0,
        join: Join::All,
        parts,
    })
}

fn number(value: i64) -> Fact {
    Fact::Number(Number::whole(value))
}

fn fixed(words: &str) -> Setting {
    Setting::Fixed(Fact::Text(words.into()))
}

fn customer() -> Setting {
    Setting::From(Id::new("customer"))
}

fn act(number: u32, call: RuleCall) -> RuleStep {
    RuleStep {
        number,
        deed: RuleDeed::Act(call),
    }
}

fn rules() -> Result<Vec<Rule>, ModelError> {
    let thanks = Setting::Mixed(vec![
        TextPiece::Words("Hello ".into()),
        TextPiece::Value(Id::new("customer")),
        TextPiece::Words(", thank you for your order over ".into()),
        TextPiece::Value(Id::new("total")),
        TextPiece::Words(" euros.".into()),
    ]);
    let paid = RuleBranch {
        conditions: all(vec![test(1, "paid", TestOp::Is, Fact::Flag(true))])?,
        then: vec![act(
            3,
            RuleCall::new("credit").with("amount", Setting::Fixed(number(20))),
        )],
        otherwise: vec![act(4, RuleCall::new("hold"))],
    };
    let large = RuleBranch {
        conditions: all(vec![test(1, "total", TestOp::AtLeast, number(500))])?,
        then: vec![
            act(
                1,
                RuleCall::new("mail")
                    .with("to", customer())
                    .with("text", thanks),
            ),
            RuleStep {
                number: 2,
                deed: RuleDeed::Branch(paid),
            },
        ],
        otherwise: Vec::new(),
    };
    let jon = Setting::Fixed(Fact::Choice(Id::new("jon")));
    let late = RuleBranch {
        then: vec![act(
            1,
            RuleCall::new("task")
                .with("who", jon)
                .with("what", fixed("Call the carrier")),
        )],
        ..RuleBranch::default()
    };
    // The shop has no longer what this rule names.
    let old = RuleBranch {
        conditions: all(vec![test(1, "voucher", TestOp::Is, Fact::Flag(true))])?,
        then: vec![
            act(
                1,
                RuleCall::new("mail")
                    .with("to", Setting::From(Id::new("guest")))
                    .with("text", fixed("Your voucher is used up.")),
            ),
            act(2, RuleCall::new("fax")),
        ],
        otherwise: Vec::new(),
    };
    let three = Setting::Fixed(number(3));
    Ok(vec![
        Rule::new(Some(RuleCall::new("order")), large)?,
        Rule::new(Some(RuleCall::new("late").with("days", three)), late)?,
        Rule::new(Some(RuleCall::new("order")), old)?,
    ])
}

/// What the conditions of a group of customers can name.
fn of_customers() -> Vec<FactField> {
    let ways = vec![
        option("mail", "By email"),
        option("post", "By post"),
        option("none", "Not at all"),
    ];
    vec![
        FactField::new("city", "City", FactKind::Text),
        FactField::new("orders", "Orders this year", FactKind::Number),
        FactField::new("news", "News", FactKind::Choice(ways)),
    ]
}

fn group() -> Result<Conditions, ModelError> {
    let city = |number, name: &str| test(number, "city", TestOp::Is, Fact::Text(name.into()));
    let cities = TestGroup {
        number: 2,
        join: Join::Any,
        parts: vec![city(3, "Bonn"), city(4, "Ulm")],
    };
    all(vec![
        test(1, "orders", TestOp::AtLeast, number(5)),
        TestPart::Group(cities),
    ])
}

/// What an order says for a trial run.
struct Order {
    customer: &'static str,
    total: i64,
    paid: bool,
}

impl Order {
    fn answer(&self, id: &Id) -> FactAnswer {
        FactAnswer::Value(match id.as_str() {
            "customer" => Fact::Text(self.customer.into()),
            "total" => number(self.total),
            "paid" => Fact::Flag(self.paid),
            _ => return FactAnswer::Unknown,
        })
    }

    /// A value in words.
    fn says(&self, id: &Id) -> Option<String> {
        Some(match self.answer(id) {
            FactAnswer::Value(Fact::Text(text)) => text,
            FactAnswer::Value(Fact::Number(number)) => number.to_string(),
            FactAnswer::Value(Fact::Flag(set)) => if set { "yes" } else { "no" }.to_owned(),
            _ => return None,
        })
    }

    /// What is entered for a field, with the values of the order in place.
    fn entered(&self, call: &RuleCall, field: &str) -> Option<String> {
        match call.values.get(&Id::new(field))? {
            Setting::Fixed(Fact::Text(text) | Fact::Day(text)) => Some(text.clone()),
            Setting::Fixed(Fact::Number(number)) => Some(number.to_string()),
            Setting::Fixed(Fact::Choice(id)) => Some(id.to_string()),
            Setting::From(id) => self.says(id),
            Setting::Mixed(pieces) => {
                let pieces = pieces.iter().map(|piece| match piece {
                    TextPiece::Words(words) => Some(words.clone()),
                    TextPiece::Value(id) => self.says(id),
                    _ => None,
                });
                pieces.collect()
            }
            _ => None,
        }
    }

    fn would(&self, call: &RuleCall) -> StepOutcome {
        let of = |field: &str| self.entered(call, field);
        let does = match call.kind.as_str() {
            "mail" => of("to")
                .zip(of("text"))
                .map(|(to, text)| format!("email to {to}: {text}")),
            "task" => of("who")
                .zip(of("what"))
                .map(|(who, what)| format!("task for {who}: {what}")),
            "credit" => of("amount").map(|amount| format!("{amount} euros for {}", self.customer)),
            "hold" => Some(format!("hold the order of {} back", self.customer)),
            _ => None,
        };
        does.map_or_else(
            || StepOutcome::Fails("something is missing or no longer exists".into()),
            StepOutcome::Would,
        )
    }

    fn walk(&self, fields: &[FactField], (number, branch): (u32, &RuleBranch), trial: &mut Trial) {
        let (held, tests) = branch.conditions.outcomes(fields, |id| self.answer(id));
        for test in branch.conditions.root().tests() {
            let held = tests.contains(&(test.number, true));
            let was = self.says(&test.field);
            trial.test(number, test.number, TestOutcome { held, was });
        }
        trial.branch(number, held);
        for step in if held {
            &branch.then
        } else {
            &branch.otherwise
        } {
            match &step.deed {
                RuleDeed::Branch(inner) => self.walk(fields, (step.number, inner), trial),
                RuleDeed::Act(call) => trial.step(step.number, self.would(call)),
                _ => trial.step(
                    step.number,
                    StepOutcome::Fails("this step is not known here".into()),
                ),
            }
        }
    }
}

/// What the rule would do for an order. An order is never late.
fn tried(rule: &Rule, example: &Id) -> Loadable<Trial> {
    let Some(&(_, _, customer, total, paid)) =
        ORDERS.iter().find(|order| order.0 == example.as_str())
    else {
        return Loadable::Failed("This order no longer exists.".into());
    };
    let mut trial = Trial::new(rule.clone(), example.clone());
    if rule
        .trigger()
        .is_none_or(|call| call.kind.as_str() != "order")
    {
        return Loadable::Ready(trial.with_note("This order does not start the rule."));
    }
    let order = Order {
        customer,
        total,
        paid,
    };
    order.walk(
        &catalog().unwrap_or_default().values_for(rule),
        (0, rule.body()),
        &mut trial,
    );
    Loadable::Ready(trial)
}

impl Rules {
    pub fn new() -> Rules {
        Rules {
            catalog: catalog().unwrap_or_default(),
            rules: rules().unwrap_or_default(),
            chosen: 0,
            editor: RuleEditorState::default(),
            before: Vec::new(),
            trial: None,
            group: group().unwrap_or_default(),
            group_editor: ConditionEditorState::default(),
        }
    }

    fn choose(&mut self, at: usize) {
        self.chosen = at;
        self.editor = RuleEditorState::default();
        self.before.clear();
        self.trial = None;
    }

    fn rule(&self) -> &Rule {
        // There are as many rules as names.
        &self.rules[self.chosen]
    }

    fn event(&mut self, event: RuleEvent) {
        match event {
            RuleEvent::Changed { rule, joins } => {
                let old = std::mem::replace(&mut self.rules[self.chosen], rule);
                if !joins {
                    self.before.push(old);
                }
            }
            RuleEvent::TrialRequested { example } => {
                self.trial = Some(tried(self.rule(), &example));
            }
            _ => {}
        }
    }

    fn undo(&mut self) {
        if let Some(rule) = self.before.pop() {
            self.rules[self.chosen] = rule;
        }
    }
}

/// The example `rule`.
pub(super) fn rule(state: &Gallery, k: &Kit) -> El {
    let page = &state.rules;
    let names = RULES.map(|rule| rule.1);
    let control = SegmentedControl::new(&names, Some(page.chosen))
        .label("Rule of the shop")
        .key("rules/choice");
    let mut control = layout::choice(k, control, WIDTH);
    for (at, (id, _)) in RULES.iter().enumerate() {
        control = control.segment_key(at, format!("rules/choice/{id}"));
    }
    let control = control.on_pick(|s: &mut Gallery, at, _| s.rules.choose(at));
    let undo = Button::new("Undo")
        .press_on_return(true)
        .disabled(page.before.is_empty())
        .on_press(|s: &mut Gallery| s.rules.undo())
        .build(k)
        .key("rules/undo");
    let head = row()
        .self_stretch()
        .flex_wrap()
        .items_center()
        .gap(space::of(k).related)
        .child(control.build(k))
        .child(undo);
    let line = RuleLine::new(page.rule(), &page.catalog).build(k);
    let editor = RuleEditor::new(
        "rules/editor",
        |s: &Gallery| s.rules.rule(),
        |s: &Gallery| &s.rules.catalog,
        |s: &Gallery| &s.rules.editor,
        |s: &mut Gallery| &mut s.rules.editor,
    )
    .trial(
        ORDERS.map(|(id, name, ..)| TrialExample::new(id, name)),
        page.trial.clone(),
    )
    .on_event(|s, event, _| s.rules.event(event))
    .build(state, k, &mut state.layers.borrow_mut());
    let intro = words(
        k,
        "Rules of a made-up shop. Carry a step at its dots to another place, or use its menu. The gallery carries out none of them.",
    );
    section(
        k,
        vec![
            intro,
            head,
            col().self_stretch().min_w(0.0).child(line),
            editor,
        ],
    )
}

/// The example `customers`.
pub(super) fn customers(state: &Gallery, k: &Kit) -> El {
    let group = &state.rules.group;
    let fields = of_customers();
    let fits = CUSTOMERS.iter().filter(|(_, city, orders, news)| {
        group.holds(&fields, |id| {
            FactAnswer::Value(match id.as_str() {
                "city" => Fact::Text((*city).into()),
                "orders" => number(*orders),
                "news" => Fact::Choice(Id::new(*news)),
                _ => return FactAnswer::Unknown,
            })
        })
    });
    let names: Vec<_> = fits.map(|customer| customer.0).collect();
    let said = format!(
        "{} of {} customers: {}",
        names.len(),
        CUSTOMERS.len(),
        names.join(", ")
    );
    let sentence = condition_words(group, &fields, k);
    let editor = ConditionEditor::new(
        "rules/group",
        |s: &Gallery| s.rules.group.clone(),
        |s: &Gallery| &s.rules.group_editor,
        |s: &mut Gallery| &mut s.rules.group_editor,
    )
    .fields(fields)
    .label("Customers who get the offer")
    .on_event(|s, event, _| {
        if let ConditionEvent::Changed { conditions, .. } = event {
            s.rules.group = conditions;
        }
    })
    .build(state, k, &mut state.layers.borrow_mut());
    section(
        k,
        vec![
            words(
                k,
                "The same conditions without a rule choose the customers who get an offer.",
            ),
            editor,
            note(k, "rules/group/sentence", &sentence),
            note(k, "rules/group/said", &said),
        ],
    )
}
