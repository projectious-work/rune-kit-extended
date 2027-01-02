//! Lines that hold on to elements (`CNV-003`, `CNV-120` to `CNV-133`).

use rune_kit_extended::model::canvas::{
    Attachment, Canvas, Course, Element, Form, Hand, Outline, Side, add_point, attach, end_of,
    free_part, grow, hit, joined, loop_out, move_part, move_point, outline, remove_points, settle,
    turned,
};

use crate::board::{
    arrow, assert_near, assert_points, connector, drawing, frame, full, hold, id, ids, labelled,
    line, line_of, near, note, shape, text, way_of,
};

fn points(canvas: &Canvas, name: &str) -> Vec<[f32; 2]> {
    canvas.get(&id(name)).unwrap().points()
}

fn elbow(name: &str, points: &[[f32; 2]], from: Attachment, to: Attachment) -> Element {
    let mut e = arrow(name, points, None, None);
    connector(&mut e).course = Course::Elbow;
    connector(&mut e).ends = [Some(from), Some(to)];
    e
}

/// Two boxes with 300 points between them, joined in their middles by `line`.
fn pair(line: &str) -> Canvas {
    let mut canvas = drawing([
        shape("a", [0.0, 0.0, 100.0, 100.0]),
        shape("b", [400.0, 0.0, 100.0, 100.0]),
        arrow(line, &[[100.0, 50.0], [400.0, 50.0]], Some("a"), Some("b")),
    ]);
    settle(&mut canvas, &ids(&["a", "b"]));
    canvas
}

/// A place on the edge of an element: a press just there hits the line of the edge, and the place is not
/// deeper within than the room of the attachment and the line.
#[track_caller]
fn assert_at_edge(e: &Element, at: [f32; 2], room: f32) {
    let mut line = e.clone();
    line.look.fill = None;
    assert!(
        hit(&line, at, room),
        "{at:?} is not at the edge of {:?}",
        e.area
    );
}

/// `CNV-003`, `CNV-123`: moved, resized and turned; the other arrow stays.
#[test]
fn cnv003_cnv123_ends_follow_an_element_that_changes() {
    let mut canvas = pair("x");
    canvas
        .add(arrow("free", &[[0.0, 300.0], [200.0, 320.0]], None, None))
        .unwrap();
    let free = canvas.get(&id("free")).unwrap().clone();
    let steps: [fn(&mut Element); 3] = [
        |e| e.area[1] += 200.0,
        |e| e.area = [380.0, 200.0, 200.0, 60.0],
        |e| e.angle = std::f32::consts::FRAC_PI_4,
    ];
    for step in steps {
        canvas.change(&ids(&["b"]), step);
        settle(&mut canvas, &ids(&["b"]));
        let ends = points(&canvas, "x");
        assert_at_edge(canvas.get(&id("b")).unwrap(), ends[1], 8.0);
        assert_at_edge(canvas.get(&id("a")).unwrap(), ends[0], 8.0);
        assert_eq!(canvas.get(&id("free")).unwrap(), &free);
    }
}

/// `CNV-003`
#[test]
fn cnv003_lines_stay_when_their_element_is_removed() {
    let mut canvas = pair("x");
    let before = points(&canvas, "x");
    canvas.remove(&ids(&["b"]));
    assert!(canvas.get(&id("b")).is_none());
    assert_points(&points(&canvas, "x"), &before, 0.001);
}

/// `CNV-120`: 30 of 200 is 0.15 of the width, 75 of 100 is 0.75 of the height; the element is turned
/// by a right angle around its middle (100, 50), which takes (30, 75) to (75, -20).
#[test]
fn cnv120_an_end_is_remembered_as_shares_of_the_box_before_it_is_turned() {
    let mut e = full("a", [0.0, 0.0, 200.0, 100.0]);
    let held = attach(&drawing([e.clone()]), [30.0, 75.0], 10.0, &[]).expect("held");
    assert_eq!(held.to, id("a"));
    assert_near(&held.at, &[0.15, 0.75], 0.001);
    e.angle = std::f32::consts::FRAC_PI_2;
    let there = turned([30.0, 75.0], [100.0, 50.0], std::f32::consts::FRAC_PI_2);
    assert_near(&there, &[75.0, -20.0], 0.01);
    let held = attach(&drawing([e]), there, 10.0, &[]).expect("held");
    assert_near(&held.at, &[0.15, 0.75], 0.001);
}

/// `CNV-120`: a tenth of 200 points is 20, of 100 points 10.
#[test]
fn cnv120_near_the_middle_the_middle_is_remembered() {
    let canvas = drawing([full("a", [0.0, 0.0, 200.0, 100.0])]);
    for at in [[100.0, 50.0], [119.0, 50.0], [100.0, 41.0]] {
        assert_eq!(
            attach(&canvas, at, 10.0, &[]).unwrap().at,
            [0.5, 0.5],
            "{at:?}"
        );
    }
    for at in [[121.0, 50.0], [100.0, 39.0]] {
        assert_near(
            &attach(&canvas, at, 10.0, &[]).unwrap().at,
            &[at[0] / 200.0, at[1] / 100.0],
            0.001,
        );
    }
}

/// `CNV-120`
#[test]
fn cnv120_an_end_within_reach_of_the_edge_is_held_and_one_beyond_is_not() {
    let canvas = drawing([shape("a", [0.0, 0.0, 200.0, 100.0])]);
    let held = attach(&canvas, [209.0, 50.0], 10.0, &[]).expect("9 points are within 10");
    assert_eq!(held.to, id("a"));
    assert!(
        attach(&canvas, [212.0, 50.0], 10.0, &[]).is_none(),
        "12 points are not"
    );
    assert!(
        attach(&canvas, [208.0, 50.0], 10.0, &ids(&["a"])).is_none(),
        "left out"
    );
}

/// `CNV-120`
#[test]
fn cnv120_lines_pen_lines_and_locked_elements_are_not_held() {
    let mut locked = full("locked", [0.0, 0.0, 100.0, 100.0]);
    locked.locked = true;
    let pen = Form::Pen(rune_kit_extended::model::canvas::PenLine {
        points: vec![[0.0, 50.0], [100.0, 50.0]],
        pressures: Vec::new(),
    });
    let pen = Element::new(id("pen"), pen, [0.0, 50.0, 100.0, 0.0]);
    for e in [locked, pen, line("line", &[[0.0, 50.0], [100.0, 50.0]])] {
        let canvas = drawing([e.clone()]);
        assert!(
            attach(&canvas, [50.0, 50.0], 10.0, &[]).is_none(),
            "{:?}",
            e.id
        );
    }
    assert!(
        attach(
            &drawing([full("open", [0.0, 0.0, 100.0, 100.0])]),
            [50.0, 50.0],
            10.0,
            &[]
        )
        .is_some()
    );
}

/// `CNV-121`: the small box stands first above and then below the large one.
#[test]
fn cnv121_the_smallest_element_that_is_not_covered_is_taken() {
    let (large, small) = ([0.0, 0.0, 300.0, 300.0], [100.0, 100.0, 50.0, 50.0]);
    let over = |cover: Element| {
        let canvas = drawing([shape("small", small), cover]);
        attach(&canvas, [110.0, 110.0], 5.0, &[]).expect("held").to
    };
    let above = drawing([full("large", large), shape("small", small)]);
    assert_eq!(
        attach(&above, [110.0, 110.0], 5.0, &[]).unwrap().to,
        id("small")
    );
    assert_eq!(
        over(shape("open", large)),
        id("small"),
        "an open shape covers nothing"
    );
    assert_eq!(over(full("large", large)), id("large"));
    assert_eq!(over(text("words", large, "Words")), id("words"));
    assert_eq!(over(note("note", large, "A note")), id("note"));
}

/// `CNV-121`
#[test]
fn cnv121_a_picture_covers_what_is_below_it() {
    let mut canvas = Canvas::new();
    canvas
        .add_image(id("garden"), crate::drawing::picture(1))
        .unwrap();
    canvas
        .add(shape("small", [100.0, 100.0, 50.0, 50.0]))
        .unwrap();
    canvas
        .add(Element::new(
            id("picture"),
            Form::Image(id("garden")),
            [0.0, 0.0, 300.0, 300.0],
        ))
        .unwrap();
    assert_eq!(
        attach(&canvas, [110.0, 110.0], 5.0, &[]).unwrap().to,
        id("picture")
    );
}

/// `CNV-121`
#[test]
fn cnv121_a_frame_is_held_at_its_edge_only() {
    let canvas = drawing([frame("frame", [0.0, 0.0, 300.0, 300.0])]);
    assert!(attach(&canvas, [150.0, 150.0], 5.0, &[]).is_none());
    assert!(attach(&canvas, [60.0, 200.0], 5.0, &[]).is_none());
    assert_eq!(
        attach(&canvas, [299.0, 150.0], 5.0, &[])
            .expect("at the edge")
            .to,
        id("frame")
    );
}

/// `CNV-122`: with a room of 10 the end stands 10 points before the line of the edge, which is as wide
/// as the look says and lies half outside of the box.
#[test]
fn cnv122_an_arrow_ends_before_the_edge_on_its_way_to_the_point() {
    let mut e = shape("a", [0.0, 0.0, 200.0, 100.0]);
    e.look.hand = Hand::Ruler;
    let width = e.look.width;
    let end = |e: &Element, at, from| {
        end_of(&drawing([e.clone()]), &hold("a", at, 10.0), from).expect("an end")
    };
    let right = end(&e, [0.5, 0.5], [500.0, 50.0]);
    assert!(
        near(right[1], 50.0, 0.01) && (210.0 - 0.1..=210.0 + width).contains(&right[0]),
        "{right:?}"
    );
    let below = end(&e, [0.25, 0.5], [50.0, 400.0]);
    assert!(
        near(below[0], 50.0, 0.01) && (110.0 - 0.1..=110.0 + width).contains(&below[1]),
        "{below:?}"
    );
    // Turned by a right angle around (100, 50), the box is 100 wide and ends at 150.
    e.angle = std::f32::consts::FRAC_PI_2;
    let right = end(&e, [0.5, 0.5], [500.0, 50.0]);
    assert!(
        near(right[1], 50.0, 0.01) && (160.0 - 0.1..=160.0 + width).contains(&right[0]),
        "{right:?}"
    );
    // An ellipse of the same box is 200 wide in its middle.
    let ellipse = Element::new(id("a"), Form::Ellipse, [0.0, 0.0, 200.0, 100.0]);
    let right = end(&ellipse, [0.5, 0.5], [500.0, 50.0]);
    assert!(
        (210.0 - 0.1..=210.0 + width).contains(&right[0]),
        "{right:?}"
    );
}

/// `CNV-122`: with no room, the end is on the edge of the shape on the straight way to the point.
#[test]
fn cnv122_the_edge_counts_for_turned_elements_and_round_corners() {
    let mut e = shape("a", [0.0, 0.0, 100.0, 100.0]);
    e.look.round = true; // A radius of 25 (`CNV-103`).
    let (from, middle) = ([250.0, 250.0], [50.0, 50.0]);
    let end = end_of(&drawing([e.clone()]), &hold("a", [0.5, 0.5], 0.0), from).unwrap();
    assert!(near(end[0], end[1], 0.01), "{end:?} is on the way");
    assert!(
        end[0] > 90.0 && end[0] < 98.0 + e.look.width,
        "{end:?} is not at the sharp corner (100, 100)"
    );
    e.look.round = false;
    for angle in [0.3, 1.0, 2.2, -0.7] {
        e.angle = angle;
        let end = end_of(&drawing([e.clone()]), &hold("a", [0.5, 0.5], 0.0), from).unwrap();
        assert!(
            near(end[0], end[1], 0.02) && end[0] > middle[0],
            "{end:?} is on the way"
        );
        assert_at_edge(&e, end, e.look.width + 0.5);
    }
}

/// `CNV-122`
#[test]
fn cnv122_an_arrow_from_inside_ends_at_the_point() {
    let canvas = drawing([full("a", [0.0, 0.0, 200.0, 100.0])]);
    let end = end_of(&canvas, &hold("a", [0.75, 0.25], 10.0), [60.0, 60.0]).unwrap();
    assert_near(&end, &[150.0, 25.0], 0.01);
}

/// `CNV-124`
#[test]
fn cnv124_the_points_between_stay() {
    let mut canvas = pair("x");
    let way = [[100.0, 50.0], [180.0, -80.0], [300.0, 160.0], [400.0, 50.0]];
    let mut bent = arrow("bent", &way, Some("a"), Some("b"));
    connector(&mut bent).course = Course::Sharp;
    canvas.add(bent).unwrap();
    canvas.change(&ids(&["a", "b"]), |e| e.area[1] += 70.0);
    settle(&mut canvas, &ids(&["a", "b"]));
    let now = points(&canvas, "bent");
    assert_points(&now[1..3], &way[1..3], 0.01);
    assert_at_edge(canvas.get(&id("b")).unwrap(), now[3], 8.0);
}

/// `CNV-125`: the boxes are 6 points apart, each end wants 10.
#[test]
fn cnv125_an_arrow_keeps_its_direction_between_close_elements() {
    let mut x = arrow("x", &[[100.0, 50.0], [106.0, 50.0]], None, None);
    connector(&mut x).ends = [
        Some(hold("a", [0.5, 0.5], 10.0)),
        Some(hold("b", [0.5, 0.5], 10.0)),
    ];
    let mut canvas = drawing([
        shape("a", [0.0, 0.0, 100.0, 100.0]),
        shape("b", [106.0, 0.0, 100.0, 100.0]),
        x,
    ]);
    settle(&mut canvas, &ids(&["a", "b"]));
    let ends = points(&canvas, "x");
    assert!(ends[0][0] < ends[1][0], "{ends:?} points back");
    assert!(
        ends[0][0] >= 99.0 && ends[1][0] <= 107.0,
        "{ends:?} is between both"
    );
}

/// Where the way of a line stands at this distance from the left.
fn height_at(e: &Element, x: f32) -> f32 {
    let way = way_of(e);
    let part = way
        .windows(2)
        .find(|p| (p[0][0] - x) * (p[1][0] - x) <= 0.0 && p[0][0] != p[1][0])
        .expect("a part there");
    part[0][1] + (part[1][1] - part[0][1]) * (x - part[0][0]) / (part[1][0] - part[0][0])
}

/// `CNV-126`: the second points back. In the middle the ways are 14 points apart.
#[test]
fn cnv126_several_arrows_between_the_same_places_stand_beside_each_other() {
    let mut canvas = pair("first");
    canvas
        .add(arrow(
            "second",
            &[[400.0, 50.0], [100.0, 50.0]],
            Some("b"),
            Some("a"),
        ))
        .unwrap();
    canvas
        .add(arrow(
            "third",
            &[[100.0, 50.0], [400.0, 50.0]],
            Some("a"),
            Some("b"),
        ))
        .unwrap();
    settle(&mut canvas, &ids(&["a", "b"]));
    let heights =
        ["first", "second", "third"].map(|n| height_at(canvas.get(&id(n)).unwrap(), 250.0));
    assert!(
        near(heights[0], 50.0, 0.1),
        "the first one stays: {heights:?}"
    );
    let mut sorted = heights;
    sorted.sort_by(f32::total_cmp);
    assert_near(
        &[sorted[1] - sorted[0], sorted[2] - sorted[1]],
        &[14.0, 14.0],
        0.5,
    );
}

/// A way leaves the box of `a` and never goes through its inside.
#[track_caller]
fn assert_around(way: &[[f32; 2]], [left, top, width, height]: [f32; 4]) {
    for part in way.windows(2) {
        for step in 0..=20_u8 {
            let share = f32::from(step) / 20.0;
            let x = part[0][0] + (part[1][0] - part[0][0]) * share;
            let y = part[0][1] + (part[1][1] - part[0][1]) * share;
            let within =
                x > left + 1.0 && x < left + width - 1.0 && y > top + 1.0 && y < top + height - 1.0;
            assert!(!within, "{x}, {y} of {way:?} is inside");
        }
    }
}

/// `CNV-127`: from the right side to the lower one.
#[test]
fn cnv127_an_arrow_that_holds_on_twice_goes_around_the_element() {
    let area = [0.0, 0.0, 200.0, 100.0];
    let (from, to) = (hold("a", [1.0, 0.5], 4.0), hold("a", [0.5, 1.0], 4.0));
    let around = elbow(
        "x",
        &[[200.0, 50.0], [100.0, 100.0]],
        from.clone(),
        to.clone(),
    );
    let mut canvas = drawing([shape("a", area), around]);
    settle(&mut canvas, &ids(&["a"]));
    let way = way_of(canvas.get(&id("x")).unwrap());
    assert!(way.len() >= 3, "{way:?}");
    assert_around(&way, area);
    for course in [Course::Sharp, Course::Curved] {
        let mut line = elbow(
            "x",
            &[[200.0, 50.0], [100.0, 100.0]],
            from.clone(),
            to.clone(),
        );
        connector(&mut line).course = course;
        let mut canvas = drawing([shape("a", area), line]);
        assert!(loop_out(&mut canvas, &id("x")), "{course:?}");
        let way = way_of(canvas.get(&id("x")).unwrap());
        let out = way.iter().any(|p| p[0] > 205.0 || p[1] > 105.0);
        assert!(
            out && way.len() >= 3,
            "{course:?} stays at the element: {way:?}"
        );
        assert_around(&way, area);
    }
}

/// `CNV-127`: a line that joins two elements is no loop.
#[test]
fn cnv127_only_a_line_at_one_element_is_led_around() {
    let mut canvas = pair("x");
    let before = canvas.clone();
    assert!(!loop_out(&mut canvas, &id("x")));
    assert!(canvas == before);
}

fn corners(way: &[[f32; 2]]) -> usize {
    let level = |p: &[[f32; 2]]| near(p[0][1], p[1][1], 0.01);
    let parts: Vec<bool> = way.windows(2).filter(|p| p[0] != p[1]).map(level).collect();
    parts.windows(2).filter(|p| p[0] != p[1]).count()
}

fn elbow_between(a: [f32; 4], b: [f32; 4], from: [f32; 2], to: [f32; 2]) -> Vec<[f32; 2]> {
    let start = [a[0] + a[2] * from[0], a[1] + a[3] * from[1]];
    let end = [b[0] + b[2] * to[0], b[1] + b[3] * to[1]];
    let x = elbow("x", &[start, end], hold("a", from, 4.0), hold("b", to, 4.0));
    let mut canvas = drawing([shape("a", a), shape("b", b), x]);
    settle(&mut canvas, &ids(&["a", "b"]));
    let way = way_of(canvas.get(&id("x")).unwrap());
    for p in way.windows(2) {
        assert!(
            near(p[0][0], p[1][0], 0.02) || near(p[0][1], p[1][1], 0.02),
            "{way:?} slants"
        );
    }
    assert_around(&way, a);
    assert_around(&way, b);
    way
}

/// `CNV-128`: at one height no corner is needed; from the middle to an element below at the right one;
/// from the right side to the left one at another height two; and back around both boxes four.
#[test]
fn cnv128_an_elbow_arrow_has_as_few_corners_as_possible() {
    let (a, mid) = ([0.0, 0.0, 100.0, 60.0], [0.5, 0.5]);
    assert_eq!(
        corners(&elbow_between(a, [300.0, 0.0, 100.0, 60.0], mid, mid)),
        0
    );
    assert_eq!(
        corners(&elbow_between(a, [300.0, 300.0, 100.0, 60.0], mid, mid)),
        1
    );
    let (right, left) = ([1.0, 0.5], [0.0, 0.5]);
    assert_eq!(
        corners(&elbow_between(a, [300.0, 300.0, 100.0, 60.0], right, left)),
        2
    );
    assert_eq!(
        corners(&elbow_between(a, [300.0, 0.0, 100.0, 60.0], left, right)),
        4
    );
}

/// `CNV-128`: the first part leaves at the side of the point and away from the element.
#[test]
fn cnv128_an_elbow_arrow_leaves_at_the_side_nearest_to_the_point() {
    let (a, b) = ([0.0, 0.0, 100.0, 60.0], [300.0, 300.0, 100.0, 60.0]);
    for (from, side) in [
        ([0.95, 0.5], [1, 0]),
        ([0.05, 0.5], [-1, 0]),
        ([0.5, 0.95], [0, 1]),
        ([0.5, 0.05], [0, -1]),
    ] {
        let way = elbow_between(a, b, from, [0.5, 0.5]);
        let sign = |v: f32| {
            if v.abs() < 0.02 {
                0
            } else if v > 0.0 {
                1
            } else {
                -1
            }
        };
        let first = [sign(way[1][0] - way[0][0]), sign(way[1][1] - way[0][1])];
        assert_eq!(first, side, "from {from:?}: {way:?}");
    }
}

/// From the right side of `a` over an upright part in the middle to the left side of `b`.
fn stairs() -> Canvas {
    let x = elbow(
        "x",
        &[[100.0, 30.0], [400.0, 230.0]],
        hold("a", [1.0, 0.5], 4.0),
        hold("b", [0.0, 0.5], 4.0),
    );
    let mut canvas = drawing([
        shape("a", [0.0, 0.0, 100.0, 60.0]),
        shape("b", [400.0, 200.0, 100.0, 60.0]),
        x,
    ]);
    settle(&mut canvas, &ids(&["a", "b"]));
    canvas
}

fn upright_at(canvas: &Canvas) -> f32 {
    let way = way_of(canvas.get(&id("x")).unwrap());
    let part = way
        .windows(2)
        .find(|p| near(p[0][0], p[1][0], 0.02) && (p[0][1] - p[1][1]).abs() > 50.0);
    part.expect("an upright part")[0][0]
}

/// `CNV-129`: when both stand side by side, a straight way is enough, and no part is left to be kept.
#[test]
fn cnv129_a_way_that_needs_no_part_gives_it_up() {
    let mut canvas = stairs();
    move_part(&mut canvas, &id("x"), 1, [150.0, 130.0]).expect("the upright part moves");
    canvas.change(&ids(&["b"]), |e| e.area[1] = 0.0);
    settle(&mut canvas, &ids(&["b"]));
    let way = way_of(canvas.get(&id("x")).unwrap());
    assert!(way.iter().all(|p| near(p[1], 30.0, 0.5)), "{way:?}");
    canvas.change(&ids(&["b"]), |e| e.area[1] = 200.0);
    settle(&mut canvas, &ids(&["b"]));
    assert!(
        !near(upright_at(&canvas), 150.0, 20.0),
        "it was given up and is not remembered"
    );
}

/// `CNV-129`
#[test]
fn cnv129_a_part_that_was_moved_keeps_its_place_until_it_is_freed() {
    let mut canvas = stairs();
    let usual = upright_at(&canvas);
    let part = move_part(&mut canvas, &id("x"), 1, [150.0, 130.0]).expect("the upright part moves");
    assert!(
        near(upright_at(&canvas), 150.0, 0.5) && !near(usual, 150.0, 20.0),
        "from {usual}"
    );
    assert!(!line_of(canvas.get(&id("x")).unwrap()).pinned.is_empty());
    canvas.change(&ids(&["b"]), |e| {
        e.area[0] += 60.0;
        e.area[1] += 90.0;
    });
    settle(&mut canvas, &ids(&["b"]));
    assert!(
        near(upright_at(&canvas), 150.0, 0.5),
        "it stays when the way is found again"
    );
    assert!(free_part(&mut canvas, &id("x"), part));
    settle(&mut canvas, &ids(&["b"]));
    assert!(line_of(canvas.get(&id("x")).unwrap()).pinned.is_empty());
    assert!(
        !near(upright_at(&canvas), 150.0, 20.0),
        "it finds its place itself again"
    );
}

/// `CNV-130`
#[test]
fn cnv130_a_shape_grows_at_each_side() {
    for (side, sign) in [
        (Side::Right, [1, 0]),
        (Side::Left, [-1, 0]),
        (Side::Bottom, [0, 1]),
        (Side::Top, [0, -1]),
    ] {
        let mut from = labelled("a", [0.0, 0.0, 120.0, 60.0], "Start");
        from.form = Form::Diamond;
        from.look.hand = Hand::Quick;
        let mut canvas = drawing([from.clone()]);
        let mut seen = vec![from.area];
        for count in 1..=4 {
            let new = grow(&mut canvas, &id("a"), side).unwrap();
            let new = canvas.get(&new).unwrap().clone();
            assert_eq!((&new.form, &new.look), (&from.form, &from.look));
            assert_eq!([new.area[2], new.area[3]], [120.0, 60.0]);
            assert!(new.label.is_none_or(|l| l.text.is_empty()), "without text");
            let by = if sign[0] == 0 {
                new.area[1] - from.area[1]
            } else {
                new.area[0] - from.area[0]
            };
            assert!(
                by * f32::from(i8::try_from(sign[0] + sign[1]).unwrap()) > 60.0,
                "{side:?}: {:?}",
                new.area
            );
            for other in &seen {
                let apart = (new.area[0] - other[0]).abs() >= 120.0
                    || (new.area[1] - other[1]).abs() >= 60.0;
                assert!(apart, "{:?} is not free", new.area);
            }
            seen.push(new.area);
            assert_eq!(canvas.elements().len(), 1 + 2 * count);
            let joins = canvas.elements().filter(|e| {
                matches!(&e.form, Form::Line(l) if l.course == Course::Elbow
                && l.ends[0].as_ref().is_some_and(|h| h.to == id("a"))
                && l.ends[1].as_ref().is_some_and(|h| h.to == new.id))
            });
            assert_eq!(joins.count(), 1, "one elbow arrow joins both");
        }
        // The first one stands opposite; the further ones in turns on both sides of it.
        let across = |a: &[f32; 4]| if sign[0] == 0 { a[0] } else { a[1] };
        let ways: Vec<f32> = seen[1..]
            .iter()
            .map(|a| across(a) - across(&seen[0]))
            .collect();
        assert!(
            near(ways[0], 0.0, 0.01) && ways[1] * ways[2] < 0.0,
            "{side:?}: {ways:?}"
        );
        assert!(
            ways[3] * ways[1] > 0.0 && ways[3].abs() > ways[1].abs(),
            "{side:?}: {ways:?}"
        );
    }
}

/// `CNV-130`
#[test]
fn cnv130_what_is_no_shape_does_not_grow() {
    let others = [
        text("a", [0.0, 0.0, 100.0, 20.0], "Words"),
        line("a", &[[0.0, 0.0], [100.0, 0.0]]),
        frame("a", [0.0, 0.0, 100.0, 100.0]),
    ];
    for other in others {
        let mut canvas = drawing([other]);
        let before = canvas.clone();
        assert!(grow(&mut canvas, &id("a"), Side::Right).is_err());
        assert!(canvas == before);
    }
    assert!(
        grow(&mut Canvas::new(), &id("a"), Side::Right).is_err(),
        "an unknown element"
    );
}

/// `CNV-131`: two elements at the right, one below; whichever way the arrow points.
#[test]
fn cnv131_the_nearest_joined_element_at_a_side_is_named() {
    let canvas = drawing([
        shape("a", [0.0, 0.0, 100.0, 60.0]),
        shape("near", [200.0, 0.0, 100.0, 60.0]),
        shape("far", [500.0, 0.0, 100.0, 60.0]),
        shape("below", [0.0, 200.0, 100.0, 60.0]),
        shape("alone", [0.0, -200.0, 100.0, 60.0]),
        arrow("x", &[[100.0, 30.0], [500.0, 30.0]], Some("a"), Some("far")),
        arrow(
            "y",
            &[[100.0, 30.0], [200.0, 30.0]],
            Some("a"),
            Some("near"),
        ),
        arrow(
            "z",
            &[[50.0, 200.0], [50.0, 60.0]],
            Some("below"),
            Some("a"),
        ),
    ]);
    assert_eq!(joined(&canvas, &id("a"), Side::Right), Some(id("near")));
    assert_eq!(joined(&canvas, &id("a"), Side::Bottom), Some(id("below")));
    assert_eq!(joined(&canvas, &id("a"), Side::Left), None);
    assert_eq!(
        joined(&canvas, &id("a"), Side::Top),
        None,
        "no arrow joins it"
    );
    assert_eq!(joined(&canvas, &id("far"), Side::Left), Some(id("a")));
}

/// `CNV-132`
#[test]
fn cnv132_points_are_added_moved_and_removed() {
    let x = id("x");
    let mut canvas = drawing([line("x", &[[0.0, 0.0], [100.0, 0.0], [200.0, 0.0]])]);
    assert!(add_point(&mut canvas, &x, 1, [50.0, 40.0]));
    assert_points(
        &points(&canvas, "x"),
        &[[0.0, 0.0], [50.0, 40.0], [100.0, 0.0], [200.0, 0.0]],
        0.01,
    );
    assert!(move_point(&mut canvas, &x, 2, [100.0, -60.0], None));
    assert_points(
        &points(&canvas, "x"),
        &[[0.0, 0.0], [50.0, 40.0], [100.0, -60.0], [200.0, 0.0]],
        0.01,
    );
    assert!(remove_points(&mut canvas, &x, &[0, 1]));
    assert_points(&points(&canvas, "x"), &[[100.0, -60.0], [200.0, 0.0]], 0.01);
    for gone in [vec![0], vec![1], vec![0, 1]] {
        remove_points(&mut canvas, &x, &gone);
        assert!(points(&canvas, "x").len() >= 2, "at least two points stay");
    }
}

/// `CNV-132`: a triangle of four points, the first of which is the last.
#[test]
fn cnv132_a_closed_line_stays_closed() {
    let triangle = [
        [0.0, 0.0],
        [100.0, 0.0],
        [100.0, 100.0],
        [0.0, 100.0],
        [0.0, 0.0],
    ];
    for index in [0, 4] {
        let mut canvas = drawing([line("x", &triangle)]);
        assert!(move_point(
            &mut canvas,
            &id("x"),
            index,
            [-30.0, -20.0],
            None
        ));
        let now = points(&canvas, "x");
        assert_near(&now[0], &[-30.0, -20.0], 0.01);
        assert_near(&now[now.len() - 1], &now[0], 0.01);
        assert!(remove_points(&mut canvas, &id("x"), &[index]));
        let now = points(&canvas, "x");
        assert_near(&now[now.len() - 1], &now[0], 0.01);
        assert_eq!(now.len(), 4, "three corners and the first again");
    }
}

/// `CNV-132`
#[test]
fn cnv132_an_end_that_is_removed_or_replaced_lets_go() {
    let way = [[100.0, 50.0], [250.0, 200.0], [400.0, 50.0]];
    let start = || {
        let mut canvas = pair("other");
        canvas.add(arrow("x", &way, Some("a"), Some("b"))).unwrap();
        canvas
    };
    let ends = |canvas: &Canvas| {
        line_of(canvas.get(&id("x")).unwrap())
            .ends
            .map(|e| e.map(|e| e.to))
    };
    let mut canvas = start();
    assert!(remove_points(&mut canvas, &id("x"), &[0]));
    assert_eq!(ends(&canvas), [None, Some(id("b"))]);
    let mut canvas = start();
    assert!(move_point(&mut canvas, &id("x"), 2, [300.0, 300.0], None));
    assert_eq!(ends(&canvas), [Some(id("a")), None]);
    assert!(move_point(
        &mut canvas,
        &id("x"),
        2,
        [50.0, 50.0],
        Some(hold("b", [0.5, 0.5], 4.0))
    ));
    assert_eq!(ends(&canvas), [Some(id("a")), Some(id("b"))]);
}

/// `CNV-132`
#[test]
fn cnv132_inner_points_of_an_elbow_line_are_refused() {
    let mut canvas = stairs();
    assert!(way_of(canvas.get(&id("x")).unwrap()).len() == 4);
    let before = canvas.clone();
    let x = id("x");
    assert!(!add_point(&mut canvas, &x, 1, [150.0, 90.0]));
    assert!(!move_point(&mut canvas, &x, 1, [150.0, 90.0], None));
    assert!(!remove_points(&mut canvas, &x, &[1]));
    assert!(canvas == before, "nothing changed");
}

/// `CNV-133`: the farthest places of `CNV-004`, boxes without a size, and parts and points that are not there.
#[test]
fn cnv133_every_way_consists_of_finite_points() {
    let far = 999_000.0;
    let areas = [
        [0.0; 4],
        [far, far, 0.0, 0.0],
        [-far, far, 500.0, 0.0],
        [far, -far, 0.0, 500.0],
        [-far, -far, 500.0, 500.0],
    ];
    for a in areas {
        for b in areas {
            for course in [Course::Sharp, Course::Curved, Course::Elbow] {
                for form in [
                    Form::Rectangle,
                    Form::Ellipse,
                    Form::Diamond,
                    Form::Shape(Outline::Cloud),
                ] {
                    let first = Element::new(id("a"), form, a);
                    let mut x = arrow("x", &[[a[0], a[1]], [b[0], b[1]]], Some("a"), Some("b"));
                    connector(&mut x).course = course;
                    let mut canvas = drawing([first, shape("b", b), x]);
                    settle(&mut canvas, &ids(&["a", "b"]));
                    for part in [0, 1, 7, usize::MAX] {
                        move_part(&mut canvas, &id("x"), part, [10.0, 10.0]);
                        free_part(&mut canvas, &id("x"), part);
                        add_point(&mut canvas, &id("x"), part, [10.0, 10.0]);
                        remove_points(&mut canvas, &id("x"), &[part]);
                        move_point(&mut canvas, &id("x"), part, [10.0, 10.0], None);
                    }
                    loop_out(&mut canvas, &id("x"));
                    let x = canvas.get(&id("x")).unwrap();
                    let (edge, _) = outline(canvas.get(&id("a")).unwrap());
                    let all = [x.points(), way_of(x), edge].concat();
                    assert!(
                        all.iter().flatten().all(|v| v.is_finite()),
                        "{a:?} to {b:?}, {course:?}"
                    );
                }
            }
        }
    }
}

/// `CNV-133`
#[test]
fn cnv133_at_most_16_parts_of_an_arrow_stay_in_place() {
    let mut canvas = stairs();
    for turn in 0..60_u8 {
        let count = way_of(canvas.get(&id("x")).unwrap()).len() - 1;
        let to = f32::from(turn) * 11.0;
        move_part(
            &mut canvas,
            &id("x"),
            usize::from(turn) % count,
            [120.0 + to, 40.0 + to],
        );
        assert!(line_of(canvas.get(&id("x")).unwrap()).pinned.len() <= 16);
    }
}
