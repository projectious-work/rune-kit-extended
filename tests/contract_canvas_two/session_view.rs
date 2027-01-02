//! Timer, voting and hidden writing in the view, `CNV-344` to `CNV-359`.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Canvas, Form, NoteReaction, Object, ReactionSign, Session, SessionChange, Tag, TimerRun,
};
use rune_kit_extended::model::export::{Delimiter, WriteOptions};
use rune_kit_extended::model::time::{Instant, Zone};
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::rune_kit::{KitEnv, KitTheme};
use rune_kit_extended::view::canvas::{CanvasCommand, CanvasPanel, CanvasState};
use rune_kit_extended::view::export::Exportable;
use rune_kit_extended::view::messages::CanvasVoteMessages;

use crate::rig::{
    App, Control, Setup, act, announced, assert_targets, canvas, controls, double_at, drawing,
    edit, fits, id, middle, note, open_with, people, press_at, said, shape, shows, spot,
    with_toolbar,
};
use crate::sessions::MINUTE;
use crate::support::{nodes, press, tab_to};

/// The time that the host gives: some day in 2026.
const NOW: i64 = 1_780_000_000_000;

fn at(millis: i64) -> Instant {
    Instant::from_millis(millis).unwrap()
}

fn words() -> CanvasVoteMessages {
    CanvasVoteMessages::default()
}

fn board() -> Canvas {
    drawing([
        note("a", "Apples", [100.0, 300.0]),
        note("b", "Bananas", [500.0, 300.0]),
        shape("s", "Square", [100.0, 700.0, 200.0, 100.0]),
    ])
}

fn start(time: bool) -> CanvasState {
    let mut state = CanvasState::new(board());
    state.set_people(people("ada"));
    if time {
        state.set_now(at(NOW));
    }
    state
}

fn panel(state: CanvasState) -> Runtime<App> {
    let mut rt = with_toolbar(state);
    edit(&mut rt, |s| s.set_panel(CanvasPanel::Session, true));
    rt
}

/// Somebody else does something in this session, and the host gives it on.
fn other(rt: &mut Runtime<App>, who: &str, f: impl Fn(&Session, &Id) -> Option<SessionChange>) {
    let change = f(rt.state.state.session(), &id(who)).expect("a change");
    let who = id(who);
    edit(rt, |s| {
        assert!(s.apply_session(&change, &who), "{change:?}")
    });
}

fn begin(rt: &mut Runtime<App>, who: &str, open: bool) {
    other(rt, who, |s, who| {
        let all = vec![id("a"), id("b")];
        let change = s.votes.begin(who, all, 3, open, None).unwrap();
        Some(SessionChange::Vote(change))
    });
}

fn vote(rt: &mut Runtime<App>, who: &str, element: &str) {
    other(rt, who, |s, who| {
        let change = s.votes.cast(who, &id(element), true, |_| true);
        change.map(SessionChange::Vote)
    });
}

/// The buttons of this kind whose name also holds these words.
fn about(rt: &Runtime<App>, template: &str, more: &str) -> Vec<Control> {
    let all = rt.elements();
    let named = |key: &str| {
        let own = all
            .iter()
            .find(|e| e.key.as_ref().is_some_and(|k| **k == *key));
        let name = own.and_then(|e| e.accessible_name.as_deref().or(e.label.as_deref()));
        name.is_some_and(|name| crate::rig::has_words(name, more))
    };
    let found = controls(rt, template).into_iter();
    found.filter(|c| named(&c.key)).collect()
}

/// `CNV-344`: a press starts 1, 3, 5, 10 or 15 minutes, and the timer pauses, goes on and stops.
#[test]
fn cnv344_the_panel_has_a_timer() {
    let words = words();
    for minutes in [1, 3, 5, 10, 15] {
        let mut rt = panel(start(true));
        let button = about(&rt, &words.start_minutes, &minutes.to_string());
        assert_eq!(button.len(), 1, "{minutes}");
        press_at(&mut rt, button[0].middle());
        let run = rt.state.state.session().timer.run();
        assert_eq!(run, TimerRun::Until(NOW + minutes * MINUTE));
    }
    let mut rt = panel(start(true));
    let five = about(&rt, &words.start_minutes, "5")[0].middle();
    press_at(&mut rt, five);
    edit(&mut rt, |s| s.set_now(at(NOW + MINUTE)));
    act(&mut rt, &words.pause);
    assert_eq!(
        rt.state.state.session().timer.run(),
        TimerRun::Paused(4 * MINUTE)
    );
    act(&mut rt, &words.go_on);
    let until = TimerRun::Until(NOW + 5 * MINUTE);
    assert_eq!(rt.state.state.session().timer.run(), until);
    act(&mut rt, &words.stop);
    assert_eq!(rt.state.state.session().timer.run(), TimerRun::Off);
    assert!(!rt.state.state.can_undo());
}

/// What shows or is read in the whole window.
fn all_words(rt: &mut Runtime<App>) -> Vec<String> {
    let mut all: Vec<String> = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.text.as_ref().map(ToString::to_string))
        .collect();
    for node in nodes(rt) {
        for part in ["name", "value", "description"] {
            all.extend(node[part].as_str().map(str::to_owned));
        }
    }
    all
}

/// `CNV-345`: the time that is left shows also without the panel. Read as minutes and seconds, 4:30.
#[test]
fn cnv345_everyone_sees_the_time_that_is_left() {
    let mut rt = with_toolbar(start(true));
    other(&mut rt, "ben", |s, who| {
        Some(SessionChange::Timer(s.timer.start(who, NOW, 5 * MINUTE)))
    });
    assert!(!rt.state.state.panel_is_open(CanvasPanel::Session));
    edit(&mut rt, |s| s.set_now(at(NOW + MINUTE / 2)));
    let all = all_words(&mut rt);
    assert!(all.iter().any(|t| t.contains("4:30")), "{all:?}");
}

/// `CNV-346`: the end of the time shows with words and is announced once.
#[test]
fn cnv346_the_end_of_the_time_is_announced_once() {
    let mut rt = with_toolbar(start(true));
    other(&mut rt, "ben", |s, who| {
        Some(SessionChange::Timer(s.timer.start(who, NOW, MINUTE)))
    });
    let up = words().time_up;
    announced(&mut rt);
    edit(&mut rt, |s| s.set_now(at(NOW + MINUTE - 1_000)));
    assert!(!announced(&mut rt).iter().any(|t| fits(&up, t)));
    let mut count = 0;
    for after in [0, 1_000, 2_000, 60_000] {
        edit(&mut rt, |s| s.set_now(at(NOW + MINUTE + after)));
        count += announced(&mut rt)
            .iter()
            .filter(|t| t.contains(&up))
            .count();
        assert!(shows(&mut rt, &up));
    }
    assert_eq!(count, 1);
}

/// `CNV-347`: without a time of the host there is no timer and no end by time.
#[test]
fn cnv347_without_a_time_there_is_no_timer() {
    let words = words();
    for time in [false, true] {
        let mut rt = panel(start(time));
        assert_eq!(!controls(&rt, &words.start_minutes).is_empty(), time);
        assert_eq!(shows(&mut rt, &words.length), time);
    }
}

/// `CNV-348`: a voting is about all notes, or about what is chosen.
#[test]
fn cnv348_a_voting_is_about_notes_or_the_choice() {
    for (chosen, wanted) in [
        (vec![], vec!["a", "b"]),
        (vec![id("b"), id("s")], vec!["b", "s"]),
    ] {
        let mut state = start(true);
        state.choose(chosen);
        let mut rt = panel(state);
        act(&mut rt, &words().start);
        let voting = rt.state.state.session().votes.voting().expect("a voting");
        let mut elements: Vec<_> = voting.elements.iter().map(ToString::to_string).collect();
        elements.sort();
        assert_eq!(elements, wanted);
        assert!((1..=99).contains(&voting.each));
        assert_eq!(voting.stamp.by, id("ada"));
    }
}

/// `CNV-349`, `CNV-353`: votes are given in the panel, also where the drawing can only be read.
#[test]
fn cnv349_cnv353_votes_are_given_in_the_panel() {
    let words = words();
    let mut state = start(true);
    state.set_read_only(true);
    let mut rt = panel(state);
    let before = canvas(&rt).clone();
    begin(&mut rt, "ben", true);
    let given = |rt: &Runtime<App>| {
        let votes = &rt.state.state.session().votes;
        votes.ballot(&id("ada")).map_or(0, |b| b.of(&id("a")))
    };
    for wanted in 1..=3 {
        let buttons = about(&rt, &words.vote, "Apples");
        let free = buttons
            .iter()
            .find(|c| !c.disabled)
            .expect("a button to vote");
        press_at(&mut rt, free.middle());
        assert_eq!(given(&rt), wanted);
    }
    // All three votes are given.
    assert!(controls(&rt, &words.vote).iter().all(|c| c.disabled));
    let back = about(&rt, &words.unvote, "Apples");
    let back = back
        .iter()
        .find(|c| !c.disabled)
        .expect("a button to take back");
    press_at(&mut rt, back.middle());
    assert_eq!(given(&rt), 2);
    assert_eq!(*canvas(&rt), before);
    assert!(!rt.state.state.can_undo());
}

/// `CNV-349`: at the element there are buttons only while it shows large enough.
#[test]
fn cnv349_votes_are_given_at_the_element() {
    let words = words();
    let mut rt = with_toolbar(start(true));
    begin(&mut rt, "ben", true);
    let button = about(&rt, &words.vote, "Apples")[0].middle();
    press_at(&mut rt, button);
    let ballot = rt.state.state.session().votes.ballot(&id("ada"));
    assert_eq!(ballot.unwrap().of(&id("a")), 1);
    edit(&mut rt, |s| {
        for _ in 0..30 {
            s.run(CanvasCommand::ZoomOut);
        }
    });
    // A note of 200 points is then smaller than a button.
    assert!(rt.state.state.scale() < 0.12, "{}", rt.state.state.scale());
    assert!(controls(&rt, &words.vote).is_empty());
}

/// How often this person is named together with more words than the name alone.
fn mentions(rt: &mut Runtime<App>, name: &str) -> usize {
    all_words(rt).iter().filter(|t| t.contains(name)).count()
}

/// `CNV-350`: everyone sees how many votes each has given, and who voted for what only where it is open.
#[test]
fn cnv350_an_open_voting_shows_who_voted_for_what() {
    let words = words();
    let mut counts = Vec::new();
    for open in [true, false] {
        let mut rt = panel(start(true));
        begin(&mut rt, "cleo", open);
        vote(&mut rt, "ben", "a");
        vote(&mut rt, "ben", "a");
        let given = said(&mut rt, &words.given);
        assert!(given.iter().any(|t| t.contains('2')), "{given:?}");
        assert!(mentions(&mut rt, "Ben Okafor") > 0);
        // The sum for everyone stands at the element only in an open voting.
        let sums = said(&mut rt, &words.all_votes);
        assert_eq!(sums.iter().any(|t| t.contains('2')), open, "{sums:?}");
        counts.push(mentions(&mut rt, "Ben Okafor"));
    }
    assert!(counts[0] > counts[1], "{counts:?}");
}

/// `CNV-351`, `CNV-352`: who started it ends the voting; the result stands by votes until it is hidden.
#[test]
fn cnv352_the_result_shows_until_it_is_hidden() {
    let words = words();
    let mut rt = panel(start(true));
    // Before the voting the names stand on the notes only.
    let notes = ["Apples", "Bananas"].map(|name| spot(&rt, name));
    act(&mut rt, &words.start);
    vote(&mut rt, "ben", "b");
    vote(&mut rt, "cleo", "b");
    vote(&mut rt, "cleo", "a");
    act(&mut rt, &words.end);
    assert!(rt.state.state.session().votes.is_ended());
    assert!(shows(&mut rt, &words.result));
    // In the panel on the side, "Bananas" with two votes stands above "Apples" with one.
    let elements = rt.elements();
    let rows = |name: &str| {
        let own = elements
            .iter()
            .filter(|e| e.text.as_deref().is_some_and(|t| t.contains(name)));
        let beside = |r: &[f32; 4]| notes.iter().all(|n| !crate::rig::overlap(*r, *n));
        own.map(|e| e.rect).filter(beside).collect::<Vec<_>>()
    };
    let (bananas, apples) = (rows("Bananas"), rows("Apples"));
    assert!(bananas.iter().any(|b| apples.iter().any(|a| b[1] < a[1])));
    // Each note shows its number. The notes are 400 points apart, so what is within 170 is at this one.
    let numbered = |rt: &Runtime<App>, at: [f32; 4], number: &str| {
        let ((x, y), by) = (middle(at), 170.0 * rt.state.state.scale());
        rt.elements().iter().any(|e| {
            let (left, top) = middle(e.rect);
            let near = (left - x).abs() <= by && (top - y).abs() <= by;
            let names = [&e.text, &e.accessible_name, &e.label];
            let mut names = names.iter().filter_map(|n| n.as_deref());
            near && names.any(|n| crate::rig::has_words(n, number))
        })
    };
    assert!(numbered(&rt, notes[0], "1") && numbered(&rt, notes[1], "2"));
    act(&mut rt, &words.close_result);
    assert!(!shows(&mut rt, &words.result));
    assert!(!numbered(&rt, notes[0], "1") && !numbered(&rt, notes[1], "2"));
}

/// `CNV-352`: the result of a secret voting names nobody.
#[test]
fn cnv352_a_secret_result_names_nobody() {
    let mut named = Vec::new();
    for open in [true, false] {
        let mut rt = panel(start(true));
        begin(&mut rt, "cleo", open);
        vote(&mut rt, "ben", "b");
        other(&mut rt, "cleo", |s, who| {
            s.votes.end(who).map(SessionChange::Vote)
        });
        let voters = said(&mut rt, &words().voter);
        named.push(voters.iter().any(|t| t.contains("Ben Okafor")));
    }
    assert_eq!(named, [true, false]);
}

/// A note of Ben, written while the notes are hidden, as Ada sees it.
fn veiled() -> Runtime<App> {
    let mut state = start(true);
    let mut secret = note("new", "Secret words", [500.0, 600.0]);
    if let Form::Object(object) = &mut secret.form
        && let Object::Note(note) = &mut **object
    {
        note.author = Some("Quentin Vale".into());
        note.tags = vec![Tag::named("hushed")];
        note.reactions = vec![NoteReaction {
            sign: ReactionSign::Idea,
            count: 4_711,
            mine: false,
        }];
    }
    state.edit(|canvas| canvas.add(secret.clone()).unwrap());
    let mut rt = with_toolbar(state);
    other(&mut rt, "ben", |s, who| {
        s.veil
            .draw(who, [id("a"), id("b")])
            .map(SessionChange::Veil)
    });
    other(&mut rt, "ben", |s, _| {
        s.veil.write([id("new")]).map(SessionChange::Veil)
    });
    rt
}

fn leaks(rt: &mut Runtime<App>) -> bool {
    let all = all_words(rt);
    let own = ["Secret words", "hushed", "Quentin Vale", "4711", "4,711"];
    all.iter().any(|t| own.iter().any(|o| t.contains(o)))
}

/// `CNV-354`, `CNV-355`: neither the drawing, a screen reader nor the contents give the text of others.
#[test]
fn cnv354_cnv355_the_notes_of_others_stay_hidden() {
    let mut rt = veiled();
    assert!(!leaks(&mut rt));
    assert!(shows(&mut rt, "Apples"), "what was there before shows");
    let element = canvas(&rt).get(&id("new")).unwrap().clone();
    assert!(rt.state.state.hides(&element));
    edit(&mut rt, |s| s.set_panel(CanvasPanel::Contents, true));
    assert!(!leaks(&mut rt));
    edit(&mut rt, |s| s.set_panel(CanvasPanel::Session, true));
    let wrote = said(&mut rt, &words().wrote);
    assert!(wrote.iter().any(|t| t.contains('1')), "{wrote:?}");
}

/// `CNV-355`: going into a hidden note does not open its text.
#[test]
fn cnv355_a_hidden_note_does_not_open() {
    let mut rt = veiled();
    // The hidden note stands 300 points below the one with the bananas.
    let (x, y) = middle(spot(&rt, "Bananas"));
    let below = (x, y + 300.0 * rt.state.state.scale());
    double_at(&mut rt, below);
    assert!(!leaks(&mut rt));
    press(&mut rt, Key::Enter);
    assert!(!leaks(&mut rt));
}

/// `CNV-355`: neither the export nor what is copied holds the text of a hidden note.
#[test]
fn cnv355_export_and_copies_hold_no_hidden_text() {
    let mut rt = veiled();
    let export = |rt: &Runtime<App>| {
        let kit = KitTheme::neutral().kit(&KitEnv::new(false));
        let sheet = rt.state.state.export_sheet(&Zone::utc(), &kit);
        sheet.map_or_else(String::new, |s| {
            s.text(Delimiter::Tsv, WriteOptions::default())
        })
    };
    let text = export(&rt);
    assert!(
        text.contains("Apples") && !text.contains("Secret words"),
        "{text}"
    );
    edit(&mut rt, |s| s.choose([id("new"), id("a")]));
    let copied = format!("{:?}", rt.state.state.copied());
    assert!(!copied.contains("Secret words") && !copied.contains("hushed"));
    other(&mut rt, "ben", |s, who| {
        s.veil.lift(who).map(SessionChange::Veil)
    });
    assert!(export(&rt).contains("Secret words"));
    assert!(format!("{:?}", rt.state.state.copied()).contains("Secret words"));
}

/// `CNV-354`, `CNV-356`: the button hides what is written from now on, and the other one shows it to all.
#[test]
fn cnv356_showing_the_notes_shows_them_to_everyone() {
    let words = words();
    let mut rt = panel(start(true));
    act(&mut rt, &words.hide);
    assert!(rt.state.state.session().veil.is_drawn());
    let change = rt.state.state.take_session_changes();
    assert!(
        change.iter().any(|c| matches!(c, SessionChange::Veil(_))) || !rt.state.events.is_empty()
    );
    let mut rt = veiled();
    edit(&mut rt, |s| s.set_panel(CanvasPanel::Session, true));
    act(&mut rt, &words.show);
    assert!(!rt.state.state.session().veil.is_drawn());
    // All of it shows, so the tests above would see what is not hidden.
    for own in ["Secret words", "hushed", "Quentin Vale", "4711"] {
        assert!(shows(&mut rt, own), "{own}");
    }
}

/// `CNV-358`: the acts work with the keys, and what others start and end is announced.
#[test]
fn cnv358_keys_and_announcements() {
    let words = words();
    let mut rt = panel(start(true));
    let one = about(&rt, &words.start_minutes, "1")[0].key.clone();
    tab_to(&mut rt, &one);
    press(&mut rt, Key::Enter);
    assert_eq!(
        rt.state.state.session().timer.run(),
        TimerRun::Until(NOW + MINUTE)
    );
    let begins = controls(&rt, &words.start)[0].key.clone();
    tab_to(&mut rt, &begins);
    press(&mut rt, Key::Enter);
    assert!(rt.state.state.session().votes.voting().is_some());
    let vote = about(&rt, &words.vote, "Apples");
    let vote = vote.iter().find(|c| !c.disabled).unwrap().key.clone();
    tab_to(&mut rt, &vote);
    press(&mut rt, Key::Enter);
    let ballot = rt.state.state.session().votes.ballot(&id("ada"));
    assert_eq!(ballot.unwrap().of(&id("a")), 1);

    let mut rt = with_toolbar(start(true));
    announced(&mut rt);
    let heard = |rt: &mut Runtime<App>, template: &str| {
        let all = announced(rt);
        assert!(all.iter().any(|t| fits(template, t)), "{template}: {all:?}");
    };
    other(&mut rt, "ben", |s, who| {
        Some(SessionChange::Timer(s.timer.start(who, NOW, 5 * MINUTE)))
    });
    assert!(!announced(&mut rt).is_empty(), "a timer started");
    other(&mut rt, "ben", |s, who| {
        s.timer.stop(who).map(SessionChange::Timer)
    });
    assert!(!announced(&mut rt).is_empty(), "a timer stopped");
    begin(&mut rt, "ben", true);
    heard(&mut rt, &words.began);
    other(&mut rt, "ben", |s, who| {
        s.votes.end(who).map(SessionChange::Vote)
    });
    assert!(!announced(&mut rt).is_empty(), "a voting ended");
    other(&mut rt, "ben", |s, who| {
        s.veil.draw(who, []).map(SessionChange::Veil)
    });
    heard(&mut rt, &words.now_hidden);
    other(&mut rt, "ben", |s, who| {
        s.veil.lift(who).map(SessionChange::Veil)
    });
    heard(&mut rt, &words.now_shown);
}

/// `CNV-358`, `CNV-359`: a finger finds targets of 44 points in a narrow window, with German texts.
#[test]
fn cnv358_cnv359_targets_and_a_narrow_window() {
    let german = CanvasVoteMessages::german();
    for dark in [false, true] {
        for theme in themes() {
            let setup = Setup {
                size: (360.0, 800.0),
                dark,
                touch: true,
                toolbar: true,
                theme: theme.with_ext(CanvasVoteMessages::german()),
            };
            let mut rt = open_with(start(true), setup);
            edit(&mut rt, |s| s.set_panel(CanvasPanel::Session, true));
            assert!(!controls(&rt, &german.start).is_empty());
            let in_panel = [&german.start, &german.start_minutes, &german.hide];
            for name in in_panel {
                for c in controls(&rt, name) {
                    assert!(c.rect[0] >= 0.0 && c.rect[0] + c.rect[2] <= 360.5, "{name}");
                    assert!(
                        c.rect[2] >= 44.0 && c.rect[3] >= 44.0,
                        "{name}: {:?}",
                        c.rect
                    );
                }
            }
            begin(&mut rt, "ben", true);
            assert_targets(&rt, |c| !c.disabled && c.role == "button");
        }
    }
}

fn themes() -> Vec<KitTheme> {
    vec![
        KitTheme::neutral(),
        #[cfg(feature = "theme-projectious")]
        rune_kit_extended::view::theme_projectious::kit_theme(
            rune_kit_extended::view::theme_projectious::AppearanceChoice::System,
        ),
    ]
}
