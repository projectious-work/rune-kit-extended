use std::f32::consts::{FRAC_PI_2, PI};

use super::*;
use crate::model::drawing::{Drawing, Mark, Picture, Sketch, Spacing, Type};

fn id(name: &str) -> Id {
    Id::new(name)
}

fn near(a: [f64; 2], b: [f64; 2]) -> bool {
    distance(a, b) < 1e-9
}

fn figure(points: Vec<FigurePoint>) -> Figure {
    Figure::new(points, Vec::new()).unwrap()
}

/// Corners of a right triangle with the sides 3, 4 and 5.
fn corners() -> Vec<FigurePoint> {
    vec![
        FigurePoint::at("A", [0.0, 0.0]),
        FigurePoint::at("B", [4.0, 0.0]),
        FigurePoint::at("C", [0.0, 3.0]),
    ]
}

fn with(more: Vec<FigurePoint>) -> Figure {
    let mut points = corners();
    points.extend(more);
    figure(points)
}

#[test]
fn gmf_010_points_are_constructed_from_others() {
    let f = with(vec![
        FigurePoint::between("M", ["B", "C"], 0.5),
        FigurePoint::between("Beyond", ["A", "B"], 1.5),
        FigurePoint::turned("T", "B", "A", 90.0),
        FigurePoint::foot("F", "A", ["B", "C"]),
    ]);
    assert!(near(f.place(&id("M")).unwrap(), [2.0, 1.5]));
    assert!(near(f.place(&id("Beyond")).unwrap(), [6.0, 0.0]));
    assert!(near(f.place(&id("T")).unwrap(), [0.0, 4.0]));
    assert!(near(f.place(&id("F")).unwrap(), [1.44, 1.92]));
}

#[test]
fn gmf_010_the_medians_of_a_triangle_cross_at_two_thirds() {
    let f = with(vec![
        FigurePoint::between("Ma", ["B", "C"], 0.5),
        FigurePoint::between("Mb", ["C", "A"], 0.5),
        FigurePoint::crossing("S", ["A", "Ma"], ["B", "Mb"]),
    ]);
    assert!(near(f.place(&id("S")).unwrap(), [4.0 / 3.0, 1.0]));
}

#[test]
fn gmf_010_two_circles_give_an_equal_sided_triangle() {
    let f = with(vec![FigurePoint::circles("D", ["A", "B"], ["B", "A"])]);
    let sides = [["A", "B"], ["B", "D"], ["D", "A"]];
    for [a, b] in sides {
        assert!((f.length(&id(a), &id(b)).unwrap() - 4.0).abs() < 1e-9);
    }
    // On the left on the way from A to B, which is above.
    assert!(f.place(&id("D")).unwrap()[1] > 0.0);
}

#[test]
fn gmf_010_a_line_leaves_a_circle_in_its_direction() {
    let f = with(vec![
        FigurePoint::on_circle("Out", ["A", "C"], ["A", "B"]),
        FigurePoint::on_circle("Back", ["A", "C"], ["B", "A"]),
    ]);
    assert!(near(f.place(&id("Out")).unwrap(), [3.0, 0.0]));
    assert!(near(f.place(&id("Back")).unwrap(), [-3.0, 0.0]));
}

#[test]
fn gmf_011_lengths_and_angles_are_computed() {
    let f = with(Vec::new());
    assert!((f.length(&id("B"), &id("C")).unwrap() - 5.0).abs() < 1e-12);
    assert!((f.angle(&id("B"), &id("A"), &id("C")).unwrap() - 90.0).abs() < 1e-9);
    let sum = ["A", "B", "C"].map(|at| {
        let rest: Vec<Id> = ["A", "B", "C"]
            .iter()
            .filter(|n| **n != at)
            .map(|n| id(n))
            .collect();
        f.angle(&rest[0], &id(at), &rest[1]).unwrap()
    });
    assert!((sum.iter().sum::<f64>() - 180.0).abs() < 1e-9);
}

#[test]
fn gmf_012_wrong_figures_are_refused_with_a_code() {
    let refused = |point: FigurePoint| {
        let mut points = corners();
        points.push(point);
        Figure::new(points, Vec::new()).unwrap_err().code()
    };
    let unknown = "unknown_id";
    assert_eq!(refused(FigurePoint::at("A", [1.0, 1.0])), "duplicate_id");
    assert_eq!(refused(FigurePoint::between("D", ["A", "E"], 0.5)), unknown);
    // A point cannot be constructed from itself.
    assert_eq!(refused(FigurePoint::between("D", ["A", "D"], 0.5)), unknown);
    let none = "invalid_domain";
    let parallel = FigurePoint::crossing("D", ["A", "B"], ["B", "A"]);
    assert_eq!(refused(parallel), none);
    assert_eq!(refused(FigurePoint::foot("D", "A", ["B", "B"])), none);
    let missed = FigurePoint::on_circle("D", ["B", "Near"], ["A", "C"]);
    assert_eq!(refused(missed), unknown);
    let no_number = "non_finite";
    assert_eq!(refused(FigurePoint::at("D", [f64::NAN, 0.0])), no_number);
    assert_eq!(refused(FigurePoint::at("D", [1e300, 0.0])), no_number);
    let far = FigurePoint::between("D", ["A", "B"], f64::MAX);
    assert_eq!(refused(far), no_number);

    let marked = |mark: FigureMark| Figure::new(corners(), vec![mark]).unwrap_err().code();
    assert_eq!(marked(FigureMark::segment(["A", "Z"])), unknown);
    assert_eq!(marked(FigureMark::segment(["A", "A"])), none);
    assert_eq!(marked(FigureMark::angle(["A", "A", "B"])), none);
    assert_eq!(marked(FigureMark::curve(vec![[f64::NAN; 2]])), no_number);
    let many = vec![[0.0; 2]; MOST_CURVE_VALUES + 1];
    assert_eq!(marked(FigureMark::curve(many)), "limit_exceeded");
    let points = (0..=MOST_FIGURE_POINTS).map(|n| FigurePoint::at(n.to_string(), [0.0; 2]));
    let many = Figure::new(points.collect(), Vec::new());
    assert_eq!(many.unwrap_err().code(), "limit_exceeded");
}

#[test]
fn gmf_013_units_never_distort_a_circle() {
    let circle = Figure::new(corners(), vec![FigureMark::circle("A", "B")]).unwrap();
    assert!(circle.clone().units([10.0, 20.0]).is_err());
    assert!(circle.clone().units([10.0, 10.0]).is_ok());
    assert!(circle.clone().units([0.0, 0.0]).is_err());
    // Four units wide on more than 20,000 points.
    assert!(circle.units([1e4, 1e4]).is_err());
    assert!(with(Vec::new()).units([10.0, 20.0]).is_ok());
}

#[test]
fn gmf_014_numbers_of_an_axis_are_round_and_have_room() {
    for (range, unit) in [
        ([-1.5, 1.5], 48.0),
        ([0.0, 1000.0], 0.3),
        ([-0.02, 0.05], 5000.0),
        ([-7.0, 3.0], 13.0),
    ] {
        let axes = SchoolAxes::new(range, [0.0, 1.0]);
        let (numbers, digits) = axes.numbers(0, unit);
        assert!(numbers.len() >= 2, "{range:?}: {numbers:?}");
        for pair in numbers.windows(2) {
            assert!((pair[1] - pair[0]) * f64::from(unit) >= 39.9);
        }
        for number in &numbers {
            assert!((range[0] - 1e-9..=range[1] + 1e-9).contains(number));
            // Written with so many digits it is the same number.
            let read: f64 = format!("{number:.digits$}").parse().unwrap();
            assert!((read - number).abs() < 1e-9, "{number} {digits}");
        }
    }
    assert!(SchoolAxes::new([1.0, 1.0], [0.0, 1.0]).check().is_err());
}

#[test]
fn gmf_015_a_curve_ends_at_the_axes_and_has_gaps() {
    let axes = SchoolAxes::new([-2.0, 2.0], [-1.0, 3.0]);
    let values: Vec<[f64; 2]> = (-20..=20)
        .map(|n| f64::from(n) / 10.0)
        .map(|x| [x, x * x])
        .collect();
    let parts = axes.clip(&values);
    assert_eq!(parts.len(), 1);
    let (first, last) = (parts[0][0], *parts[0].last().unwrap());
    assert!((first[1] - 3.0).abs() < 1e-9 && (last[1] - 3.0).abs() < 1e-9);
    // 1 / x breaks at zero.
    let broken: Vec<[f64; 2]> = (-20..=20)
        .map(|n| f64::from(n) / 10.0)
        .map(|x| [x, 1.0 / x])
        .collect();
    let parts = axes.clip(&broken);
    assert_eq!(parts.len(), 2);
    for at in parts.iter().flatten() {
        assert!((-1.0 - 1e-9..=3.0 + 1e-9).contains(&at[1]));
    }
}

#[test]
fn gmf_016_a_name_stands_where_no_line_is() {
    let close = |a: f32, b: f32| (a - b).abs() < 0.01;
    assert!(close(free_direction(&[]), -FRAC_PI_2));
    // One line to the right: the name stands on the left.
    assert!(close(free_direction(&[0.0]), PI));
    // A line through the point: above it, not below.
    assert!(close(
        free_direction(&[0.0, PI]).rem_euclid(2.0 * PI),
        1.5 * PI
    ));
    // The corner of a square, at the lower left: away from both sides.
    let corner = free_direction(&[0.0, -FRAC_PI_2]).rem_euclid(2.0 * PI);
    assert!(close(corner, 0.75 * PI));
}

#[test]
fn gmf_017_the_text_of_an_angle_keeps_clear_of_its_sides() {
    let size = [30.0, 12.0];
    for (half, middle) in [(0.2f32, 0.0f32), (0.4, 1.0), (0.7, 2.5), (1.2, -1.0)] {
        let far = wedge_distance(half, middle, size, 3.0, 1e4).unwrap();
        let at = [middle.cos() * far, middle.sin() * far];
        for corner in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0f32, 1.0]] {
            let (x, y) = (at[0] + corner[0] * 15.0, at[1] + corner[1] * 6.0);
            let off = (y.atan2(x) - middle + PI).rem_euclid(2.0 * PI) - PI;
            assert!(off.abs() < half, "{half} {middle}: {off}");
        }
    }
    assert!(wedge_distance(0.05, 0.0, size, 3.0, 100.0).is_none());
}

/// The drawing of a figure with letters of a fixed width.
fn drawn(figure: &Figure) -> Drawing {
    let measure = |words: &str, _: Type| [words.chars().count() as f32 * 7.0, 16.0];
    let number = |value: f64, digits: usize| format!("{value:.digits$}");
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    figure.sketch(&mut pen);
    pen.finish()
}

fn texts(drawing: &Drawing) -> Vec<(&str, [f32; 4])> {
    let text = |mark: &'_ Mark| match mark {
        Mark::Text { rect, .. } => Some(*rect),
        _ => None,
    };
    let words = drawing.marks().iter().filter_map(|mark| match mark {
        Mark::Text { words, .. } => Some(words.as_str()),
        _ => None,
    });
    words.zip(drawing.marks().iter().filter_map(text)).collect()
}

/// The figure of a triangle with everything that this module can draw at its lines.
fn full() -> Figure {
    let mut points = corners();
    points.extend([
        FigurePoint::between("M", ["B", "C"], 0.5).dot(),
        FigurePoint::foot("H", "A", ["B", "C"]),
    ]);
    let marks = vec![
        FigureMark::polygon(&["A", "B", "C"]).filled(),
        FigureMark::segment(["A", "H"]).dashed().text("h"),
        FigureMark::angle(["B", "A", "C"]),
        FigureMark::angle(["A", "B", "C"]).filled(),
        FigureMark::angle(["B", "C", "A"]).text("γ"),
        FigureMark::length(["A", "B"]),
        FigureMark::brace(["A", "C"], "b"),
        FigureMark::circle("M", "B"),
        FigureMark::equal(["B", "M"], 2),
        FigureMark::arrow(["A", "M"]).text("v"),
    ];
    let figure = Figure::new(points, marks).unwrap().units([64.0; 2]);
    figure.unwrap().unit_name("cm")
}

#[test]
fn gmf_020_no_text_covers_another_one() {
    let axes = SchoolAxes::new([-1.0, 5.0], [-1.0, 4.0]).grid();
    for figure in [full(), full().axes(axes).unwrap()] {
        let drawing = drawn(&figure);
        let texts = texts(&drawing);
        assert!(texts.len() >= 9, "{texts:?}");
        for (at, (name, a)) in texts.iter().enumerate() {
            for (other, b) in &texts[at + 1..] {
                let apart = a[0] + a[2] <= b[0] + 0.01
                    || b[0] + b[2] <= a[0] + 0.01
                    || a[1] + a[3] <= b[1] + 0.01
                    || b[1] + b[3] <= a[1] + 0.01;
                assert!(apart, "{name} {a:?} covers {other} {b:?}");
            }
        }
    }
}

#[test]
fn gmf_021_every_part_says_what_it_is() {
    let drawing = drawn(&full());
    let parts: Vec<(&str, &str)> = drawing
        .parts()
        .iter()
        .map(|part| (part.name.as_str(), part.detail.as_str()))
        .collect();
    assert!(parts.contains(&("∠BAC", "90°")), "{parts:?}");
    assert!(parts.contains(&("∠BCA", "γ = 53.1°")));
    assert!(parts.contains(&("|AB|", "4\u{a0}cm")));
    assert!(parts.contains(&("AH", "h = 2.4\u{a0}cm")));
    assert!(parts.contains(&("⊙M", "r = 2.5\u{a0}cm")));
    assert!(parts.contains(&("C", "(0 | 3)")));
    let mut ids: Vec<_> = drawing.parts().iter().map(|p| p.id.clone()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), drawing.parts().len());
}

#[test]
fn gmf_022_a_right_angle_is_a_square() {
    let bends = |figure: &Figure| {
        let drawing = drawn(figure);
        let lines = drawing.marks().iter().filter_map(|mark| match mark {
            Mark::Line { points, .. } => Some(points.len()),
            _ => None,
        });
        lines.max().unwrap_or(0)
    };
    let angle = |sides| Figure::new(corners(), vec![FigureMark::angle(sides)]).unwrap();
    assert_eq!(bends(&angle(["B", "A", "C"])), 3);
    assert!(bends(&angle(["A", "B", "C"])) > 5);
}

#[test]
fn gmf_023_the_largest_figure_is_drawn_whole() {
    let many = MOST_FIGURE_POINTS as u32;
    let points = (0..many).map(|n| {
        let turn = f64::from(n) * 2.4;
        let far = f64::from(n).sqrt();
        FigurePoint::at(n.to_string(), [turn.cos() * far, turn.sin() * far])
    });
    let marks = (0..MOST_FIGURE_MARKS - 1).map(|n| {
        let name = |by: usize| ((n + by) % MOST_FIGURE_POINTS).to_string();
        FigureMark::angle([&name(0), &name(1), &name(2)])
    });
    let curve = FigureMark::curve(vec![[1.0; 2]; MOST_CURVE_VALUES]);
    let figure = Figure::new(points.collect(), marks.chain([curve]).collect()).unwrap();
    let drawing = drawn(&figure);
    assert!(!drawing.is_cut());
    assert_eq!(
        texts(&drawing).len(),
        MOST_FIGURE_POINTS + MOST_FIGURE_MARKS - 1
    );
}

#[test]
fn gmf_020_no_line_goes_through_the_numbers_of_an_axis() {
    let points = vec![
        FigurePoint::at("O", [0.0, 0.0]).name(""),
        FigurePoint::at("I", [1.0, 0.0]).name(""),
    ];
    let axes = SchoolAxes::new([-1.4, 1.4], [-1.2, 1.2]);
    let circle = vec![FigureMark::circle("O", "I")];
    let figure = Figure::new(points, circle).unwrap().axes(axes).unwrap();
    let figure = figure.units([140.0; 2]).unwrap();
    let measure = |text: &str, _: Type| [text.len() as f32 * 7.0, 14.0];
    let number = |value: f64, digits: usize| format!("{value:.digits$}");
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    figure.sketch(&mut pen);
    let drawing = pen.finish();
    let mut ones = 0;
    for mark in drawing.marks() {
        let Mark::Text { rect, words, .. } = mark else {
            continue;
        };
        if words.trim_start_matches('-') == "1.0" {
            ones += 1;
            // The whole text is on one side of the circle.
            let [x, y, w, h] = *rect;
            let near = |from: f32, size: f32| from.max(-from - size).max(0.0);
            let far = |from: f32, size: f32| from.abs().max((from + size).abs());
            let near = f32::hypot(near(x, w), near(y, h));
            let far = f32::hypot(far(x, w), far(y, h));
            assert!(near > 140.0 || far < 140.0, "{words}: {near} to {far}");
        }
    }
    assert_eq!(ones, 4);
}

#[test]
fn gmf_015_a_function_has_a_gap_where_it_jumps() {
    let axes = SchoolAxes::new([-4.0, 4.0], [-3.0, 3.0]);
    let parts = |f: fn(f64) -> f64| {
        let mark = FigureMark::function([-4.0, 4.0], f);
        let Kind::Curve(values) = mark.kind() else {
            unreachable!()
        };
        axes.clip(values).len()
    };
    assert_eq!(parts(f64::tan), 3);
    assert_eq!(parts(|x| 1.0 / (x - 0.123)), 2);
    assert_eq!(parts(|x| (x / 3.0).floor()), 4);
    // Steep, but whole.
    assert_eq!(parts(|x| 1e4 * x), 1);
    assert_eq!(parts(f64::cbrt), 1);
    assert_eq!(parts(|x| x.sin().powi(2) + x.cos().powi(2)), 1);
}
