//! Arranging, frames, snapping, finding and copying (`CNV-160` to `CNV-179`).

use std::f32::consts::{FRAC_PI_2, PI};

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Canvas, CanvasFont, Course, Edge, Element, Form, Guide, Mind, Object, Outline, PenLine, Table,
    Topic, align, bounds, copy_out, distribute, duplicate, fill_frame, find, flip, frame_around,
    frame_at, group, paste_in, refit, resize, rotate, snap, ungroup, with_framed,
};

use crate::board::{
    arrow, assert_near, assert_points, card, connector, drawing, frame, hold, id, ids, labelled,
    line, line_of, near, note, outlined, shape, text, way_of,
};
use crate::drawing::picture;

fn area(canvas: &Canvas, name: &str) -> [f32; 4] {
    canvas
        .get(&id(name))
        .unwrap_or_else(|| panic!("no {name}"))
        .area
}

fn grouped(mut e: Element, groups: &[&str]) -> Element {
    e.groups = ids(groups);
    e
}

fn framed(mut e: Element, frame: &str) -> Element {
    e.frame = Some(id(frame));
    e
}

fn groups(canvas: &Canvas, name: &str) -> Vec<Id> {
    canvas.get(&id(name)).unwrap().groups.clone()
}

/// The box around all three: from 0 to 300 and from 0 to 200, its middle at (150, 100).
fn three() -> Canvas {
    drawing([
        shape("a", [0.0, 40.0, 100.0, 20.0]),
        shape("b", [120.0, 0.0, 40.0, 40.0]),
        shape("c", [240.0, 140.0, 60.0, 60.0]),
    ])
}

/// `CNV-160`
#[test]
fn cnv160_elements_are_aligned_in_the_box_around_them() {
    let expected: [(Edge, [[f32; 2]; 3]); 6] = [
        (Edge::Left, [[0.0, 40.0], [0.0, 0.0], [0.0, 140.0]]),
        (Edge::Center, [[100.0, 40.0], [130.0, 0.0], [120.0, 140.0]]),
        (Edge::Right, [[200.0, 40.0], [260.0, 0.0], [240.0, 140.0]]),
        (Edge::Top, [[0.0, 0.0], [120.0, 0.0], [240.0, 0.0]]),
        (Edge::Middle, [[0.0, 90.0], [120.0, 80.0], [240.0, 70.0]]),
        (Edge::Bottom, [[0.0, 180.0], [120.0, 160.0], [240.0, 140.0]]),
    ];
    for (edge, places) in expected {
        let mut canvas = three();
        align(&mut canvas, &ids(&["a", "b", "c"]), edge);
        for (name, place) in ["a", "b", "c"].into_iter().zip(places) {
            assert_near(&area(&canvas, name)[..2], &place, 0.01);
        }
    }
}

/// `CNV-160`: a box of 100 by 20, turned upright around its middle, shows from 40 to 60.
#[test]
fn cnv160_a_turned_element_is_measured_by_what_shows() {
    let mut turned = shape("a", [200.0, 0.0, 100.0, 20.0]);
    turned.angle = FRAC_PI_2;
    let mut canvas = drawing([turned, shape("b", [0.0, 200.0, 50.0, 50.0])]);
    align(&mut canvas, &ids(&["a", "b"]), Edge::Left);
    assert_near(
        &bounds(canvas.get(&id("a")).unwrap()),
        &[0.0, -40.0, 20.0, 100.0],
        0.1,
    );
}

/// `CNV-161`
#[test]
fn cnv161_a_whole_group_and_a_frame_with_its_elements_move_as_one() {
    let mut canvas = drawing([
        shape("a", [0.0, 0.0, 50.0, 50.0]),
        grouped(shape("b", [200.0, 100.0, 50.0, 50.0]), &["g"]),
        grouped(shape("c", [300.0, 150.0, 50.0, 50.0]), &["g"]),
        frame("f", [500.0, 300.0, 200.0, 200.0]),
        framed(shape("d", [520.0, 330.0, 50.0, 50.0]), "f"),
    ]);
    align(&mut canvas, &ids(&["a", "b", "c", "f"]), Edge::Left);
    assert_near(&area(&canvas, "b"), &[0.0, 100.0, 50.0, 50.0], 0.01);
    assert_near(&area(&canvas, "c"), &[100.0, 150.0, 50.0, 50.0], 0.01);
    assert_near(&area(&canvas, "f"), &[0.0, 300.0, 200.0, 200.0], 0.01);
    assert_near(&area(&canvas, "d"), &[20.0, 330.0, 50.0, 50.0], 0.01);
}

/// `CNV-161`
#[test]
fn cnv161_where_only_one_group_is_chosen_its_parts_are_arranged() {
    let mut canvas = three();
    canvas.change(&ids(&["a", "b", "c"]), |e| e.groups = ids(&["g"]));
    align(&mut canvas, &ids(&["a", "b", "c"]), Edge::Left);
    for name in ["a", "b", "c"] {
        assert!(near(area(&canvas, name)[0], 0.0, 0.01));
    }
}

/// `CNV-162`: the arrow reaches far to the left, which does not count.
#[test]
fn cnv162_an_arrow_that_holds_on_does_not_count_and_follows() {
    let mut x = arrow(
        "x",
        &[[0.0, 20.0], [-500.0, 300.0], [200.0, 220.0]],
        Some("a"),
        Some("b"),
    );
    connector(&mut x).course = Course::Sharp;
    let mut canvas = drawing([
        shape("a", [0.0, 0.0, 100.0, 40.0]),
        shape("b", [200.0, 200.0, 100.0, 40.0]),
        x,
    ]);
    align(&mut canvas, &ids(&["a", "b", "x"]), Edge::Left);
    assert_near(&area(&canvas, "a"), &[0.0, 0.0, 100.0, 40.0], 0.01);
    assert_near(&area(&canvas, "b"), &[0.0, 200.0, 100.0, 40.0], 0.01);
    let end = *canvas.get(&id("x")).unwrap().points().last().unwrap();
    assert!(
        end[0] < 101.0 + 8.0 && end[0] > -9.0 && end[1] > 191.0 && end[1] < 249.0,
        "{end:?} is at b"
    );
}

/// `CNV-163`: from 0 to 400 there are 100 + 40 + 60 points of boxes, so 200 remain for two gaps.
#[test]
fn cnv163_the_room_between_elements_becomes_even() {
    let mut canvas = drawing([
        shape("a", [0.0, 0.0, 100.0, 10.0]),
        shape("b", [110.0, 50.0, 40.0, 10.0]),
        shape("c", [340.0, 90.0, 60.0, 10.0]),
    ]);
    let all = ids(&["c", "a", "b"]);
    distribute(&mut canvas, &all, false);
    assert_near(&area(&canvas, "a"), &[0.0, 0.0, 100.0, 10.0], 0.01);
    assert_near(&area(&canvas, "b"), &[200.0, 50.0, 40.0, 10.0], 0.01);
    assert_near(&area(&canvas, "c"), &[340.0, 90.0, 60.0, 10.0], 0.01);
    // Down: from 0 to 100 with three boxes of 10, so 35 between each.
    distribute(&mut canvas, &all, true);
    assert_near(&area(&canvas, "b"), &[200.0, 45.0, 40.0, 10.0], 0.01);
}

/// `CNV-163`: 100 + 180 + 100 points of boxes do not fit into 260; the middles are at 50 and 210.
#[test]
fn cnv163_without_room_the_middles_become_even() {
    let mut canvas = drawing([
        shape("a", [0.0, 0.0, 100.0, 10.0]),
        shape("b", [20.0, 0.0, 180.0, 10.0]),
        shape("c", [160.0, 0.0, 100.0, 10.0]),
    ]);
    distribute(&mut canvas, &ids(&["a", "b", "c"]), false);
    assert!(near(area(&canvas, "a")[0], 0.0, 0.01) && near(area(&canvas, "c")[0], 160.0, 0.01));
    assert!(
        near(area(&canvas, "b")[0] + 90.0, 130.0, 0.01),
        "{:?}",
        area(&canvas, "b")
    );
}

/// `CNV-163`: two elements have nothing to make even.
#[test]
fn cnv163_two_elements_stay() {
    let mut canvas = drawing([
        shape("a", [0.0, 0.0, 10.0, 10.0]),
        shape("b", [70.0, 0.0, 10.0, 10.0]),
    ]);
    let before = canvas.clone();
    distribute(&mut canvas, &ids(&["a", "b"]), false);
    assert!(canvas == before);
}

/// `CNV-164`: mirrored in the box from 0 to 400; what was at `x` comes to `400 - x`.
#[test]
fn cnv164_elements_are_mirrored_in_the_box_around_them() {
    let pen = Form::Pen(PenLine {
        points: vec![[100.0, 0.0], [130.0, 20.0], [200.0, 10.0]],
        pressures: Vec::new(),
    });
    let mut turned = shape("turned", [200.0, 0.0, 100.0, 50.0]);
    turned.angle = 0.3;
    let mut canvas = drawing([
        shape("a", [0.0, 0.0, 50.0, 50.0]),
        shape("end", [350.0, 0.0, 50.0, 200.0]),
        line("line", &[[10.0, 60.0], [110.0, 90.0]]),
        Element::new(id("pen"), pen, [100.0, 0.0, 100.0, 20.0]),
        outlined("right", Outline::ArrowRight, [60.0, 100.0, 80.0, 40.0]),
        text("words", [200.0, 100.0, 60.0, 20.0], "Words"),
        turned,
    ]);
    let all: Vec<Id> = canvas.elements().map(|e| e.id.clone()).collect();
    let before = canvas.clone();
    flip(&mut canvas, &all, false);
    let get = |name: &str| canvas.get(&id(name)).unwrap();
    assert_near(&get("a").area, &[350.0, 0.0, 50.0, 50.0], 0.01);
    assert_near(&get("end").area, &[0.0, 0.0, 50.0, 200.0], 0.01);
    assert_points(&get("line").points(), &[[390.0, 60.0], [290.0, 90.0]], 0.01);
    assert_points(
        &get("pen").points(),
        &[[300.0, 0.0], [270.0, 20.0], [200.0, 10.0]],
        0.01,
    );
    assert_eq!(get("right").form, Form::Shape(Outline::ArrowLeft));
    assert_near(&get("right").area, &[260.0, 100.0, 80.0, 40.0], 0.01);
    assert_eq!(get("words").words().unwrap().text, "Words");
    assert_near(&get("words").area, &[140.0, 100.0, 60.0, 20.0], 0.01);
    assert!(
        near(get("words").angle, 0.0, 0.001),
        "a text stays readable"
    );
    assert_near(&get("turned").area, &[100.0, 0.0, 100.0, 50.0], 0.01);
    assert!(
        near((get("turned").angle + 0.3).sin(), 0.0, 0.001),
        "turned the other way"
    );
    flip(&mut canvas, &all, false);
    for e in before.elements() {
        assert_near(&canvas.get(&e.id).unwrap().area, &e.area, 0.02);
    }
}

/// `CNV-164`: a point at a tenth of the width from the left comes to nine tenths.
#[test]
fn cnv164_arrows_hold_on_to_the_mirrored_point_and_shapes_change_up_and_down() {
    let mut x = arrow("x", &[[10.0, 0.0], [200.0, 300.0]], None, None);
    connector(&mut x).ends = [Some(hold("a", [0.1, 0.2], 4.0)), None];
    let mut canvas = drawing([outlined("a", Outline::ArrowUp, [0.0, 0.0, 100.0, 60.0]), x]);
    let all = ids(&["a", "x"]);
    flip(&mut canvas, &all, false);
    let held = line_of(canvas.get(&id("x")).unwrap()).ends[0]
        .clone()
        .unwrap();
    assert_near(&held.at, &[0.9, 0.2], 0.001);
    assert_eq!(
        canvas.get(&id("a")).unwrap().form,
        Form::Shape(Outline::ArrowUp)
    );
    flip(&mut canvas, &all, true);
    let held = line_of(canvas.get(&id("x")).unwrap()).ends[0]
        .clone()
        .unwrap();
    assert_near(&held.at, &[0.9, 0.8], 0.001);
    assert_eq!(
        canvas.get(&id("a")).unwrap().form,
        Form::Shape(Outline::ArrowDown)
    );
}

/// `CNV-165`: groups are named from the innermost.
#[test]
fn cnv165_groups_hold_groups_and_are_taken_apart_from_the_outside() {
    let mut canvas = three();
    let inner = group(&mut canvas, &ids(&["a", "b"])).expect("a group");
    assert!(
        group(&mut canvas, &ids(&["a", "b"])).is_none(),
        "not again of the same elements"
    );
    assert_eq!(groups(&canvas, "a"), std::slice::from_ref(&inner));
    let outer = group(&mut canvas, &ids(&["a", "b", "c"])).expect("a group around");
    assert_eq!(groups(&canvas, "a"), [inner.clone(), outer.clone()]);
    assert_eq!(groups(&canvas, "c"), [outer]);
    ungroup(&mut canvas, &ids(&["a", "b", "c"]));
    assert_eq!(groups(&canvas, "a"), std::slice::from_ref(&inner));
    assert_eq!(groups(&canvas, "b"), [inner]);
    assert!(groups(&canvas, "c").is_empty());
    ungroup(&mut canvas, &ids(&["a", "b"]));
    assert!(groups(&canvas, "a").is_empty());
}

/// `CNV-166`
#[test]
fn cnv166_a_group_of_some_members_stands_within_their_group() {
    let mut canvas =
        drawing(["a", "b", "c"].map(|n| grouped(shape(n, [0.0, 0.0, 10.0, 10.0]), &["outer"])));
    let new = group(&mut canvas, &ids(&["a", "b"])).unwrap();
    assert_eq!(groups(&canvas, "a"), [new.clone(), id("outer")]);
    assert_eq!(groups(&canvas, "b"), [new, id("outer")]);
    assert_eq!(groups(&canvas, "c"), [id("outer")]);
}

/// `CNV-166`: `c` leaves the group of `b`, in which `b` alone remains, so that it ends.
#[test]
fn cnv166_a_group_with_one_member_left_ends() {
    let mut canvas = drawing([
        shape("a", [0.0, 0.0, 10.0, 10.0]),
        grouped(shape("b", [20.0, 0.0, 10.0, 10.0]), &["old"]),
        grouped(shape("c", [40.0, 0.0, 10.0, 10.0]), &["old"]),
    ]);
    let new = group(&mut canvas, &ids(&["a", "c"])).unwrap();
    assert_eq!(groups(&canvas, "a"), std::slice::from_ref(&new));
    assert_eq!(groups(&canvas, "c"), [new]);
    assert!(groups(&canvas, "b").is_empty());
}

/// `CNV-167`: from 200 by 100 to 400 by 150, so twice as wide and 1.5 times as high. Letters grow by
/// what both sides have in common, which is at least 1.5 and at most 2.
#[test]
fn cnv167_several_elements_are_scaled_from_one_box_to_the_other() {
    let mut words = text("words", [100.0, 50.0, 100.0, 50.0], "Words");
    let size = words.words().unwrap().size;
    words.angle = 0.0;
    let mut canvas = drawing([
        shape("a", [0.0, 0.0, 50.0, 50.0]),
        line("x", &[[50.0, 0.0], [200.0, 100.0]]),
        words,
    ]);
    resize(
        &mut canvas,
        &ids(&["a", "x", "words"]),
        [0.0, 0.0, 200.0, 100.0],
        [10.0, 20.0, 400.0, 150.0],
    );
    assert_near(&area(&canvas, "a"), &[10.0, 20.0, 100.0, 75.0], 0.01);
    assert_points(
        &canvas.get(&id("x")).unwrap().points(),
        &[[110.0, 20.0], [410.0, 170.0]],
        0.01,
    );
    let words = canvas.get(&id("words")).unwrap();
    let factor = words.words().unwrap().size / size;
    assert!((1.49..=2.01).contains(&factor), "letters grow by {factor}");
}

/// `CNV-167`: where only the width changes, both sides have nothing in common, and letters stay. Where
/// both sides change by the same, letters do too.
#[test]
fn cnv167_letters_change_by_what_both_sides_have_in_common() {
    let sized = |to: [f32; 4]| {
        let mut canvas = drawing([
            labelled("a", [0.0, 0.0, 100.0, 100.0], "Words"),
            shape("b", [100.0, 0.0, 100.0, 100.0]),
        ]);
        let before = canvas.get(&id("a")).unwrap().words().unwrap().size;
        resize(&mut canvas, &ids(&["a", "b"]), [0.0, 0.0, 200.0, 100.0], to);
        canvas.get(&id("a")).unwrap().words().unwrap().size / before
    };
    assert!(near(sized([0.0, 0.0, 400.0, 100.0]), 1.0, 0.01));
    assert!(near(sized([0.0, 0.0, 400.0, 200.0]), 2.0, 0.01));
}

/// `CNV-167`: turned by 0.5 it stays twice as wide as high; turned by a quarter, its own width is what
/// shows as height.
#[test]
fn cnv167_a_turned_element_keeps_its_shape_and_no_size_becomes_zero() {
    let turned = |angle: f32| {
        let mut e = shape("a", [50.0, 50.0, 100.0, 50.0]);
        e.angle = angle;
        let mut canvas = drawing([e, shape("b", [200.0, 200.0, 50.0, 50.0])]);
        resize(
            &mut canvas,
            &ids(&["a", "b"]),
            [0.0, 0.0, 250.0, 250.0],
            [0.0, 0.0, 500.0, 250.0],
        );
        area(&canvas, "a")
    };
    let [_, _, w, h] = turned(0.5);
    assert!(near(w / h, 2.0, 0.01), "{w} by {h}");
    let [_, _, w, h] = turned(FRAC_PI_2);
    assert_near(&[w, h], &[100.0, 100.0], 0.05);
    let mut canvas = three();
    resize(
        &mut canvas,
        &ids(&["a", "b", "c"]),
        [0.0, 0.0, 300.0, 200.0],
        [0.0, 0.0, 0.0, 0.0],
    );
    for name in ["a", "b", "c"] {
        let [x, y, w, h] = area(&canvas, name);
        assert!(
            w > 0.0 && h > 0.0 && x.is_finite() && y.is_finite(),
            "{name} is {w} by {h}"
        );
    }
}

/// `CNV-168`: a right angle around (100, 100) takes (x, y) to (200 - y, x).
#[test]
fn cnv168_several_elements_turn_around_one_point() {
    let mut elbow = line("x", &[[0.0, 0.0], [60.0, 0.0], [60.0, 80.0], [150.0, 80.0]]);
    connector(&mut elbow).course = Course::Elbow;
    let start = || {
        drawing([
            shape("a", [0.0, 0.0, 40.0, 20.0]),
            line("y", &[[0.0, 0.0], [50.0, 10.0]]),
            elbow.clone(),
        ])
    };
    let mut canvas = start();
    rotate(
        &mut canvas,
        &ids(&["a", "y", "x"]),
        [100.0, 100.0],
        FRAC_PI_2,
    );
    let a = canvas.get(&id("a")).unwrap();
    assert_near(&bounds(a), &[180.0, 0.0, 20.0, 40.0], 0.05);
    let y = canvas.get(&id("y")).unwrap();
    assert_near(
        &bounds(y)[..2],
        &[190.0 - y.look.width, 0.0 - y.look.width],
        y.look.width + 0.1,
    );
    for angle in [FRAC_PI_2, 0.4, 1.1] {
        let mut canvas = start();
        rotate(&mut canvas, &ids(&["a", "x"]), [100.0, 100.0], angle);
        let x = canvas.get(&id("x")).unwrap();
        assert!(
            near((2.0 * x.angle).sin(), 0.0, 0.001),
            "an elbow line turns by quarters only: {}",
            x.angle
        );
        for p in way_of(x).windows(2) {
            assert!(
                near(p[0][0], p[1][0], 0.02) || near(p[0][1], p[1][1], 0.02),
                "{p:?} slants"
            );
        }
    }
}

/// `CNV-169`
#[test]
fn cnv169_nothing_chosen_changes_nothing() {
    for chosen in [Vec::new(), ids(&["unknown", "other", "third"])] {
        let mut canvas = three();
        let before = canvas.clone();
        align(&mut canvas, &chosen, Edge::Right);
        distribute(&mut canvas, &chosen, true);
        flip(&mut canvas, &chosen, false);
        resize(
            &mut canvas,
            &chosen,
            [0.0, 0.0, 1.0, 1.0],
            [0.0, 0.0, 9.0, 9.0],
        );
        rotate(&mut canvas, &chosen, [5.0, 5.0], PI);
        assert!(group(&mut canvas, &chosen).is_none());
        ungroup(&mut canvas, &chosen);
        assert!(frame_around(&mut canvas, &chosen, "Name").is_none());
        assert!(duplicate(&mut canvas, &chosen, [5.0, 5.0]).is_empty());
        refit(&mut canvas, &chosen);
        assert!(canvas == before);
        assert!(copy_out(&canvas, &chosen).is_empty());
    }
}

/// `CNV-170`
#[test]
fn cnv170_an_element_counts_to_the_frame_that_holds_its_middle() {
    let canvas = drawing([frame("f", [0.0, 0.0, 200.0, 200.0])]);
    assert_eq!(
        frame_at(&canvas, [150.0, 50.0, 90.0, 20.0]),
        Some(id("f")),
        "the middle at 195 is within"
    );
    assert_eq!(
        frame_at(&canvas, [160.0, 50.0, 90.0, 20.0]),
        None,
        "the middle at 205 is not"
    );
    assert_eq!(
        frame_at(&canvas, [-10.0, -10.0, 220.0, 220.0]),
        None,
        "a box that reaches around it"
    );
}

/// `CNV-170`
#[test]
fn cnv170_a_new_frame_takes_in_what_is_without_one_and_lets_go_of_the_rest() {
    let mut canvas = drawing([
        shape("in", [20.0, 20.0, 40.0, 40.0]),
        framed(shape("other", [80.0, 20.0, 40.0, 40.0]), "g"),
        framed(shape("out", [500.0, 20.0, 40.0, 40.0]), "f"),
        frame("g", [60.0, 0.0, 100.0, 100.0]),
        frame("f", [0.0, 0.0, 200.0, 200.0]),
    ]);
    fill_frame(&mut canvas, &id("f"));
    let held = |name: &str| canvas.get(&id(name)).unwrap().frame.clone();
    assert_eq!(held("in"), Some(id("f")));
    assert_eq!(held("other"), Some(id("g")), "it has a frame");
    assert_eq!(held("out"), None, "it is outside");
    assert_eq!(
        (held("g"), held("f")),
        (None, None),
        "frames do not stand in frames"
    );
}

/// `CNV-171`: of two frames over each other the upper one counts; within its own frame an element stays there.
#[test]
fn cnv171_moved_elements_count_to_the_frame_where_they_are() {
    let mut canvas = drawing([
        frame("low", [0.0, 0.0, 200.0, 200.0]),
        frame("top", [100.0, 0.0, 200.0, 200.0]),
        shape("free", [120.0, 50.0, 20.0, 20.0]),
        framed(shape("own", [120.0, 100.0, 20.0, 20.0]), "low"),
        framed(shape("gone", [900.0, 0.0, 20.0, 20.0]), "low"),
        grouped(shape("one", [180.0, 150.0, 60.0, 20.0]), &["g"]),
        grouped(shape("two", [320.0, 150.0, 20.0, 20.0]), &["g"]),
    ]);
    refit(&mut canvas, &ids(&["free", "own", "gone", "one", "two"]));
    let held = |name: &str| canvas.get(&id(name)).unwrap().frame.clone();
    assert_eq!(held("free"), Some(id("top")));
    assert_eq!(held("own"), Some(id("low")));
    assert_eq!(held("gone"), None);
    assert_eq!(held("one"), held("two"), "a group has one frame");
}

/// `CNV-172`: around a box from (10, 20) to (210, 140).
#[test]
fn cnv172_a_frame_is_put_around_a_choice() {
    let mut canvas = drawing([
        shape("a", [10.0, 20.0, 100.0, 50.0]),
        shape("b", [110.0, 90.0, 100.0, 50.0]),
        shape("c", [600.0, 0.0, 10.0, 10.0]),
    ]);
    let new = frame_around(&mut canvas, &ids(&["a", "b"]), "Plan").unwrap();
    let around = canvas.get(&new).unwrap();
    assert_eq!(around.form, Form::Frame("Plan".to_owned()));
    assert_near(&around.area, &[-10.0, 0.0, 240.0, 160.0], 0.01);
    for (name, held) in [
        ("a", Some(new.clone())),
        ("b", Some(new.clone())),
        ("c", None),
    ] {
        assert_eq!(canvas.get(&id(name)).unwrap().frame, held);
    }
    let mut both = with_framed(&canvas, std::slice::from_ref(&new));
    both.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    let mut expected = vec![id("a"), id("b"), new];
    expected.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    assert_eq!(both, expected);
}

const ALL: [bool; 4] = [true; 4];

/// `CNV-173`: the left edge at 103 is 3 from the edge of the other at 100, within a reach of 5.
#[test]
fn cnv173_edges_and_middles_snap_to_those_of_others() {
    let other = [100.0, 0.0, 200.0, 100.0];
    let by = |moving: [f32; 4], sides| snap(moving, sides, &[other], 5.0, None).by;
    assert_near(&by([103.0, 400.0, 37.0, 21.0], ALL), &[-3.0, 0.0], 0.001);
    assert_near(&by([259.0, 400.0, 37.0, 21.0], ALL), &[4.0, 0.0], 0.001);
    assert_near(&by([179.0, 400.0, 38.0, 21.0], ALL), &[2.0, 0.0], 0.001);
    assert_near(&by([500.0, 52.0, 38.0, 21.0], ALL)[1..], &[-2.0], 0.001);
    assert_near(&by([107.0, 400.0, 37.0, 21.0], ALL), &[0.0, 0.0], 0.001);
}

/// `CNV-173`: three elements stand on the line at 100, from 0 to 420.
#[test]
fn cnv173_one_line_shows_along_all_elements_on_it() {
    let others = [[100.0, 0.0, 51.0, 33.0], [100.0, 200.0, 77.0, 21.0]];
    let snapped = snap([102.0, 400.0, 37.0, 20.0], ALL, &others, 5.0, None);
    let upright: Vec<_> = snapped
        .guides
        .iter()
        .filter_map(|g| match g {
            Guide::Line(a, b) if near(a[0], 100.0, 0.01) && near(b[0], 100.0, 0.01) => {
                Some([a[1].min(b[1]), a[1].max(b[1])])
            }
            _ => None,
        })
        .collect();
    assert_eq!(upright.len(), 1, "{:?}", snapped.guides);
    assert!(
        upright[0][0] <= 0.01 && upright[0][1] >= 419.99,
        "{upright:?}"
    );
}

/// `CNV-173`: only the edge that is dragged moves; the reading of `sides` is left, top, right, bottom.
#[test]
fn cnv173_an_edge_that_does_not_move_does_not_snap() {
    let others = [[300.0, 500.0, 50.0, 50.0]];
    // The right edge at 297 is near 300, and nothing else is.
    let moving = [100.0, 0.0, 197.0, 40.0];
    assert_near(
        &snap(moving, [false, false, true, false], &others, 5.0, None).by,
        &[3.0, 0.0],
        0.001,
    );
    assert_near(
        &snap(moving, [true, false, false, false], &others, 5.0, None).by,
        &[0.0, 0.0],
        0.001,
    );
}

/// `CNV-174`: between 50 and 350 a box of 40 is in the middle at 180; beside two that are 30 apart it
/// stands 30 further.
#[test]
fn cnv174_an_element_snaps_between_two_neighbours_and_beside_two() {
    let gaps = |guides: &[Guide]| {
        guides
            .iter()
            .filter_map(|g| match g {
                Guide::Gap(a, b) => Some((b[0] - a[0]).abs()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let others = [[0.0, 0.0, 50.0, 90.0], [350.0, 0.0, 51.0, 90.0]];
    let snapped = snap([183.0, 11.0, 40.0, 40.0], ALL, &others, 5.0, None);
    assert!(near(snapped.by[0], -3.0, 0.001), "{snapped:?}");
    assert_eq!(gaps(&snapped.guides).len(), 2, "{snapped:?}");
    assert!(
        gaps(&snapped.guides).iter().all(|g| near(*g, 130.0, 0.01)),
        "{snapped:?}"
    );
    let others = [[0.0, 0.0, 50.0, 90.0], [80.0, 0.0, 61.0, 90.0]];
    let snapped = snap([169.0, 11.0, 47.0, 40.0], ALL, &others, 5.0, None);
    assert!(
        near(snapped.by[0], 2.0, 0.001),
        "141 and 30 are 171: {snapped:?}"
    );
    assert!(gaps(&snapped.guides).len() >= 2);
    assert!(
        gaps(&snapped.guides).iter().all(|g| near(*g, 30.0, 0.01)),
        "{snapped:?}"
    );
}

/// `CNV-176`
#[test]
fn cnv176_a_grid_holds_what_nothing_else_holds() {
    let by = |moving: [f32; 4], others: &[[f32; 4]]| snap(moving, ALL, others, 5.0, Some(20.0)).by;
    // 43 is 3 from the line at 40; 43 + 27 = 70 is in the middle between two lines. Down: 102 and 100.
    assert_near(&by([43.0, 102.0, 27.0, 28.0], &[]), &[-3.0, -2.0], 0.001);
    // An edge at 45 is nearer to hold, so the grid does not count across.
    assert_near(
        &by([43.0, 102.0, 27.0, 28.0], &[[45.0, 700.0, 300.0, 50.0]]),
        &[2.0, -2.0],
        0.001,
    );
}

/// `CNV-177`
#[test]
fn cnv177_snapping_never_fails() {
    let odd = [0.0, 1e6, -1e6, f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
    for a in odd {
        for b in odd {
            for size in [0.0, 5.0, f32::NAN] {
                for reach in [0.0, 5.0, f32::NAN, f32::INFINITY] {
                    for grid in [None, Some(0.0), Some(20.0), Some(f32::NAN)] {
                        let others = [[b, a, size, size], [a, a, 0.0, 0.0], [0.0, 0.0, 5.0, 5.0]];
                        let snapped = snap([a, b, size, size], ALL, &others, reach, grid);
                        assert!(snapped.by.iter().all(|v| v.is_finite()), "{snapped:?}");
                    }
                }
            }
        }
    }
}

/// `CNV-175`, `CNV-066`: in every kind of element that holds a text, from the top to the bottom.
#[test]
fn cnv175_a_text_is_found_wherever_it_stands() {
    let mut mind = Topic::new("Trip");
    mind.topics.push(Topic::new("Needle in a topic"));
    let table = Table::of_texts([["one", "two"], ["three", "a needle here"]]).unwrap();
    let records = {
        use rune_kit_extended::model::canvas::{FieldKind, RecordField, Records};
        let mut list = Records::new(
            "Tasks",
            vec![RecordField::new("name", "Name", FieldKind::Text)],
        )
        .unwrap();
        list.add("Thread the NEEDLE", None).unwrap();
        list
    };
    let at = |row: u8| [0.0, f32::from(row) * 400.0, 300.0, 200.0];
    let object =
        |name: &str, row, object| Element::new(id(name), Form::Object(Box::new(object)), at(row));
    let mut title = frame("frame", at(7));
    title.form = Form::Frame("Needle work".to_owned());
    let canvas = drawing([
        title,
        object("mind", 6, Object::Mind(Mind::new(mind))),
        object("records", 5, Object::Records(records)),
        object("table", 4, Object::Table(table)),
        card("card", at(3), "A needle card"),
        note("note", at(2), "First line\nthe nEEdle\nlast"),
        labelled("label", at(1), "needle"),
        text("text", at(0), "No pin but a Needle"),
        text("none", at(8), "Nothing"),
    ]);
    let found = find(&canvas, "needle");
    let names: Vec<_> = found.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(
        names,
        [
            "text", "label", "note", "card", "table", "records", "mind", "frame"
        ]
    );
    for hit in &found {
        assert_eq!(hit.line[hit.at.clone()].to_lowercase(), "needle", "{hit:?}");
    }
    assert_eq!(found[2].line, "the nEEdle", "the line around the place");
    assert!(find(&canvas, "haystack").is_empty());
}

/// `CNV-175`: 1,500 places, of which 1,000 are named.
#[test]
fn cnv175_at_most_1_000_places_are_found() {
    let canvas = drawing([text("a", [0.0, 0.0, 100.0, 100.0], &"pin ".repeat(1_500))]);
    assert_eq!(find(&canvas, "pin").len(), 1_000);
    let fewer = drawing([text("a", [0.0, 0.0, 100.0, 100.0], &"pin ".repeat(999))]);
    assert_eq!(find(&fewer, "pin").len(), 999);
}

/// `CNV-178`
#[test]
fn cnv178_a_copy_of_a_frame_brings_what_it_holds() {
    let mut canvas = drawing([
        frame("f", [0.0, 0.0, 300.0, 200.0]),
        framed(shape("a", [20.0, 20.0, 50.0, 50.0]), "f"),
        shape("b", [600.0, 20.0, 50.0, 50.0]),
        framed(
            arrow("x", &[[70.0, 45.0], [600.0, 45.0]], Some("a"), Some("b")),
            "f",
        ),
    ]);
    let new = duplicate(&mut canvas, &ids(&["f"]), [0.0, 500.0]);
    assert_eq!(new.len(), 3, "the frame and what it holds");
    let copies: Vec<_> = new.iter().map(|id| canvas.get(id).unwrap()).collect();
    let copy = copies
        .iter()
        .find(|e| matches!(e.form, Form::Frame(_)))
        .unwrap();
    assert!(
        copies
            .iter()
            .filter(|e| e.id != copy.id)
            .all(|e| e.frame == Some(copy.id.clone()))
    );
    let arrow = copies
        .iter()
        .find(|e| matches!(e.form, Form::Line(_)))
        .unwrap();
    let ends = line_of(arrow).ends;
    assert!(new.contains(&ends[0].as_ref().expect("holds the copy").to));
    assert!(ends[1].is_none(), "b was not copied, so its end is let go");
}

/// `CNV-178`
#[test]
fn cnv178_the_copy_of_a_part_of_a_group_stays_in_it() {
    let mut canvas =
        drawing(["a", "b", "c"].map(|n| grouped(shape(n, [0.0, 0.0, 10.0, 10.0]), &["g"])));
    let new = duplicate(&mut canvas, &ids(&["a"]), [20.0, 0.0]);
    assert_eq!(canvas.get(&new[0]).unwrap().groups, ids(&["g"]));
}

/// `CNV-179`: both drawings name a picture `p`; `q` is the same picture as `p` of the canvas.
#[test]
fn cnv179_pictures_keep_their_names_or_get_new_ones() {
    let image = |name: &str, picture: &str| {
        Element::new(id(name), Form::Image(id(picture)), [0.0, 0.0, 50.0, 50.0])
    };
    let mut canvas = Canvas::new();
    canvas.add_image(id("p"), picture(1)).unwrap();
    canvas.add(image("mine", "p")).unwrap();
    let mut from = Canvas::new();
    from.add_image(id("p"), picture(2)).unwrap();
    from.add_image(id("q"), picture(1)).unwrap();
    from.add_all([image("clash", "p"), image("equal", "q")])
        .unwrap();
    let new = paste_in(&mut canvas, &from, [100.0, 0.0]);
    assert_eq!(new.len(), 2);
    assert_eq!(canvas.images().count(), 2, "equal pictures are kept once");
    let shown = |id: &Id| match &canvas.get(id).unwrap().form {
        Form::Image(name) => canvas.image(name).unwrap().bytes.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(shown(&id("mine")), picture(1).bytes);
    let mut pasted: Vec<_> = new.iter().map(shown).collect();
    pasted.sort();
    assert_eq!(pasted, [picture(1).bytes, picture(2).bytes]);
}

/// `CNV-179`
#[test]
fn cnv179_what_lands_in_a_frame_belongs_to_it_and_all_or_nothing_is_pasted() {
    let mut canvas = drawing([frame("f", [1000.0, 0.0, 300.0, 300.0])]);
    let from = drawing([shape("a", [0.0, 0.0, 50.0, 50.0])]);
    let new = paste_in(&mut canvas, &from, [1100.0, 100.0]);
    assert_eq!(canvas.get(&new[0]).unwrap().frame, Some(id("f")));
    assert_near(
        &canvas.get(&new[0]).unwrap().area,
        &[1100.0, 100.0, 50.0, 50.0],
        0.01,
    );
    let many = |name: &str, count: usize| {
        drawing((0..count).map(|i| shape(&format!("{name}{i}"), [0.0, 0.0, 1.0, 1.0])))
    };
    let mut almost = many("e", 19_999);
    let before = almost.clone();
    assert!(
        paste_in(&mut almost, &many("n", 2), [0.0, 0.0]).is_empty(),
        "20,001 do not fit"
    );
    assert!(almost == before);
    assert_eq!(paste_in(&mut almost, &many("n", 1), [0.0, 0.0]).len(), 1);
}

/// `CNV-164`, `CNV-180`: the letters of a table or a note are not touched by mirroring.
#[test]
fn cnv164_objects_stay_readable() {
    let mut table = Table::of_texts([["left", "right"]]).unwrap();
    table.font = CanvasFont::Code;
    let form = Form::Object(Box::new(Object::Table(table)));
    let mut canvas = drawing([
        Element::new(id("t"), form.clone(), [0.0, 0.0, 200.0, 50.0]),
        note("n", [300.0, 0.0, 100.0, 100.0], "Words"),
    ]);
    let note_form = canvas.get(&id("n")).unwrap().form.clone();
    flip(&mut canvas, &ids(&["t", "n"]), false);
    assert_eq!(canvas.get(&id("t")).unwrap().form, form);
    assert_eq!(canvas.get(&id("n")).unwrap().form, note_form);
    assert_near(&area(&canvas, "t")[..1], &[200.0], 0.01);
}
