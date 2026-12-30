//! Tests of strokes, heads and pen lines.
#![allow(clippy::unwrap_used)]

use super::super::geometry::{around, inside};
use super::super::*;
use super::path::{length, loops};
use crate::model::base::Id;

const FILL: Option<CanvasColor> = Some(CanvasColor::Named(Hue::Blue));
const HATCHES: [Hatch; 4] = [Hatch::Lines, Hatch::Crossed, Hatch::Zigzag, Hatch::Solid];

fn shape(form: Form, w: f32, h: f32) -> Element {
    Element::new(Id::new("a"), form, [300.0, -50.0, w, h])
}

fn connector(points: &[[f32; 2]], course: Course, heads: [Head; 2]) -> Element {
    let mut element = Element::line(Id::new("a"), points, heads);
    if let Form::Line(line) = &mut element.form {
        line.course = course;
    }
    element
}

fn pen(points: Vec<[f32; 2]>, pressures: Vec<f32>) -> Element {
    let mut element = shape(
        Form::Pen(PenLine {
            points: Vec::new(),
            pressures,
        }),
        0.0,
        0.0,
    );
    element.set_points(&points);
    element
}

fn points(stroke: &Stroke) -> &[[f32; 2]] {
    let (Stroke::Line { points, .. } | Stroke::Area { points, .. }) = stroke;
    points
}

fn count(strokes: &[Stroke]) -> usize {
    strokes.iter().map(|s| points(s).len()).sum()
}

fn lines_of(all: &[Stroke], which: Paint) -> Vec<&[[f32; 2]]> {
    all.iter()
        .filter(|s| matches!(s, Stroke::Line { paint, .. } if *paint == which))
        .map(points)
        .collect()
}

/// A number that looks like chance, from 0 to 1.
fn chance(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*state >> 8) as f32 / (1 << 24) as f32
}

/// Whether the edge of an area crosses itself by more than rounding does.
fn crosses(area: &[[f32; 2]]) -> bool {
    let p: Vec<[f64; 2]> = area.iter().map(|p| p.map(f64::from)).collect();
    let side = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        let far = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
        ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / far
    };
    let apart = |x: f64, y: f64| x.abs() > 1e-3 && y.abs() > 1e-3 && x * y < 0.0;
    (0..p.len()).any(|i| {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        (i + 1..p.len()).any(|k| {
            let (c, d) = (p[k], p[(k + 1) % p.len()]);
            apart(side(a, b, c), side(a, b, d)) && apart(side(c, d, a), side(c, d, b))
        })
    })
}

fn star() -> Vec<[f32; 2]> {
    let point = |i: usize| {
        let (sin, cos) = ((i % 5) as f32 * 0.8 * std::f32::consts::PI).sin_cos();
        [60.0 + 60.0 * sin, 60.0 - 60.0 * cos]
    };
    (0..=5).map(point).collect()
}

#[test]
fn cnv100_the_same_element_has_the_same_strokes_and_another_seed_others() {
    let mut element = shape(Form::Rectangle, 200.0, 100.0);
    element.look.fill = FILL;
    let first = strokes(&element);
    assert_eq!(first, strokes(&element));
    // Neither its place nor its angle changes them.
    element.area[0] += 1_000.0;
    element.angle = 1.0;
    assert_eq!(first, strokes(&element));
    element.seed += 1;
    assert_ne!(first, strokes(&element));
}

#[test]
fn cnv101_a_hand_draws_twice_and_stays_near_the_edge() {
    for (hand, far) in [(Hand::Calm, 3.0), (Hand::Quick, 8.0)] {
        for form in [Form::Rectangle, Form::Diamond, Form::Ellipse] {
            let mut element = shape(form, 200.0, 100.0);
            (element.look.hand, element.look.round) = (hand, false);
            let edges = if element.form == Form::Ellipse { 1 } else { 4 };
            let drawn = strokes(&element);
            assert_eq!(drawn.len(), 2 * edges);
            element.area = [0.0, 0.0, 200.0, 100.0];
            for p in drawn.iter().flat_map(points) {
                let mut thin = element.clone();
                thin.look.width = 0.0;
                assert!(hit(&thin, *p, far), "{p:?} of {:?}", element.form);
            }
        }
    }
}

#[test]
fn cnv102_a_ruler_draws_exact_edges() {
    let mut element = shape(Form::Rectangle, 200.0, 100.0);
    (element.look.hand, element.look.round) = (Hand::Ruler, false);
    let drawn = strokes(&element);
    let corners = [[0.0, 0.0], [200.0, 0.0], [200.0, 100.0], [0.0, 100.0]];
    let closed: Vec<_> = corners.into_iter().chain([[0.0; 2]]).collect();
    assert_eq!(drawn.len(), 1);
    assert_eq!(points(&drawn[0]), closed);
}

#[test]
fn cnv103_round_corners_stay_within_the_shape() {
    let mut element = shape(Form::Rectangle, 200.0, 100.0);
    element.look.hand = Hand::Ruler;
    let drawn = strokes(&element);
    assert_eq!(around(points(&drawn[0])), [0.0, 0.0, 200.0, 100.0]);
    // A quarter of the shorter side is round.
    assert!(points(&drawn[0]).contains(&[25.0, 0.0]));
    assert!(!points(&drawn[0]).contains(&[0.0, 0.0]));
}

#[test]
fn cnv104_a_line_keeps_its_waves_while_it_grows() {
    let draw = |long: f32| {
        let mut element = shape(Form::Rectangle, long, 300.0);
        element.look.round = false;
        points(&strokes(&element)[0]).to_vec()
    };
    let (short, longer) = (draw(400.0), draw(402.0));
    for (a, b) in short.iter().zip(&longer) {
        assert!((a[1] - b[1]).abs() < 0.2, "{a:?} {b:?}");
    }
}

#[test]
fn cnv105_dashes_are_drawn_once() {
    let mut element = shape(Form::Ellipse, 200.0, 100.0);
    element.look.dashes = Dashes::Dashed;
    assert_eq!(strokes(&element).len(), 1);
}

#[test]
fn cnv106_a_hatching_stays_in_dents_and_out_of_them() {
    let u = [
        [0.0, 0.0],
        [160.0, 0.0],
        [160.0, 110.0],
        [110.0, 110.0],
        [110.0, 40.0],
        [50.0, 40.0],
        [50.0, 110.0],
        [0.0, 110.0],
        [0.0, 0.0],
    ];
    for hatch in [Hatch::Lines, Hatch::Crossed, Hatch::Zigzag] {
        let mut element = connector(&u, Course::Sharp, [Head::None; 2]);
        element.look.hand = Hand::Ruler;
        (element.look.fill, element.look.hatch) = (FILL, hatch);
        let drawn = strokes(&element);
        let lines = lines_of(&drawn, Paint::Fill);
        assert!(lines.len() > 1);
        for line in &lines {
            for two in line.windows(2) {
                let middle = [0, 1].map(|i| (two[0][i] + two[1][i]) / 2.0);
                // The way between two rows of a zigzag may lie on the edge.
                let mut near = [[0.1, 0.0], [-0.1, 0.0], [0.0, 0.1], [0.0, -0.1]].into_iter();
                let stays = near.any(|by| inside([middle[0] + by[0], middle[1] + by[1]], &u));
                assert!(stays, "{hatch:?} at {middle:?}");
            }
        }
        // Lines 8 points apart: an eighth of the area is their length.
        let whole: f32 = lines.iter().map(|line| length(line)).sum();
        let once = 13_400.0 / 8.0;
        let share = whole / once / if hatch == Hatch::Crossed { 2.0 } else { 1.0 };
        assert!((0.9..1.5).contains(&share), "{hatch:?}: {share}");
    }
}

#[test]
fn cnv106_a_zigzag_is_one_line_where_the_area_has_no_dents() {
    let mut element = shape(Form::Ellipse, 200.0, 100.0);
    (element.look.fill, element.look.hatch) = (FILL, Hatch::Zigzag);
    assert_eq!(lines_of(&strokes(&element), Paint::Fill).len(), 1);
}

#[test]
fn cnv106_every_outline_is_drawn_with_its_inner_lines() {
    for outline in Outline::ALL {
        let mut element = shape(Form::Shape(*outline), 160.0, 100.0);
        (element.look.fill, element.look.hatch) = (FILL, Hatch::Solid);
        element.look.hand = Hand::Ruler;
        let drawn = strokes(&element);
        let inner = outline.details([160.0, 100.0]).len();
        assert_eq!(lines_of(&drawn, Paint::Ink).len(), 1 + inner, "{outline:?}");
        let areas = drawn.iter().filter(|s| matches!(s, Stroke::Area { .. }));
        let areas: Vec<_> = areas.map(points).collect();
        assert_eq!(areas.len(), usize::from(outline.is_closed()), "{outline:?}");
        assert!(!areas.iter().any(|area| crosses(area)), "{outline:?}");
    }
}

#[test]
fn cnv107_an_edge_that_crosses_itself_becomes_areas_that_do_not() {
    let star = star();
    let areas = loops(&star);
    assert!(areas.len() > 1);
    assert!(!areas.iter().any(|area| crosses(area)));
    // The middle and a tip are both filled.
    for at in [[60.0, 60.0], [60.0, 8.0]] {
        assert!(areas.iter().any(|area| inside(at, area)), "{at:?}");
    }
    let mut state = 7;
    for _ in 0..40 {
        let wild: Vec<_> = (0..40)
            .map(|_| [0; 2].map(|_| chance(&mut state) * 300.0))
            .collect();
        assert!(!loops(&wild).iter().any(|area| crosses(area)));
    }
}

#[test]
fn cnv108_each_head_points_along_the_line_and_the_line_stops_before_it() {
    let heads = [
        (Head::Arrow, 0.0),
        (Head::Triangle, 18.0),
        (Head::TriangleEdge, 18.0),
        (Head::Bar, 0.0),
        (Head::Dot, 10.8),
        (Head::Circle, 10.8),
        (Head::Diamond, 18.0),
        (Head::DiamondEdge, 18.0),
        (Head::One, 0.0),
        (Head::Many, 0.0),
        (Head::OneOrMany, 0.0),
    ];
    for (head, cut) in heads {
        let mut element = connector(
            &[[0.0, 0.0], [0.0, 200.0]],
            Course::Sharp,
            [Head::None, head],
        );
        element.look.hand = Hand::Ruler;
        let drawn = strokes(&element);
        let line = points(&drawn[0]);
        assert!((line[1][1] - (200.0 - cut)).abs() < 0.01, "{head:?}");
        assert!(drawn.len() > 1, "{head:?}");
        for p in drawn[1..].iter().flat_map(points) {
            assert!(p[1] > 175.0 && p[1] < 200.01, "{head:?} at {p:?}");
            assert!(p[0].abs() < 10.0, "{head:?} at {p:?}");
        }
        let filled = matches!(head, Head::Triangle | Head::Dot | Head::Diamond);
        let area = |s: &Stroke| {
            matches!(
                s,
                Stroke::Area {
                    paint: Paint::Ink,
                    ..
                }
            )
        };
        assert_eq!(drawn.iter().any(area), filled, "{head:?}");
    }
}

#[test]
fn cnv109_a_head_follows_a_curve_and_fits_a_short_line() {
    let bent = [[0.0, 0.0], [100.0, 0.0], [100.0, 100.0]];
    for course in [Course::Curved, Course::Elbow] {
        let mut element = connector(&bent, course, [Head::None, Head::Arrow]);
        element.look.hand = Hand::Ruler;
        let drawn = strokes(&element);
        let [left, tip, right] = points(&drawn[1]) else {
            panic!("an arrow has two wings");
        };
        assert_eq!(*tip, [100.0, 100.0]);
        assert!(left[1] < 90.0 && right[1] < 90.0, "{course:?}");
        assert!(left[0] > 100.0 && right[0] < 100.0, "{course:?}");
    }
    let short = connector(
        &[[0.0, 0.0], [10.0, 0.0]],
        Course::Sharp,
        [Head::Triangle; 2],
    );
    for p in strokes(&short).iter().flat_map(points) {
        assert!((-1.0..11.0).contains(&p[0]), "{p:?}");
    }
}

#[test]
fn cnv110_a_pen_line_is_wide_where_it_is_pressed_and_where_the_hand_is_slow() {
    let wide = |element: &Element, from: f32, to: f32| {
        let drawn = strokes(element);
        let near = drawn.iter().flat_map(points);
        let near = near.filter(|p| p[0] > from && p[0] < to);
        near.fold(0.0_f32, |most, p| most.max(p[1].abs()))
    };
    let level = |x: f32| [x, 0.0];
    let even: Vec<_> = (0..=100).map(|i| level(i as f32 * 4.0)).collect();
    let presses = (0..=100).map(|i| if i < 50 { 0.1 } else { 0.9 }).collect();
    let pressed = pen(even, presses);
    assert!(wide(&pressed, 300.0, 380.0) > 2.0 * wide(&pressed, 20.0, 150.0));
    // First with steps of 3 points, then with steps of 15.
    let slow = (0..=60).map(|i| level(i as f32 * 3.0));
    let quick = (1..=20).map(|i| level(180.0 + i as f32 * 15.0));
    let hand = pen(slow.chain(quick).collect(), Vec::new());
    assert!(wide(&hand, 50.0, 150.0) > 1.2 * wide(&hand, 230.0, 300.0));
}

#[test]
fn cnv111_what_is_drawn_stays_while_the_pen_goes_on() {
    let place = |i: usize| [i as f32 * 5.0, (i as f32 / 6.0).sin() * 30.0 + 30.0];
    let draw = |count: usize| {
        let element = pen((0..count).map(place).collect(), Vec::new());
        let [x, y, ..] = element.area;
        let own = strokes(&element);
        let all = own.iter().flat_map(points).map(|p| [p[0] + x, p[1] + y]);
        all.filter(|p| p[0] < 200.0).collect::<Vec<_>>()
    };
    let (now, later) = (draw(60), draw(90));
    for p in now {
        let near = |q: &[f32; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.05;
        assert!(later.iter().any(near), "{p:?} has moved");
    }
}

#[test]
fn cnv112_no_area_of_a_pen_line_crosses_itself() {
    let mut state = 1;
    for round in 0..150 {
        let step = [2.0, 10.0, 60.0][round % 3];
        let mut at = [200.0; 2];
        let mut presses = Vec::new();
        let way: Vec<_> = (0..60)
            .map(|_| {
                at = at.map(|v| v + (chance(&mut state) - 0.5) * step);
                presses.push(chance(&mut state));
                at
            })
            .collect();
        let mut element = pen(way, if round % 2 == 0 { presses } else { Vec::new() });
        element.look.width = [1.0, 4.0, 12.0][round / 3 % 3];
        for stroke in strokes(&element) {
            assert!(matches!(stroke, Stroke::Area { .. }));
            assert!(!crosses(points(&stroke)), "round {round}: {stroke:?}");
        }
    }
}

#[test]
fn cnv113_a_press_is_a_dot_and_dashes_have_one_width() {
    let dot = strokes(&pen(vec![[5.0, 5.0]], vec![0.5]));
    assert_eq!(dot.len(), 1);
    let [.., w, h] = around(points(&dot[0]));
    assert!(w > 2.0 && (w - h).abs() < 0.1);
    let mut line = pen(vec![[0.0, 0.0], [50.0, 0.0], [90.0, 9.0]], Vec::new());
    line.look.dashes = Dashes::Dotted;
    let drawn = strokes(&line);
    assert!(matches!(
        drawn.as_slice(),
        [Stroke::Line {
            dashes: Dashes::Dotted,
            ..
        }]
    ));
}

#[test]
fn cnv114_a_pen_line_that_comes_back_is_filled() {
    let ring: Vec<_> = (0..=40)
        .map(|i| {
            let (sin, cos) = (i as f32 * 0.157).sin_cos();
            [50.0 + 50.0 * cos, 50.0 + 50.0 * sin]
        })
        .collect();
    let filled = |points: &[[f32; 2]], hatch| {
        let mut element = pen(points.to_vec(), Vec::new());
        (element.look.fill, element.look.hatch) = (FILL, hatch);
        let fills = |s: &Stroke| {
            let (Stroke::Line { paint, .. } | Stroke::Area { paint, .. }) = s;
            *paint == Paint::Fill
        };
        strokes(&element).iter().any(fills)
    };
    for hatch in HATCHES {
        assert!(filled(&ring, hatch));
        assert!(!filled(&ring[..30], hatch));
    }
}

#[test]
fn cnv115_the_largest_elements_have_few_points() {
    let mut state = 3;
    let mut far = |size: f32| -> Vec<_> {
        (0..POINTS)
            .map(|_| [0; 2].map(|_| chance(&mut state) * size))
            .collect()
    };
    let mut all = Vec::new();
    for size in [10.0, 2_000.0, 1_000_000.0] {
        let mut wild = far(size);
        wild.push(wild[0]);
        wild.remove(1);
        for course in [Course::Sharp, Course::Curved, Course::Elbow] {
            all.push(connector(&wild, course, [Head::OneOrMany; 2]));
        }
        all.push(pen(wild, Vec::new()));
        all.push(shape(Form::Ellipse, size, size / 3.0));
        all.push(shape(Form::Rectangle, 0.0, size));
    }
    for element in &mut all {
        for hatch in HATCHES {
            (element.look.fill, element.look.hatch) = (FILL, hatch);
            for width in [0.0, 1.0, 100.0] {
                element.look.width = width;
                let drawn = strokes(element);
                assert!(count(&drawn) <= 300_000, "{}", count(&drawn));
                assert!(drawn.len() <= 10_000, "{}", drawn.len());
                let mut numbers = drawn.iter().flat_map(points).flatten();
                assert!(numbers.all(|v| v.is_finite()));
            }
        }
    }
}

#[test]
fn cnv116_odd_elements_neither_fail_nor_draw_nonsense() {
    let same = vec![[3.0, 3.0]; 5];
    let mut all = vec![pen(same.clone(), Vec::new()), pen(Vec::new(), Vec::new())];
    for course in [Course::Sharp, Course::Curved, Course::Elbow] {
        all.push(connector(&same, course, [Head::Diamond; 2]));
        all.push(connector(&[], course, [Head::Arrow; 2]));
        all.push(connector(&[[1.0, 1.0]], course, [Head::Arrow; 2]));
    }
    for form in [Form::Rectangle, Form::Diamond, Form::Ellipse] {
        all.push(shape(form.clone(), 0.0, 0.0));
        all.push(shape(form, 0.0, 50.0));
    }
    for mut element in all {
        for hatch in HATCHES {
            (element.look.fill, element.look.hatch) = (FILL, hatch);
            let drawn = strokes(&element);
            let mut numbers = drawn.iter().flat_map(points).flatten();
            assert!(numbers.all(|v| v.is_finite()), "{element:?}");
        }
    }
    for bad in [f32::NAN, f32::INFINITY] {
        assert!(strokes(&shape(Form::Ellipse, bad, 5.0)).is_empty());
        assert!(strokes(&pen(vec![[0.0, 0.0], [bad, 1.0]], Vec::new())).is_empty());
    }
}
