use std::f32::consts::{FRAC_PI_2, PI};

use super::*;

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
            assert!((pair[1] - pair[0]) * f64::from(unit) >= 25.9);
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
