//! Conversations on the canvas, `CNV-310` to `CNV-319`.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Canvas, RemarkAct, RemarkChange, RemarkNote, RemarkSpot, Remarks, read_remarks, rotate,
    write_remarks,
};
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::canvas::{
    CanvasCommand, CanvasEvent, CanvasPanel, CanvasState, CanvasTool,
};
use rune_kit_extended::view::messages::{CanvasRemarkMessages, CommentMessages};

use crate::rig::{
    App, CTRL, SHIFT, Setup, canvas, close, controls, drag, drawing, edit, fits, id, open_with,
    people, place, press_at, shape, shows, spots, with_toolbar,
};
use crate::support::{focused, nodes, press, press_with, settle, tab_to, type_text};

fn words_of(own: &str, text: &str) -> RemarkNote {
    RemarkNote {
        id: id(own),
        name: "Name".into(),
        text: text.into(),
        when: None,
    }
}

fn begin(thread: &str, at: [f32; 2], text: &str) -> RemarkAct {
    let note = words_of(&format!("{thread}-0"), text);
    RemarkAct::Begin(id(thread), RemarkSpot::free(at), note)
}

fn answer(thread: &str, own: &str, text: &str) -> RemarkAct {
    RemarkAct::Answer(id(thread), words_of(own, text))
}

/// Does something in these conversations and gives it as the value for the others.
fn act(remarks: &mut Remarks, by: &str, act: RemarkAct) -> (Id, RemarkChange) {
    let change = remarks.change(act);
    assert!(remarks.apply(&change, &id(by)).unwrap(), "{change:?}");
    (id(by), change)
}

fn texts(remarks: &Remarks, thread: &str) -> Vec<String> {
    let thread = remarks.get(&id(thread));
    let all = thread.map_or(&[][..], |t| t.notes());
    all.iter().map(|r| r.note.text.clone()).collect()
}

/// What can be seen of all conversations, without the order in which they came.
fn seen(remarks: &Remarks) -> Vec<String> {
    let all = remarks.threads().iter();
    let mut all: Vec<String> = all
        .map(|t| {
            let notes: Vec<_> = t
                .notes()
                .iter()
                .map(|n| (n.author.clone(), n.note.text.clone(), n.is_edited()))
                .collect();
            format!(
                "{:?} {} {:?} {notes:?}",
                t.id(),
                t.is_resolved(),
                t.spot().at
            )
        })
        .collect();
    all.sort();
    all
}

fn history() -> (Remarks, Vec<(Id, RemarkChange)>) {
    let mut own = Remarks::new();
    let log = vec![
        act(&mut own, "ada", begin("t1", [10.0, 10.0], "first")),
        act(&mut own, "ben", answer("t1", "t1-1", "second")),
        act(&mut own, "ada", begin("t2", [50.0, 50.0], "other")),
        act(
            &mut own,
            "ben",
            RemarkAct::Rewrite(id("t1"), id("t1-1"), "changed".into()),
        ),
        act(&mut own, "cleo", RemarkAct::Resolve(id("t1"), true)),
        act(
            &mut own,
            "ada",
            RemarkAct::Move(id("t2"), RemarkSpot::free([70.0, 80.0])),
        ),
        act(&mut own, "cleo", answer("t2", "t2-1", "gone soon")),
        act(&mut own, "cleo", RemarkAct::Remove(id("t2"), id("t2-1"))),
    ];
    (own, log)
}

/// `CNV-310`: the same changes give the same conversations, in any order and however often.
#[test]
fn cnv310_any_order_gives_the_same_conversations() {
    let (own, log) = history();
    assert_eq!(texts(&own, "t1"), ["first", "changed"]);
    assert_eq!(texts(&own, "t2"), ["other"]);
    for turn in 0..log.len() {
        let mut mixed = log.clone();
        mixed.rotate_left(turn);
        let backwards: Vec<_> = mixed.iter().rev().cloned().collect();
        for order in [mixed, backwards] {
            let mut other = Remarks::new();
            for (by, change) in order.iter().chain(&order) {
                other.apply(change, by).unwrap();
            }
            assert_eq!(seen(&other), seen(&own), "{turn}");
        }
    }
}

/// `CNV-310`: a change comes from whom the host names.
#[test]
fn cnv310_a_change_comes_from_whom_the_host_says() {
    let mut own = Remarks::new();
    act(&mut own, "ada", begin("t", [0.0, 0.0], "hers"));
    let mut false_name = words_of("t-1", "mine");
    false_name.name = "Ada Lind".into();
    act(&mut own, "ben", RemarkAct::Answer(id("t"), false_name));
    let notes = own.get(&id("t")).unwrap().notes();
    assert_eq!(notes[1].author, id("ben"));
}

/// `CNV-311`: only the own comments can be changed and removed.
#[test]
fn cnv311_only_the_author_changes_a_comment() {
    let (own, _) = history();
    for what in [
        RemarkAct::Rewrite(id("t1"), id("t1-0"), "false".into()),
        RemarkAct::Remove(id("t1"), id("t1-0")),
    ] {
        let mut other = own.clone();
        let change = other.change(what);
        assert!(!matches!(other.apply(&change, &id("ben")), Ok(true)));
        assert_eq!(seen(&other), seen(&own));
        assert!(matches!(other.apply(&change, &id("ada")), Ok(true)));
    }
}

/// `CNV-311`: without its first comment a conversation is gone, and a late change does not bring it back.
#[test]
fn cnv311_what_was_removed_does_not_come_back() {
    let mut own = Remarks::new();
    let first = act(&mut own, "ada", begin("t", [0.0, 0.0], "first"));
    let mut elsewhere = own.clone();
    let late = act(&mut elsewhere, "ben", answer("t", "t-1", "late"));
    act(&mut own, "ada", RemarkAct::Remove(id("t"), id("t-0")));
    assert!(own.get(&id("t")).is_none() && own.threads().is_empty());
    for (by, change) in [&late, &first] {
        own.apply(change, by).unwrap();
        assert!(own.threads().is_empty());
    }
}

/// `CNV-312`: a conversation goes along with its element, and stays where it was when that is removed.
#[test]
fn cnv312_a_conversation_goes_along_with_its_element() {
    let mut canvas = drawing([shape("a", "", [100.0, 100.0, 200.0, 100.0])]);
    let element = canvas.get(&id("a")).unwrap().clone();
    let mut own = Remarks::new();
    // A quarter from the left and at half the height: 150, 150.
    let spot = RemarkSpot::on(&element, [150.0, 150.0]);
    act(
        &mut own,
        "ada",
        RemarkAct::Begin(id("t"), spot, words_of("t-0", "here")),
    );
    let is_at = |canvas: &Canvas, own: &Remarks, wanted: [f32; 2]| {
        let place = own.places(canvas)[0];
        let fine = close(place[0], wanted[0], 0.5) && close(place[1], wanted[1], 0.5);
        assert!(fine, "{place:?} instead of {wanted:?}");
    };
    is_at(&canvas, &own, [150.0, 150.0]);
    canvas.change(&[id("a")], |e| e.area = [300.0, 0.0, 200.0, 100.0]);
    is_at(&canvas, &own, [350.0, 50.0]);
    canvas.change(&[id("a")], |e| e.area = [300.0, 0.0, 400.0, 200.0]);
    is_at(&canvas, &own, [400.0, 100.0]);
    // A half turn around the middle 500, 100 leads from 400 to 600.
    rotate(
        &mut canvas,
        &[id("a")],
        [500.0, 100.0],
        std::f32::consts::PI,
    );
    is_at(&canvas, &own, [600.0, 100.0]);
    let before = canvas.clone();
    canvas.remove(&[id("a")]);
    own.let_go(&before, &canvas);
    is_at(&canvas, &own, [600.0, 100.0]);
    own.let_go(&canvas, &before);
    let mut back = before.clone();
    back.change(&[id("a")], |e| e.area[1] += 50.0);
    is_at(&back, &own, [600.0, 150.0]);
}

/// `CNV-313`: conversations come back from their text, and all that is known is taken in as a whole.
#[test]
fn cnv313_conversations_are_written_and_read() {
    let (own, log) = history();
    let text = write_remarks(&log);
    assert_eq!(read_remarks(&text).unwrap(), log);
    assert!(read_remarks(&text[..text.len() / 2]).is_err());
    assert!(read_remarks("no such thing").is_err());
    let mut other = Remarks::new();
    let all = read_remarks(&write_remarks(&own.log())).unwrap();
    assert!(other.catch_up(&all).unwrap());
    assert_eq!(seen(&other), seen(&own));
    assert!(!other.catch_up(&all).unwrap(), "nothing new");
    // As a whole: with one part that is refused, nothing is taken.
    let mut broken = all;
    let bad = own.change(begin("bad", [f32::NAN, 0.0], "x"));
    broken.push((id("ada"), bad));
    let mut third = Remarks::new();
    assert!(third.catch_up(&broken).is_err());
    assert!(third.is_empty());
}

/// `CNV-314`: what is beyond a limit is refused, and the conversations stay.
#[test]
fn cnv314_a_change_beyond_a_limit_is_refused() {
    let mut own = Remarks::new();
    act(
        &mut own,
        "ada",
        begin("t", [1_000_000.0, 0.0], &"x".repeat(10_000)),
    );
    let before = seen(&own);
    let mut named = words_of("n", "x");
    named.name = "n".repeat(201);
    for what in [
        begin("a", [0.0, 0.0], &"x".repeat(10_001)),
        begin("a", [1_000_001.0, 0.0], "x"),
        begin("a", [0.0, f32::INFINITY], "x"),
        answer("t", "n", &"x".repeat(10_001)),
        RemarkAct::Answer(id("t"), named.clone()),
        RemarkAct::Rewrite(id("t"), id("t-0"), "x".repeat(10_001)),
        RemarkAct::Move(id("t"), RemarkSpot::free([f32::NAN, 0.0])),
    ] {
        let change = own.change(what);
        assert!(own.apply(&change, &id("ada")).is_err(), "{change:?}");
        assert_eq!(seen(&own), before);
    }
    named.name = "n".repeat(200);
    act(&mut own, "ada", RemarkAct::Answer(id("t"), named));
    for n in 2..200 {
        act(&mut own, "ben", answer("t", &format!("t-{n}"), "x"));
    }
    // The first comment and 199 answers are 200.
    assert_eq!(texts(&own, "t").len(), 200);
    let change = own.change(answer("t", "more", "x"));
    assert!(own.apply(&change, &id("ben")).is_err());
    assert_eq!(texts(&own, "t").len(), 200);
}

/// `CNV-314`: at most 2,000 conversations.
#[test]
fn cnv314_there_are_at_most_2000_conversations() {
    let mut own = Remarks::new();
    for n in 0..2_000 {
        act(&mut own, "ada", begin(&format!("t{n}"), [0.0, 0.0], "x"));
    }
    let change = own.change(begin("more", [0.0, 0.0], "x"));
    assert!(own.apply(&change, &id("ada")).is_err());
    assert_eq!(own.threads().len(), 2_000);
}

fn start() -> CanvasState {
    let canvas = drawing([shape("a", "Apple", [400.0, 300.0, 200.0, 100.0])]);
    let mut state = CanvasState::new(canvas);
    state.set_people(people("ada"));
    state
}

fn said(rt: &Runtime<App>) -> Vec<RemarkChange> {
    let all = rt.state.events.iter().filter_map(|e| match e {
        CanvasEvent::Remarked(change) => Some(change.clone()),
        _ => None,
    });
    all.collect()
}

fn in_a_field(rt: &mut Runtime<App>) -> bool {
    let own = focused(rt);
    let all = rt.elements();
    let found = all.iter().find(|e| e.focused);
    found.is_some_and(|e| ["textbox", "searchbox", "combobox"].contains(&e.role)) && !own.is_empty()
}

/// Sends what is in the field, as the contract of the comments says (`COM-051`).
fn send(rt: &mut Runtime<App>) {
    press_with(rt, Key::Enter, CTRL);
}

/// `CNV-315`: C and a press begin a conversation, whose field has the keys; it is no change of the drawing.
#[test]
fn cnv315_a_conversation_begins_with_a_key_and_a_press() {
    let mut rt = with_toolbar(start());
    press_at(&mut rt, (900.0, 800.0));
    let before = canvas(&rt).clone();
    press(&mut rt, Key::Text("c".into()));
    assert_eq!(rt.state.state.tool(), CanvasTool::Comment);
    press_at(&mut rt, (800.0, 700.0));
    assert!(in_a_field(&mut rt));
    type_text(&mut rt, "Hello");
    send(&mut rt);
    let all = said(&rt);
    assert_eq!(all.len(), 1);
    let RemarkAct::Begin(_, _, note) = &all[0].act else {
        panic!("{:?}", all[0]);
    };
    assert_eq!(note.text, "Hello");
    assert_eq!(rt.state.state.remarks().threads().len(), 1);
    assert_eq!(*canvas(&rt), before);
    assert!(!rt.state.state.can_undo());
    assert!(
        !rt.state
            .events
            .iter()
            .any(|e| matches!(e, CanvasEvent::Changed))
    );
}

/// `CNV-315`: with the tool, Enter begins in the middle of the view; C with a choice is about that.
#[test]
fn cnv315_a_conversation_begins_without_the_pointer() {
    let mut rt = open_with(start(), Setup::default());
    press_at(&mut rt, (1_100.0, 850.0));
    press(&mut rt, Key::Text("c".into()));
    press(&mut rt, Key::Enter);
    assert!(in_a_field(&mut rt));
    let shown = rt.state.state.spot().shown;
    let middle = [shown[0] + shown[2] / 2.0, shown[1] + shown[3] / 2.0];
    type_text(&mut rt, "Middle");
    send(&mut rt);
    let at = rt.state.state.remarks().places(canvas(&rt))[0];
    assert!(
        close(at[0], middle[0], 2.0) && close(at[1], middle[1], 2.0),
        "{at:?} {middle:?}"
    );
    let mut rt = open_with(start(), Setup::default());
    let at = place(&rt, [430.0, 320.0]);
    press_at(&mut rt, at);
    assert_eq!(rt.state.state.chosen(), [id("a")]);
    press(&mut rt, Key::Text("c".into()));
    assert!(in_a_field(&mut rt));
    type_text(&mut rt, "About it");
    send(&mut rt);
    let thread = &rt.state.state.remarks().threads()[0];
    assert_eq!(thread.spot().on.as_ref().map(|on| &on.0), Some(&id("a")));
}

fn talk(state: &mut CanvasState, thread: &str, by: &str, at: [f32; 2], text: &str) {
    let change = state.remarks().change(begin(thread, at, text));
    assert!(state.apply_remark(&change, &id(by)).unwrap());
}

/// `CNV-316`: the panel lists the conversations, open, resolved or all.
#[test]
fn cnv316_the_panel_lists_the_conversations() {
    let mut state = start();
    talk(&mut state, "t1", "ben", [300.0, 200.0], "Question one");
    talk(&mut state, "t2", "cleo", [700.0, 600.0], "Settled two");
    let done = state.remarks().change(RemarkAct::Resolve(id("t2"), true));
    state.apply_remark(&done, &id("cleo")).unwrap();
    let mut rt = with_toolbar(state);
    edit(&mut rt, |s| s.set_panel(CanvasPanel::Remarks, true));
    let words = CommentMessages::default();
    let lists = |rt: &Runtime<App>, text: &str| !spots(rt, text).is_empty();
    assert!(lists(&rt, "Question one") && !lists(&rt, "Settled two"));
    for (filter, one, two) in [(&words.resolved, false, true), (&words.all, true, true)] {
        if controls(&rt, filter).is_empty() {
            crate::rig::act(&mut rt, &words.filter);
        }
        crate::rig::act(&mut rt, filter);
        assert_eq!(lists(&rt, "Question one"), one, "{filter}");
        assert_eq!(lists(&rt, "Settled two"), two, "{filter}");
    }
}

fn marks(rt: &Runtime<App>) -> Vec<crate::rig::Control> {
    controls(rt, &CanvasRemarkMessages::default().mark)
}

/// `CNV-317`: a mark keeps its size at every scale and is large enough for a finger.
#[test]
fn cnv317_a_mark_has_the_same_size_at_every_scale() {
    let mut state = start();
    talk(&mut state, "t1", "ben", [300.0, 200.0], "One");
    let setup = Setup {
        touch: true,
        ..Setup::default()
    };
    let mut rt = open_with(state, setup);
    let before = marks(&rt)[0].rect;
    assert!(before[2] >= 44.0 && before[3] >= 44.0, "{before:?}");
    edit(&mut rt, |s| {
        s.run(CanvasCommand::ZoomOut);
        s.run(CanvasCommand::ZoomOut);
    });
    let after = marks(&rt)[0].rect;
    assert!(close(before[2], after[2], 0.5) && close(before[3], after[3], 0.5));
}

/// `CNV-317`: a press opens the conversation, a drag and the arrow keys move its mark.
#[test]
fn cnv317_a_mark_opens_and_moves() {
    let mut state = start();
    talk(&mut state, "t1", "ada", [300.0, 200.0], "Only here");
    let mut rt = open_with(state, Setup::default());
    let at = |rt: &Runtime<App>| rt.state.state.remarks().places(canvas(rt))[0];
    let from = marks(&rt)[0].middle();
    drag(&mut rt, from, (from.0 + 100.0, from.1 + 50.0));
    let scale = rt.state.state.scale();
    let now = at(&rt);
    assert!(
        close(now[0], 300.0 + 100.0 / scale, 4.0) && close(now[1], 200.0 + 50.0 / scale, 4.0),
        "{now:?}"
    );
    assert!(matches!(
        said(&rt).last().map(|c| &c.act),
        Some(RemarkAct::Move(..))
    ));
    let from = marks(&rt)[0].middle();
    press_at(&mut rt, from);
    assert!(shows(&mut rt, "Only here"), "the conversation is open");
}

/// `CNV-317`: Enter opens the conversation of a mark, the arrow keys move it.
#[test]
fn cnv317_a_mark_works_with_the_keys() {
    let mut state = start();
    talk(&mut state, "t1", "ada", [300.0, 200.0], "Only here");
    let mut rt = open_with(state, Setup::default());
    let mark = marks(&rt)[0].key.clone();
    tab_to(&mut rt, &mark);
    press(&mut rt, Key::Right);
    let now = rt.state.state.remarks().places(canvas(&rt))[0];
    assert!(now[0] > 300.0 && close(now[1], 200.0, 0.5), "{now:?}");
    press(&mut rt, Key::Enter);
    assert!(shows(&mut rt, "Only here"));
}

/// `CNV-318`: marks that would cover each other are one with their number; a press takes them apart.
#[test]
fn cnv318_marks_in_one_place_stand_as_one() {
    let mut state = start();
    for (n, x) in [300.0, 304.0, 308.0].into_iter().enumerate() {
        talk(&mut state, &format!("t{n}"), "ben", [x, 200.0], "x");
    }
    let mut rt = open_with(state, Setup::default());
    let many = CanvasRemarkMessages::default().marks;
    let one = controls(&rt, &many);
    assert_eq!(one.len(), 1);
    let all = nodes(&mut rt);
    let named = all.iter().filter_map(|n| n["name"].as_str());
    assert!(named.into_iter().any(|t| fits(&many, t) && t.contains('3')));
    let scale = rt.state.state.scale();
    press_at(&mut rt, one[0].middle());
    settle(&mut rt);
    assert!(rt.state.state.scale() > scale);
    assert!(controls(&rt, &many).is_empty());
    assert_eq!(marks(&rt).len(), 3);
}

/// `CNV-319`: Shift+C hides the marks; who can only look may comment, unless the conversations are closed.
#[test]
fn cnv319_marks_hide_and_readers_may_comment() {
    let mut state = start();
    talk(&mut state, "t1", "ben", [300.0, 200.0], "One");
    let mut rt = open_with(state, Setup::default());
    assert_eq!(marks(&rt).len(), 1);
    press_at(&mut rt, (1_100.0, 850.0));
    press_with(&mut rt, Key::Text("C".into()), SHIFT);
    assert!(marks(&rt).is_empty());
    press_with(&mut rt, Key::Text("C".into()), SHIFT);
    assert_eq!(marks(&rt).len(), 1);
    let mut state = start();
    state.set_read_only(true);
    state.choose([id("a")]);
    assert!(state.can(CanvasCommand::Comment));
    state.set_remarks_closed(true);
    assert!(!state.can(CanvasCommand::Comment));
    // Nobody is named as the user.
    let mut state = CanvasState::new(drawing([shape("a", "", [0.0, 0.0, 50.0, 50.0])]));
    state.choose([id("a")]);
    assert!(!state.can(CanvasCommand::Comment));
}

/// `CNV-312`: a conversation whose element was removed says so.
#[test]
fn cnv312_a_conversation_says_that_its_element_is_gone() {
    let mut state = start();
    let element = state.canvas().get(&id("a")).unwrap().clone();
    let spot = RemarkSpot::on(&element, [450.0, 350.0]);
    let change = state.remarks().change(RemarkAct::Begin(
        id("t"),
        spot,
        words_of("t-0", "About the apple"),
    ));
    state.apply_remark(&change, &id("ben")).unwrap();
    let mut rt = with_toolbar(state);
    edit(&mut rt, |s| s.set_panel(CanvasPanel::Remarks, true));
    let gone = CanvasRemarkMessages::default().gone;
    assert!(!shows(&mut rt, &gone));
    edit(&mut rt, |s| {
        s.choose([id("a")]);
        s.run(CanvasCommand::Remove);
    });
    assert!(canvas(&rt).get(&id("a")).is_none());
    assert!(shows(&mut rt, &gone));
    edit(&mut rt, |s| {
        s.undo();
    });
    assert!(!shows(&mut rt, &gone));
}

/// Opens the panel with one open conversation of Ben and a resolved one of Cleo.
fn with_panel() -> Runtime<App> {
    let mut state = start();
    talk(&mut state, "t1", "ben", [300.0, 200.0], "Question one");
    talk(&mut state, "t2", "cleo", [700.0, 600.0], "Settled two");
    let done = state.remarks().change(RemarkAct::Resolve(id("t2"), true));
    state.apply_remark(&done, &id("cleo")).unwrap();
    let mut rt = with_toolbar(state);
    edit(&mut rt, |s| s.set_panel(CanvasPanel::Remarks, true));
    rt
}

/// `CNV-316`: the marks on the drawing are those of the list.
#[test]
fn cnv316_the_marks_are_those_of_the_list() {
    let words = CommentMessages::default();
    let mut rt = with_panel();
    assert_eq!(marks(&rt).len(), 1);
    let open = marks(&rt)[0].rect;
    for (filter, count) in [(&words.resolved, 1), (&words.all, 2)] {
        if controls(&rt, filter).is_empty() {
            crate::rig::act(&mut rt, &words.filter);
        }
        crate::rig::act(&mut rt, filter);
        let all = marks(&rt);
        assert_eq!(all.len(), count, "{filter}");
        let has_open = all.iter().any(|m| m.rect == open);
        assert_eq!(has_open, count == 2, "{filter}");
    }
}

/// Presses what has this name in the panel, after opening the conversation where that is needed.
fn in_thread(rt: &mut Runtime<App>, name: &str) {
    if controls(rt, name).is_empty() {
        let at = crate::rig::middle(crate::rig::spot(rt, "Question one"));
        press_at(rt, at);
    }
    crate::rig::act(rt, name);
}

/// `CNV-316`: a conversation is answered and resolved in the panel, as in the comments of documents.
#[test]
fn cnv316_the_panel_answers_and_resolves() {
    let words = CommentMessages::default();
    let mut rt = with_panel();
    in_thread(&mut rt, &words.reply);
    if !in_a_field(&mut rt) {
        crate::rig::act(&mut rt, &words.reply);
    }
    type_text(&mut rt, "An answer");
    send(&mut rt);
    let notes = |rt: &Runtime<App>| -> Vec<String> {
        let thread = rt.state.state.remarks().get(&id("t1")).unwrap();
        thread.notes().iter().map(|n| n.note.text.clone()).collect()
    };
    assert_eq!(notes(&rt), ["Question one", "An answer"]);
    in_thread(&mut rt, &words.resolve);
    let thread = rt.state.state.remarks().get(&id("t1")).unwrap();
    assert!(thread.is_resolved());
    let acts: Vec<_> = said(&rt).into_iter().map(|c| c.act).collect();
    assert!(
        matches!(
            acts[..],
            [RemarkAct::Answer(..), RemarkAct::Resolve(_, true)]
        ),
        "{acts:?}"
    );
}

/// `CNV-317`: the mark has the letters of who began the conversation.
#[test]
fn cnv317_a_mark_has_the_letters_of_its_person() {
    for (who, letter, both) in [("ben", "B", "BO"), ("cleo", "C", "CM")] {
        let mut state = start();
        talk(&mut state, "t1", who, [300.0, 200.0], "One");
        let rt = open_with(state, Setup::default());
        let mark = marks(&rt)[0].rect;
        let all = rt.elements();
        let found = all.iter().any(|e| {
            let text = e.text.as_deref().map(str::trim);
            let inside = crate::rig::overlap(e.rect, mark);
            inside && text.is_some_and(|t| t == letter || t == both)
        });
        assert!(found, "{who}");
    }
}

/// `CNV-316`: the own words are changed and removed in the panel, the latter after a question (`COM-012`).
#[test]
fn cnv316_the_panel_changes_and_removes() {
    let words = CommentMessages::default();
    let mut state = start();
    talk(&mut state, "t1", "ada", [300.0, 200.0], "Question one");
    let mut rt = with_toolbar(state);
    edit(&mut rt, |s| s.set_panel(CanvasPanel::Remarks, true));
    in_thread(&mut rt, &words.edit);
    assert!(in_a_field(&mut rt));
    press_with(&mut rt, Key::Command('a'), CTRL);
    type_text(&mut rt, "Other words");
    send(&mut rt);
    let thread = rt.state.state.remarks().get(&id("t1")).unwrap();
    assert_eq!(thread.notes()[0].note.text, "Other words");
    if controls(&rt, &words.delete).is_empty() {
        let at = crate::rig::middle(crate::rig::spot(&rt, "Other words"));
        press_at(&mut rt, at);
    }
    let before: Vec<[f32; 4]> = controls(&rt, &words.delete)
        .iter()
        .map(|c| c.rect)
        .collect();
    crate::rig::act(&mut rt, &words.delete);
    let there = |rt: &Runtime<App>| rt.state.state.remarks().get(&id("t1")).is_some();
    assert!(there(&rt), "first there is a question");
    assert!(shows(&mut rt, &words.delete_all_question));
    // The answer has the same name, at another place or at the same one.
    let all = controls(&rt, &words.delete);
    let answer = all.iter().find(|c| !before.contains(&c.rect));
    let answer = answer.or(all.first()).expect("an answer").middle();
    press_at(&mut rt, answer);
    assert!(!there(&rt));
}
