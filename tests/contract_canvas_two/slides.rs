//! Slides, the way through a canvas and the map as values, `CNV-320` to `CNV-329`.

use std::rc::Rc;

use rune_kit_extended::model::canvas::{
    Attachment, Canvas, Deck, DeckChange, Element, Form, PenLine, Slide, StopKind, Way, group,
    reading_order,
};
use rune_kit_extended::view::canvas::OverviewState;

use crate::rig::{arrow, drawing, frame, id, note, shape, within};

pub fn order(slides: &[Slide]) -> Vec<String> {
    slides.iter().map(|s| s.id.to_string()).collect()
}

/// Four frames in two rows, put in in another order than one reads them.
pub fn four() -> Canvas {
    drawing([
        frame("d", "Fourth", [1_000.0, 800.0, 800.0, 600.0]),
        frame("b", "Second", [1_000.0, 0.0, 800.0, 600.0]),
        frame("c", "Third", [0.0, 800.0, 800.0, 600.0]),
        frame("a", "First", [0.0, 0.0, 800.0, 600.0]),
    ])
}

/// `CNV-320`: every frame is a slide, in the order in which one reads them.
#[test]
fn cnv320_every_frame_is_a_slide_in_reading_order() {
    let mut canvas = four();
    canvas.add(note("n", "No slide", [3_000.0, 0.0])).unwrap();
    let slides = Deck::new().slides(&canvas);
    assert_eq!(order(&slides), ["a", "b", "c", "d"]);
    assert_eq!(slides[0].name, "First");
    assert_eq!(slides[3].area, [1_000.0, 800.0, 800.0, 600.0]);
}

/// `CNV-321`: a moved slide keeps its place, and new frames follow in reading order.
#[test]
fn cnv321_a_moved_slide_keeps_the_order() {
    let mut canvas = four();
    let mut deck = Deck::new();
    assert!(deck.move_to(&canvas, &id("d"), 0));
    assert_eq!(order(&deck.slides(&canvas)), ["d", "a", "b", "c"]);
    canvas
        .add(frame("f", "", [1_000.0, -900.0, 800.0, 600.0]))
        .unwrap();
    canvas
        .add(frame("e", "", [0.0, -900.0, 800.0, 600.0]))
        .unwrap();
    assert_eq!(order(&deck.slides(&canvas)), ["d", "a", "b", "c", "e", "f"]);
    assert!(deck.apply(&canvas, DeckChange::Moved(id("a"), 5)).unwrap());
    assert_eq!(order(&deck.slides(&canvas)), ["d", "b", "c", "e", "f", "a"]);
}

/// `CNV-322`: a missing frame keeps its place and notes until the deck is tidied.
#[test]
fn cnv322_a_missing_frame_keeps_its_place() {
    let whole = four();
    let mut deck = Deck::new();
    deck.move_to(&whole, &id("c"), 0);
    deck.set_notes(id("c"), "Say hello").unwrap();
    let mut without = whole.clone();
    without.remove(&[id("c")]);
    assert_eq!(order(&deck.slides(&without)), ["a", "b", "d"]);
    assert_eq!(order(&deck.slides(&whole)), ["c", "a", "b", "d"]);
    assert_eq!(deck.notes(&id("c")), "Say hello");
    deck.tidy(&without);
    assert_eq!(deck.notes(&id("c")), "");
    assert_eq!(order(&deck.slides(&whole)), ["a", "b", "d", "c"]);
}

/// `CNV-323`: notes over the limits are refused, and the former ones stay.
#[test]
fn cnv323_notes_have_limits() {
    let canvas = four();
    let mut deck = Deck::new();
    deck.set_notes(id("a"), "n".repeat(20_000)).unwrap();
    assert!(deck.set_notes(id("a"), "n".repeat(20_001)).is_err());
    let change = DeckChange::Notes(id("a"), "n".repeat(20_001));
    assert!(deck.apply(&canvas, change).is_err());
    assert_eq!(deck.notes(&id("a")).len(), 20_000);
    // "ä" has two bytes.
    assert!(deck.set_notes(id("b"), "ä".repeat(10_001)).is_err());
    // 50 slides with 20,000 bytes are 1,000,000.
    for n in 1..50 {
        deck.set_notes(id(&format!("x{n}")), "n".repeat(20_000))
            .unwrap();
    }
    assert!(deck.set_notes(id("b"), "n").is_err());
    assert_eq!(deck.notes(&id("b")), "");
}

/// `CNV-325`: rows from the top, in them from the left; what nothing separates from the top.
#[test]
fn cnv325_boxes_are_read_in_rows_and_columns() {
    let rows = [
        [200.0, 0.0, 100.0, 50.0],
        [0.0, 10.0, 100.0, 50.0],
        [0.0, 100.0, 100.0, 50.0],
    ];
    assert_eq!(reading_order(&rows), [1, 0, 2]);
    // One high box on the left, two rows on the right: a column each, and rows within the second.
    let columns = [
        [200.0, 100.0, 100.0, 50.0],
        [0.0, 0.0, 100.0, 150.0],
        [200.0, 0.0, 100.0, 50.0],
    ];
    assert_eq!(reading_order(&columns), [1, 2, 0]);
    let tangled = [[10.0, 20.0, 100.0, 100.0], [30.0, 0.0, 100.0, 100.0]];
    assert_eq!(reading_order(&tangled), [1, 0]);
}

fn names(way: &Way) -> Vec<&str> {
    way.stops().iter().map(|s| s.name.as_str()).collect()
}

/// `CNV-326`: each frame, what it holds, then what stands outside.
#[test]
fn cnv326_the_way_goes_frame_by_frame() {
    let canvas = drawing([
        note("outside", "Outside", [0.0, -500.0]),
        frame("b", "Second", [1_000.0, 0.0, 800.0, 600.0]),
        within(&note("b1", "In second", [1_100.0, 100.0]), "b"),
        frame("a", "First", [0.0, 0.0, 800.0, 600.0]),
        within(&note("a2", "Right", [500.0, 100.0]), "a"),
        within(&note("a1", "Left", [100.0, 100.0]), "a"),
    ]);
    let way = Way::of(&canvas, &Deck::new());
    let wanted = ["First", "Left", "Right", "Second", "In second", "Outside"];
    assert_eq!(names(&way), wanted);
    assert_eq!(way.stops()[1].inside, Some(id("a")));
    assert_eq!(way.stops()[5].inside, None);
    let mut deck = Deck::new();
    deck.move_to(&canvas, &id("b"), 0);
    let way = Way::of(&canvas, &deck);
    assert_eq!(names(&way)[..3], ["Second", "In second", "First"]);
}

fn bind(canvas: &mut Canvas, line: &str, from: Option<&str>, to: Option<&str>) {
    let hold = |name: Option<&str>| {
        name.map(|name| Attachment {
            to: id(name),
            at: [0.5, 0.5],
            gap: 0.0,
        })
    };
    canvas.change(&[id(line)], |e| {
        if let Form::Line(line) = &mut e.form {
            line.ends = [hold(from), hold(to)];
        }
    });
}

fn pen(name: &str, at: [f32; 2]) -> Element {
    let line = PenLine {
        points: vec![[0.0, 0.0], [20.0, 10.0], [40.0, 40.0]],
        pressures: Vec::new(),
    };
    Element::new(id(name), Form::Pen(line), [at[0], at[1], 40.0, 40.0])
}

/// `CNV-327`: a group stays together, and a line stands after the element where it starts.
#[test]
fn cnv327_groups_and_lines_have_their_place() {
    let mut canvas = drawing([
        shape("one", "One", [0.0, 0.0, 100.0, 100.0]),
        shape("between", "Between", [200.0, 0.0, 100.0, 100.0]),
        shape("two", "Two", [400.0, 0.0, 100.0, 100.0]),
    ]);
    group(&mut canvas, &[id("one"), id("two")]).unwrap();
    let way = Way::of(&canvas, &Deck::new());
    let place = |name: &str| way.place(&id(name)).unwrap();
    assert_eq!(place("one").abs_diff(place("two")), 1);

    let mut canvas = drawing([
        shape("one", "One", [0.0, 0.0, 100.0, 100.0]),
        shape("two", "Two", [0.0, 400.0, 100.0, 100.0]),
        shape("three", "Three", [0.0, 800.0, 100.0, 100.0]),
    ]);
    canvas
        .add(arrow("both", &[[50.0, 100.0], [50.0, 400.0]]))
        .unwrap();
    canvas
        .add(arrow("end", &[[500.0, 850.0], [100.0, 850.0]]))
        .unwrap();
    bind(&mut canvas, "both", Some("one"), Some("two"));
    bind(&mut canvas, "end", None, Some("three"));
    let way = Way::of(&canvas, &Deck::new());
    let order: Vec<_> = way.stops().iter().map(|s| s.ids[0].to_string()).collect();
    assert_eq!(order, ["one", "both", "two", "three", "end"]);
    let both = &way.stops()[1];
    assert_eq!(both.kind, StopKind::Arrow);
    assert_eq!(both.ends, [Some("One".to_owned()), Some("Two".to_owned())]);
    assert_eq!(way.stops()[4].ends, [None, Some("Three".to_owned())]);
}

/// `CNV-328`: pen lines in a row are one stop; the way knows what comes after and before.
#[test]
fn cnv328_pen_lines_are_one_stop() {
    let canvas = drawing([
        shape("a", "First", [0.0, 0.0, 100.0, 100.0]),
        pen("p1", [0.0, 300.0]),
        pen("p2", [60.0, 300.0]),
        pen("p3", [120.0, 300.0]),
        shape("b", "Last", [0.0, 600.0, 100.0, 100.0]),
    ]);
    let way = Way::of(&canvas, &Deck::new());
    assert_eq!(way.stops().len(), 3);
    let joined = &way.stops()[1];
    assert_eq!((joined.kind, joined.ids.len()), (StopKind::Pen, 3));
    for name in ["p1", "p2", "p3"] {
        assert_eq!(way.place(&id(name)), Some(1));
        assert_eq!(way.after(Some(&id(name))).unwrap().ids, [id("b")]);
        assert_eq!(way.before(Some(&id(name))).unwrap().ids, [id("a")]);
    }
}

/// `CNV-329`: a name is one line of at most 200 letters.
#[test]
fn cnv329_names_are_short_and_on_one_line() {
    let canvas = drawing([
        note("a", "One\nTwo", [0.0, 0.0]),
        note("b", &"ä".repeat(500), [0.0, 500.0]),
    ]);
    let way = Way::of(&canvas, &Deck::new());
    for stop in way.stops() {
        assert!(!stop.name.contains('\n') && !stop.name.is_empty());
        assert!(stop.name.chars().count() <= 200, "{}", stop.name);
    }
}

/// `CNV-329`: the way is the same one until the canvas or the deck changes.
#[test]
fn cnv329_the_way_is_made_once() {
    let mut canvas = four();
    let mut deck = Deck::new();
    let state = OverviewState::default();
    let first = state.way(&canvas, &deck);
    assert!(Rc::ptr_eq(&first, &state.way(&canvas, &deck)));
    deck.move_to(&canvas, &id("d"), 0);
    let second = state.way(&canvas, &deck);
    assert_eq!(second.stops()[0].ids, [id("d")]);
    canvas.add(note("n", "New", [5_000.0, 0.0])).unwrap();
    assert_eq!(state.way(&canvas, &deck).stops().len(), 5);
}
