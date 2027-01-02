//! Drawing together, `CNV-304` to `CNV-309`: what a user sees of the others.

use rune_kit_extended::model::base::{Id, Sent};
use rune_kit_extended::model::canvas::{Canvas, CanvasChange, CanvasSpot};
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::rune_kit::KitTheme;
use rune_kit_extended::view::canvas::{CanvasCommand, CanvasEvent, CanvasState};
use rune_kit_extended::view::messages::CanvasPresenceMessages;

use crate::rig::{
    App, Setup, act, assert_targets, canvas, close, controls, drawing, edit, has_words, hold,
    holds, id, middle, note, note_list, open_with, people, place, press_at, said, shape, spots,
    with_toolbar,
};
use crate::support::{nodes, press, settle, type_text};

fn words() -> CanvasPresenceMessages {
    CanvasPresenceMessages::default()
}

fn start() -> Canvas {
    drawing([
        shape("a", "Apple", [200.0, 200.0, 160.0, 100.0]),
        shape("b", "Berry", [600.0, 200.0, 160.0, 100.0]),
        shape("c", "Cedar", [200.0, 600.0, 160.0, 100.0]),
    ])
}

fn shared(canvas: Canvas) -> CanvasState {
    let mut state = CanvasState::new(canvas);
    state.share(id("one"));
    state.set_people(people("ada"));
    state
}

/// A window without a toolbar that shares its drawing with another one.
fn two() -> (Runtime<App>, CanvasState) {
    let first = shared(start());
    let mut other = CanvasState::new(Canvas::new());
    other.join(id("two"), first.snapshot().unwrap());
    (open_with(first, Setup::default()), other)
}

fn give(rt: &mut Runtime<App>, other: &mut CanvasState, message: &Sent<CanvasChange>) {
    other.receive(message.clone());
    edit(rt, |s| drop(s.receive(message.clone())));
}

pub fn spot_at(pointer: [f32; 2]) -> CanvasSpot {
    CanvasSpot {
        calls: 0,
        chosen: Vec::new(),
        pointer: Some(pointer),
        shown: [0.0, 0.0, 1_200.0, 900.0],
        writing: false,
    }
}

pub fn goes(rt: &mut Runtime<App>, person: &str, spot: CanvasSpot, now: f64) {
    edit(rt, |s| {
        s.set_spot(&id(person), Some(spot), now).unwrap();
    });
}

/// `CNV-304`: changes of others arrive while the user drags, and the drag goes on.
#[test]
fn cnv304_a_drag_goes_on_while_others_change_things() {
    let (mut rt, mut other) = two();
    let (from, to) = (place(&rt, [280.0, 250.0]), place(&rt, [380.0, 350.0]));
    hold(&mut rt, from, to);
    other.edit(|c| c.change(&[id("b")], |e| e.area[0] = 800.0));
    let message = other.outgoing().unwrap();
    give(&mut rt, &mut other, &message);
    let b = canvas(&rt).get(&id("b")).unwrap().area;
    assert!(close(b[0], 800.0, 0.1));
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    let a = canvas(&rt).get(&id("a")).unwrap().area;
    // The canvas may snap the last points to a neighbor.
    assert!(
        close(a[0], 300.0, 12.0) && close(a[1], 300.0, 12.0),
        "{a:?}"
    );
}

/// `CNV-304`: changes of others arrive while the user writes, and the writing goes on.
#[test]
fn cnv304_writing_goes_on_while_others_change_things() {
    let mut first = shared(drawing([
        note("n", "", [200.0, 200.0]),
        shape("b", "Berry", [600.0, 200.0, 160.0, 100.0]),
    ]));
    first.choose([id("n")]);
    let mut other = CanvasState::new(Canvas::new());
    other.join(id("two"), first.snapshot().unwrap());
    let mut rt = open_with(first, Setup::default());
    crate::rig::enter(&mut rt, "n");
    type_text(&mut rt, "be");
    other.edit(|c| c.change(&[id("b")], |e| e.area[1] = 500.0));
    let message = other.outgoing().unwrap();
    give(&mut rt, &mut other, &message);
    type_text(&mut rt, "fore");
    press(&mut rt, Key::Escape);
    assert_eq!(note_list(canvas(&rt)), [(id("n"), "before".to_owned())]);
    assert_eq!(canvas(&rt).get(&id("b")).unwrap().area[1], 500.0);
}

/// `CNV-305`: the canvas says that a change had no effect, until the user closes the notice.
#[test]
fn cnv305_a_change_without_effect_is_told() {
    for closes in [true, false] {
        let first = shared(start());
        let mut other = CanvasState::new(Canvas::new());
        other.join(id("two"), first.snapshot().unwrap());
        let mut rt = with_toolbar(first);
        let missed = words().missed;
        assert!(said(&mut rt, &missed).is_empty());
        // The other deletes the element first; then the own move of it arrives.
        other.edit(|c| c.remove(&[id("a")]));
        let gone = other.outgoing().unwrap();
        edit(&mut rt, |s| {
            s.edit(|c| c.change(&[id("a")], |e| e.area[0] = 250.0));
        });
        let own = rt.update_and_take();
        give(&mut rt, &mut other, &gone);
        give(&mut rt, &mut other, &own);
        assert!(canvas(&rt).get(&id("a")).is_none());
        assert!(!said(&mut rt, &missed).is_empty() || !spots(&rt, &missed).is_empty());
        if closes {
            act(&mut rt, &words().close);
        } else {
            edit(&mut rt, |s| {
                s.choose([id("b")]);
                assert!(s.run(CanvasCommand::Remove));
            });
        }
        assert!(said(&mut rt, &missed).is_empty());
    }
}

trait Take {
    fn update_and_take(&mut self) -> Sent<CanvasChange>;
}

impl Take for Runtime<App> {
    /// The message that the window has for the others.
    fn update_and_take(&mut self) -> Sent<CanvasChange> {
        let mut taken = None;
        self.update(|s, _| taken = s.state.outgoing());
        settle(self);
        taken.expect("there is something to say")
    }
}

/// `CNV-306`: the pointer of each other with the name, a frame around what they chose, and all in the toolbar.
#[test]
fn cnv306_the_others_are_seen() {
    let mut rt = open_with(shared(start()), Setup::default());
    assert!(spots(&rt, "Ben Okafor").is_empty());
    goes(&mut rt, "ben", spot_at([900.0, 500.0]), 1.0);
    let (x, y) = place(&rt, [900.0, 500.0]);
    let near = spots(&rt, "Ben Okafor").into_iter().any(|r| {
        let wide = [r[0] - 40.0, r[1] - 40.0, r[2] + 80.0, r[3] + 80.0];
        holds(wide, [x, y, 0.0, 0.0])
    });
    assert!(near, "{:?} near {x}, {y}", spots(&rt, "Ben Okafor"));
    // Who is at an element is told with the element.
    let mut spot = spot_at([900.0, 500.0]);
    spot.chosen = vec![id("a")];
    goes(&mut rt, "ben", spot, 2.0);
    let all = nodes(&mut rt);
    let told = all.iter().any(|n| {
        let text = [&n["name"], &n["description"], &n["value"]];
        let text: String = text
            .iter()
            .filter_map(|t| t.as_str())
            .collect::<Vec<_>>()
            .join(" | ");
        has_words(&text, "Apple") && text.contains("Ben Okafor")
    });
    assert!(told);
    let mut rt = with_toolbar(shared(start()));
    goes(&mut rt, "ben", spot_at([900.0, 500.0]), 1.0);
    goes(&mut rt, "cleo", spot_at([950.0, 550.0]), 1.0);
    let top = |name: &str| spots(&rt, name).into_iter().any(|r| r[1] < 80.0);
    assert!(top("Ben Okafor") && top("Cleo Marsh"));
}

/// `CNV-306`: the host hears of the user's place only while others are there.
#[test]
fn cnv306_the_host_hears_of_moves_only_with_others() {
    let moves = |rt: &Runtime<App>| {
        let all = rt.state.events.iter();
        all.filter(|e| matches!(e, CanvasEvent::Moved)).count()
    };
    let mut rt = open_with(shared(start()), Setup::default());
    rt.pointer_move(300.0, 300.0);
    settle(&mut rt);
    press_at(&mut rt, (310.0, 320.0));
    assert_eq!(moves(&rt), 0);
    goes(&mut rt, "ben", spot_at([900.0, 500.0]), 1.0);
    rt.pointer_move(500.0, 400.0);
    settle(&mut rt);
    rt.pointer_move(520.0, 420.0);
    settle(&mut rt);
    assert!(moves(&rt) > 0);
    let now = rt
        .state
        .state
        .spot()
        .pointer
        .expect("the pointer is on the drawing");
    let there = place(&rt, now);
    assert!(
        close(there.0, 520.0, 1.0) && close(there.1, 420.0, 1.0),
        "{there:?}"
    );
}

/// `CNV-307`: a pointer that rests for 8 seconds goes until it moves again.
#[test]
fn cnv307_a_resting_pointer_goes() {
    let mut rt = open_with(shared(start()), Setup::default());
    goes(&mut rt, "ben", spot_at([900.0, 500.0]), 100.0);
    let seen = |rt: &Runtime<App>| !spots(rt, "Ben Okafor").is_empty();
    edit(&mut rt, |s| {
        s.rest(107.0);
    });
    assert!(seen(&rt));
    edit(&mut rt, |s| {
        s.rest(108.5);
    });
    assert!(!seen(&rt));
    goes(&mut rt, "ben", spot_at([910.0, 500.0]), 110.0);
    assert!(seen(&rt));
}

/// `CNV-307`: the pointer glides to its new place, but not where the user wants less motion.
#[test]
fn cnv307_a_pointer_glides_unless_less_motion_is_wanted() {
    for less in [false, true] {
        let mut rt = open_with(shared(start()), Setup::default());
        rt.set_system_reduced_motion(less);
        goes(&mut rt, "ben", spot_at([100.0, 800.0]), 1.0);
        let x = |rt: &Runtime<App>| spots(rt, "Ben Okafor")[0][0];
        let old = x(&rt);
        rt.update(|s, _| {
            let next = Some(spot_at([1_000.0, 800.0]));
            s.state.set_spot(&id("ben"), next, 2.0).unwrap();
        });
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        let soon = x(&rt);
        settle(&mut rt);
        settle(&mut rt);
        let end = x(&rt);
        assert!(end > old + 300.0);
        assert_eq!(close(soon, end, 2.0), less, "{old} {soon} {end}");
    }
}

/// `CNV-307`: the key U hides the others and shows them again; the others still see the user.
#[test]
fn cnv307_the_others_can_be_hidden() {
    let mut rt = open_with(shared(start()), Setup::default());
    let mut spot = spot_at([900.0, 500.0]);
    spot.chosen = vec![id("b")];
    goes(&mut rt, "ben", spot, 1.0);
    press_at(&mut rt, (1_000.0, 800.0));
    let seen = |rt: &Runtime<App>| !spots(rt, "Ben Okafor").is_empty();
    assert!(seen(&rt));
    press(&mut rt, Key::Text("u".into()));
    assert!(rt.state.state.others_are_hidden() && !seen(&rt));
    rt.state.events.clear();
    rt.pointer_move(600.0, 700.0);
    settle(&mut rt);
    assert!(
        rt.state
            .events
            .iter()
            .any(|e| matches!(e, CanvasEvent::Moved))
    );
    edit(&mut rt, |s| assert!(s.run(CanvasCommand::Others)));
    assert!(!rt.state.state.others_are_hidden() && seen(&rt));
}

fn follows(rt: &Runtime<App>) -> Option<Id> {
    rt.state.state.following().cloned()
}

fn with_shown(shown: [f32; 4], calls: u64) -> CanvasSpot {
    CanvasSpot {
        calls,
        shown,
        ..spot_at([shown[0] + 10.0, shown[1] + 10.0])
    }
}

/// `CNV-308`: following shows the part that the other sees, goes along, says so and can be stopped.
#[test]
fn cnv308_the_canvas_goes_along_with_someone() {
    let mut rt = with_toolbar(shared(start()));
    let part = [2_000.0, 1_000.0, 600.0, 450.0];
    goes(&mut rt, "ben", with_shown(part, 0), 1.0);
    edit(&mut rt, |s| assert!(s.follow(Some(&id("ben")))));
    settle(&mut rt);
    assert!(
        holds(rt.state.state.spot().shown, part),
        "{:?}",
        rt.state.state.spot().shown
    );
    let told = said(&mut rt, &words().following);
    assert!(told.iter().any(|t| t.contains("Ben")), "{told:?}");
    let part = [-3_000.0, 0.0, 600.0, 450.0];
    goes(&mut rt, "ben", with_shown(part, 0), 2.0);
    settle(&mut rt);
    assert!(holds(rt.state.state.spot().shown, part));
    act(&mut rt, &words().stop);
    assert_eq!(follows(&rt), None);
    edit(&mut rt, |s| assert!(s.follow(Some(&id("ben")))));
    // The user moves the drawing with the wheel.
    rt.pointer_move(600.0, 500.0);
    rt.wheel(600.0, 500.0, 120.0);
    settle(&mut rt);
    assert_eq!(follows(&rt), None);
    press_at(&mut rt, (900.0, 800.0));
    edit(&mut rt, |s| assert!(s.follow(Some(&id("ben")))));
    press(&mut rt, Key::Escape);
    assert_eq!(follows(&rt), None);
}

/// `CNV-309`: a call makes the other canvases follow, but not one whose user draws, and no call from before.
#[test]
fn cnv309_a_call_brings_everyone_along() {
    let part = [2_000.0, 1_000.0, 600.0, 450.0];
    let mut rt = open_with(shared(start()), Setup::default());
    // The first that is known of someone: this call was before the user joined.
    goes(&mut rt, "ben", with_shown(part, 4), 1.0);
    assert_eq!(follows(&rt), None);
    goes(&mut rt, "ben", with_shown(part, 5), 2.0);
    assert_eq!(follows(&rt), Some(id("ben")));
    let mut rt = open_with(shared(start()), Setup::default());
    goes(&mut rt, "ben", with_shown(part, 0), 1.0);
    let (from, to) = (place(&rt, [280.0, 250.0]), place(&rt, [380.0, 350.0]));
    hold(&mut rt, from, to);
    goes(&mut rt, "ben", with_shown(part, 1), 2.0);
    assert_eq!(follows(&rt), None);
    // The own call counts one up for the others.
    let mut state = shared(start());
    state
        .set_spot(&id("ben"), Some(with_shown(part, 0)), 1.0)
        .unwrap();
    let before = state.spot().calls;
    assert!(state.gather());
    assert_eq!(state.spot().calls, before + 1);
}

/// `CNV-309`: light and dark, in German, 360 points wide and with targets for fingers.
#[test]
fn cnv309_it_fits_into_a_narrow_window() {
    let german = CanvasPresenceMessages::german();
    for dark in [false, true] {
        let setup = Setup {
            size: (360.0, 720.0),
            dark,
            touch: true,
            toolbar: true,
            theme: KitTheme::neutral().with_ext(german.clone()),
        };
        let mut rt = open_with(shared(start()), setup);
        goes(&mut rt, "ben", with_shown([0.0, 0.0, 600.0, 450.0], 0), 1.0);
        edit(&mut rt, |s| assert!(s.follow(Some(&id("ben")))));
        assert!(!said(&mut rt, &german.following).is_empty());
        let stop = &controls(&rt, &german.stop)[0];
        assert!(
            stop.rect[2] >= 44.0 && stop.rect[3] >= 44.0,
            "{:?}",
            stop.rect
        );
        assert!(holds([0.0, 0.0, 360.0, 720.0], stop.rect));
        assert_targets(&rt, |c| !c.disabled);
        // The press below reaches the button, so nothing lies on it.
        press_at(&mut rt, middle(stop.rect));
        assert_eq!(follows(&rt), None);
    }
}

/// What shows around the shape "Apple", while Ben has his pointer nowhere.
fn around_apple(rt: &mut Runtime<App>) -> Vec<[u8; 3]> {
    let (x, y) = place(rt, [200.0, 200.0]);
    let scale = rt.state.state.scale();
    let wide = [
        x - 30.0,
        y - 30.0,
        160.0 * scale + 60.0,
        100.0 * scale + 60.0,
    ];
    crate::rig::Picture::of(rt, crate::rig::SIZE).part(wide)
}

/// `CNV-306`, `CNV-307`: a frame around what somebody has chosen, a sign at what they change; both go with
/// the others.
#[test]
fn cnv306_cnv307_a_frame_and_a_sign_show_who_is_there() {
    let mut rt = open_with(shared(start()), Setup::default());
    let at = |chosen: Vec<Id>, writing: bool| CanvasSpot {
        chosen,
        pointer: None,
        writing,
        ..spot_at([0.0, 0.0])
    };
    goes(&mut rt, "ben", at(Vec::new(), false), 1.0);
    let alone = around_apple(&mut rt);
    goes(&mut rt, "ben", at(vec![id("a")], false), 2.0);
    let framed = around_apple(&mut rt);
    assert!(framed != alone, "a frame");
    goes(&mut rt, "ben", at(vec![id("a")], true), 3.0);
    let signed = around_apple(&mut rt);
    assert!(signed != framed, "a sign");
    edit(&mut rt, |s| assert!(s.run(CanvasCommand::Others)));
    assert!(rt.state.state.others_are_hidden());
    assert!(around_apple(&mut rt) == alone, "both are gone");
}

/// `CNV-306`: the frames of two people have different colors.
#[test]
fn cnv306_a_frame_has_the_color_of_its_person() {
    let of = |who: &str| {
        let mut rt = open_with(shared(start()), Setup::default());
        let spot = CanvasSpot {
            chosen: vec![id("a")],
            pointer: None,
            ..spot_at([0.0, 0.0])
        };
        goes(&mut rt, who, spot, 1.0);
        let mut counts = std::collections::BTreeMap::new();
        for color in around_apple(&mut rt) {
            *counts.entry(color).or_insert(0) += 1;
        }
        // A line around 160 by 100 points has far more than 100 pixels, the edge of a letter fewer.
        counts.retain(|_, count| *count >= 100);
        counts.into_keys().collect::<Vec<_>>()
    };
    let (ben, cleo) = (of("ben"), of("cleo"));
    assert!(ben != cleo, "the same colors for both");
}

/// `CNV-309`: a call does not take along who writes.
#[test]
fn cnv309_a_call_leaves_who_writes() {
    let part = [2_000.0, 1_000.0, 600.0, 450.0];
    let state = shared(drawing([note("n", "", [200.0, 200.0])]));
    let mut rt = open_with(state, Setup::default());
    goes(&mut rt, "ben", with_shown(part, 0), 1.0);
    crate::rig::enter(&mut rt, "n");
    type_text(&mut rt, "be");
    goes(&mut rt, "ben", with_shown(part, 1), 2.0);
    assert_eq!(follows(&rt), None);
    type_text(&mut rt, "fore");
    press(&mut rt, Key::Escape);
    assert_eq!(note_list(canvas(&rt)), [(id("n"), "before".to_owned())]);
}
