#![allow(clippy::unwrap_used, reason = "a failed test step stops the test")]

use super::super::{Connector, Note, PenLine, Words};
use super::*;
use crate::model::canvas::Hue;

const AREA: [f32; 4] = [0.0, 0.0, 80.0, 40.0];

fn made(id: &str, form: Form) -> Element {
    Element::new(Id::new(id), form, AREA)
}

fn line(id: &str, points: &[[f32; 2]]) -> Element {
    Element::line(Id::new(id), points, [Head::None, Head::Arrow])
}

fn arrow() -> Element {
    line("arrow", &[[0.0, 0.0], [90.0, 10.0]])
}

fn loop_line() -> Element {
    line(
        "loop",
        &[[0.0, 0.0], [90.0, 10.0], [40.0, 60.0], [0.0, 0.0]],
    )
}

fn filled(mut element: Element) -> Element {
    element.look.fill = Some(CanvasColor::Named(Hue::Blue));
    element
}

fn labelled(mut element: Element) -> Element {
    element.label = Some(Words::new("Orders"));
    element
}

/// One element of every kind, some of them with a fill or a label.
fn kinds() -> Vec<Element> {
    vec![
        made("rectangle", Form::Rectangle),
        filled(labelled(made("diamond", Form::Diamond))),
        filled(made("ellipse", Form::Ellipse)),
        made("shape", Form::Shape(super::super::Outline::Hexagon)),
        labelled(arrow()),
        filled(loop_line()),
        made(
            "pen",
            Form::Pen(PenLine {
                points: vec![[0.0, 0.0], [80.0, 40.0]],
                pressures: Vec::new(),
            }),
        ),
        made("text", Form::Text(Words::new("Free"))),
        made("image", Form::Image(Id::new("photo"))),
        filled(made(
            "note",
            Form::Object(Box::new(Object::Note(Note::default()))),
        )),
        made(
            "table",
            Form::Object(Box::new(Object::Table(super::super::Table::default()))),
        ),
        made("frame", Form::Frame("Plan".into())),
    ]
}

/// One change of every kind, each to a value that nothing in [`kinds`] has.
const CHANGES: [LookChange; 14] = [
    LookChange::Ink(CanvasColor::Named(Hue::Red)),
    LookChange::Fill(Some(CanvasColor::Rgb([1, 2, 3]))),
    LookChange::Hatch(Hatch::Zigzag),
    LookChange::Width(4.0),
    LookChange::Dashes(Dashes::Dotted),
    LookChange::Hand(Hand::Quick),
    LookChange::Round(false),
    LookChange::Opacity(0.5),
    LookChange::Font(CanvasFont::Code),
    LookChange::Size(36.0),
    LookChange::Align(TextAlign::Right),
    LookChange::Course(Course::Elbow),
    LookChange::Start(Head::Dot),
    LookChange::End(Head::Many),
];

/// Whether `shared` offers the property of `change`, and whether all have its value.
fn seen(shared: &Shared, change: LookChange) -> (bool, bool) {
    fn of<T: PartialEq>(common: Option<Common<T>>, value: T) -> (bool, bool) {
        (common.is_some(), common == Some(Common::One(value)))
    }
    match change {
        LookChange::Ink(v) => of(shared.ink, v),
        LookChange::Fill(v) => of(shared.fill, v),
        LookChange::Hatch(v) => of(shared.hatch, v),
        LookChange::Width(v) => of(shared.width, v),
        LookChange::Dashes(v) => of(shared.dashes, v),
        LookChange::Hand(v) => of(shared.hand, v),
        LookChange::Round(v) => of(shared.round, v),
        LookChange::Opacity(v) => of(shared.opacity, v),
        LookChange::Font(v) => of(shared.font, v),
        LookChange::Size(v) => of(shared.size, v),
        LookChange::Align(v) => of(shared.align, v),
        LookChange::Course(v) => of(shared.course, v),
        LookChange::Start(v) => of(shared.start, v),
        LookChange::End(v) => of(shared.end, v),
    }
}

#[test]
fn cnv180_a_change_reaches_exactly_the_elements_that_offer_the_property() {
    for element in kinds() {
        for change in CHANGES {
            let mut after = element.clone();
            let changed = change.apply(&mut after);
            let name = element.id.as_str();
            let (offered, _) = seen(&Shared::of(&[&element]), change);
            assert_eq!(changed, offered, "{name}: {change:?}");
            assert_eq!(changed, after != element, "{name}: {change:?}");
            // The second time there is nothing left to change.
            assert!(!change.apply(&mut after), "{name}: {change:?}");
            if changed {
                let now = seen(&Shared::of(&[&after]), change);
                assert_eq!(now, (true, true), "{name}: {change:?}");
            }
        }
    }
}

#[test]
fn cnv180_each_kind_offers_what_it_has() {
    let offers = |id: &str| -> Vec<usize> {
        let all = kinds();
        let element = all.iter().find(|e| e.id.as_str() == id).unwrap();
        let shared = Shared::of(&[element]);
        let has = |at: &usize| seen(&shared, CHANGES[*at]).0;
        (0..CHANGES.len()).filter(has).collect()
    };
    // The numbers are places in `CHANGES`.
    assert_eq!(offers("rectangle"), [0, 1, 3, 4, 5, 6, 7]);
    assert_eq!(offers("diamond"), (0..=10).collect::<Vec<_>>());
    assert_eq!(offers("ellipse"), [0, 1, 2, 3, 4, 5, 7]);
    assert_eq!(offers("arrow"), [0, 3, 4, 5, 7, 8, 9, 10, 11, 12, 13]);
    // A line that ends where it starts has an area and no ends.
    assert_eq!(offers("loop"), [0, 1, 2, 3, 4, 5, 7, 11]);
    assert_eq!(offers("pen"), [0, 3, 7]);
    assert_eq!(offers("text"), [0, 7, 8, 9, 10]);
    assert_eq!(offers("image"), [6, 7]);
    assert_eq!(offers("note"), [1, 7]);
    assert_eq!(offers("table"), [7]);
    assert_eq!(offers("frame"), [0_usize; 0]);
}

#[test]
fn cnv181_numbers_stay_within_their_limits() {
    let after = |change: LookChange| {
        let mut element = labelled(made("a", Form::Rectangle));
        let changed = change.apply(&mut element);
        let size = element.words().unwrap().size;
        (changed, element.look.width, element.look.opacity, size)
    };
    let usual = (false, 2.0, 1.0, 20.0);
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(after(LookChange::Width(bad)), usual);
        assert_eq!(after(LookChange::Opacity(bad)), usual);
        assert_eq!(after(LookChange::Size(bad)), usual);
    }
    assert_eq!(after(LookChange::Width(-3.0)), (true, 0.5, 1.0, 20.0));
    assert_eq!(after(LookChange::Width(1e9)), (true, 100.0, 1.0, 20.0));
    assert_eq!(after(LookChange::Opacity(-1.0)), (true, 2.0, 0.0, 20.0));
    assert_eq!(after(LookChange::Size(0.0)), (true, 2.0, 1.0, 4.0));
    assert_eq!(after(LookChange::Size(1e9)), (true, 2.0, 1.0, 1000.0));
}

#[test]
fn cnv182_what_is_not_the_same_is_mixed() {
    let (mut a, b) = (made("a", Form::Rectangle), filled(made("b", Form::Ellipse)));
    a.look.width = 4.0;
    let text = made("c", Form::Text(Words::new("Free")));
    let shared = Shared::of(&[&a, &b, &text]);
    assert_eq!(shared.count, 3);
    assert_eq!(shared.ink, Some(Common::One(CanvasColor::default())));
    assert_eq!(shared.fill, Some(Common::Mixed));
    assert_eq!(shared.width, Some(Common::Mixed));
    // Only one of them has it, so its value is that of all that have it.
    assert_eq!(shared.hatch, Some(Common::One(Hatch::Lines)));
    assert_eq!(shared.round, Some(Common::One(true)));
    assert_eq!(shared.size, Some(Common::One(20.0)));
    assert_eq!(shared.course, None);
    // A third value like the first does not make it one again.
    let mut c = a.clone();
    c.look.width = 4.0;
    assert_eq!(Shared::of(&[&a, &b, &c]).width, Some(Common::Mixed));
    assert_eq!(Shared::of(&[]), Shared::default());
}

#[test]
fn cnv183_a_locked_element_keeps_its_look_and_does_not_count() {
    let mut locked = made("a", Form::Rectangle);
    locked.locked = true;
    locked.look.width = 9.0;
    for change in CHANGES {
        assert!(!change.apply(&mut locked.clone()));
    }
    let free = made("b", Form::Rectangle);
    let shared = Shared::of(&[&locked, &free]);
    assert_eq!(shared.width, Some(Common::One(2.0)));
    assert_eq!((shared.count, shared.locked), (2, 1));
    assert!(shared.allows(BoardAct::Lock) && shared.allows(BoardAct::Duplicate));
    assert!(!shared.allows(BoardAct::Unlock) && !shared.allows(BoardAct::Delete));
    let only = Shared::of(&[&locked]);
    assert_eq!(only.opacity, None);
    assert!(only.allows(BoardAct::Unlock) && !only.allows(BoardAct::Delete));
}

#[test]
fn cnv184_a_change_of_many_names_those_that_changed() {
    let mut canvas = Canvas::new();
    canvas.add_all(kinds()).unwrap();
    let before = canvas.clone();
    let ids: Vec<Id> = canvas.elements().map(|e| e.id.clone()).collect();
    let changed = restyle(&mut canvas, &ids, LookChange::Size(36.0));
    let changed: Vec<&str> = changed.iter().map(Id::as_str).collect();
    assert_eq!(changed, ["diamond", "arrow", "text"]);
    assert!(LookChange::Size(36.0).moves_letters());
    assert_eq!(before.get(&ids[0]), canvas.get(&ids[0]));
    // The same again changes nothing, nor does an identity that nothing has.
    let now = canvas.clone();
    assert!(restyle(&mut canvas, &ids, LookChange::Size(36.0)).is_empty());
    assert!(restyle(&mut canvas, &[Id::new("x")], CHANGES[0]).is_empty());
    assert_eq!(canvas, now);
    // Every change of all of them keeps the canvas within its limits.
    for change in CHANGES {
        for id in restyle(&mut canvas, &ids, change) {
            assert_ne!(canvas.get(&id), before.get(&id));
        }
    }
}

#[test]
fn cnv185_acts_need_enough_elements() {
    let one = made("a", Form::Rectangle);
    let (two, three) = (made("b", Form::Ellipse), arrow());
    let align = BoardAct::Align(Edge::Left);
    let distribute = BoardAct::Distribute { down: false };
    let of = |all: &[&Element], act| Shared::of(all).allows(act);
    assert!(!of(&[], BoardAct::Delete) && of(&[&one], BoardAct::Delete));
    assert!(!of(&[&one], align) && of(&[&one, &two], align));
    assert!(!of(&[&one, &two], distribute) && of(&[&one, &two, &three], distribute));
    assert!(!of(&[&one], BoardAct::Ungroup));
    let mut held = one.clone();
    held.groups.push(Id::new("g"));
    assert!(of(&[&held], BoardAct::Ungroup));
}

#[test]
fn cnv186_a_typed_color_is_read_or_refused() {
    let read = CanvasColor::from_hex;
    let color = CanvasColor::Rgb([0x1a, 0x2b, 0x3c]);
    for text in ["#1a2b3c", "1A2B3C", "  #1A2b3c\n"] {
        assert_eq!(read(text), Some(color));
    }
    assert_eq!(read("#abc"), Some(CanvasColor::Rgb([0xaa, 0xbb, 0xcc])));
    assert_eq!(color.hex().as_deref(), Some("#1a2b3c"));
    assert_eq!(CanvasColor::default().hex(), None);
    let long = "f".repeat(1_000_000);
    for text in [
        "", "#", "##abc", "#12", "#1234", "#12345g", "+12", "aé", "ééé", &long,
    ] {
        assert_eq!(read(text), None);
    }
}

#[test]
fn a_connector_keeps_what_a_change_of_its_ends_does_not_name() {
    let mut element = arrow();
    LookChange::Start(Head::Dot).apply(&mut element);
    let Form::Line(Connector { heads, points, .. }) = &element.form else {
        panic!("still a line");
    };
    assert_eq!((heads, points.len()), (&[Head::Dot, Head::Arrow], 2));
}
