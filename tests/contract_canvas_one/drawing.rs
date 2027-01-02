//! The drawing as a value (`CNV-002` to `CNV-005`) and copies (`CNV-050`).

use std::rc::Rc;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::canvas::{
    Canvas, CanvasImage, Element, Form, Object, Slot, duplicate,
};
use rune_kit_extended::view::canvas::CanvasState;

use crate::board::{arrow, drawing, id, ids, line, line_of, object, shape, text};

/// The eight bytes with which every PNG begins, and some that tell the pictures apart.
pub fn picture(number: u8) -> CanvasImage {
    picture_of(64, number)
}

fn picture_of(size: usize, number: u8) -> CanvasImage {
    let mut bytes = vec![number; size];
    bytes[..8].copy_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
    CanvasImage {
        mime: "image/png".to_owned(),
        bytes: Rc::from(bytes),
    }
}

#[track_caller]
fn limit<T: std::fmt::Debug>(result: Result<T, ModelError>) -> &'static str {
    match result {
        Err(ModelError::LimitExceeded { limit, .. }) => limit,
        other => panic!("no limit but {other:?}"),
    }
}

/// `CNV-002`: the host takes the drawing, keeps it and hands it back.
#[test]
fn cnv002_the_drawing_is_a_value() {
    let canvas = drawing([
        shape("a", [0.0, 0.0, 10.0, 10.0]),
        text("b", [0.0, 20.0, 50.0, 20.0], "Words"),
    ]);
    let mut state = CanvasState::new(canvas.clone());
    let kept = state.canvas().clone();
    assert!(kept == canvas);
    state.edit(|c| c.remove(&ids(&["a"])));
    assert!(
        *state.canvas() != kept,
        "a changed drawing is another value"
    );
    assert_eq!(
        kept.elements().len(),
        2,
        "what the host keeps does not change"
    );
    state.open(kept.clone());
    assert!(*state.canvas() == kept);
    assert_eq!(
        CanvasState::new(kept)
            .canvas()
            .get(&id("b"))
            .unwrap()
            .words()
            .unwrap()
            .text,
        "Words"
    );
}

/// `CNV-004`
#[test]
fn cnv004_a_drawing_holds_20_000_elements_and_no_more() {
    let small = |i: usize| shape(&format!("e{i}"), [0.0, 0.0, 1.0, 1.0]);
    let mut canvas = Canvas::new();
    canvas.add_all((0..20_000).map(small)).unwrap();
    assert_eq!(limit(canvas.add(small(20_000))), "canvas_elements");
    assert_eq!(canvas.elements().len(), 20_000);
    assert!(canvas.get(&id("e20000")).is_none());
}

/// `CNV-004`
#[test]
fn cnv004_a_line_holds_10_000_points_and_no_more() {
    let way = |count: u16| (0..count).map(|i| [f32::from(i), 0.0]).collect::<Vec<_>>();
    let mut canvas = drawing([line("a", &way(10_000))]);
    let before = canvas.clone();
    assert_eq!(limit(canvas.add(line("b", &way(10_001)))), "canvas_points");
    assert_eq!(
        limit(canvas.replace(line("a", &way(10_001)))),
        "canvas_points"
    );
    assert!(canvas == before);
}

/// `CNV-004`: an umlaut takes two bytes, so 10,000 of them are 20,000 bytes.
#[test]
fn cnv004_a_text_holds_20_000_bytes_and_no_more() {
    let area = [0.0, 0.0, 100.0, 100.0];
    let mut canvas = drawing([text("a", area, &"ä".repeat(10_000))]);
    let before = canvas.clone();
    assert_eq!(
        limit(canvas.replace(text("a", area, &format!("{}x", "ä".repeat(10_000))))),
        "canvas_text"
    );
    let mut labelled = shape("b", area);
    labelled.label = Some(rune_kit_extended::model::canvas::Words::new(
        "x".repeat(20_001),
    ));
    assert_eq!(limit(canvas.add(labelled)), "canvas_text");
    assert!(canvas == before);
}

/// `CNV-004`
#[test]
fn cnv004_pictures_have_64_million_bytes_together_and_no_more() {
    let mut canvas = Canvas::new();
    canvas
        .add_image(id("a"), picture_of(40_000_000, 1))
        .unwrap();
    assert_eq!(
        limit(canvas.add_image(id("b"), picture_of(24_000_001, 2))),
        "canvas_images"
    );
    assert!(canvas.image(&id("b")).is_none());
    assert_eq!(canvas.images().count(), 1);
    canvas
        .add_image(id("b"), picture_of(24_000_000, 2))
        .unwrap();
    assert_eq!(
        limit(canvas.add_image(id("c"), picture_of(8, 3))),
        "canvas_images"
    );
}

/// `CNV-004`, `[limits]`: at most 2,000 pictures.
#[test]
fn cnv004_a_drawing_has_2_000_pictures_and_no_more() {
    let mut canvas = Canvas::new();
    for i in 0..2_000 {
        canvas
            .add_image(Id::new(format!("p{i}")), picture(1))
            .unwrap();
    }
    assert_eq!(
        limit(canvas.add_image(id("more"), picture(1))),
        "canvas_images"
    );
    assert_eq!(canvas.images().count(), 2_000);
}

/// `CNV-004`
#[test]
fn cnv004_places_are_finite_and_within_a_million_points() {
    let mut canvas = drawing([shape("a", [999_990.0, -1_000_000.0, 10.0, 10.0])]);
    let before = canvas.clone();
    let mut refused = vec![
        shape("b", [1_000_001.0, 0.0, 1.0, 1.0]),
        shape("b", [0.0, -1_000_001.0, 1.0, 1.0]),
        line("b", &[[0.0, 0.0], [1_000_001.0, 0.0]]),
    ];
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        refused.extend([
            shape("b", [bad, 0.0, 1.0, 1.0]),
            shape("b", [0.0, 0.0, 1.0, bad]),
            line("b", &[[0.0, 0.0], [bad, 5.0]]),
        ]);
        let mut turned = shape("b", [0.0, 0.0, 1.0, 1.0]);
        turned.angle = bad;
        refused.push(turned);
    }
    for e in refused {
        assert!(canvas.add(e.clone()).is_err(), "{e:?}");
        assert!(canvas.replace(Element { id: id("a"), ..e }).is_err());
        assert!(canvas == before);
    }
    canvas.change(&ids(&["a"]), |e| e.area[0] = f32::NAN);
    assert!(canvas == before, "a change is refused in the same way");
    canvas.change(&ids(&["a"]), |e| e.area[0] = 2_000_000.0);
    assert!(canvas == before);
}

/// `[limits]` `canvas_slot`: what the host keeps in a view of its own.
#[test]
fn cnv004_a_slot_holds_a_million_bytes_and_no_more() {
    let slot = |bytes: usize| {
        let slot = Slot {
            kind: "chart".to_owned(),
            name: "Sales".to_owned(),
            data: "x".repeat(bytes),
        };
        object("a", [0.0, 0.0, 100.0, 100.0], Object::Slot(slot))
    };
    let mut canvas = drawing([slot(1_000_000 - 100)]);
    let before = canvas.clone();
    assert_eq!(limit(canvas.replace(slot(1_000_001))), "canvas_slot");
    assert!(canvas == before);
}

/// `CNV-005`
#[test]
fn cnv005_when_one_element_is_refused_none_is_added() {
    let good = |name: &str| shape(name, [0.0, 0.0, 10.0, 10.0]);
    let mut canvas = drawing([good("a")]);
    let before = canvas.clone();
    assert!(
        canvas
            .add_all([good("b"), shape("c", [f32::NAN, 0.0, 1.0, 1.0]), good("d")])
            .is_err()
    );
    assert!(canvas == before);
    let twice = canvas.add_all([good("b"), good("a")]);
    assert!(matches!(twice, Err(ModelError::DuplicateId { id: name, .. }) if name == id("a")));
    assert!(canvas == before);
    assert!(
        canvas.add_all([good("b"), good("b")]).is_err(),
        "two of the same name among the new ones"
    );
    assert!(canvas == before);
}

/// `CNV-050`: two shapes of a group with an arrow between them.
#[test]
fn cnv050_a_copy_keeps_groups_and_attachments_and_has_own_names() {
    let mut elements = vec![
        shape("a", [0.0, 0.0, 100.0, 50.0]),
        shape("b", [300.0, 0.0, 100.0, 50.0]),
        arrow("x", &[[100.0, 25.0], [300.0, 25.0]], Some("a"), Some("b")),
    ];
    elements.iter_mut().for_each(|e| e.groups = ids(&["pair"]));
    let mut canvas = drawing(elements);
    let before = canvas.clone();
    let new = duplicate(&mut canvas, &ids(&["a", "b", "x"]), [0.0, 200.0]);
    assert_eq!((new.len(), canvas.elements().len()), (3, 6));
    for e in before.elements() {
        assert_eq!(canvas.get(&e.id), Some(e), "what was copied stays");
        assert!(!new.contains(&e.id));
    }
    let copies: Vec<&Element> = new.iter().map(|id| canvas.get(id).unwrap()).collect();
    assert_eq!(copies[0].groups.len(), 1);
    assert_ne!(
        copies[0].groups,
        ids(&["pair"]),
        "the group is one of its own"
    );
    assert!(copies.iter().all(|e| e.groups == copies[0].groups));
    let arrow = copies
        .iter()
        .find(|e| matches!(e.form, Form::Line(_)))
        .unwrap();
    let held = line_of(arrow)
        .ends
        .map(|end| canvas.get(&end.expect("held").to).unwrap().area);
    assert_eq!(
        held,
        [[0.0, 200.0, 100.0, 50.0], [300.0, 200.0, 100.0, 50.0]]
    );
}
