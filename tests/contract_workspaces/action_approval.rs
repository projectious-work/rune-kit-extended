//! `action-approval@v2`, the view: reading a list of proposed actions and deciding on it.

use rune_kit_extended::model::base::RequestId;
use rune_kit_extended::model::form::{
    ActionCatalog, ActionField, ActionFieldKind, ActionList, ActionSpec, ActionValue,
    ProposedAction, ProposedValue, revealed,
};
use rune_kit_extended::rune::{Cx, El, Key, KeyEvent, LiveRegion, Mods, Runtime, col};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{ActionApproval, ActionDecision, ApprovalState};

use crate::action_check::option;
use crate::helpers::{self, by_key, id, ids, is, marked, middle, said, says, texts, there, window};
use crate::support;

const SIZE: (f32, f32) = (600.0, 1600.0);

struct Host {
    state: ApprovalState,
    messages: Messages,
    handler: bool,
    decisions: Vec<ActionDecision>,
    /// Opened while the host handles a decision.
    next: Option<ActionList>,
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let kit = helpers::kit().with_ext(s.messages.clone());
    let mut approval = ActionApproval::new(&s.state);
    if s.handler {
        approval = approval.on_decide(
            |s: &mut Host| &mut s.state,
            |s, decision, _| {
                s.decisions.push(decision);
                if let Some(next) = s.next.take() {
                    s.state.open(next).expect("the decided list is gone");
                }
            },
        );
    }
    col().w_full().child(approval.build(&kit))
}

fn catalog() -> ActionCatalog {
    let long = ActionFieldKind::Text { max: 50_000 };
    let whole = ActionFieldKind::Whole { min: 0, max: 99 };
    let pace = ActionFieldKind::Choice(vec![option("s", "Slowly"), option("f", "Quickly")]);
    ActionCatalog::new(vec![
        ActionSpec::new("note", "Write a note").field(ActionField::new("words", "Words", long)),
        ActionSpec::new("wipe", "Wipe the board")
            .warning("This cannot be undone")
            .field(ActionField::new("rows", "Rows", whole)),
        ActionSpec::new("walk", "Take a walk")
            .field(ActionField::new("alone", "Alone", ActionFieldKind::Flag))
            .field(ActionField::new("pace", "Pace", pace).optional()),
    ])
    .unwrap()
}

fn note(name: &str, words: &str) -> ProposedAction {
    ProposedAction::new(name, "note").argument("words", ProposedValue::Text(words.to_owned()))
}

fn three() -> ActionList {
    let wipe = ProposedAction::new("two", "wipe").argument("rows", ProposedValue::Whole(12));
    let walk = ProposedAction::new("three", "walk").argument("alone", ProposedValue::Flag(true));
    catalog()
        .check(&[note("one", "buy milk"), wipe, walk])
        .unwrap()
}

fn notes(all: &[(&str, &str)]) -> ActionList {
    let all: Vec<_> = all.iter().map(|(name, words)| note(name, words)).collect();
    catalog().check(&all).unwrap()
}

fn host() -> Host {
    Host {
        state: ApprovalState::new("ask"),
        messages: Messages::default(),
        handler: true,
        decisions: Vec::new(),
        next: None,
    }
}

fn open(list: ActionList) -> Runtime<Host> {
    let mut state = host();
    assert_eq!(state.state.open(list), Some(RequestId(1)));
    window(state, view, SIZE)
}

fn include(action: &str) -> String {
    format!("ask/1/action/{action}/include")
}

fn checked(rt: &mut Runtime<Host>, action: &str) -> bool {
    is(&by_key(rt, &include(action)), "checked")
}

fn space() -> Key {
    Key::Text(" ".to_owned())
}

/// `ACA-020`, `ACA-021`, `ACA-023`, `ACA-040`, J2.1: the number of actions, their titles, the
/// warning and every declared field show in the declared order.
#[test]
fn aca020_the_list_shows_every_action_and_field() {
    let mut rt = open(three());
    assert!(support::names(&mut rt, "status").contains(&"Actions to approve: 3".to_owned()));
    assert!(there(&rt, "ask/1/count"));
    let names = [
        "Action 1 of 3: Write a note",
        "Action 2 of 3: Wipe the board",
        "Action 3 of 3: Take a walk",
    ];
    let groups = support::names(&mut rt, "group").into_iter();
    let groups: Vec<_> = groups
        .filter(|name| names.contains(&name.as_str()))
        .collect();
    assert_eq!(groups, names);
    assert_eq!(support::names(&mut rt, "check-box"), names);
    for action in ["one", "two", "three"] {
        assert!(there(&rt, &format!("ask/1/action/{action}")));
    }
    for name in [
        "Words: buy milk",
        "Rows: 12",
        "Alone: Yes",
        "Pace has no value, Not given",
    ] {
        assert!(support::has(&mut rt, name), "nothing is read as {name:?}");
    }
    let drawn = texts(&rt);
    let place = |words: &str| {
        let found = drawn.iter().position(|text| text.contains(words));
        found.unwrap_or_else(|| panic!("{words:?} is not in {drawn:?}"))
    };
    let order = [
        "Write a note",
        "buy milk",
        "Wipe the board",
        "This cannot be undone",
        "12",
        "Take a walk",
        "Alone",
        "Yes",
        "Pace",
        "Not given",
    ]
    .map(place);
    for (first, second) in [
        (0, 1),
        (1, 2),
        (2, 3),
        (2, 4),
        (4, 5),
        (5, 6),
        (6, 8),
        (8, 9),
    ] {
        assert!(order[first] < order[second], "{drawn:?}");
    }
}

/// `ACA-020`, `ACA-023`: nothing shows without a list, and no identity of the agent shows with one.
#[test]
fn aca023_only_declared_things_show() {
    let mut rt = window(host(), view, SIZE);
    assert!(texts(&rt).is_empty(), "{:?}", texts(&rt));
    assert!(support::names(&mut rt, "button").is_empty());
    let mut rt = open(notes(&[("xyzzy", "words")]));
    assert!(!helpers::everything(&mut rt).contains("xyzzy"));
    rt.state.state.withdraw();
    support::settle(&mut rt);
    assert!(texts(&rt).is_empty());
    assert!(rt.state.decisions.is_empty());
}

/// The drawn texts of values, put together again.
fn drawn_value(rt: &Runtime<Host>, sign: char) -> String {
    let all = texts(rt).into_iter();
    all.filter(|text| text.contains(sign)).collect()
}

/// `ACA-021`, J2.2: a value of 2,000 characters without a space is whole and inside the width.
#[test]
fn aca021_a_long_value_is_whole_and_wrapped() {
    let long: String = "0123456789".repeat(200);
    let rt = open(notes(&[("one", &long)]));
    assert_eq!(drawn_value(&rt, '7'), long);
    for element in rt.elements().iter().filter(|e| e.text.is_some()) {
        assert!(!element.text_cut, "{:?}", element.text);
        assert!(element.rect[0] + element.rect[2] <= SIZE.0 + 0.5);
    }
}

/// `ACA-021`: an empty text and a missing value say so with a name and a sign that no value has.
#[test]
fn aca021_no_value_can_pretend_to_be_empty() {
    let mut empty = open(notes(&[("one", "")]));
    assert!(says(&empty, "Empty text"));
    assert!(support::has(&mut empty, "Words has no value, Empty text"));
    let mut pretended = open(notes(&[("one", "Empty text")]));
    assert!(support::has(&mut pretended, "Words: Empty text"));
    assert!(!support::has(
        &mut pretended,
        "Words has no value, Empty text"
    ));
    let drawn = |rt: &mut Runtime<Host>| helpers::shape(&helpers::picture(rt, SIZE));
    assert!(
        drawn(&mut empty) != drawn(&mut pretended),
        "both look the same"
    );
}

/// `ACA-022`, J2.2: hidden signs, pretended codes and spaces at the ends show their code; the value
/// stays as it was.
#[test]
fn aca022_hidden_signs_show_their_code() {
    let words = [
        ("one", "pay\u{202E}100", "pay‹U+202E›100"),
        ("two", "pay‹U+202E›200", "pay‹U+2039›U+202E›200"),
        ("three", " pay300 ", "‹U+0020›pay300‹U+0020›"),
    ];
    let mut rt = open(notes(&words.map(|(name, words, _)| (name, words))));
    for (_, _, shown) in words {
        assert!(says(&rt, shown), "{shown} in {:?}", texts(&rt));
        assert!(support::has(&mut rt, &format!("Words: {shown}")));
    }
    support::click(&mut rt, "ask/1/approve");
    for (action, (_, words, _)) in rt.state.decisions[0].approved.iter().zip(words) {
        assert_eq!(action.text("words"), Some(words));
    }
}

/// `ACA-026`, J2: of a text with many marks the further ones show as codes, in pieces of at most
/// 1,000 characters, and all of it can be read back.
#[test]
fn aca026_too_many_marks_show_as_codes() {
    let words = format!("a{}", "\u{0301}".repeat(20)).repeat(1_000);
    let rt = open(notes(&[("one", &words)]));
    let drawn: Vec<_> = texts(&rt)
        .into_iter()
        .filter(|text| text.contains('\u{0301}') || text.contains("U+0301"))
        .collect();
    let all: String = drawn.concat();
    assert!(all.contains("‹U+0301›"), "no code shows");
    assert!(
        all.contains('\u{0301}'),
        "the marks within the limit show as codes too"
    );
    assert!(
        all.replace("‹U+0301›", "\u{0301}") == words,
        "a part is missing"
    );
    for piece in &drawn {
        // The codes are longer than the signs of the value that they stand for.
        let signs = piece.replace("‹U+0301›", "\u{0301}").chars().count();
        assert!(signs <= 1_000, "a piece of {signs} characters");
    }
    assert_eq!(revealed(&words), words, "the value itself is not hidden");
    // A usual text with a few marks stays as it is.
    let usual = "Cre\u{0301}me bru\u{0302}le\u{0301}e for Zoe\u{0308}";
    let rt = open(notes(&[("one", usual)]));
    assert!(says(&rt, usual), "{:?}", texts(&rt));
    assert!(!says(&rt, "‹U+"), "{:?}", texts(&rt));
}

/// `ACA-024`, `ACA-025`, `ACA-030`, J3.1: what has a warning starts left out; selecting reports
/// nothing and changes the button.
#[test]
fn aca024_an_action_with_a_warning_starts_left_out() {
    let mut rt = open(three());
    assert!(checked(&mut rt, "one") && !checked(&mut rt, "two") && checked(&mut rt, "three"));
    assert!(rt.state.state.is_included("one") && !rt.state.state.is_included("two"));
    assert!(there(&rt, "ask/1/action/two/left-out"));
    assert!(!there(&rt, "ask/1/action/one/left-out"));
    assert!(says(&rt, "Not selected: this will not run"));
    assert_eq!(helpers::name_of(&mut rt, "ask/1/approve"), "Approve 2 of 3");
    support::click(&mut rt, &include("two"));
    assert_eq!(helpers::name_of(&mut rt, "ask/1/approve"), "Approve 3 of 3");
    assert!(!says(&rt, "Not selected: this will not run"));
    support::tab_to(&mut rt, &include("two"));
    support::press(&mut rt, space());
    assert!(!checked(&mut rt, "two"));
    assert_eq!(helpers::name_of(&mut rt, "ask/1/approve"), "Approve 2 of 3");
    assert!(rt.state.decisions.is_empty());
}

/// `ACA-030`, `ACA-040`, J3.2: approving gives one decision with the values of the list, says so,
/// and the list is gone.
#[test]
fn aca030_approving_decides_once() {
    let mut rt = open(three());
    let _ = said(&mut rt);
    let shown: Vec<_> = rt.state.state.actions().to_vec();
    let at = middle(support::rect(&rt, "ask/1/approve"));
    support::click(&mut rt, "ask/1/approve");
    let decision = &rt.state.decisions[0];
    assert_eq!(decision.request_id, RequestId(1));
    assert_eq!(decision.rejected, ids(&["two"]));
    assert_eq!(decision.approved.len(), 2);
    for (action, before) in decision.approved.iter().zip([&shown[0], &shown[2]]) {
        assert_eq!(action.id(), before.id());
        assert_eq!(action.title(), before.title());
        for (field, same) in action.fields().iter().zip(before.fields()) {
            assert_eq!((field.label(), field.value()), (same.label(), same.value()));
        }
    }
    assert_eq!(
        decision.approved[1].value("alone"),
        Some(&ActionValue::Flag(true))
    );
    assert_eq!(rt.state.state.waiting(), None);
    assert!(texts(&rt).is_empty());
    let words = said(&mut rt);
    let expected = "Approved: 2, rejected: 1";
    assert!(
        words
            .iter()
            .any(|(text, live)| text == expected && *live != LiveRegion::Off),
        "{words:?}"
    );
    rt.pointer_down(at.0, at.1);
    rt.pointer_up(at.0, at.1);
    support::settle(&mut rt);
    assert_eq!(rt.state.decisions.len(), 1);
}

/// `ACA-025`, `ACA-041`, J3.3: rejecting by Enter, Space and pointer gives one decision each.
#[test]
fn aca041_rejecting_works_with_and_without_a_pointer() {
    for key in [Some(Key::Enter), Some(space()), None] {
        let mut rt = open(three());
        if let Some(key) = key {
            support::tab_to(&mut rt, "ask/1/reject");
            support::press(&mut rt, key);
        } else {
            support::click(&mut rt, "ask/1/reject");
        }
        assert_eq!(rt.state.decisions.len(), 1);
        assert!(rt.state.decisions[0].approved.is_empty());
        assert_eq!(
            rt.state.decisions[0].rejected,
            ids(&["one", "two", "three"])
        );
    }
    for key in [Key::Enter, space()] {
        let mut rt = open(three());
        support::tab_to(&mut rt, "ask/1/approve");
        support::press(&mut rt, key);
        assert_eq!(rt.state.decisions.len(), 1);
        assert_eq!(rt.state.decisions[0].approved.len(), 2);
    }
}

/// `ACA-025`, `ACA-031`, J3.4: with nothing selected approving is disabled, and no key decides right
/// after opening.
#[test]
fn aca031_no_key_decides_without_a_focus() {
    let mut rt = open(three());
    assert!(rt.elements().iter().all(|e| !e.focused));
    for key in [Key::Enter, space(), Key::Escape] {
        support::press(&mut rt, key);
    }
    assert!(rt.state.decisions.is_empty());
    assert_eq!(rt.state.state.waiting(), Some(RequestId(1)));
    support::click(&mut rt, &include("one"));
    support::click(&mut rt, &include("three"));
    assert!(helpers::disabled(&mut rt, "ask/1/approve"));
    assert_eq!(helpers::name_of(&mut rt, "ask/1/approve"), "Approve 0 of 3");
    let at = support::rect(&rt, "ask/1/approve");
    helpers::press_at(&mut rt, at);
    assert!(rt.state.decisions.is_empty());
}

/// `ACA-031`, `ACA-032`, J4.1: a waiting list stays; the next list has the next number, and neither
/// focus nor key passes to it.
#[test]
fn aca032_a_second_list_has_to_wait() {
    let mut rt = open(three());
    assert_eq!(rt.state.state.open(notes(&[("x", "later")])), None);
    assert_eq!(rt.state.state.waiting(), Some(RequestId(1)));
    assert_eq!(rt.state.state.actions().len(), 3);
    support::tab_to(&mut rt, "ask/1/approve");
    assert_eq!(rt.state.state.withdraw(), Some(RequestId(1)));
    assert_eq!(rt.state.state.withdraw(), None);
    let next = rt.state.state.open(notes(&[("x", "later")]));
    assert_eq!(next, Some(RequestId(2)));
    support::settle(&mut rt);
    assert!(there(&rt, "ask/2/approve") && !there(&rt, "ask/1/approve"));
    support::press(&mut rt, Key::Enter);
    support::press(&mut rt, space());
    assert!(rt.state.decisions.is_empty());
    assert_eq!(rt.state.state.waiting(), Some(RequestId(2)));
}

/// `ACA-031`, J4.1: the same holds for a list that the host opens while it handles a decision.
#[test]
fn aca031_a_list_opened_while_deciding_is_not_decided() {
    let mut rt = open(three());
    rt.state.next = Some(notes(&[("x", "later")]));
    support::tab_to(&mut rt, "ask/1/approve");
    support::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.decisions.len(), 1);
    assert_eq!(rt.state.state.waiting(), Some(RequestId(2)));
    support::press(&mut rt, Key::Enter);
    support::press(&mut rt, space());
    assert_eq!(rt.state.decisions.len(), 1);
    assert_eq!(rt.state.state.waiting(), Some(RequestId(2)));
}

/// `ACA-033`, J4.2: what was drawn for the first list does nothing to the second one.
#[test]
fn aca033_a_control_of_an_old_list_does_nothing() {
    for key in ["ask/1/approve", "ask/1/reject", "ask/1/action/one/include"] {
        let mut rt = open(three());
        let (x, y) = middle(support::rect(&rt, key));
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        // The host exchanges the list before the window is drawn again.
        rt.state.state.withdraw();
        let second = notes(&[("one", "later")]);
        assert_eq!(rt.state.state.open(second), Some(RequestId(2)));
        rt.pointer_up(x, y);
        support::settle(&mut rt);
        assert!(rt.state.decisions.is_empty(), "{key}");
        assert_eq!(rt.state.state.waiting(), Some(RequestId(2)));
        assert!(rt.state.state.is_included("one"), "{key}");
    }
    let mut rt = open(three());
    support::tab_to(&mut rt, "ask/1/reject");
    rt.state.state.withdraw();
    rt.state.state.open(notes(&[("one", "later")])).unwrap();
    rt.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    support::settle(&mut rt);
    assert!(rt.state.decisions.is_empty());
}

/// `ACA-040`: a line break of a value is said in words.
#[test]
fn aca040_a_line_break_is_said() {
    let mut rt = open(notes(&[("one", "first\nsecond")]));
    assert!(support::has(&mut rt, "Words: first (new line) second"));
}

/// `ACA-034`, J5.2: without a handler every control is disabled.
#[test]
fn aca034_without_a_handler_every_control_is_disabled() {
    let mut state = host();
    state.handler = false;
    state.state.open(three()).unwrap();
    let mut rt = window(state, view, SIZE);
    for key in [
        include("one"),
        include("two"),
        include("three"),
        "ask/1/approve".to_owned(),
        "ask/1/reject".to_owned(),
    ] {
        assert!(helpers::disabled(&mut rt, &key), "{key}");
    }
}

/// `ACA-031`, J5.2: identities with `/` and `%` make no key twice.
#[test]
fn aca031_identities_make_no_key_twice() {
    let mut rt = open(notes(&[
        ("a", "1"),
        ("a/include", "2"),
        ("a%2Finclude", "3"),
    ]));
    helpers::keys_are_unique(&rt);
    support::click(&mut rt, &include("a%2Finclude"));
    assert!(!rt.state.state.is_included("a/include"));
    assert!(rt.state.state.is_included("a"));
    support::click(&mut rt, &include("a%252Finclude"));
    support::click(&mut rt, "ask/1/approve");
    assert_eq!(rt.state.decisions[0].approved[0].id(), &id("a"));
    assert_eq!(
        rt.state.decisions[0].rejected,
        ids(&["a/include", "a%2Finclude"])
    );
}

/// `ACA-014`: the debug output of a decision holds no value and no identity of the agent.
#[test]
fn aca014_a_decision_hides_its_values() {
    let mut rt = open(notes(&[("xyzzy", "plugh"), ("frotz", "gnusto")]));
    support::click(&mut rt, &include("frotz"));
    support::click(&mut rt, "ask/1/approve");
    let all = format!("{:?}", rt.state.decisions[0]);
    for word in ["xyzzy", "plugh", "frotz", "gnusto"] {
        assert!(!all.contains(word), "{all}");
    }
}

/// `ACA-042`, J5.1: with every message replaced no text of the library remains.
#[test]
fn aca042_every_text_comes_from_the_messages_or_the_host() {
    let mut state = host();
    state.messages = marked!(
        Messages::default(),
        actions,
        action_name,
        action_field,
        action_no_value,
        action_line_break,
        action_yes,
        action_no,
        action_not_given,
        action_empty,
        action_left_out,
        action_approve,
        action_reject,
        action_decided,
    );
    state.state.open(three()).unwrap();
    let mut rt = window(state, view, SIZE);
    let own = [
        "Write a note",
        "Wipe the board",
        "Take a walk",
        "This cannot be undone",
        "Words:",
        "Rows:",
        "Alone:",
        "Pace:",
        "buy milk",
        "12",
    ];
    let foreign = helpers::foreign(&mut rt, &own);
    assert!(foreign.is_empty(), "{foreign:?}");
    let _ = said(&mut rt);
    support::click(&mut rt, "ask/1/reject");
    let words = said(&mut rt);
    assert!(
        words
            .iter()
            .any(|(text, _)| text.starts_with(helpers::MARK))
    );
}
