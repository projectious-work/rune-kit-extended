//! The check of proposed actions, without a window.

#![allow(clippy::unwrap_used)]

use std::borrow::Cow;

use super::*;
use crate::model::base::unseen::is_unseen;
use crate::model::form::revealed;

fn option(id: &str, label: &str) -> ChoiceOption {
    ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    }
}

fn mail() -> ActionSpec {
    ActionSpec::new("send_mail", "Send an email")
        .warning("It cannot be called back.")
        .field(ActionField::new(
            "to",
            "To",
            ActionFieldKind::Text { max: 20 },
        ))
        .field(ActionField::new(
            "copies",
            "Copies",
            ActionFieldKind::Whole { min: 1, max: 5 },
        ))
        .field(ActionField::new("urgent", "Urgent", ActionFieldKind::Flag).optional())
        .field(
            ActionField::new(
                "from",
                "From",
                ActionFieldKind::Choice(vec![option("team", "Our team"), option("me", "Myself")]),
            )
            .optional(),
        )
}

fn catalog() -> ActionCatalog {
    ActionCatalog::new(vec![mail(), ActionSpec::new("wait", "Wait").at_most(2)]).unwrap()
}

fn text(value: &str) -> ProposedValue {
    ProposedValue::Text(value.into())
}

fn good(id: &str) -> ProposedAction {
    ProposedAction::new(id, "send_mail")
        .argument("copies", ProposedValue::Whole(2))
        .argument("to", text("ada@example.org"))
}

fn wait(id: &str) -> ProposedAction {
    ProposedAction::new(id, "wait")
}

fn refused(proposal: &[ProposedAction]) -> (usize, Option<String>, ActionFault, &'static str) {
    let refusal = catalog().check(proposal).unwrap_err();
    let field = refusal.field.as_ref().map(ToString::to_string);
    let code = refusal.code();
    (refusal.index, field, refusal.fault, code)
}

#[test]
fn a_checked_action_has_declared_texts_and_proposed_values() {
    let proposal = [good("a").argument("from", text("team")), wait("b")];
    let list = catalog().check(&proposal).unwrap();
    let [first, second] = list.actions() else {
        unreachable!("two actions")
    };
    assert_eq!(first.id().as_str(), "a");
    assert_eq!(first.kind().as_str(), "send_mail");
    assert_eq!(first.title(), "Send an email");
    assert_eq!(first.warning(), Some("It cannot be called back."));
    let labels: Vec<_> = first.fields().iter().map(CheckedField::label).collect();
    assert_eq!(labels, ["To", "Copies", "Urgent", "From"], "declared order");
    assert_eq!(first.text("to"), Some("ada@example.org"));
    assert_eq!(first.value("copies"), Some(&ActionValue::Whole(2)));
    assert_eq!(first.value("urgent"), None, "left out");
    let team = ActionValue::Choice(option("team", "Our team"));
    assert_eq!(first.value("from"), Some(&team));
    assert!(second.fields().is_empty() && second.warning().is_none());
}

#[test]
fn each_fault_names_its_place() {
    let with = |name: &str, value| vec![wait("w"), good("a").argument(name, value)];
    let at = |field: &str| Some(field.to_owned());
    assert_eq!(
        refused(&[]),
        (0, None, ActionFault::NoAction, "invalid_action")
    );
    assert_eq!(
        refused(&[good("a"), ProposedAction::new("b", "format_disk")]),
        (1, None, ActionFault::UnknownAction, "unknown_id")
    );
    assert_eq!(
        refused(&[good("a"), wait("a")]),
        (1, None, ActionFault::RepeatedAction, "duplicate_id")
    );
    assert_eq!(
        refused(&with("bcc", text("eve"))),
        (1, None, ActionFault::UnknownField, "unknown_id")
    );
    assert_eq!(
        refused(&with("to", text("eve"))),
        (1, at("to"), ActionFault::RepeatedField, "duplicate_id")
    );
    assert_eq!(
        refused(&[ProposedAction::new("a", "send_mail").argument("to", text("ada"))]),
        (0, at("copies"), ActionFault::MissingField, "invalid_action")
    );
    for value in [text("true"), ProposedValue::Whole(1), ProposedValue::Other] {
        assert_eq!(
            refused(&with("urgent", value)),
            (1, at("urgent"), ActionFault::WrongKind, "invalid_action")
        );
    }
    assert_eq!(
        refused(&with("from", text("Our team"))),
        (1, at("from"), ActionFault::UnknownOption, "unknown_id")
    );
}

#[test]
fn ranges_and_lengths_include_their_ends() {
    let catalog = catalog();
    let mail = |copies: i64, to: &str| {
        let action = ProposedAction::new("a", "send_mail")
            .argument("copies", ProposedValue::Whole(copies))
            .argument("to", text(to));
        catalog.check(&[action]).map_err(|refusal| refusal.fault)
    };
    assert!(mail(1, &"ü".repeat(20)).is_ok() && mail(5, "").is_ok());
    for copies in [0, 6, i64::MIN, i64::MAX] {
        assert_eq!(mail(copies, "").unwrap_err(), ActionFault::OutOfRange);
    }
    let long = mail(1, &"ü".repeat(21)).unwrap_err();
    assert_eq!(long, ActionFault::TooLong { max: 20 });
}

#[test]
fn limits_are_checked_before_the_content() {
    let limits = ActionLimits {
        actions: 2,
        bytes: 40,
    };
    let small = catalog().limits(limits);
    let refusal = |proposal: &[ProposedAction]| {
        let refusal = small.check(proposal).unwrap_err();
        assert_eq!(refusal.code(), "limit_exceeded");
        (refusal.index, refusal.fault)
    };
    let unknown = |id: &str| ProposedAction::new(id, "x");
    let three = [unknown("a"), unknown("b"), unknown("c")];
    assert_eq!(refusal(&three), (2, ActionFault::Limit("actions")));
    let long = unknown("b").argument("x", text(&"x".repeat(40)));
    assert_eq!(
        refusal(&[unknown("a"), long]),
        (1, ActionFault::Limit("action_bytes"))
    );
    let waits = [wait("a"), wait("b"), wait("c")];
    assert_eq!(
        refused(&waits),
        (
            2,
            None,
            ActionFault::Limit("actions_of_kind"),
            "limit_exceeded"
        )
    );
}

#[test]
fn the_host_can_refuse_by_a_rule_of_its_own() {
    let own = mail().test(|action| {
        let to = action.text("to").unwrap_or_default();
        (!to.ends_with("@example.org")).then(|| "only our own addresses".into())
    });
    let catalog = ActionCatalog::new(vec![own]).unwrap();
    assert!(catalog.check(&[good("a")]).is_ok());
    let other = ProposedAction::new("a", "send_mail")
        .argument("copies", ProposedValue::Whole(1))
        .argument("to", text("eve@evil.test"));
    let refusal = catalog.check(&[other]).unwrap_err();
    assert_eq!(
        refusal.to_string(),
        "invalid_action: action 0: only our own addresses"
    );
}

#[test]
fn a_contradictory_catalog_is_refused() {
    let code = |specs| ActionCatalog::new(specs).unwrap_err().code();
    let field = |id: &str, kind| ActionField::new(id, id, kind);
    let with = |field| vec![ActionSpec::new("a", "A").field(field)];
    assert_eq!(code(vec![mail(), mail()]), "duplicate_id");
    let twice = mail().field(field("to", ActionFieldKind::Flag));
    assert_eq!(code(vec![twice]), "duplicate_id");
    let options = |second, label| vec![option("x", "X"), option(second, label)];
    for options in [options("x", "Y"), options("y", "X")] {
        let choice = field("c", ActionFieldKind::Choice(options));
        assert_eq!(code(with(choice)), "duplicate_id");
    }
    let same_title = vec![ActionSpec::new("a", "A"), ActionSpec::new("b", "A")];
    assert_eq!(code(same_title), "duplicate_id");
    let same_label = ActionSpec::new("a", "A")
        .field(ActionField::new("x", "X", ActionFieldKind::Flag))
        .field(ActionField::new("y", "X", ActionFieldKind::Flag));
    assert_eq!(code(vec![same_label]), "duplicate_id");
    let range = ActionFieldKind::Whole { min: 2, max: 1 };
    assert_eq!(code(with(field("n", range))), "invalid_interval");
}

#[test]
fn errors_and_debug_output_hold_no_text_of_the_agent() {
    let secret = "s3cret";
    let bad = [
        ProposedAction::new(secret, secret),
        good(secret).argument(secret, text(secret)),
        good(secret).argument("from", text(secret)),
    ];
    for action in bad {
        assert!(!format!("{action:?}").contains(secret));
        let refusal = catalog().check(&[action]).unwrap_err();
        assert!(!format!("{refusal} {refusal:?}").contains(secret));
    }
    let action = ProposedAction::new(secret, "send_mail")
        .argument("copies", ProposedValue::Whole(1))
        .argument("to", text(secret));
    let list = catalog().check(std::slice::from_ref(&action)).unwrap();
    assert!(!format!("{action:?} {list:?}").contains(secret));
}

#[test]
fn unseen_characters_are_revealed() {
    let plain = "Zeile 1\n\tZeile 2, größer: 5 €, 日本, שלום ‹x›";
    assert!(matches!(revealed(plain), Cow::Borrowed(text) if text == plain));
    assert_eq!(revealed("a\u{202e}txt.exe"), "a‹U+202E›txt.exe");
    assert_eq!(revealed("a\0b\rc"), "a‹U+0000›b‹U+000D›c");
    assert_eq!(revealed("ada\u{fffc}@x"), "ada‹U+FFFC›@x");
    assert_eq!(revealed(" a b\n"), "‹U+0020›a b‹U+000A›");
    assert_eq!(revealed("  "), "‹U+0020›‹U+0020›");
    assert_eq!(
        revealed("a‹U+202E›b"),
        "a‹U+2039›U+202E›b",
        "no pretended sign"
    );
}

/// Both ends of each range of `unseen` are revealed; the characters beside them are not.
#[test]
fn the_ranges_of_unseen_characters_are_exact() {
    let catalog = include_str!("../../../../docs/specs/action-approval/v1/interfaces.toml");
    let ranges = catalog.lines().find_map(|l| l.strip_prefix("ranges = "));
    let ranges: Vec<(u32, u32)> = ranges
        .unwrap()
        .split(['[', ']', ',', '"', ' '])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let (first, last) = part.split_once('-').unwrap_or((part, part));
            let read = |hex| u32::from_str_radix(hex, 16).unwrap();
            (read(first), read(last))
        })
        .collect();
    assert!(ranges.len() > 20);
    // Not in the list of v1: they draw nothing either.
    let more = |code: u32| matches!(code, 0xfff0..=0xfff8 | 0xfffc | 0x1d159);
    let listed = |code: u32| more(code) || ranges.iter().any(|(a, b)| (*a..=*b).contains(&code));
    for code in (0..=0x10_ffff).filter(|code| *code >= 0xa0) {
        let Some(c) = char::from_u32(code) else {
            continue;
        };
        assert_eq!(is_unseen(c), listed(code), "U+{code:04X}");
    }
}

#[test]
fn values_at_the_limits_pass() {
    let limits = ActionLimits::default();
    assert_eq!((limits.actions, limits.bytes), (20, 65_536));
    let most: Vec<_> = (0..20).map(|i| good(&i.to_string())).collect();
    assert!(catalog().check(&most).is_ok());
    // a + send_mail + copies + to + ada@example.org
    let exact = 1 + 9 + 6 + 2 + 15;
    let with = |bytes| catalog().limits(ActionLimits { actions: 1, bytes });
    assert!(with(exact).check(&[good("a")]).is_ok());
    let refusal = with(exact - 1).check(&[good("a")]).unwrap_err();
    assert_eq!(refusal.fault, ActionFault::Limit("action_bytes"));
}

/// The order of the checks where a proposal has several faults.
#[test]
fn the_first_fault_wins() {
    let fault = |proposal: &[ProposedAction]| refused(proposal).2;
    let unknown = ProposedAction::new("a", "format_disk");
    assert_eq!(fault(&[wait("a"), unknown]), ActionFault::RepeatedAction);
    let more = wait("c").argument("x", text("y"));
    let many = [wait("a"), wait("b"), more];
    assert_eq!(fault(&many), ActionFault::Limit("actions_of_kind"));
    let wrong = ProposedAction::new("a", "send_mail").argument("to", ProposedValue::Other);
    assert_eq!(fault(&[wrong]), ActionFault::WrongKind, "before missing");
}

/// Whatever is proposed, the check ends with an answer and lets only declared values through.
#[test]
fn any_mixture_is_checked_without_a_panic() {
    let values = [
        text(""),
        text("team"),
        text(&"x".repeat(21)),
        ProposedValue::Whole(3),
        ProposedValue::Whole(-1),
        ProposedValue::Flag(true),
        ProposedValue::Other,
    ];
    let names = ["to", "copies", "urgent", "from", "none"];
    let mut seed = 7_u64;
    let mut next = |below: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        usize::try_from(seed >> 33).unwrap() % below
    };
    let (catalog, mut passed) = (catalog(), 0);
    for _ in 0..20_000 {
        let mut action = ProposedAction::new("a", "send_mail");
        for _ in 0..next(5) {
            action = action.argument(names[next(5)], values[next(7)].clone());
        }
        let Ok(list) = catalog.check(std::slice::from_ref(&action)) else {
            continue;
        };
        passed += 1;
        let [checked] = list.actions() else {
            unreachable!("one action")
        };
        assert!(checked.text("to").is_some_and(|to| to.len() <= 20));
        assert_eq!(checked.value("copies"), Some(&ActionValue::Whole(3)));
        let given = checked.fields().iter().filter(|f| f.value().is_some());
        assert_eq!(given.count(), action.arguments.len());
    }
    assert!(passed > 10, "{passed}");
}
