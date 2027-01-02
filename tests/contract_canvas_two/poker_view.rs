//! Planning poker in the panel and on the canvas, `CNV-360`, `CNV-361`, `CNV-364`, `CNV-368`, `CNV-369`.

use rune_kit_extended::model::canvas::{
    Object, PokerCard, PokerChange, PokerDeck, PokerSet, PokerSubject, write_poker,
};
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::rune_kit::KitTheme;
use rune_kit_extended::view::canvas::{CanvasCommand, CanvasEvent, CanvasPanel, CanvasState};
use rune_kit_extended::view::messages::CanvasPokerMessages;

use crate::poker::value;
use crate::rig::{
    App, CTRL, Setup, act, assert_targets, canvas, controls, drawing, edit, fits, has_words, id,
    note, object_of, open_with, people, press_at, shows, with_toolbar,
};
use crate::support::{nodes, press, press_with, type_text};

fn words() -> CanvasPokerMessages {
    CanvasPokerMessages::default()
}

fn start() -> CanvasState {
    let mut state = CanvasState::new(drawing([note("n", "Login", [700.0, 300.0])]));
    state.set_people(people("ada"));
    state
}

fn panel() -> Runtime<App> {
    let mut state = start();
    state.choose([id("n")]);
    let mut rt = with_toolbar(state);
    edit(&mut rt, |s| s.set_panel(CanvasPanel::Poker, true));
    rt
}

fn sent(rt: &Runtime<App>) -> Vec<PokerChange> {
    let all = rt.state.events.iter().filter_map(|e| match e {
        CanvasEvent::Poker(change) => Some(change.clone()),
        _ => None,
    });
    all.collect()
}

/// A change that somebody else made, as the host gives it on.
fn hears(rt: &mut Runtime<App>, who: &str, change: &PokerChange) {
    let who = id(who);
    edit(rt, |s| {
        s.apply_poker(change, &who).unwrap();
    });
}

/// Ben begins a round and chooses a card, hidden from Ada.
fn ben_begins(rt: &mut Runtime<App>) -> rune_kit_extended::model::canvas::Poker {
    let mut ben = rune_kit_extended::model::canvas::Poker::new();
    let subject = PokerSubject::new("Login").at(id("n"), None);
    let began = ben.begin(&id("ben"), subject, PokerSet::Fibonacci.deck());
    hears(rt, "ben", &began.unwrap());
    let chose = ben.choose(&id("ben"), Some(value("3"))).unwrap();
    hears(rt, "ben", &chose);
    ben
}

/// The places of the cards with this number.
fn cards(rt: &Runtime<App>, number: &str) -> Vec<(f32, f32)> {
    let all = rt.elements().into_iter().filter(|e| {
        let name = e.accessible_name.as_deref().or(e.label.as_deref());
        ["button", "radio", "option", "togglebutton", "switch"].contains(&e.role)
            && !e.disabled
            && name.is_some_and(|name| has_words(name, number))
    });
    all.map(|e| crate::rig::middle(e.target)).collect()
}

fn tag(rt: &Runtime<App>) -> Vec<String> {
    let Object::Note(note) = object_of(canvas(rt), "n") else {
        panic!("a note");
    };
    note.tags.iter().map(|t| t.name.clone()).collect()
}

/// `CNV-361`, `CNV-364`, `CNV-368`: a whole round in the panel, and the estimate is one step to undo.
#[test]
fn cnv368_a_round_from_the_title_to_the_estimate() {
    let mut rt = panel();
    act(&mut rt, &words().start);
    let round = rt.state.state.poker().round().expect("a round");
    assert_eq!(round.subject().element, Some(id("n")));
    let card = cards(&rt, "5")[0];
    press_at(&mut rt, card);
    assert_eq!(rt.state.state.poker().hand(), Some(&value("5")));
    for change in sent(&rt) {
        assert!(!matches!(change, PokerChange::Showed { .. }));
        if matches!(change, PokerChange::Chose { .. }) {
            assert!(!format!("{change:?} {}", write_poker(&change)).contains("Value"));
        }
    }
    act(&mut rt, &words().reveal);
    assert!(rt.state.state.poker().round().unwrap().is_revealed());
    let showed =
        |c: &PokerChange| matches!(c, PokerChange::Showed { card, .. } if *card == value("5"));
    assert!(sent(&rt).iter().any(showed));
    settle_on_five(&mut rt);
    let steps = rt.state.state.can_undo();
    assert!(!steps, "nothing changed on the canvas so far");
    act(&mut rt, &words().put);
    let tags = tag(&rt);
    assert!(tags.len() == 1 && tags[0].contains('5'), "{tags:?}");
    edit(&mut rt, |s| {
        s.undo();
    });
    assert!(tag(&rt).is_empty());
    assert!(!rt.state.state.can_undo());
}

/// Takes 5 as the estimate, where it is not taken already because all agree.
fn settle_on_five(rt: &mut Runtime<App>) {
    let settled = |rt: &Runtime<App>| {
        let round = rt.state.state.poker().round().unwrap();
        round.estimate() == Some(&value("5"))
    };
    if !settled(rt) {
        let all = cards(rt, "5");
        for card in all {
            if !settled(rt) {
                press_at(rt, card);
            }
        }
    }
    assert!(settled(rt), "an estimate of 5");
}

/// The name of what has the keys.
fn name(rt: &Runtime<App>) -> String {
    let all = rt.elements();
    let own = all.iter().find(|e| e.focused);
    let own = own.and_then(|e| {
        e.accessible_name
            .as_deref()
            .or(e.label.as_deref())
            .map(str::to_owned)
    });
    own.unwrap_or_default()
}

/// Goes on with Tab, and with the arrow keys within a group, until the keys belong to this one.
fn reach(rt: &mut Runtime<App>, wanted: impl Fn(&str) -> bool) {
    for _ in 0..120 {
        if wanted(&name(rt)) {
            return;
        }
        let before = name(rt);
        for _ in 0..16 {
            press(rt, Key::Right);
            let now = name(rt);
            if wanted(&now) {
                return;
            }
            if now == before {
                break;
            }
        }
        press(rt, Key::Tab);
    }
    panic!("the keys do not get there; they are at {:?}", name(rt));
}

/// `CNV-368`: the same with the keys alone.
#[test]
fn cnv368_a_round_with_the_keys_alone() {
    let words = words();
    let mut state = start();
    state.choose([id("n")]);
    let mut rt = with_toolbar(state);
    edit(&mut rt, |s| {
        s.choose([]);
        s.set_panel(CanvasPanel::Poker, true);
    });
    press(&mut rt, Key::Tab);
    reach(&mut rt, |n| fits(&words.subject, n));
    press_with(&mut rt, Key::Command('a'), CTRL);
    type_text(&mut rt, "Logout");
    reach(&mut rt, |n| fits(&words.start, n));
    press(&mut rt, Key::Enter);
    let round = rt.state.state.poker().round().expect("a round");
    assert_eq!(round.subject().title, "Logout");
    reach(&mut rt, |n| has_words(n, "5"));
    if rt.state.state.poker().hand() != Some(&value("5")) {
        press(&mut rt, Key::Enter);
    }
    assert_eq!(rt.state.state.poker().hand(), Some(&value("5")));
    reach(&mut rt, |n| fits(&words.reveal, n));
    press(&mut rt, Key::Enter);
    let round = rt.state.state.poker().round().unwrap();
    assert!(round.is_revealed());
    if round.estimate().is_none() {
        reach(&mut rt, |n| has_words(n, "5"));
        press(&mut rt, Key::Enter);
    }
    let round = rt.state.state.poker().round().unwrap();
    assert_eq!(round.estimate(), Some(&value("5")));
}

/// `CNV-360`, `CNV-369`: the panel offers the four decks, and an own one; what is wrong with own cards is said.
#[test]
fn cnv369_the_panel_says_why_own_cards_cannot_be_used() {
    let words = words();
    let mut rt = panel();
    let sets = [
        &words.set_fibonacci,
        &words.set_rounded,
        &words.set_shirts,
        &words.set_doubled,
    ];
    if sets.iter().any(|name| !shows(&mut rt, name)) {
        open_decks(&mut rt);
    }
    for name in sets {
        assert!(shows(&mut rt, name), "{name}");
    }
    act(&mut rt, &words.set_own);
    let all = rt.elements();
    let field = all
        .iter()
        .filter(|e| e.role == "textbox")
        .find(|e| {
            let name = e.accessible_name.as_deref().or(e.label.as_deref());
            name.is_some_and(|n| fits(&words.own, n))
        })
        .map(|e| crate::rig::middle(e.rect))
        .expect("a field for own cards");
    press_at(&mut rt, field);
    press_with(&mut rt, Key::Command('a'), CTRL);
    // One card only, where at least two are needed.
    type_text(&mut rt, "lonely");
    assert!(PokerDeck::read("lonely").is_err());
    if let Some(start) = controls(&rt, &words.start).iter().find(|c| !c.disabled) {
        press_at(&mut rt, start.middle());
    }
    assert!(rt.state.state.poker().round().is_none());
    let wrong = nodes(&mut rt).iter().any(|n| {
        let parts = [&n["name"], &n["value"], &n["description"]];
        parts.iter().filter_map(|p| p.as_str()).any(|t| {
            fits(&words.own_wrong, t) || t.contains(&words.own_wrong) || fits(&words.own_empty, t)
        })
    });
    assert!(wrong, "the panel says what is wrong");
}

/// Opens the choice of the deck, which shows the deck that is chosen now.
fn open_decks(rt: &mut Runtime<App>) {
    let all = rt.elements();
    let found = all.iter().find(|e| {
        let name = e.accessible_name.as_deref().or(e.label.as_deref());
        ["combobox", "button"].contains(&e.role) && name.is_some_and(|n| n.contains(&words().cards))
    });
    let at = crate::rig::middle(found.expect("a choice of the deck").rect);
    press_at(rt, at);
}

/// `CNV-369`: the panel shows who has chosen, and after that the lowest and the highest estimate.
#[test]
fn cnv369_the_panel_shows_who_has_chosen() {
    let words = words();
    let mut rt = panel();
    let mut ben = ben_begins(&mut rt);
    let has = |rt: &mut Runtime<App>, what: &str| {
        let all = nodes(rt);
        all.iter().any(|n| {
            let parts = [&n["name"], &n["value"], &n["description"]];
            let text: Vec<_> = parts.iter().filter_map(|p| p.as_str()).collect();
            text.join(" ").contains(what)
        }) || !crate::rig::spots(rt, what).is_empty()
    };
    assert!(has(&mut rt, "Ben Okafor") && has(&mut rt, &words.ready));
    let card = cards(&rt, "8")[0];
    press_at(&mut rt, card);
    act(&mut rt, &words.reveal);
    let revealed = sent(&rt);
    let mut shown = Vec::new();
    for change in &revealed {
        // What Ben knows already may be refused or do nothing.
        if let Ok(Some(answer)) = ben.apply(change, &id("ada"), &id("ben")) {
            shown.push(answer);
        }
    }
    for change in shown {
        hears(&mut rt, "ben", &change);
    }
    let summary = rt.state.state.poker().round().unwrap().summary();
    assert_eq!(summary.ends, Some([value("3"), value("8")]));
    assert!(has(&mut rt, &words.lowest) && has(&mut rt, &words.highest));
}

/// `CNV-369`: with the panel closed, the canvas asks once whether the user joins.
#[test]
fn cnv369_the_canvas_asks_once() {
    let words = words();
    for joins in [true, false] {
        let mut rt = with_toolbar(start());
        let ben = ben_begins(&mut rt);
        assert_eq!(controls(&rt, &words.join).len(), 1);
        act(&mut rt, if joins { &words.join } else { &words.decline });
        assert_eq!(rt.state.state.panel_is_open(CanvasPanel::Poker), joins);
        edit(&mut rt, |s| s.set_panel(CanvasPanel::Poker, false));
        let whole = ben.whole();
        edit(&mut rt, |s| {
            s.catch_up_poker(&whole).unwrap();
        });
        assert!(controls(&rt, &words.join).is_empty(), "it asks only once");
    }
    // Nobody is asked about the own round.
    let mut rt = panel();
    act(&mut rt, &words.start);
    edit(&mut rt, |s| s.set_panel(CanvasPanel::Poker, false));
    assert!(controls(&rt, &words.join).is_empty());
}

/// `CNV-369`: targets of 44 points on touch.
#[test]
fn cnv369_targets_for_fingers() {
    let setup = Setup {
        size: (360.0, 800.0),
        touch: true,
        toolbar: true,
        theme: KitTheme::neutral(),
        ..Setup::default()
    };
    let mut rt = open_with(start(), setup);
    edit(&mut rt, |s| s.set_panel(CanvasPanel::Poker, true));
    assert_targets(&rt, |c| !c.disabled);
    ben_begins(&mut rt);
    assert!(!cards(&rt, "5").is_empty());
    assert_targets(&rt, |c| !c.disabled);
}

/// `CNV-360`: the cards for "I cannot tell" and for a pause can be chosen as well, and taken back.
#[test]
fn cnv360_cards_without_a_number_can_be_chosen() {
    let words = words();
    let mut rt = panel();
    ben_begins(&mut rt);
    for (name, card) in [
        (&words.unsure, PokerCard::Unsure),
        (&words.pause, PokerCard::Pause),
    ] {
        act(&mut rt, name);
        assert_eq!(rt.state.state.poker().hand(), Some(&card));
    }
    assert!(!rt.state.state.can(CanvasCommand::Undo), "no step to undo");
}
