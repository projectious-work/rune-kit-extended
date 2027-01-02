//! `action-approval@v2`, the part without a view: declaring kinds of actions, checking a proposal and
//! showing hidden signs of a text.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::form::{
    ActionCatalog, ActionFault, ActionField, ActionFieldKind, ActionLimits, ActionSpec,
    ActionValue, ChoiceOption, ProposedAction, ProposedValue, revealed,
};

use crate::helpers::id;

pub fn option(name: &str, label: &str) -> ChoiceOption {
    ChoiceOption {
        id: id(name),
        label: label.to_owned(),
    }
}

const TEXT: ActionFieldKind = ActionFieldKind::Text { max: 5 };
const WHOLE: ActionFieldKind = ActionFieldKind::Whole { min: -3, max: 7 };

fn colors() -> ActionFieldKind {
    ActionFieldKind::Choice(vec![option("r", "Red"), option("g", "Green")])
}

fn paint() -> ActionSpec {
    ActionSpec::new("paint", "Paint a wall")
        .warning("This cannot be undone")
        .field(ActionField::new("word", "Word", TEXT))
        .field(ActionField::new("count", "Count", WHOLE))
        .field(ActionField::new("twice", "Twice", ActionFieldKind::Flag))
        .field(ActionField::new("color", "Color", colors()).optional())
}

fn catalog() -> ActionCatalog {
    ActionCatalog::new(vec![paint(), ActionSpec::new("rest", "Rest")]).unwrap()
}

fn text(words: &str) -> ProposedValue {
    ProposedValue::Text(words.to_owned())
}

fn full(name: &str) -> ProposedAction {
    ProposedAction::new(name, "paint")
        .argument("twice", ProposedValue::Flag(true))
        .argument("count", ProposedValue::Whole(7))
        .argument("word", text("abcde"))
}

/// The place, the field, the fault and the code of a refusal.
type Refusal = (usize, Option<String>, ActionFault, &'static str);

fn refusal(catalog: &ActionCatalog, proposal: &[ProposedAction]) -> Refusal {
    let Err(refusal) = catalog.check(proposal) else {
        panic!("the proposal passed: {proposal:?}")
    };
    let field = refusal.field.as_ref().map(|id| id.as_str().to_owned());
    let code = refusal.code();
    (refusal.index, field, refusal.fault, code)
}

fn fault(index: usize, field: Option<&str>, fault: ActionFault, code: &'static str) -> Refusal {
    (index, field.map(str::to_owned), fault, code)
}

/// `ACA-001`, `ACA-002`, `ACA-010`, `ACA-015`, J1.1: a checked action has the texts and the order of
/// the declaration and the values of the proposal.
#[test]
fn aca001_a_checked_action_follows_its_declaration() {
    let list = catalog()
        .check(&[full("one"), ProposedAction::new("two", "rest")])
        .unwrap();
    let [one, two] = list.actions() else {
        panic!("two actions")
    };
    assert_eq!((one.id(), one.kind()), (&id("one"), &id("paint")));
    assert_eq!(one.title(), "Paint a wall");
    assert_eq!(one.warning(), Some("This cannot be undone"));
    let labels: Vec<_> = one
        .fields()
        .iter()
        .map(|f| (f.id().as_str(), f.label()))
        .collect();
    assert_eq!(
        labels,
        [
            ("word", "Word"),
            ("count", "Count"),
            ("twice", "Twice"),
            ("color", "Color")
        ]
    );
    assert_eq!(one.text("word"), Some("abcde"));
    assert_eq!(one.value("count"), Some(&ActionValue::Whole(7)));
    assert_eq!(one.value("twice"), Some(&ActionValue::Flag(true)));
    assert_eq!(one.value("color"), None);
    assert_eq!(one.fields()[3].value(), None);
    assert_eq!(
        (two.id(), two.title(), two.warning()),
        (&id("two"), "Rest", None)
    );
    assert!(two.fields().is_empty());
    let own: Vec<_> = list.into_actions().iter().map(|a| a.id().clone()).collect();
    assert_eq!(own, [id("one"), id("two")]);
}

/// `ACA-011`, `ACA-015`: an option is proposed by its identity and carries the declared label.
#[test]
fn aca015_an_option_carries_the_declared_label() {
    let with = |color: &str| full("one").argument("color", text(color));
    let list = catalog().check(&[with("g")]).unwrap();
    assert_eq!(
        list.actions()[0].value("color"),
        Some(&ActionValue::Choice(option("g", "Green")))
    );
    let found = refusal(&catalog(), &[with("Green")]);
    assert_eq!(
        found,
        fault(0, Some("color"), ActionFault::UnknownOption, "unknown_id")
    );
}

/// The arguments of a whole proposal, with one of them replaced.
fn with(name: &str, value: ProposedValue) -> ProposedAction {
    let mut action = full("one");
    for argument in &mut action.arguments {
        if argument.0 == name {
            argument.1 = value;
            return action;
        }
    }
    action.argument(name, value)
}

/// `ACA-011`, J1.2: each fault is refused with its code, its place and its field.
#[test]
fn aca011_each_fault_is_refused() {
    use ActionFault as F;
    let first = || ProposedAction::new("first", "rest");
    let missing = ProposedAction::new("one", "paint")
        .argument("twice", ProposedValue::Flag(true))
        .argument("word", text("a"));
    let cases = [
        (vec![], fault(0, None, F::NoAction, "invalid_action")),
        (
            vec![first(), ProposedAction::new("one", "fly")],
            fault(1, None, F::UnknownAction, "unknown_id"),
        ),
        (
            vec![first(), full("first")],
            fault(1, None, F::RepeatedAction, "duplicate_id"),
        ),
        (
            vec![first(), missing],
            fault(1, Some("count"), F::MissingField, "invalid_action"),
        ),
        (
            vec![first(), full("one").argument("word", text("b"))],
            fault(1, Some("word"), F::RepeatedField, "duplicate_id"),
        ),
        (
            vec![first(), with("color", text("blue"))],
            fault(1, Some("color"), F::UnknownOption, "unknown_id"),
        ),
        (
            vec![first(), with("word", text("abcdef"))],
            fault(1, Some("word"), F::TooLong { max: 5 }, "limit_exceeded"),
        ),
        (
            vec![first(), with("count", ProposedValue::Whole(8))],
            fault(1, Some("count"), F::OutOfRange, "invalid_action"),
        ),
        (
            vec![first(), with("count", ProposedValue::Whole(-4))],
            fault(1, Some("count"), F::OutOfRange, "invalid_action"),
        ),
    ];
    for (proposal, expected) in cases {
        assert_eq!(refusal(&catalog(), &proposal), expected);
    }
    // The name of an unknown field is a text of the agent: it is no declared field.
    let found = refusal(
        &catalog(),
        &[first(), full("one").argument("size", text("b"))],
    );
    assert_eq!(found, fault(1, None, F::UnknownField, "unknown_id"));
}

/// `ACA-011`: no value is converted to the kind of its field.
#[test]
fn aca011_a_value_of_another_kind_is_not_converted() {
    let wrong = [
        ("word", ProposedValue::Whole(1)),
        ("word", ProposedValue::Other),
        ("count", text("3")),
        ("count", ProposedValue::Flag(true)),
        ("twice", text("true")),
        ("twice", ProposedValue::Whole(1)),
        ("color", ProposedValue::Whole(0)),
        ("color", ProposedValue::Other),
    ];
    for (name, value) in wrong {
        let found = refusal(&catalog(), &[with(name, value)]);
        let expected = fault(0, Some(name), ActionFault::WrongKind, "invalid_action");
        assert_eq!(found, expected);
    }
}

/// `ACA-011`, J1.2: both ends of a range and a text of exactly the largest length pass, counted in
/// characters.
#[test]
fn aca011_the_ends_of_a_range_pass() {
    for value in [-3, 7] {
        let list = catalog().check(&[with("count", ProposedValue::Whole(value))]);
        let list = list.unwrap();
        assert_eq!(
            list.actions()[0].value("count"),
            Some(&ActionValue::Whole(value))
        );
    }
    // Five characters of more than one byte each.
    for words in ["abcde", "äöü€😀", "", " a "] {
        let list = catalog().check(&[with("word", text(words))]).unwrap();
        assert_eq!(list.actions()[0].text("word"), Some(words));
    }
}

/// `ACA-012`, J1.3: the number of actions is limited before the kinds are read.
#[test]
fn aca012_the_number_of_actions_is_limited() {
    let many = |count: usize, kind: &str| {
        let all = (0..count).map(|n| ProposedAction::new(format!("a{n}"), kind));
        all.collect::<Vec<_>>()
    };
    let limits = ActionLimits::default();
    assert_eq!((limits.actions, limits.bytes), (20, 65_536));
    assert_eq!(
        catalog().check(&many(20, "rest")).unwrap().actions().len(),
        20
    );
    let expected = fault(20, None, ActionFault::Limit("actions"), "limit_exceeded");
    assert_eq!(refusal(&catalog(), &many(21, "rest")), expected);
    assert_eq!(refusal(&catalog(), &many(21, "unknown")), expected);
    let small = catalog().limits(ActionLimits {
        actions: 2,
        bytes: 65_536,
    });
    assert!(small.check(&many(2, "rest")).is_ok());
    let expected = fault(2, None, ActionFault::Limit("actions"), "limit_exceeded");
    assert_eq!(refusal(&small, &many(3, "rest")), expected);
}

/// `ACA-012`, J1.3: the bytes of names and texts together are limited before the kinds are read.
#[test]
fn aca012_the_bytes_of_all_texts_are_limited() {
    let proposal = [ProposedAction::new("one", "rest"), full("two")];
    // one + rest = 7; two + paint = 8; twice, count and word = 14; abcde = 5. Together 34.
    let at = |bytes| catalog().limits(ActionLimits { actions: 20, bytes });
    assert!(at(34).check(&proposal).is_ok());
    let expected = fault(
        1,
        None,
        ActionFault::Limit("action_bytes"),
        "limit_exceeded",
    );
    assert_eq!(refusal(&at(33), &proposal), expected);
    let expected = fault(
        0,
        None,
        ActionFault::Limit("action_bytes"),
        "limit_exceeded",
    );
    assert_eq!(refusal(&at(6), &proposal), expected);
    // A letter of two bytes counts twice, and the kinds are not read before: e + 2 + 5 = 8.
    let unknown = [ProposedAction::new("é", "flying")];
    assert_eq!(refusal(&at(7), &unknown), expected);
    assert_eq!(refusal(&at(8), &unknown).2, ActionFault::UnknownAction);
}

/// `ACA-012`, J1.3: a kind may occur as often as the host allows and no more.
#[test]
fn aca012_a_kind_may_be_limited() {
    let catalog = ActionCatalog::new(vec![
        ActionSpec::new("rest", "Rest").at_most(2),
        ActionSpec::new("go", "Go"),
    ])
    .unwrap();
    let rest = |name| ProposedAction::new(name, "rest");
    let two = [rest("a"), ProposedAction::new("b", "go"), rest("c")];
    assert!(catalog.check(&two).is_ok());
    let mut three = two.to_vec();
    three.push(rest("d"));
    let expected = fault(
        3,
        None,
        ActionFault::Limit("actions_of_kind"),
        "limit_exceeded",
    );
    assert_eq!(refusal(&catalog, &three), expected);
}

/// `ACA-013`, J1.3: the rule of the host sees the checked action last, and its text is the reason.
#[test]
fn aca013_the_rule_of_the_host_comes_last() {
    let spec = paint().test(|action| {
        assert_eq!(action.title(), "Paint a wall");
        let count = action.value("count").expect("only checked actions arrive");
        (count == &ActionValue::Whole(7)).then(|| "Seven is too much".to_owned())
    });
    let catalog = ActionCatalog::new(vec![spec]).unwrap();
    let reason = ActionFault::Refused("Seven is too much".to_owned());
    let found = refusal(&catalog, &[full("one")]);
    assert_eq!(found, fault(0, None, reason, "invalid_action"));
    let fine = with("count", ProposedValue::Whole(6));
    assert!(catalog.check(std::slice::from_ref(&fine)).is_ok());
    let missing = ProposedAction::new("one", "paint");
    assert_eq!(refusal(&catalog, &[missing]).2, ActionFault::MissingField);
    let refused = catalog.check(&[full("one")]).unwrap_err();
    assert!(
        refused.to_string().contains("Seven is too much"),
        "{refused}"
    );
}

/// `ACA-010`, J1.4: of two faults the earlier one of `check_order` is reported.
#[test]
fn aca010_the_first_fault_in_the_order_is_reported() {
    use ActionFault as F;
    let one_only = ActionCatalog::new(vec![paint().at_most(1)]).unwrap();
    let fly = |name| ProposedAction::new(name, "fly");
    let cases: [(Vec<ProposedAction>, usize, F); 8] = [
        // 3 before 4.
        (vec![full("one"), fly("one")], 1, F::RepeatedAction),
        // One action after the other: the unknown kind at 0 before the repetition at 1.
        (vec![fly("one"), fly("one")], 0, F::UnknownAction),
        // 5 before 6.
        (
            vec![full("one"), full("two").argument("size", text("x"))],
            1,
            F::Limit("actions_of_kind"),
        ),
        // 6 in the order of the proposal.
        (
            vec![with("word", text("too long")).argument("size", text("x"))],
            0,
            F::TooLong { max: 5 },
        ),
        (
            vec![
                ProposedAction::new("one", "paint")
                    .argument("size", text("x"))
                    .argument("word", text("too long")),
            ],
            0,
            F::UnknownField,
        ),
        // A second value is a repetition before it is a wrong one.
        (
            vec![full("one").argument("word", ProposedValue::Whole(1))],
            0,
            F::RepeatedField,
        ),
        // 6 before 7.
        (
            vec![ProposedAction::new("one", "paint").argument("count", ProposedValue::Whole(99))],
            0,
            F::OutOfRange,
        ),
        // 7 in the declared order is looked at below.
        (
            vec![ProposedAction::new("one", "paint")],
            0,
            F::MissingField,
        ),
    ];
    for (proposal, index, expected) in cases {
        let found = refusal(&one_only, &proposal);
        assert_eq!((found.0, found.2), (index, expected));
    }
    let nothing = refusal(&one_only, &[ProposedAction::new("one", "paint")]);
    assert_eq!(nothing.1.as_deref(), Some("word"));
    // 2: the number of actions before the bytes.
    let tight = catalog().limits(ActionLimits {
        actions: 1,
        bytes: 1,
    });
    let found = refusal(&tight, &[full("one"), full("two")]);
    assert_eq!(found.2, F::Limit("actions"));
}

/// `ACA-014`, J1.4: neither a refusal nor a debug output holds a word of the agent.
#[test]
fn aca014_no_word_of_the_agent_gets_out() {
    const WORD: &str = "xyzzy";
    let catalog = ActionCatalog::new(vec![
        paint(),
        ActionSpec::new("note", "Note").field(ActionField::new(
            "word",
            "Word",
            ActionFieldKind::Text { max: 20 },
        )),
    ])
    .unwrap();
    let odd = [
        ProposedAction::new(WORD, WORD).argument(WORD, text(WORD)),
        ProposedAction::new(WORD, "note").argument(WORD, text(WORD)),
        ProposedAction::new(WORD, "paint").argument("word", text(&WORD.repeat(3))),
        ProposedAction::new(WORD, "paint").argument("color", text(WORD)),
        ProposedAction::new(WORD, "paint").argument("count", text(WORD)),
    ];
    for action in odd {
        assert!(!format!("{action:?}").contains(WORD), "{action:?}");
        let refused = catalog.check(&[action]).unwrap_err();
        let all = format!("{refused} {refused:?}");
        assert!(!all.contains(WORD), "{all}");
    }
    let twice = [
        ProposedAction::new(WORD, "rest"),
        ProposedAction::new(WORD, "rest"),
    ];
    let refused = self::catalog().check(&twice).unwrap_err();
    assert!(!format!("{refused} {refused:?}").contains(WORD));
    let fine = ProposedAction::new(WORD, "note").argument("word", text(WORD));
    let list = catalog.check(&[fine]).unwrap();
    let action = &list.actions()[0];
    assert_eq!(action.text("word"), Some(WORD));
    let all = format!("{action:?} {:?}", action.value("word"));
    assert!(!all.contains(WORD), "{all}");
    assert!(!format!("{:?}", text(WORD)).contains(WORD));
}

/// `ACA-003`, J1.4: contradictory declarations are refused.
#[test]
fn aca003_contradictory_declarations_are_refused() {
    let field = |id: &str, label: &str| ActionField::new(id, label, ActionFieldKind::Flag);
    let choice = |second: ChoiceOption| {
        let kind = ActionFieldKind::Choice(vec![option("r", "Red"), second]);
        vec![ActionSpec::new("a", "A").field(ActionField::new("c", "C", kind))]
    };
    let one = |spec: ActionSpec| vec![spec];
    let twice = [
        (
            vec![ActionSpec::new("a", "A"), ActionSpec::new("a", "B")],
            "a",
        ),
        (
            vec![ActionSpec::new("a", "A"), ActionSpec::new("b", "A")],
            "b",
        ),
        (
            one(ActionSpec::new("a", "A")
                .field(field("x", "X"))
                .field(field("x", "Y"))),
            "x",
        ),
        (
            one(ActionSpec::new("a", "A")
                .field(field("x", "X"))
                .field(field("y", "X"))),
            "y",
        ),
        (choice(option("r", "Green")), "r"),
        (choice(option("g", "Red")), "g"),
    ];
    for (specs, second) in twice {
        let error = ActionCatalog::new(specs).unwrap_err();
        assert_eq!(error, ModelError::DuplicateId { id: id(second) });
        assert_eq!(error.code(), "duplicate_id");
    }
    let range = |min, max| {
        let whole = ActionField::new("n", "N", ActionFieldKind::Whole { min, max });
        vec![
            ActionSpec::new("a", "A")
                .field(field("x", "X"))
                .field(whole),
        ]
    };
    assert!(ActionCatalog::new(range(4, 4)).is_ok());
    let error = ActionCatalog::new(range(5, 4)).unwrap_err();
    assert_eq!(error, ModelError::InvalidInterval { index: 1 });
    assert_eq!(error.code(), "invalid_interval");
}

/// Quality of `ACA-011`: of 20,000 made-up proposals none passes with an undeclared field, a value
/// outside its declaration or a missing required value.
#[test]
fn aca011_of_20_000_made_up_proposals_none_passes_wrongly() {
    let catalog = catalog();
    let names = ["word", "count", "twice", "color", "size"];
    let values = [
        text("abc"),
        text("abcdef"),
        text("g"),
        ProposedValue::Whole(7),
        ProposedValue::Whole(8),
        ProposedValue::Flag(false),
        ProposedValue::Other,
    ];
    let fits = |name: &str, value: &ProposedValue| match (name, value) {
        ("word", ProposedValue::Text(words)) => words.chars().count() <= 5,
        ("count", ProposedValue::Whole(number)) => (-3..=7).contains(number),
        ("twice", ProposedValue::Flag(_)) => true,
        ("color", ProposedValue::Text(words)) => words == "r" || words == "g",
        _ => false,
    };
    let (mut passed, mut refused) = (0, 0);
    for n in 0..20_000_usize {
        // Two arguments run through all pairs of 35 possibilities, the two before them through
        // what fits or nearly fits: 1,225 pairs, 16 beginnings.
        let (pair, start) = (n % 1_225, n / 1_225);
        let mut arguments: Vec<(&str, ProposedValue)> = Vec::new();
        if start & 1 == 0 {
            arguments.push(("twice", ProposedValue::Flag(true)));
        }
        if start & 2 == 0 {
            arguments.push((
                "count",
                ProposedValue::Whole(if start & 4 == 0 { 1 } else { 9 }),
            ));
        }
        for part in [pair / 35, pair % 35] {
            arguments.push((names[part / 7], values[part % 7].clone()));
        }
        if start & 8 != 0 {
            arguments.reverse();
        }
        let sound = arguments.iter().all(|(name, value)| fits(name, value))
            && ["word", "count", "twice"]
                .iter()
                .all(|need| arguments.iter().any(|(name, _)| name == need))
            && names
                .iter()
                .all(|one| arguments.iter().filter(|(name, _)| name == one).count() < 2);
        let mut action = ProposedAction::new("a", "paint");
        for (name, value) in &arguments {
            action = action.argument(*name, value.clone());
        }
        assert_eq!(catalog.check(&[action]).is_ok(), sound, "{arguments:?}");
        if sound {
            passed += 1;
        } else {
            refused += 1;
        }
    }
    assert!(passed > 0 && refused > 0);
}

/// The ranges of `unseen` in the contract.
const UNSEEN: [(u32, u32); 24] = [
    (0x00A0, 0x00A0),
    (0x00AD, 0x00AD),
    (0x034F, 0x034F),
    (0x061C, 0x061C),
    (0x115F, 0x1160),
    (0x1680, 0x1680),
    (0x17B4, 0x17B5),
    (0x180B, 0x180F),
    (0x2000, 0x200F),
    (0x2028, 0x202F),
    (0x205F, 0x206F),
    (0x2800, 0x2800),
    (0x3000, 0x3000),
    (0x3164, 0x3164),
    (0xFE00, 0xFE0F),
    (0xFEFF, 0xFEFF),
    (0xFFA0, 0xFFA0),
    (0xFFF0, 0xFFFC),
    (0x13430, 0x13440),
    (0x1BCA0, 0x1BCA3),
    (0x1D159, 0x1D159),
    (0x1D173, 0x1D17A),
    (0xE0000, 0xE0FFF),
    (0x007F, 0x009F),
];

/// `ACA-022`: each character of `unseen` inside a text is shown by its code, every other one as it
/// is.
#[test]
fn aca022_hidden_signs_are_shown_by_their_code() {
    for code in (0..0x2_0000).chain(0xD_FF00..0xE_1100) {
        let Some(sign) = char::from_u32(code) else {
            continue;
        };
        let control = code < 0x20 && code != 0x0A && code != 0x09;
        let hidden = control
            || UNSEEN
                .iter()
                .any(|(from, to)| (*from..=*to).contains(&code));
        let text = format!("a{sign}b");
        let expected = if hidden {
            format!("a‹U+{code:04X}›b")
        } else {
            text.clone()
        };
        assert_eq!(revealed(&text), expected, "U+{code:04X}");
    }
}

/// `ACA-022`, J2.2: spaces at the ends and a pretended code are shown by their code.
#[test]
fn aca022_ends_and_pretended_codes_are_marked() {
    for (text, expected) in [
        ("a b", "a b"),
        (" a b", "‹U+0020›a b"),
        ("a  ", "a‹U+0020›‹U+0020›"),
        ("\na\t", "‹U+000A›a‹U+0009›"),
        ("a\nb\tc", "a\nb\tc"),
        ("‹U+202E›", "‹U+2039›U+202E›"),
        ("‹U‹ ›", "‹U‹ ›"),
        ("", ""),
    ] {
        assert_eq!(revealed(text), expected, "{text:?}");
    }
}
