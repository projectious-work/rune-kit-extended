#![allow(clippy::unwrap_used)]

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::*;
use crate::model::canvas::{Attachment, Head, group};

fn id(name: &str) -> Id {
    Id::new(name)
}

fn ids(names: &str) -> Vec<Id> {
    names.chars().map(|c| Id::new(c.to_string())).collect()
}

fn drawing(areas: &[(&str, [f32; 4])]) -> Canvas {
    let mut canvas = Canvas::new();
    for (name, area) in areas {
        let element = Element::new(id(name), Form::Rectangle, *area);
        canvas.add(element).unwrap();
    }
    canvas
}

fn area(canvas: &Canvas, name: &str) -> [f32; 4] {
    canvas.get(&id(name)).unwrap().area
}

fn left(canvas: &Canvas, names: &str) -> Vec<f32> {
    let each = names.chars().map(|c| area(canvas, &c.to_string())[0]);
    each.collect()
}

fn three() -> Canvas {
    drawing(&[
        ("a", [0.0, 0.0, 20.0, 20.0]),
        ("b", [30.0, 50.0, 40.0, 40.0]),
        ("c", [100.0, 10.0, 60.0, 10.0]),
    ])
}

/// An arrow that holds on to two elements.
fn join(canvas: &mut Canvas, name: &str, ends: [&str; 2], at: [f32; 2]) {
    let mut arrow = Element::line(id(name), &[[0.0; 2], [9.0; 2]], [Head::None, Head::Arrow]);
    if let Form::Line(line) = &mut arrow.form {
        line.ends = ends.map(|to| {
            Some(Attachment {
                to: id(to),
                at,
                gap: 0.0,
            })
        });
    }
    canvas.add(arrow).unwrap();
    settle(canvas, &[id(name)]);
}

fn close(a: [f32; 4], b: [f32; 4]) {
    let near = a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01);
    assert!(near, "{a:?} is not {b:?}");
}

#[test]
fn cnv160_elements_are_aligned_in_the_box_around_them() {
    for (edge, axis, wanted) in [
        (Edge::Left, 0, [0.0, 0.0, 0.0]),
        (Edge::Center, 0, [70.0, 60.0, 50.0]),
        (Edge::Right, 0, [140.0, 120.0, 100.0]),
        (Edge::Top, 1, [0.0, 0.0, 0.0]),
        (Edge::Middle, 1, [35.0, 25.0, 40.0]),
        (Edge::Bottom, 1, [70.0, 50.0, 80.0]),
    ] {
        let mut canvas = three();
        align(&mut canvas, &ids("abc"), edge);
        let now = ["a", "b", "c"].map(|name| area(&canvas, name)[axis]);
        assert_eq!(now, wanted, "{edge:?}");
    }
}

#[test]
fn cnv160_a_turned_element_is_aligned_by_what_shows() {
    let mut canvas = three();
    canvas.change(&[id("c")], |e| e.angle = FRAC_PI_2);
    align(&mut canvas, &ids("ac"), Edge::Top);
    let c = canvas.get(&id("c")).unwrap();
    // It was the upper one, from -15 on, and `a` went to it.
    close(bounds(c), [125.0, -15.0, 10.0, 60.0]);
    assert!((area(&canvas, "a")[1] + 15.0).abs() < 0.01);
}

#[test]
fn cnv161_a_group_moves_as_one_and_a_single_group_is_opened() {
    let mut canvas = three();
    group(&mut canvas, &ids("ab"));
    align(&mut canvas, &ids("abc"), Edge::Right);
    assert_eq!(left(&canvas, "abc"), [90.0, 120.0, 100.0]);
    align(&mut canvas, &ids("ab"), Edge::Left);
    assert_eq!(left(&canvas, "abc"), [90.0, 90.0, 100.0]);
}

#[test]
fn cnv161_a_frame_takes_along_what_it_holds() {
    let mut canvas = three();
    canvas
        .add(Element::new(
            id("f"),
            Form::Frame(String::new()),
            [20.0, 40.0, 60.0, 60.0],
        ))
        .unwrap();
    canvas.change(&[id("b")], |e| e.frame = Some(id("f")));
    // Chosen with or without its frame, `b` moves once.
    for chosen in ["af", "afb"] {
        let mut canvas = canvas.clone();
        align(&mut canvas, &ids(chosen), Edge::Left);
        assert_eq!(left(&canvas, "afb"), [0.0, 0.0, 10.0]);
    }
}

#[test]
fn cnv162_arrows_follow_and_do_not_count() {
    let mut canvas = three();
    join(&mut canvas, "x", ["a", "b"], [0.5; 2]);
    let mut without = three();
    align(&mut canvas, &ids("abcx"), Edge::Bottom);
    align(&mut without, &ids("abc"), Edge::Bottom);
    for name in ["a", "b", "c"] {
        assert_eq!(area(&canvas, name), area(&without, name));
    }
    let points = canvas.get(&id("x")).unwrap().points();
    // From the right side of `a` to the left side of `b`, between their middles.
    // It ends before the lines of the edges, which have a width.
    assert!((points[0][0] - 20.0).abs() < 2.0 && (points[1][0] - 30.0).abs() < 2.0);
}

#[test]
fn cnv163_the_room_between_elements_becomes_even() {
    let mut canvas = drawing(&[
        ("c", [200.0, 0.0, 50.0, 10.0]),
        ("a", [0.0, 0.0, 20.0, 10.0]),
        ("b", [30.0, 0.0, 80.0, 10.0]),
        ("d", [111.0, 0.0, 10.0, 10.0]),
    ]);
    distribute(&mut canvas, &ids("abcd"), false);
    assert_eq!(left(&canvas, "abdc"), [0.0, 50.0, 160.0, 200.0]);
    let before = canvas.clone();
    distribute(&mut canvas, &ids("ab"), false);
    assert_eq!(canvas, before, "two are always even");
}

#[test]
fn cnv163_without_room_the_middles_become_even() {
    let mut canvas = drawing(&[
        ("a", [0.0, 0.0, 10.0, 100.0]),
        ("b", [0.0, 30.0, 10.0, 60.0]),
        ("c", [0.0, 60.0, 10.0, 100.0]),
    ]);
    distribute(&mut canvas, &ids("abc"), true);
    assert_eq!(area(&canvas, "a")[1], 0.0);
    assert_eq!(area(&canvas, "b")[1], 50.0);
    assert_eq!(area(&canvas, "c")[1], 60.0);
}

#[test]
fn cnv164_what_is_mirrored_twice_is_as_before() {
    let mut canvas = three();
    canvas.change(&[id("b")], |e| e.angle = 0.5);
    let arrow = Element::new(
        id("s"),
        Form::Shape(Outline::ArrowLeft),
        [0.0, 0.0, 9.0, 9.0],
    );
    canvas.add(arrow).unwrap();
    let line = Element::line(id("l"), &[[0.0, 0.0], [50.0, 10.0]], [Head::None; 2]);
    canvas.add(line).unwrap();
    join(&mut canvas, "x", ["a", "c"], [0.1, 0.2]);
    let before = canvas.clone();
    let all = ids("abcslx");
    for down in [false, true] {
        flip(&mut canvas, &all, down);
        if !down {
            assert_eq!(area(&canvas, "a"), [140.0, 0.0, 20.0, 20.0]);
            let form = &canvas.get(&id("s")).unwrap().form;
            assert_eq!(*form, Form::Shape(Outline::ArrowRight));
            let points = canvas.get(&id("l")).unwrap().points();
            assert_eq!(points, [[160.0, 0.0], [110.0, 10.0]]);
            let angle = canvas.get(&id("b")).unwrap().angle;
            assert!((angle - (TAU - 0.5)).abs() < 1e-5);
        }
        flip(&mut canvas, &all, down);
        for (now, old) in canvas.elements().zip(before.elements()) {
            close(now.area, old.area);
            assert!((now.angle - old.angle).abs() < 1e-5);
        }
    }
}

#[test]
fn cnv164_an_arrow_holds_on_to_the_mirrored_point() {
    let mut canvas = three();
    join(&mut canvas, "x", ["a", "c"], [0.25, 0.5]);
    // The arrow itself is not chosen.
    flip(&mut canvas, &ids("a"), false);
    let Form::Line(line) = &canvas.get(&id("x")).unwrap().form else {
        panic!("an arrow is a line");
    };
    let at = line.ends.clone().map(|end| end.unwrap().at);
    assert_eq!(at, [[0.75, 0.5], [0.25, 0.5]]);
}

#[test]
fn cnv167_elements_go_from_one_box_to_another() {
    let mut canvas = three();
    canvas.change(&[id("b")], |e| e.label = Some(Words::new("Label")));
    let text = Element::new(
        id("t"),
        Form::Text(Words::new("Text")),
        [0.0, 80.0, 40.0, 10.0],
    );
    canvas.add(text).unwrap();
    let all = ids("abct");
    let from = [0.0, 0.0, 160.0, 90.0];
    let mut even = canvas.clone();
    resize(&mut even, &all, from, [10.0, 0.0, 320.0, 180.0]);
    assert_eq!(area(&even, "b"), [70.0, 100.0, 80.0, 80.0]);
    assert_eq!(area(&even, "t"), [10.0, 160.0, 80.0, 20.0]);
    let size = |canvas: &Canvas, name| canvas.get(&id(name)).unwrap().words().unwrap().size;
    assert_eq!((size(&even, "b"), size(&even, "t")), (40.0, 40.0));
    // Only wider: the letters stay as they are.
    resize(&mut canvas, &all, from, [0.0, 0.0, 320.0, 90.0]);
    assert_eq!(area(&canvas, "b"), [60.0, 50.0, 80.0, 40.0]);
    assert_eq!(area(&canvas, "t"), [20.0, 80.0, 40.0, 10.0]);
    assert_eq!((size(&canvas, "b"), size(&canvas, "t")), (20.0, 20.0));
}

#[test]
fn cnv167_what_is_turned_keeps_its_shape() {
    let mut canvas = three();
    canvas.change(&[id("a")], |e| e.angle = 0.7);
    canvas.change(&[id("c")], |e| e.angle = FRAC_PI_2);
    let from = [0.0, 0.0, 100.0, 100.0];
    resize(&mut canvas, &ids("ac"), from, [0.0, 0.0, 50.0, 200.0]);
    assert_eq!(area(&canvas, "a")[2..], [10.0, 10.0]);
    // It stands upright, so that its own width is its height.
    assert_eq!(area(&canvas, "c")[2..], [120.0, 5.0]);
}

#[test]
fn cnv167_a_box_without_a_size_stays_usable() {
    let mut canvas = three();
    let flat = [0.0, 0.0, 160.0, 0.0];
    resize(&mut canvas, &ids("abc"), flat, [0.0, 0.0, 0.0, 0.0]);
    let sizes = canvas.elements().map(|e| [e.area[2], e.area[3]]);
    assert!(sizes.flatten().all(|size| size > 0.0 && size.is_finite()));
}

#[test]
fn cnv168_elements_turn_together_around_a_point() {
    let mut canvas = three();
    join(&mut canvas, "x", ["a", "b"], [0.5; 2]);
    let before = canvas.clone();
    rotate(&mut canvas, &ids("abx"), [0.0, 0.0], PI);
    close(area(&canvas, "a"), [-20.0, -20.0, 20.0, 20.0]);
    close(area(&canvas, "b"), [-70.0, -90.0, 40.0, 40.0]);
    assert_eq!(area(&canvas, "c"), area(&before, "c"));
    let points = |canvas: &Canvas| canvas.get(&id("x")).unwrap().points();
    for (now, old) in points(&canvas).iter().zip(points(&before)) {
        assert!((now[0] + old[0]).abs() < 0.01 && (now[1] + old[1]).abs() < 0.01);
    }
}

#[test]
fn cnv168_a_loose_elbow_line_stays_level_and_upright() {
    let mut canvas = Canvas::new();
    let points = [[0.0, 0.0], [50.0, 0.0], [50.0, 80.0]];
    let mut line = Element::line(id("e"), &points, [Head::None; 2]);
    if let Form::Line(line) = &mut line.form {
        line.course = Course::Elbow;
    }
    canvas.add(line).unwrap();
    rotate(&mut canvas, &ids("e"), [0.0, 0.0], 0.6);
    let line = canvas.get(&id("e")).unwrap();
    assert_eq!(line.angle, 0.0);
    let straight =
        |p: &[[f32; 2]]| (p[0][0] - p[1][0]).abs() < 0.01 || (p[0][1] - p[1][1]).abs() < 0.01;
    assert!(
        line.points().windows(2).all(straight),
        "{:?}",
        line.points()
    );
}

#[test]
fn cnv169_nothing_and_unknown_elements_change_nothing() {
    let mut canvas = three();
    for chosen in [Vec::new(), ids("z")] {
        align(&mut canvas, &chosen, Edge::Left);
        distribute(&mut canvas, &chosen, true);
        flip(&mut canvas, &chosen, true);
        resize(&mut canvas, &chosen, [0.0; 4], [1.0; 4]);
        rotate(&mut canvas, &chosen, [0.0; 2], 1.0);
    }
    assert_eq!(canvas, three());
}
