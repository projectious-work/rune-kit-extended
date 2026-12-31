#![allow(clippy::unwrap_used)]

use super::*;
use crate::model::canvas::{Attachment, CanvasImage, Head, group, whole};

fn ids(names: &str) -> Vec<Id> {
    names.chars().map(|c| Id::new(c.to_string())).collect()
}

/// `a` and `b`, joined by the arrow `x`, and `c`.
fn board() -> Canvas {
    let mut canvas = Canvas::new();
    for (at, id) in ids("abc").into_iter().enumerate() {
        let area = [at as f32 * 100.0, 0.0, 50.0, 50.0];
        canvas.add(Element::new(id, Form::Rectangle, area)).unwrap();
    }
    let points = [[50.0, 25.0], [100.0, 25.0]];
    let mut arrow = Element::line(Id::new("x"), &points, [Head::None, Head::Arrow]);
    if let Form::Line(line) = &mut arrow.form {
        line.ends = ["a", "b"].map(|to| {
            Some(Attachment {
                to: Id::new(to),
                at: [0.5; 2],
                gap: 0.0,
            })
        });
    }
    canvas.add(arrow).unwrap();
    canvas
}

fn holds(canvas: &Canvas, id: &Id) -> [Option<Id>; 2] {
    match &canvas.get(id).unwrap().form {
        Form::Line(line) => line.ends.clone().map(|end| end.map(|end| end.to)),
        _ => panic!("no line"),
    }
}

fn picture(bytes: &[u8]) -> CanvasImage {
    CanvasImage {
        mime: "image/png".into(),
        bytes: bytes.into(),
    }
}

fn with_picture(bytes: &[u8]) -> Canvas {
    let mut canvas = Canvas::new();
    canvas.add_image(Id::new("p"), picture(bytes)).unwrap();
    let form = Form::Image(Id::new("p"));
    let element = Element::new(Id::new("i"), form, [0.0, 0.0, 9.0, 9.0]);
    canvas.add(element).unwrap();
    canvas
}

#[test]
fn cnv178_copies_get_new_names_and_hold_on_to_each_other() {
    let mut canvas = board();
    let old = group(&mut canvas, &ids("ab")).unwrap();
    let new = duplicate(&mut canvas, &ids("abx"), [10.0, 20.0]);
    assert_eq!((new.len(), canvas.elements().len()), (3, 7));
    let [a, b, x] = new.as_slice() else {
        panic!("three copies");
    };
    assert_eq!(canvas.get(a).unwrap().area, [10.0, 20.0, 50.0, 50.0]);
    assert_eq!(holds(&canvas, x), [Some(a.clone()), Some(b.clone())]);
    assert_eq!(
        holds(&canvas, &Id::new("x")),
        [Some(Id::new("a")), Some(Id::new("b"))]
    );
    assert_eq!(whole(&canvas, a, None), [a.clone(), b.clone()]);
    assert_ne!(canvas.get(a).unwrap().groups, [old]);
    // Without `b`, the end there is loose.
    let new = duplicate(&mut canvas, &ids("ax"), [0.0; 2]);
    assert_eq!(holds(&canvas, &new[1]), [Some(new[0].clone()), None]);
}

#[test]
fn cnv178_the_copy_of_a_part_of_a_group_stays_in_it() {
    let mut canvas = board();
    let whole = group(&mut canvas, &ids("abc")).unwrap();
    let new = duplicate(&mut canvas, &ids("a"), [0.0; 2]);
    assert_eq!(
        canvas.get(&new[0]).unwrap().groups,
        std::slice::from_ref(&whole)
    );
    // In a drawing of its own it is no group any more.
    let out = copy_out(&canvas, &ids("a"));
    assert!(out.elements().all(|e| e.groups.is_empty()));
}

#[test]
fn cnv178_a_frame_is_copied_with_what_it_holds() {
    let mut canvas = board();
    let area = [-10.0, -10.0, 70.0, 70.0];
    let frame = Element::new(Id::new("f"), Form::Frame(String::new()), area);
    canvas.add(frame).unwrap();
    canvas.change(&ids("a"), |e| e.frame = Some(Id::new("f")));
    let new = duplicate(&mut canvas, &ids("f"), [0.0, 500.0]);
    assert_eq!(new.len(), 2);
    let frame = new
        .iter()
        .find(|id| canvas.get(id).unwrap().frame.is_none());
    let held = new
        .iter()
        .find_map(|id| canvas.get(id).unwrap().frame.as_ref());
    assert_eq!(frame, held);
    assert_eq!(copy_out(&canvas, &ids("f")).elements().len(), 2);
    // Something that is put down in a frame belongs to it, and something moved out of it does not.
    let inside = copy_out(&canvas, &ids("c"));
    let new = paste_in(&mut canvas, &inside, [-200.0, 0.0]);
    assert_eq!(canvas.get(&new[0]).unwrap().frame, Some(Id::new("f")));
    let new = duplicate(&mut canvas, &ids("a"), [0.0, 900.0]);
    assert_eq!(canvas.get(&new[0]).unwrap().frame, None);
}

#[test]
fn cnv179_a_drawing_is_pasted_twice_without_a_clash() {
    let board = board();
    let mut canvas = board.clone();
    let copy = copy_out(&canvas, &ids("abx"));
    for count in [7, 10] {
        let new = paste_in(&mut canvas, &copy, [5.0, 5.0]);
        assert_eq!((new.len(), canvas.elements().len()), (3, count));
        assert_eq!(holds(&canvas, &new[2])[0].as_ref(), Some(&new[0]));
    }
    assert!(paste_in(&mut canvas, &Canvas::new(), [0.0; 2]).is_empty());
}

#[test]
fn cnv179_a_picture_with_a_known_name_stays_the_one_it_was() {
    let mut canvas = with_picture(b"one");
    let new = paste_in(&mut canvas, &with_picture(b"two"), [0.0; 2]);
    let shows = |canvas: &Canvas, id: &Id| match &canvas.get(id).unwrap().form {
        Form::Image(id) => canvas.image(id).unwrap().bytes.to_vec(),
        _ => panic!("no picture"),
    };
    assert_eq!(shows(&canvas, &Id::new("i")), b"one");
    assert_eq!(shows(&canvas, &new[0]), b"two");
    // The same pictures are kept once.
    paste_in(&mut canvas, &with_picture(b"one"), [0.0; 2]);
    paste_in(&mut canvas, &with_picture(b"two"), [0.0; 2]);
    assert_eq!(canvas.images().count(), 2);
}

#[test]
fn cnv179_what_does_not_fit_changes_nothing() {
    let mut canvas = with_picture(b"one");
    let before = canvas.clone();
    let far = [f32::INFINITY, 0.0];
    assert!(paste_in(&mut canvas, &with_picture(b"two"), far).is_empty());
    assert!(duplicate(&mut canvas, &ids("i"), far).is_empty());
    assert_eq!(canvas, before);
}

#[test]
fn cnv179_names_of_a_file_do_not_clash_across_kinds() {
    // An element, a group and a picture can have the same name in a drawing from elsewhere.
    let mut from = with_picture(b"one");
    from.change(&ids("i"), |e| e.groups = ids("ip"));
    let mut canvas = from.clone();
    let new = paste_in(&mut canvas, &from, [0.0; 2]);
    let copy = canvas.get(&new[0]).unwrap();
    let mut names: Vec<&Id> = copy.groups.iter().chain([&copy.id]).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 3);
    assert!(names.iter().all(|id| !ids("ip").contains(id)));
}
