//! Tests of the arrows that hold on to elements.
#![allow(clippy::unwrap_used)]

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use super::edge::{edge_of, nearest};
use super::*;
use crate::model::base::ModelError;
use crate::model::canvas::{
    CanvasColor, Head, Outline, PenLine, Words, bounds, fitted, moved as shifted,
};

fn id(name: &str) -> Id {
    Id::new(name)
}

fn shape(name: &str, form: Form, area: [f32; 4]) -> Element {
    let mut element = Element::new(id(name), form, area);
    element.look.width = 0.0;
    element.look.round = false;
    element
}

/// Two boxes of 100 by 60, `b` 300 to the right of `a`.
fn pair() -> Canvas {
    let mut canvas = Canvas::new();
    for (name, x) in [("a", 0.0), ("b", 300.0)] {
        let element = shape(name, Form::Rectangle, [x, 0.0, 100.0, 60.0]);
        canvas.add(element).unwrap();
    }
    canvas
}

fn hold(to: &str, at: [f32; 2]) -> Option<Attachment> {
    let to = id(to);
    Some(Attachment { to, at, gap: 10.0 })
}

fn join(canvas: &mut Canvas, name: &str, course: Course, ends: [Option<Attachment>; 2]) {
    let mut arrow = Element::line(
        id(name),
        &[[-50.0, -50.0], [500.0, 200.0]],
        [Head::None, Head::Arrow],
    );
    if let Form::Line(line) = &mut arrow.form {
        line.course = course;
        line.ends = ends;
    }
    canvas.add(arrow).unwrap();
    settle(canvas, &[id(name)]);
}

fn line(canvas: &Canvas, name: &str) -> Connector {
    match &canvas.get(&id(name)).unwrap().form {
        Form::Line(line) => line.clone(),
        _ => panic!("{name} is a line"),
    }
}

fn points(canvas: &Canvas, name: &str) -> Vec<[f32; 2]> {
    plain(canvas.get(&id(name)).unwrap())
}

#[track_caller]
fn same(is: &[[f32; 2]], wanted: &[[f32; 2]]) {
    let near = |(a, b): (&[f32; 2], &[f32; 2])| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.1;
    assert!(
        is.len() == wanted.len() && is.iter().zip(wanted).all(near),
        "{is:?} is not {wanted:?}"
    );
}

const MID: [f32; 2] = [0.5, 0.5];

#[test]
fn cnv120_an_arrow_holds_on_to_what_is_under_its_end() {
    let mut canvas = pair();
    let held = attach(&canvas, [20.0, 15.0], 8.0, &[]).unwrap();
    assert_eq!((held.to, held.at), (id("a"), [0.2, 0.25]));
    // Near the middle it takes the middle, and beside the edge the edge.
    assert_eq!(attach(&canvas, [54.0, 27.0], 8.0, &[]).unwrap().at, MID);
    let beside = attach(&canvas, [105.0, 30.0], 8.0, &[]).unwrap();
    assert_eq!((beside.to, beside.at), (id("a"), [1.0, 0.5]));
    assert_eq!(attach(&canvas, [110.0, 30.0], 8.0, &[]), None);
    assert_eq!(attach(&canvas, [20.0, 15.0], 8.0, &[id("a")]), None);
    canvas.change(&[id("a")], |element| element.locked = true);
    assert_eq!(attach(&canvas, [20.0, 15.0], 8.0, &[]), None);
}

#[test]
fn cnv120_every_kind_but_lines_can_be_held_also_turned() {
    let forms = [
        Form::Rectangle,
        Form::Diamond,
        Form::Ellipse,
        Form::Text(Words::new("text")),
        Form::Image(id("picture")),
        Form::Shape(Outline::Hexagon),
    ];
    for form in forms {
        for round in [false, true] {
            let mut canvas = Canvas::new();
            let mut element = shape("a", form.clone(), [0.0, 0.0, 200.0, 20.0]);
            element.angle = FRAC_PI_2;
            element.look.round = round;
            let edge = edge_of(&element);
            canvas.add(element).unwrap();
            let held = attach(&canvas, [100.0, 80.0], 2.0, &[]).unwrap();
            same(&[held.at], &[[0.85, 0.5]]);
            assert_eq!(attach(&canvas, [20.0, 10.0], 2.0, &[]), None);
            let end = end_of(&canvas, &held, [100.0, 400.0]).unwrap();
            let away = nearest(end, &edge).1;
            assert!((away - held.gap).abs() < 0.1, "{form:?}: {away}");
        }
    }
    let mut canvas = Canvas::new();
    let pen = PenLine {
        points: vec![[0.0, 0.0], [50.0, 50.0]],
        pressures: Vec::new(),
    };
    canvas
        .add(shape("a", Form::Pen(pen), [0.0, 0.0, 50.0, 50.0]))
        .unwrap();
    assert_eq!(attach(&canvas, [25.0, 25.0], 8.0, &[]), None);
}

#[test]
fn cnv121_the_smaller_one_wins_unless_it_is_covered() {
    let mut canvas = Canvas::new();
    let small = shape("small", Form::Rectangle, [40.0, 40.0, 20.0, 20.0]);
    let mut large = shape("large", Form::Rectangle, [0.0, 0.0, 100.0, 100.0]);
    canvas.add(small).unwrap();
    canvas.add(large.clone()).unwrap();
    let at = |canvas: &Canvas, p| attach(canvas, p, 5.0, &[]).unwrap().to;
    assert_eq!(at(&canvas, [50.0, 50.0]), id("small"));
    assert_eq!(at(&canvas, [36.0, 50.0]), id("small"), "beside it");
    assert_eq!(at(&canvas, [20.0, 50.0]), id("large"));
    large.look.fill = Some(CanvasColor::default());
    canvas.replace(large).unwrap();
    assert_eq!(at(&canvas, [50.0, 50.0]), id("large"));
}

#[test]
fn cnv121_a_frame_is_held_at_its_edge_only() {
    let mut canvas = Canvas::new();
    let frame = Form::Frame("Frame".to_owned());
    canvas
        .add(shape("f", frame, [0.0, 0.0, 300.0, 200.0]))
        .unwrap();
    assert_eq!(attach(&canvas, [150.0, 100.0], 8.0, &[]), None);
    let held = attach(&canvas, [295.0, 100.0], 8.0, &[]).unwrap();
    assert_eq!(held.at, [1.0, 0.5]);
    // From inside, the arrow ends before the edge inside.
    let end = |from| end_of(&canvas, &held, from).unwrap();
    same(&[end([100.0, 100.0])], &[[294.0, 100.0]]);
    same(&[end([500.0, 100.0])], &[[306.0, 100.0]]);
}

#[test]
fn cnv122_an_arrow_ends_with_room_on_its_way_to_its_aim() {
    let mut canvas = pair();
    let end = hold("a", MID).unwrap();
    let from = |canvas: &Canvas, from| [end_of(canvas, &end, from).unwrap()];
    same(&from(&canvas, [200.0, 30.0]), &[[110.0, 30.0]]);
    same(&from(&canvas, [50.0, -200.0]), &[[50.0, -10.0]]);
    // From inside it goes to its aim.
    same(&from(&canvas, [20.0, 30.0]), &[[50.0, 30.0]]);
    // The width of the line counts from its middle.
    canvas.change(&[id("a")], |element| element.look.width = 8.0);
    same(&from(&canvas, [200.0, 30.0]), &[[114.0, 30.0]]);
    let nobody = hold("nobody", MID).unwrap();
    assert_eq!(end_of(&canvas, &nobody, [0.0; 2]), None);
}

#[test]
fn cnv122_a_round_corner_lets_the_arrow_come_closer() {
    let mut canvas = pair();
    let end = hold("a", MID).unwrap();
    let far = |canvas: &Canvas| {
        let [x, y] = end_of(canvas, &end, [150.0, 90.0]).unwrap();
        (x - 50.0).hypot(y - 30.0)
    };
    let sharp = far(&canvas);
    canvas.change(&[id("a")], |element| element.look.round = true);
    assert!(far(&canvas) < sharp - 1.0);
}

#[test]
fn cnv123_an_arrow_follows_what_it_holds() {
    let mut canvas = pair();
    let ends = [hold("a", MID), hold("b", MID)];
    join(&mut canvas, "arrow", Course::Sharp, ends);
    same(&points(&canvas, "arrow"), &[[110.0, 30.0], [290.0, 30.0]]);
    canvas.change(&[id("b")], |e| *e = shifted(e, [100.0, 0.0]));
    settle(&mut canvas, &[id("b")]);
    same(&points(&canvas, "arrow"), &[[110.0, 30.0], [390.0, 30.0]]);
    canvas.change(&[id("a")], |e| *e = fitted(e, [0.0, 0.0, 200.0, 60.0]));
    settle(&mut canvas, &[id("a")]);
    same(&points(&canvas, "arrow"), &[[210.0, 30.0], [390.0, 30.0]]);
    canvas.change(&[id("a")], |element| element.angle = FRAC_PI_2);
    settle(&mut canvas, &[id("a")]);
    same(&points(&canvas, "arrow"), &[[140.0, 30.0], [390.0, 30.0]]);
    // What it does not hold leaves it alone.
    let before = canvas.clone();
    settle(&mut canvas, &[id("nobody")]);
    assert_eq!(canvas, before);
}

#[test]
fn cnv123_a_turned_arrow_that_holds_on_stays_where_its_ends_are() {
    let mut canvas = pair();
    let ends = [hold("a", MID), hold("b", MID)];
    join(&mut canvas, "arrow", Course::Sharp, ends);
    let before = canvas.clone();
    canvas.change(&[id("arrow")], |element| element.angle = 1.0);
    settle(&mut canvas, &[id("arrow")]);
    same(&points(&canvas, "arrow"), &points(&before, "arrow"));
    assert!(canvas.get(&id("arrow")).unwrap().angle == 0.0);
}

#[test]
fn cnv124_points_between_the_ends_stay() {
    let mut canvas = pair();
    let ends = [hold("a", MID), hold("b", MID)];
    join(&mut canvas, "arrow", Course::Curved, ends);
    assert!(add_point(&mut canvas, &id("arrow"), 1, [50.0, 300.0]));
    same(
        &points(&canvas, "arrow")[..2],
        &[[50.0, 70.0], [50.0, 300.0]],
    );
    canvas.change(&[id("a")], |e| *e = shifted(e, [0.0, -40.0]));
    settle(&mut canvas, &[id("a")]);
    same(
        &points(&canvas, "arrow")[..2],
        &[[50.0, 30.0], [50.0, 300.0]],
    );
}

#[test]
fn cnv125_close_elements_keep_the_direction_of_their_arrow() {
    for x in [90.0, 100.0, 102.0, 106.0, 112.0, 118.0, 130.0] {
        let mut canvas = pair();
        canvas.change(&[id("b")], |e| e.area[0] = x);
        let ends = [hold("a", MID), hold("b", MID)];
        for (name, course) in [("s", Course::Sharp), ("e", Course::Elbow)] {
            join(&mut canvas, name, course, ends.clone());
            let points = points(&canvas, name);
            let (first, last) = (points[0], points[points.len() - 1]);
            if x > 104.0 {
                assert!(last[0] > first[0], "{x} {name}: {points:?}");
                assert!(
                    first[0] > 99.0 && last[0] < x + 1.0,
                    "{x} {name}: {points:?}"
                );
            }
            assert!(first != last, "{x} {name}");
        }
    }
}

#[test]
fn cnv126_arrows_between_the_same_elements_do_not_cover_each_other() {
    let mut canvas = pair();
    let (a, b) = (hold("a", MID), hold("b", MID));
    join(&mut canvas, "1", Course::Sharp, [a.clone(), b.clone()]);
    join(&mut canvas, "2", Course::Sharp, [b.clone(), a.clone()]);
    join(&mut canvas, "3", Course::Sharp, [a.clone(), b.clone()]);
    same(&points(&canvas, "1"), &[[110.0, 30.0], [290.0, 30.0]]);
    same(&points(&canvas, "2"), &[[290.0, 44.0], [110.0, 44.0]]);
    same(&points(&canvas, "3"), &[[110.0, 16.0], [290.0, 16.0]]);
    // Those that aim elsewhere anyway stay.
    join(&mut canvas, "4", Course::Sharp, [hold("a", [0.5, 0.0]), b]);
    assert!(points(&canvas, "4")[0][1] < 16.0);
    // They move together.
    canvas.change(&[id("b")], |e| *e = shifted(e, [0.0, 500.0]));
    settle(&mut canvas, &[id("b")]);
    let starts = ["1", "2", "3"].map(|name| points(&canvas, name));
    assert!(starts[0][0] != starts[1][1] && starts[0][0] != starts[2][0]);
}

#[test]
fn cnv127_an_arrow_to_its_own_element_goes_around_a_corner() {
    let ends = [hold("a", MID), hold("a", MID)];
    let mut canvas = pair();
    join(&mut canvas, "arrow", Course::Elbow, ends.clone());
    let way = points(&canvas, "arrow");
    assert_eq!(way.len(), 5, "three corners: {way:?}");
    let area = canvas.get(&id("a")).unwrap().area;
    clear(&way, &[area]);
    join(&mut canvas, "curve", Course::Curved, ends);
    assert!(loop_out(&mut canvas, &id("curve")));
    assert_eq!(points(&canvas, "curve").len(), 5);
    assert!(!loop_out(&mut canvas, &id("curve")), "it already is one");
    // From one point of a side to the same one.
    let side = [hold("a", [1.0, 0.5]), hold("a", [1.0, 0.5])];
    join(&mut canvas, "side", Course::Elbow, side);
    let way = points(&canvas, "side");
    assert!(way.len() > 2 && way[0] != way[way.len() - 1], "{way:?}");
    clear(&way, &[area]);
}

/// Each part is level or upright, turns at each point, and goes through none of the boxes.
#[track_caller]
fn clear(way: &[[f32; 2]], boxes: &[[f32; 4]]) {
    let mut before = None;
    for pair in way.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let level = (a[1] - b[1]).abs() < 0.1;
        let upright = (a[0] - b[0]).abs() < 0.1;
        assert!(level != upright, "{way:?}");
        assert_ne!(before, Some(level), "{way:?}");
        before = Some(level);
        for [x, y, w, h] in boxes {
            let misses = a[0].max(b[0]) <= x + 0.5
                || a[0].min(b[0]) >= x + w - 0.5
                || a[1].max(b[1]) <= y + 0.5
                || a[1].min(b[1]) >= y + h - 0.5;
            assert!(misses, "{way:?} goes through {:?}", [x, y, w, h]);
        }
    }
}

#[test]
fn cnv128_an_elbow_arrow_has_few_corners() {
    // Where `b` stands, and how many corners the way there needs.
    for (place, corners) in [
        ([300.0, 0.0], 0),
        ([300.0, 5.0], 0),
        ([300.0, 40.0], 2),
        ([300.0, 200.0], 1),
        ([-300.0, -200.0], 1),
        ([20.0, 200.0], 2),
        ([0.0, -200.0], 0),
    ] {
        let mut canvas = pair();
        canvas.change(&[id("b")], |e| {
            e.area[0] = place[0];
            e.area[1] = place[1];
        });
        let ends = [hold("a", MID), hold("b", MID)];
        join(&mut canvas, "arrow", Course::Elbow, ends);
        let way = points(&canvas, "arrow");
        assert_eq!(way.len(), corners + 2, "{place:?}: {way:?}");
        clear(
            &way,
            &[[0.0, 0.0, 100.0, 60.0], [place[0], place[1], 100.0, 60.0]],
        );
    }
}

#[test]
fn cnv128_an_elbow_arrow_leaves_at_the_side_it_aims_at() {
    let mut canvas = pair();
    canvas.change(&[id("b")], |e| e.area[1] = 200.0);
    let ends = [hold("a", [1.0, 0.5]), hold("b", [0.0, 0.5])];
    join(&mut canvas, "arrow", Course::Elbow, ends);
    let wanted = [[110.0, 30.0], [200.0, 30.0], [200.0, 230.0], [290.0, 230.0]];
    same(&points(&canvas, "arrow"), &wanted);
    // On the other side, the way goes around both.
    canvas.change(&[id("b")], |e| e.area[0] = -300.0);
    settle(&mut canvas, &[id("b")]);
    let way = points(&canvas, "arrow");
    assert!(way[1][0] > way[0][0] && way[way.len() - 2][0] < way[way.len() - 1][0]);
    clear(
        &way,
        &[[0.0, 0.0, 100.0, 60.0], [-300.0, 200.0, 100.0, 60.0]],
    );
}

#[test]
fn cnv128_free_ends_and_ends_in_a_frame_work_too() {
    let mut canvas = pair();
    join(&mut canvas, "free", Course::Elbow, [None, None]);
    let way = points(&canvas, "free");
    assert_eq!((way[0], way.len()), ([-50.0, -50.0], 3));
    assert_eq!(way[2], [500.0, 200.0]);
    join(&mut canvas, "half", Course::Elbow, [None, hold("a", MID)]);
    clear(&points(&canvas, "half"), &[[0.0, 0.0, 100.0, 60.0]]);
    let frame = Form::Frame("Frame".to_owned());
    let area = [-100.0, -100.0, 700.0, 300.0];
    canvas.add(shape("f", frame, area)).unwrap();
    let ends = [hold("b", MID), hold("f", [1.0, 0.5])];
    join(&mut canvas, "in", Course::Elbow, ends);
    let way = points(&canvas, "in");
    assert_eq!(way[way.len() - 1], [590.0, 50.0], "it ends inside");
    clear(&way, &[[300.0, 0.0, 100.0, 60.0]]);
}

/// Numbers that look like chance and are the same each time.
fn chance(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*state >> 8) as f32 / (1_u32 << 24) as f32
}

#[test]
fn cnv128_no_way_goes_through_the_elements_wherever_they_stand() {
    let mut seed = 7;
    for round in 0..600 {
        let mut canvas = Canvas::new();
        let mut boxes = Vec::new();
        for name in ["a", "b"] {
            let form = match round % 3 {
                0 => Form::Rectangle,
                1 => Form::Diamond,
                _ => Form::Ellipse,
            };
            let mut next = |least: f32, most: f32| least + chance(&mut seed) * (most - least);
            let area = [
                next(-300.0, 300.0),
                next(-300.0, 300.0),
                next(20.0, 200.0),
                next(20.0, 200.0),
            ];
            let mut element = shape(name, form, area);
            if round % 4 == 0 {
                element.angle = FRAC_PI_4;
            }
            boxes.push(bounds(&element));
            canvas.add(element).unwrap();
        }
        let aims = [[1.0, 0.5], [0.5, 0.0], MID, [0.0, 0.5], [0.5, 1.0]];
        let mut end = |name| hold(name, aims[(chance(&mut seed) * 5.0) as usize]);
        let ends = [end("a"), end("b")];
        join(&mut canvas, "arrow", Course::Elbow, ends);
        let way = points(&canvas, "arrow");
        let apart = (0..2)
            .map(|i| {
                let (a, b) = (boxes[0], boxes[1]);
                (b[i] - a[i] - a[i + 2]).max(a[i] - b[i] - b[i + 2])
            })
            .fold(f32::MIN, f32::max);
        // The boxes of turned shapes and of diamonds reach farther than their edges; the first and
        // the last part may touch them.
        let inner = if round % 3 == 0 && round % 4 != 0 {
            0
        } else {
            1
        };
        if apart > 1.0 && way.len() > 2 * inner + 1 {
            for pair in way[inner..way.len() - inner].windows(2) {
                clear(pair, &boxes);
            }
        }
        let corners = way.windows(3);
        assert!(corners.count() <= 6, "{round}: {way:?}");
        // Finding the way again changes nothing.
        let before = canvas.clone();
        settle(&mut canvas, &[id("a"), id("arrow")]);
        assert_eq!(canvas, before, "{round}");
    }
}

/// An arrow from the right side of `a` to the left side of `b`, which stands lower.
fn stairs() -> Canvas {
    let mut canvas = pair();
    canvas.change(&[id("b")], |e| e.area[1] = 200.0);
    let ends = [hold("a", [1.0, 0.5]), hold("b", [0.0, 0.5])];
    join(&mut canvas, "arrow", Course::Elbow, ends);
    canvas
}

#[test]
fn cnv129_a_part_that_the_user_moves_stays() {
    let mut canvas = stairs();
    let arrow = id("arrow");
    assert_eq!(move_part(&mut canvas, &arrow, 1, [250.0, 90.0]), Some(1));
    let wanted = [[110.0, 30.0], [250.0, 30.0], [250.0, 230.0], [290.0, 230.0]];
    same(&points(&canvas, "arrow"), &wanted);
    canvas.change(&[id("b")], |e| *e = shifted(e, [50.0, 40.0]));
    settle(&mut canvas, &[id("b")]);
    let wanted = [[110.0, 30.0], [250.0, 30.0], [250.0, 270.0], [340.0, 270.0]];
    same(&points(&canvas, "arrow"), &wanted);
    assert_eq!(line(&canvas, "arrow").pinned, [1]);
    // The arrow with both elements moves as a whole.
    let all = ["a", "b", "arrow"].map(id);
    canvas.change(&all, |e| *e = shifted(e, [10.0, 10.0]));
    settle(&mut canvas, &all);
    let wanted = wanted.map(|p| [p[0] + 10.0, p[1] + 10.0]);
    same(&points(&canvas, "arrow"), &wanted);
    assert!(free_part(&mut canvas, &arrow, 1));
    assert_eq!(line(&canvas, "arrow").pinned, [0; 0]);
    same(&points(&canvas, "arrow")[1..2], &[[235.0, 40.0]]);
}

#[test]
fn cnv129_the_first_part_can_be_moved_too() {
    let mut canvas = stairs();
    let arrow = id("arrow");
    let part = move_part(&mut canvas, &arrow, 0, [150.0, 100.0]).unwrap();
    let way = points(&canvas, "arrow");
    same(&way[..1], &[[110.0, 30.0]]);
    assert!((way[part][1] - 100.0).abs() < 0.1 && (way[part + 1][1] - 100.0).abs() < 0.1);
    // A second one.
    let last = way.len() - 2;
    let part = move_part(&mut canvas, &arrow, last, [250.0, 150.0]).unwrap();
    let way = points(&canvas, "arrow");
    clear(
        &way,
        &[[0.0, 0.0, 100.0, 60.0], [300.0, 200.0, 100.0, 60.0]],
    );
    assert_eq!(line(&canvas, "arrow").pinned.len(), 2, "{way:?}");
    assert!((way[part][1] - 150.0).abs() < 0.1);
}

#[test]
fn cnv129_a_part_that_is_not_needed_any_more_goes() {
    let mut canvas = stairs();
    move_part(&mut canvas, &id("arrow"), 1, [250.0, 90.0]).unwrap();
    canvas.change(&[id("b")], |e| e.area[1] = 0.0);
    settle(&mut canvas, &[id("b")]);
    same(&points(&canvas, "arrow"), &[[110.0, 30.0], [290.0, 30.0]]);
    assert_eq!(line(&canvas, "arrow").pinned, [0; 0]);
}

#[test]
fn cnv130_a_shape_grows_from_another_one() {
    let mut canvas = pair();
    canvas.change(&[id("a")], |e| e.label = Some(Words::new("Start")));
    let below = grow(&mut canvas, &id("a"), Side::Bottom).unwrap();
    let element = canvas.get(&below).unwrap();
    assert_eq!(element.area, [0.0, 160.0, 100.0, 60.0]);
    assert!(element.label.is_none() && element.form == Form::Rectangle);
    let arrow = canvas.elements().last().unwrap();
    same(&plain(arrow), &[[50.0, 66.0], [50.0, 154.0]]);
    let Form::Line(joint) = &arrow.form else {
        panic!("an arrow joins them");
    };
    assert_eq!(joint.heads, [Head::None, Head::Arrow]);
    let ends: Vec<&Id> = joint.ends.iter().flatten().map(|end| &end.to).collect();
    assert_eq!(ends, [&id("a"), &below]);
}

#[test]
fn cnv130_several_shapes_fan_out() {
    let mut canvas = pair();
    canvas.remove(&[id("b")]);
    let tops: Vec<f32> = (0..4)
        .map(|_| {
            let new = grow(&mut canvas, &id("a"), Side::Right).unwrap();
            let [x, y, ..] = canvas.get(&new).unwrap().area;
            assert!(x == 200.0);
            y
        })
        .collect();
    assert_eq!(tops, [0.0, 100.0, -100.0, 200.0]);
}

#[test]
fn cnv130_only_shapes_grow() {
    let mut canvas = pair();
    let nobody = grow(&mut canvas, &id("nobody"), Side::Left);
    assert!(matches!(nobody, Err(ModelError::UnknownId { .. })));
    let text = Form::Text(Words::new("text"));
    canvas.add(shape("t", text, [0.0, 0.0, 9.0, 9.0])).unwrap();
    let before = canvas.clone();
    let grown = grow(&mut canvas, &id("t"), Side::Left);
    assert_eq!(grown, Err(ModelError::InvalidDomain));
    assert_eq!(canvas, before);
}

#[test]
fn cnv131_the_keyboard_walks_along_arrows() {
    let mut canvas = pair();
    let below = grow(&mut canvas, &id("a"), Side::Bottom).unwrap();
    assert_eq!(joined(&canvas, &id("a"), Side::Bottom), Some(below.clone()));
    assert_eq!(joined(&canvas, &below, Side::Top), Some(id("a")));
    assert_eq!(joined(&canvas, &id("a"), Side::Right), None, "no arrow");
}

#[test]
fn cnv132_points_of_a_line_come_and_go() {
    let mut canvas = pair();
    let name = id("line");
    let corners = [[0.0, 200.0], [100.0, 200.0], [100.0, 300.0], [0.0, 200.0]];
    let element = Element::line(name.clone(), &corners, [Head::None; 2]);
    canvas.add(element).unwrap();
    assert!(add_point(&mut canvas, &name, 3, [0.0, 300.0]));
    assert_eq!(points(&canvas, "line").len(), 5);
    // The corner where it closes is one point.
    assert!(move_point(&mut canvas, &name, 0, [-10.0, 190.0], None));
    let way = points(&canvas, "line");
    same(&[way[0], way[4]], &[[-10.0, 190.0]; 2]);
    assert!(remove_points(&mut canvas, &name, &[0]));
    let way = points(&canvas, "line");
    same(&[way[0], way[way.len() - 1]], &[[100.0, 200.0]; 2]);
    assert!(
        !remove_points(&mut canvas, &name, &[0, 1, 2, 3]),
        "no line is left"
    );
    assert!(!add_point(&mut canvas, &name, 99, [0.0; 2]));
    assert!(!move_point(&mut canvas, &name, 99, [0.0; 2], None));
    assert!(!move_point(&mut canvas, &name, 1, [f32::NAN, 0.0], None));
}

#[test]
fn cnv132_an_end_lets_go_and_takes_hold() {
    let mut canvas = pair();
    let arrow = id("arrow");
    join(
        &mut canvas,
        "arrow",
        Course::Sharp,
        [hold("a", MID), hold("b", MID)],
    );
    assert!(move_point(&mut canvas, &arrow, 1, [50.0, 300.0], None));
    assert!(line(&canvas, "arrow").ends[1].is_none());
    same(&points(&canvas, "arrow"), &[[50.0, 70.0], [50.0, 300.0]]);
    let to = attach(&canvas, [301.0, 30.0], 5.0, std::slice::from_ref(&arrow));
    assert!(move_point(&mut canvas, &arrow, 1, [301.0, 30.0], to));
    same(&points(&canvas, "arrow"), &[[110.0, 30.0], [294.0, 30.0]]);
    assert!(add_point(&mut canvas, &arrow, 2, [350.0, 300.0]));
    assert!(line(&canvas, "arrow").ends[1].is_none(), "the end is new");
}

#[test]
fn cnv133_far_and_empty_elements_do_no_harm() {
    let far = 1_000_000.0;
    let areas = [
        [0.0, 0.0, 0.0, 0.0],
        [far, -far, 0.0, 10.0],
        [-far, -far, far, far],
        [0.0, 0.0, 1.0e-30, 1.0e-30],
    ];
    for a in areas {
        for b in areas {
            for course in [Course::Sharp, Course::Curved, Course::Elbow] {
                for at in [MID, [far, -far], [0.0, 0.0]] {
                    let mut canvas = Canvas::new();
                    canvas.add(shape("a", Form::Rectangle, a)).unwrap();
                    canvas.add(shape("b", Form::Ellipse, b)).unwrap();
                    join(&mut canvas, "l", course, [hold("a", at), hold("b", at)]);
                    let way = points(&canvas, "l");
                    assert!(way.len() >= 2 && way.as_flattened().iter().all(|v| v.is_finite()));
                    let _ = attach(&canvas, [a[0], a[1]], 5.0, &[]);
                    let _ = move_part(&mut canvas, &id("l"), 0, [5.0, 5.0]);
                }
            }
        }
    }
}

#[test]
fn cnv133_parts_that_do_not_exist_are_ignored() {
    let mut canvas = stairs();
    canvas.change(&[id("arrow")], |element| {
        if let Form::Line(line) = &mut element.form {
            line.pinned = vec![1, 7, usize::MAX];
        }
    });
    settle(&mut canvas, &[id("arrow")]);
    assert_eq!(line(&canvas, "arrow").pinned, [1]);
    let arrow = id("arrow");
    assert_eq!(move_part(&mut canvas, &arrow, usize::MAX, [0.0; 2]), None);
    assert!(!free_part(&mut canvas, &arrow, 0));
}

#[test]
fn cnv126_elbow_arrows_beside_each_other_do_not_cross() {
    for place in [[300.0, 200.0], [300.0, -200.0], [-300.0, 200.0]] {
        for aims in [[[1.0, 0.5], [0.0, 0.5]], [MID, MID]] {
            let mut canvas = pair();
            canvas.change(&[id("b")], |e| {
                e.area[0] = place[0];
                e.area[1] = place[1];
            });
            for name in ["1", "2", "3"] {
                let ends = [hold("a", aims[0]), hold("b", aims[1])];
                join(&mut canvas, name, Course::Elbow, ends);
            }
            let ways = ["1", "2", "3"].map(|name| points(&canvas, name));
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                for p in ways[a].windows(2) {
                    for q in ways[b].windows(2) {
                        let apart = (0..2).any(|i| {
                            p[0][i].max(p[1][i]) < q[0][i].min(q[1][i])
                                || q[0][i].max(q[1][i]) < p[0][i].min(p[1][i])
                        });
                        // On a way around both elements, one crosses the other, but they never
                        // share a part.
                        let across = ways[a].len() > 4 && {
                            let level = |p: &[[f32; 2]]| (p[0][1] - p[1][1]).abs() < 0.1;
                            level(p) != level(q)
                        };
                        assert!(apart || across, "{place:?} {aims:?}: {ways:?}");
                    }
                }
            }
        }
    }
}
