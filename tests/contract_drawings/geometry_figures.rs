//! `geometry-figures@v1`: figures of plane geometry, axes of a school book and diagrams of sets.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::drawing::{
    Area, Drawing, Figure, FigureMark, FigurePoint, FigureTone, MOST_CURVE_VALUES,
    MOST_FIGURE_MARKS, MOST_FIGURE_POINTS, MOST_SET_ENTRIES, MOST_SETS, Mark, SchoolAxes, SetItem,
    SetRegion, Sets, Stroke, Tone,
};

use crate::pen::{self, Point, Rect, code, drawn, id, named, texts};
use crate::support;
use crate::window;

fn at(name: &str, x: f64, y: f64) -> FigurePoint {
    FigurePoint::at(name, [x, y]).name(name)
}

fn figure(points: Vec<FigurePoint>, marks: Vec<FigureMark>) -> Figure {
    Figure::new(points, marks).unwrap()
}

/// A right triangle with sides of 3, 4 and 5; the right angle is at C.
fn corners() -> Vec<FigurePoint> {
    vec![at("A", 4.0, 0.0), at("B", 0.0, 3.0), at("C", 0.0, 0.0)]
}

fn near(one: f64, other: f64) -> bool {
    (one - other).abs() < 1e-6
}

fn place(figure: &Figure, name: &str) -> [f64; 2] {
    figure.place(&id(name)).expect("a place")
}

fn long(figure: &Figure, from: &str, to: &str) -> f64 {
    figure.length(&id(from), &id(to)).expect("a length")
}

/// `GMF-010`: each construction, worked out by hand.
#[test]
fn gmf010_points_are_constructed_from_earlier_ones() {
    let mut points = corners();
    points.extend([
        // A quarter of the way from A (4, 0) to B (0, 3).
        FigurePoint::between("share", ["A", "B"], 0.25),
        FigurePoint::turned("turned", "A", "C", 90.0),
        // The height of 12/5 from C; its foot is C + 2.4 * (3/5, 4/5).
        FigurePoint::foot("foot", "C", ["A", "B"]),
        at("D", 4.0, 3.0),
        // The diagonals of the rectangle meet in its middle.
        FigurePoint::crossing("middle", ["A", "B"], ["C", "D"]),
        // The circle around C through A has the radius 4 and meets the line to D.
        FigurePoint::on_circle("on", ["C", "A"], ["C", "D"]),
        // Radius 4 around C, radius 3 around the point (5, 0).
        at("E", 5.0, 0.0),
        at("F", 5.0, 3.0),
        FigurePoint::circles("both", ["C", "A"], ["E", "F"]),
    ]);
    let figure = figure(points, vec![]);
    let is = |name: &str, x: f64, y: f64| {
        let [a, b] = place(&figure, name);
        assert!(near(a, x) && near(b, y), "{name} is at {a}, {b}");
    };
    is("share", 3.0, 0.75);
    is("foot", 1.44, 1.92);
    is("middle", 2.0, 1.5);
    assert!(near(long(&figure, "turned", "C"), 4.0));
    let angle = figure.angle(&id("turned"), &id("C"), &id("A"));
    assert!(near(angle.expect("an angle"), 90.0));
    // The line meets the circle at C + 4 * (4/5, 3/5) and at the other side.
    let [x, y] = place(&figure, "on");
    assert!(near(x.abs(), 3.2) && near(y.abs(), 2.4) && x * y > 0.0);
    assert!(near(long(&figure, "both", "C"), 4.0));
    assert!(near(long(&figure, "both", "E"), 3.0));
}

/// `GMF-011`: distances, and the smaller of the two angles at a point.
#[test]
fn gmf011_distances_and_angles_are_computed() {
    let figure = figure(corners(), vec![]);
    assert!(near(long(&figure, "A", "B"), 5.0));
    let angle = |a: &str, b: &str, c: &str| figure.angle(&id(a), &id(b), &id(c));
    assert!(near(angle("A", "C", "B").unwrap(), 90.0));
    assert!(near(angle("B", "C", "A").unwrap(), 90.0), "not 270");
    // The tangent of the angle at A is 3/4.
    let wanted = 0.75_f64.atan().to_degrees();
    assert!(near(angle("B", "A", "C").unwrap(), wanted));
    assert!(figure.length(&id("A"), &id("X")).is_none());
}

/// `GMF-012`, J4.1. The contract gives no code for a construction without a result.
#[test]
fn gmf012_wrong_figures_are_refused_with_a_code() {
    let with = |point: FigurePoint| {
        let mut points = corners();
        points.extend([
            at("D", 4.0, 3.0),
            at("E", 20.0, 0.0),
            at("F", 21.0, 0.0),
            point,
        ]);
        code(Figure::new(points, vec![]))
    };
    // BC and AD are both upright.
    let parallel = FigurePoint::crossing("x", ["B", "C"], ["A", "D"]);
    let missed = FigurePoint::on_circle("x", ["E", "F"], ["B", "C"]);
    let apart = FigurePoint::circles("x", ["C", "A"], ["E", "F"]);
    for point in [parallel, missed, apart] {
        let code = with(point);
        assert!(["invalid_domain", "non_finite"].contains(&code), "{code}");
    }
    assert_eq!(with(at("A", 1.0, 1.0)), "duplicate_id");
    assert_eq!(
        with(FigurePoint::between("x", ["A", "Q"], 0.5)),
        "unknown_id"
    );
    assert_eq!(with(at("x", f64::NAN, 0.0)), "non_finite");
    let endless = FigurePoint::between("x", ["A", "B"], f64::INFINITY);
    assert_eq!(with(endless), "non_finite");
    let lost = vec![FigureMark::segment(["A", "Q"])];
    assert_eq!(code(Figure::new(corners(), lost)), "unknown_id");
    // A point from one that comes later.
    let later = vec![
        at("A", 0.0, 0.0),
        FigurePoint::between("x", ["A", "B"], 0.5),
        at("B", 1.0, 0.0),
    ];
    assert_eq!(code(Figure::new(later, vec![])), "unknown_id");
}

/// `GMF-013`: 48 points for a unit across and 24 down distort all of these, but no curve.
#[test]
fn gmf013_two_units_are_refused_where_they_distort() {
    let of = |mark: FigureMark, units: [f32; 2]| code(figure(corners(), vec![mark]).units(units));
    let distorted = || {
        [
            FigureMark::circle("C", "A"),
            FigureMark::arc("C", "A", "B"),
            FigureMark::angle(["A", "C", "B"]),
            FigureMark::length(["A", "B"]),
        ]
    };
    for mark in distorted() {
        let code = of(mark, [48.0, 24.0]);
        assert_eq!(code, "invalid_domain");
    }
    for mark in distorted() {
        assert_eq!(of(mark, [24.0, 24.0]), "accepted");
    }
    let curve = FigureMark::function([0.0, 2.0], |x| x * x);
    assert_eq!(of(curve, [48.0, 24.0]), "accepted");
}

/// The numbers at an axis with the places of their middles: those that stand in one row or column.
fn numbers(drawing: &Drawing, axis: usize) -> Vec<(f64, f32, String)> {
    let all: Vec<_> = texts(drawing)
        .into_iter()
        .filter_map(|(words, rect)| {
            let value = words.replace('−', "-").parse::<f64>().ok()?;
            Some((value, rect, words))
        })
        .collect();
    let across = |rect: &Rect| {
        if axis == 0 {
            pen::middle(*rect)[1]
        } else {
            // The numbers of the upright axis end or begin at one place.
            pen::right(*rect)
        }
    };
    let line = |one: &Rect| {
        all.iter()
            .filter(|(_, other, _)| (across(one) - across(other)).abs() < 1.0)
            .count()
    };
    let best = all.iter().max_by_key(|(_, rect, _)| line(rect));
    let best = across(&best.expect("numbers").1);
    let mut row: Vec<_> = all
        .iter()
        .filter(|(_, rect, _)| (across(rect) - best).abs() < 1.0)
        .map(|(value, rect, words)| (*value, pen::middle(*rect)[axis], words.clone()))
        .collect();
    row.sort_by(|a, b| a.0.total_cmp(&b.0));
    row
}

fn axes(x: [f64; 2], y: [f64; 2], unit: f32) -> Drawing {
    let figure = figure(vec![], vec![]);
    let figure = figure.units([unit, unit]).unwrap();
    drawn(&figure.axes(SchoolAxes::new(x, y)).unwrap())
}

/// `GMF-014`: the step is 1, 2 or 5 times a power of ten, at least 40 points wide, and the numbers have
/// only the digits that they need.
#[test]
fn gmf014_numbers_of_an_axis_have_round_steps() {
    for (range, unit) in [
        ([-3.0, 3.0], 48.0),
        ([-10.0, 10.0], 20.0),
        ([-20.0, 20.0], 12.0),
        ([0.0, 2.0], 300.0),
        ([0.0, 3_000.0], 0.2),
    ] {
        let drawing = axes(range, [0.0, 0.1], unit);
        let row = numbers(&drawing, 0);
        assert!(row.len() >= 2, "{row:?}");
        let step = row
            .windows(2)
            .map(|pair| pair[1].0 - pair[0].0)
            .fold(f64::MAX, f64::min);
        let power = 10_f64.powf(step.log10().floor());
        assert!(
            [1.0, 2.0, 5.0, 10.0].iter().any(|n| near(step / power, *n)),
            "a step of {step}"
        );
        for (value, _, words) in &row {
            assert!(near(value / step, (value / step).round()), "{value}");
            assert!(*value >= range[0] - 1e-9 && *value <= range[1] + 1e-9);
            assert!(
                !words.contains('.') || !words.ends_with('0'),
                "{words} has a digit too many"
            );
        }
        for pair in row.windows(2) {
            assert!(pair[1].1 - pair[0].1 >= 39.9, "{pair:?} are too near");
        }
    }
}

/// Where a value stands across the drawing, from two numbers of the axis.
fn across(drawing: &Drawing, value: f64) -> f32 {
    let row = numbers(drawing, 0);
    let (first, last) = (&row[0], &row[row.len() - 1]);
    #[allow(clippy::cast_possible_truncation)]
    let part = ((value - first.0) / (last.0 - first.0)) as f32;
    first.1 + (last.1 - first.1) * part
}

/// `GMF-014`: the upright axis stands at zero, or at the end of the range that is nearest to it.
#[test]
fn gmf014_axes_cross_at_zero_or_at_the_nearest_end() {
    for (range, crossing) in [([-3.0, 3.0], 0.0), ([2.0, 8.0], 2.0), ([-8.0, -2.0], -2.0)] {
        let drawing = axes(range, [-2.0, 3.0], 48.0);
        let longest = pen::strokes(&drawing)
            .into_iter()
            .map(|(points, _)| pen::bounds(points))
            .filter(|rect| rect[2] < 0.5)
            .max_by(|a, b| a[3].total_cmp(&b[3]))
            .expect("an upright axis");
        let wanted = across(&drawing, crossing);
        assert!(
            (longest[0] - wanted).abs() < 1.0,
            "{} instead of {wanted} for {range:?}",
            longest[0]
        );
    }
}

/// The lines in the color of a series, which the application gave to one mark only.
fn curve(drawing: &Drawing, series: usize) -> Vec<Vec<Point>> {
    let lines = pen::strokes(drawing).into_iter();
    lines
        .filter(|(points, stroke)| {
            points.len() > 1 && matches!(stroke.tone, Tone::Series(n) if n == series)
        })
        .map(|(points, _)| points.to_vec())
        .collect()
}

fn with_axes(mark: FigureMark) -> Drawing {
    let figure = figure(vec![], vec![mark.tone(FigureTone::Series(3))]);
    let axes = SchoolAxes::new([-3.0, 3.0], [-2.0, 4.0]);
    drawn(&figure.axes(axes).unwrap())
}

/// `GMF-015`, J2.1: the parabola leaves the range of the upright axis at 4; its ends at -3 and 3 would be
/// 9. With 48 points for a unit, the axes are 288 points wide and high.
#[test]
fn gmf015_a_curve_ends_at_the_ranges_of_the_axes() {
    let drawing = with_axes(FigureMark::function([-9.0, 9.0], |x| x * x));
    let points: Vec<_> = curve(&drawing, 3).concat();
    let rect = pen::bounds(&points);
    // x * x = 4 at -2 and 2, so the curve is 4 units wide and, from 0 to 4, 4 units high.
    assert!((rect[2] - 4.0 * 48.0).abs() < 3.0, "{rect:?} wide");
    assert!((rect[3] - 4.0 * 48.0).abs() < 3.0, "{rect:?} high");
    assert!((rect[0] - across(&drawing, -2.0)).abs() < 3.0);
}

/// `GMF-015`, J2.1: `1/x` has a gap at zero, and a step function at each of its jumps.
#[test]
fn gmf015_a_curve_has_gaps() {
    let drawing = with_axes(FigureMark::function([-3.0, 3.0], |x| 1.0 / x));
    let zero = across(&drawing, 0.0);
    let lines = curve(&drawing, 3);
    assert!(lines.len() >= 2);
    for line in &lines {
        let rect = pen::bounds(line);
        assert!(
            pen::right(rect) <= zero + 0.5 || rect[0] >= zero - 0.5,
            "a line crosses zero"
        );
    }
    let drawing = with_axes(FigureMark::function([-1.5, 1.5], f64::floor));
    for line in curve(&drawing, 3) {
        assert!(pen::bounds(&line)[3] < 1.0, "a jump is drawn as a line");
    }
    let nan = f64::NAN;
    let values = vec![[-2.0, 1.0], [-1.0, 1.0], [0.0, nan], [1.0, 1.0], [2.0, 1.0]];
    let drawing = with_axes(FigureMark::curve(values));
    let (left, right) = (across(&drawing, -0.9), across(&drawing, 0.9));
    let gap = [left, -1e6, right - left, 2e6];
    let lines = curve(&drawing, 3);
    assert_eq!(lines.len(), 2);
    for line in lines {
        assert!(!pen::enters(&line, gap), "the missing value is joined");
    }
}

/// `GMF-016`: lines leave P to the right, upwards and to the left, so the widest gap is below. Places grow
/// upwards in a figure and downwards in a drawing.
#[test]
fn gmf016_the_name_of_a_point_stands_in_the_widest_gap() {
    let ends = [("A", [2.0, 0.0]), ("B", [0.0, 2.0]), ("C", [-2.0, 0.0])];
    let mut points = vec![at("P", 0.0, 0.0).dot()];
    points.extend(ends.map(|(name, place)| FigurePoint::at(name, place)));
    let marks = ends.map(|(name, _)| FigureMark::segment(["P", name]));
    let drawing = drawn(&figure(points, marks.to_vec()));
    let point = pen::middle(named(&drawing, "P").area.bounds());
    let name = pen::middle(pen::text(&drawing, "P"));
    let lines = pen::strokes(&drawing);
    let level = lines
        .iter()
        .map(|(points, _)| pen::bounds(points))
        .find(|rect| rect[3] < 0.5)
        .expect("a level line")[1];
    assert!(name[1] > level + 2.0, "{name:?} is not below {level}");
    assert!((name[0] - point[0]).abs() < name[1] - level);
}

/// `GMF-017`: 60 degrees between two sides of 5 units.
#[test]
fn gmf017_the_size_of_an_angle_stands_between_its_sides() {
    let points = vec![
        at("A", 0.0, 0.0),
        at("B", 5.0, 0.0),
        FigurePoint::turned("C", "B", "A", 60.0).name("C"),
    ];
    let marks = vec![
        FigureMark::segment(["A", "B"]),
        FigureMark::segment(["A", "C"]),
        FigureMark::angle(["B", "A", "C"]),
    ];
    let drawing = drawn(&figure(points, marks));
    let (_, size) = texts(&drawing)
        .into_iter()
        .find(|(words, _)| words.contains("60"))
        .expect("the size");
    let sides: Vec<_> = pen::strokes(&drawing)
        .into_iter()
        .filter(|(points, _)| {
            let rect = pen::bounds(points);
            (rect[2].hypot(rect[3]) - 240.0).abs() < 1.0
        })
        .map(|(points, _)| points.to_vec())
        .collect();
    assert_eq!(sides.len(), 2, "two sides of 5 times 48 points");
    for side in &sides {
        assert!(!pen::enters(side, size), "the size touches a side");
    }
    let ends = sides.concat();
    let tip = ends
        .iter()
        .find(|p| {
            ends.iter()
                .filter(|q| pen::distance(**p, **q) < 1.0)
                .count()
                == 2
        })
        .expect("the tip");
    let middle = pen::middle(size);
    let turn = (tip[1] - middle[1])
        .atan2(middle[0] - tip[0])
        .to_degrees()
        .abs();
    let down = middle[1] > tip[1];
    assert!(!down && (0.0..60.0).contains(&turn), "{turn} degrees");
}

fn measured() -> Figure {
    let marks = vec![
        FigureMark::polygon(&["A", "B", "C"]).filled(),
        FigureMark::angle(["B", "A", "C"]),
        FigureMark::angle(["A", "B", "C"]),
        FigureMark::angle(["A", "C", "B"]),
        FigureMark::length(["A", "B"]),
        FigureMark::length(["B", "C"]),
        FigureMark::length(["C", "A"]),
    ];
    figure(corners(), marks).units([80.0, 80.0]).unwrap()
}

/// `GMF-020`, J1: three names, angles and lengths have room around a triangle of 320 by 240 points, so
/// none covers another or a line.
#[test]
fn gmf020_journey_1_texts_cover_nothing_where_there_is_room() {
    let drawing = drawn(&measured());
    let shown = texts(&drawing);
    assert!(shown.len() >= 3 + 2 + 3, "{shown:?}");
    pen::assert_apart(&shown);
    for (words, rect) in &shown {
        for (points, _) in pen::strokes(&drawing) {
            assert!(!pen::enters(points, *rect), "a line runs through {words}");
        }
    }
    for length in ["3", "4", "5"] {
        assert!(
            shown.iter().any(|(words, _)| words.contains(length)),
            "{length}"
        );
    }
}

/// `GMF-010` and `GMF-016`, J1.2: after a point moved, its foot and the lengths follow.
#[test]
fn gmf010_journey_1_constructed_points_follow() {
    let with = |x: f64| {
        let mut points = corners();
        points[0] = at("A", x, 0.0);
        points.push(FigurePoint::between("M", ["A", "C"], 0.5).name("M"));
        figure(points, vec![FigureMark::length(["A", "C"])])
    };
    let (before, after) = (with(4.0), with(8.0));
    assert!(near(place(&before, "M")[0], 2.0) && near(place(&after, "M")[0], 4.0));
    let has = |figure: &Figure, words: &str| {
        texts(&drawn(figure))
            .iter()
            .any(|(shown, _)| shown.contains(words))
    };
    assert!(has(&before, "4") && !has(&before, "8"));
    assert!(has(&after, "8") && !has(&after, "4"));
}

/// `GMF-021`: a line, an area and curves with a text are parts that say it; a line of 5 and an area of
/// 3 times 4 by 2 have a size.
#[test]
fn gmf021_lines_areas_and_curves_with_a_text_are_parts() {
    let marks = [
        (FigureMark::segment(["A", "B"]), Some("5")),
        (FigureMark::polygon(&["A", "B", "C"]).filled(), Some("6")),
        (FigureMark::function([0.0, 2.0], |x| x * x), None),
        (
            FigureMark::curve(vec![[0.0, 0.0], [1.0, 2.0], [3.0, 1.0]]),
            None,
        ),
    ];
    for (n, (mark, size)) in marks.into_iter().enumerate() {
        let drawing = drawn(&figure(corners(), vec![mark.text("says")]));
        let all = drawing.parts().iter();
        let mut found = all.filter(|part| part.id.as_str().starts_with("mark/"));
        let part = found
            .next_back()
            .unwrap_or_else(|| panic!("mark {n} is no part"));
        assert!(pen::said(part).contains("says"), "{part:?}");
        if let Some(size) = size {
            assert!(part.detail.contains(size), "{part:?} without {size}");
        }
    }
}

/// `GMF-021`: the signs of geometry as names and the size as detail.
#[test]
fn gmf021_points_and_marks_are_parts_with_the_signs_of_geometry() {
    let figure = measured();
    let drawing = drawn(&figure);
    for (name, size) in [("∠ACB", "90"), ("|AB|", "5"), ("|BC|", "3"), ("|CA|", "4")] {
        let part = named(&drawing, name);
        assert!(part.detail.contains(size), "{part:?} without {size}");
        assert!(part.id.as_str().starts_with("mark/"), "{part:?}");
    }
    for name in ["A", "B", "C"] {
        assert!(named(&drawing, name).id.as_str().starts_with("point/"));
    }
    let circle = self::figure(corners(), vec![FigureMark::circle("C", "A")]);
    let drawing = drawn(&circle);
    assert!(named(&drawing, "⊙C").detail.contains('4'), "the radius");
    pen::assert_german(&figure);
}

/// The lines of an angle, which alone has the color of a series.
fn angle_lines(drawing: &Drawing, series: usize) -> Vec<Vec<Point>> {
    let is = |stroke: &Stroke| matches!(stroke.tone, Tone::Series(n) if n == series);
    let marks = drawing.marks().iter();
    marks
        .filter_map(|mark| match mark {
            Mark::Line { points, stroke } if is(stroke) => Some(points.clone()),
            Mark::Outline { points, paint } if paint.outline.as_ref().is_some_and(is) => {
                Some(points.clone())
            }
            Mark::Box { rect, paint, .. } if paint.outline.as_ref().is_some_and(is) => {
                let (r, b) = (pen::right(*rect), pen::bottom(*rect));
                Some(vec![[rect[0], rect[1]], [r, rect[1]], [r, b]])
            }
            _ => None,
        })
        .collect()
}

/// `GMF-022`: a square has pieces at right angles and no more than five points, an arc many.
#[test]
fn gmf022_a_right_angle_is_a_square_and_others_are_arcs() {
    let points = || {
        let mut all = corners();
        all.push(at("D", 4.0, 4.0));
        all
    };
    let of = |sides: [&str; 3]| {
        let mark = FigureMark::angle(sides).tone(FigureTone::Series(3));
        let lines = angle_lines(&drawn(&figure(points(), vec![mark])), 3);
        assert!(!lines.is_empty());
        lines.iter().map(Vec::len).max().unwrap()
    };
    assert!(of(["A", "C", "B"]) <= 5, "90 degrees");
    assert!(of(["A", "C", "D"]) > 5, "45 degrees");
}

/// `GMF-022`: two angles at one point, one within the other, have arcs of different radii.
#[test]
fn gmf022_arcs_that_would_cover_each_other_have_different_radii() {
    let mut points = vec![at("A", 0.0, 0.0), at("B", 5.0, 0.0)];
    for (name, turn) in [("C", 40.0), ("D", 75.0)] {
        points.push(FigurePoint::turned(name, "B", "A", turn));
    }
    let marks = vec![
        FigureMark::segment(["A", "B"]),
        FigureMark::angle(["B", "A", "C"]).tone(FigureTone::Series(3)),
        FigureMark::angle(["B", "A", "D"]).tone(FigureTone::Series(4)),
    ];
    let drawing = drawn(&figure(points, marks));
    let tip = pen::middle(named(&drawing, "A").area.bounds());
    let level = pen::strokes(&drawing)
        .into_iter()
        .map(|(points, _)| pen::bounds(points))
        .find(|rect| rect[3] < 0.1 && (rect[2] - 240.0).abs() < 1.0)
        .expect("the side");
    let tip = [level[0], level[1].max(tip[1].min(level[1]))];
    let radius = |series: usize| {
        let arc = angle_lines(&drawing, series)
            .into_iter()
            .max_by_key(Vec::len)
            .expect("an arc");
        pen::distance(arc[arc.len() / 2], tip)
    };
    assert!((radius(3) - radius(4)).abs() > 2.0);
}

fn many(points: usize, marks: usize) -> Result<Figure, ModelError> {
    let all = (0_u32..).take(points).map(|n| {
        let (x, y) = (f64::from(n % 25), f64::from(n / 25));
        FigurePoint::at(n.to_string(), [x, y]).name(format!("P{n}"))
    });
    let marks = (0..marks).map(|n| {
        let to = (n * 7 + 1 + n / points) % points;
        FigureMark::segment([&(n % points).to_string(), &to.to_string()]).text("s")
    });
    Figure::new(all.collect(), marks.collect())
}

/// `GMF-023` and `GMF-050`: 500 points and 500 marks are drawn whole, one more is refused.
#[test]
fn gmf023_the_largest_figure_is_drawn_whole() {
    assert_eq!((MOST_FIGURE_POINTS, MOST_FIGURE_MARKS), (500, 500));
    pen::assert_whole(&drawn(&many(500, 500).unwrap()), 1_000);
    assert_eq!(code(many(501, 0)), "limit_exceeded");
    assert_eq!(code(many(500, 501)), "limit_exceeded");
}

/// `GMF-050`: 50,000 values of curves, in one curve or in two.
#[test]
fn gmf050_values_of_curves_have_a_limit() {
    assert_eq!(MOST_CURVE_VALUES, 50_000);
    let curve = |count: u32| {
        let values = (0..count).map(|n| [f64::from(n) / 1e4, 1.0]);
        FigureMark::curve(values.collect())
    };
    let of = |marks| code(Figure::new(vec![], marks));
    assert_eq!(of(vec![curve(50_000)]), "accepted");
    assert_eq!(of(vec![curve(50_001)]), "limit_exceeded");
    assert_eq!(of(vec![curve(25_000), curve(25_001)]), "limit_exceeded");
}

const NAMES: [&str; 4] = ["A", "B", "C", "D"];

fn items(count: usize) -> Vec<SetItem> {
    NAMES[..count]
        .iter()
        .map(|n| SetItem::new(*n, *n))
        .collect()
}

fn rings(drawing: &Drawing, name: &str) -> Vec<Vec<Point>> {
    match &pen::part(drawing, name).area {
        Area::Region(rings) => rings.clone(),
        Area::Disc([x, y], radius) => vec![ring([*x, *y], *radius)],
        Area::Rect(rect) => vec![vec![
            [rect[0], rect[1]],
            [pen::right(*rect), rect[1]],
            [pen::right(*rect), pen::bottom(*rect)],
            [rect[0], pen::bottom(*rect)],
        ]],
        other => panic!("{other:?}"),
    }
}

fn ring([x, y]: Point, radius: f32) -> Vec<Point> {
    let turn = |n: u16| f32::from(n).to_radians().sin_cos();
    (0..360)
        .map(|n| [x + radius * turn(n).1, y + radius * turn(n).0])
        .collect()
}

fn covers(rings: &[Vec<Point>], at: Point) -> bool {
    rings.iter().filter(|ring| pen::inside(at, ring)).count() % 2 == 1
}

/// All regions by their bits: 1 for the first set, 2 for the second, 4, 8.
fn regions(drawing: &Drawing) -> Vec<(u32, Vec<Vec<Point>>)> {
    let parts = drawing.parts().iter();
    parts
        .filter_map(|p| {
            let bits = p.id.as_str().strip_prefix("region/")?;
            Some((bits.parse().expect("bits"), rings(drawing, p.id.as_str())))
        })
        .collect()
}

/// Every second point of the drawing.
fn samples(drawing: &Drawing) -> impl Iterator<Item = Point> + use<> {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let [wide, high] = drawing.size().map(|v| (v / 2.0) as u16 + 20);
    (0..wide).flat_map(move |x| {
        (0..high).map(move |y| [f32::from(x) * 2.0 - 19.3, f32::from(y) * 2.0 - 19.7])
    })
}

/// `GMF-030`: 1, 3, 7 and 15 combinations, each with a region that can be seen.
#[test]
fn gmf030_each_combination_has_a_region_of_its_own() {
    for count in 1..=4 {
        let drawing = drawn(&Sets::new(items(count), vec![]).unwrap());
        let regions = regions(&drawing);
        let mut bits: Vec<_> = regions.iter().map(|(bits, _)| *bits).collect();
        bits.sort_unstable();
        assert_eq!(bits, (1..1 << count).collect::<Vec<u32>>());
        let mut found = vec![0; 1 << count];
        for at in samples(&drawing) {
            let here: Vec<_> = regions.iter().filter(|(_, r)| covers(r, at)).collect();
            assert!(here.len() <= 1, "two regions at {at:?}");
            for (bits, _) in here {
                found[*bits as usize] += 1;
            }
        }
        assert!(found[1..].iter().all(|n| *n > 10), "{found:?}");
    }
}

/// The outline of a set: the closed mark whose bounds are those of all regions of the set.
fn outline(drawing: &Drawing, set: u32) -> Vec<Point> {
    let all = regions(drawing).into_iter();
    let own = all.filter(|(bits, _)| bits & set != 0);
    let rect = pen::bounds(
        &own.flat_map(|(_, rings)| rings.concat())
            .collect::<Vec<_>>(),
    );
    let shapes = pen::shapes(drawing).into_iter();
    let found = shapes.map(|(points, _)| points).find(|points| {
        let other = pen::bounds(points);
        rect.iter().zip(other).all(|(a, b)| (a - b).abs() < 1.5)
    });
    found.unwrap_or_else(|| panic!("no outline of set {set} around {rect:?}"))
}

/// `GMF-031`: counted in squares of 2 by 2 points, the regions of a set have the area of its outline.
#[test]
fn gmf031_the_regions_of_a_set_fill_its_outline() {
    for count in 1..=4 {
        let drawing = drawn(&Sets::new(items(count), vec![]).unwrap());
        let regions = regions(&drawing);
        for set in 0..count {
            let set = 1 << set;
            let outline = outline(&drawing, set);
            let (mut whole, mut parts) = (0_i32, 0_i32);
            for at in samples(&drawing) {
                whole += i32::from(pen::inside(at, &outline));
                let own = regions.iter().filter(|(bits, _)| bits & set != 0);
                parts += i32::try_from(own.filter(|(_, r)| covers(r, at)).count()).unwrap();
            }
            assert!(
                whole > 100 && (whole - parts).abs() * 50 <= whole,
                "{whole}, {parts}"
            );
        }
    }
}

fn value(sets: &[&str], value: f64) -> SetRegion {
    SetRegion::new(sets).value(value)
}

fn in_proportion(a: f64, b: f64, both: f64) -> Result<Sets, ModelError> {
    let regions = vec![value(&["A"], a), value(&["B"], b), value(&["A", "B"], both)];
    Sets::in_proportion(items(2), regions)
}

/// `GMF-032`: 30, 10 and 20: the regions have half, a sixth and a third of the area.
#[test]
fn gmf032_two_sets_have_areas_in_proportion() {
    let drawing = drawn(&in_proportion(30.0, 10.0, 20.0).unwrap());
    let regions = regions(&drawing);
    let mut counts = [0.0_f64; 4];
    for at in samples(&drawing) {
        for (bits, rings) in &regions {
            counts[*bits as usize] += f64::from(u8::from(covers(rings, at)));
        }
    }
    let all: f64 = counts.iter().sum();
    for (bits, share) in [(1, 30.0), (2, 10.0), (3, 20.0)] {
        let found = counts[bits] / all * 60.0;
        assert!((found - share).abs() < 1.2, "{found} instead of {share}");
    }
}

/// `GMF-033`: all of B is shared; then nothing is.
#[test]
fn gmf033_a_shared_set_lies_inside_and_a_foreign_one_beside() {
    let drawing = drawn(&in_proportion(30.0, 0.0, 10.0).unwrap());
    let (a, b) = (outline(&drawing, 1), inner(&drawing));
    assert!(b.iter().all(|p| pen::inside(*p, &pen::scaled(&a, 1.01))));

    let drawing = drawn(&in_proportion(30.0, 10.0, 0.0).unwrap());
    let (a, b) = (outline(&drawing, 1), outline(&drawing, 2));
    assert!(!pen::polygons_meet(
        &pen::scaled(&a, 0.99),
        &pen::scaled(&b, 0.99)
    ));
}

fn inner(drawing: &Drawing) -> Vec<Point> {
    let shared = rings(drawing, "region/3");
    shared.into_iter().next().expect("the shared region")
}

/// `GMF-034`, J4.1: each fault; the code for a region that is too small is not in the contract.
#[test]
fn gmf034_wrong_sets_are_refused_with_a_code() {
    let with = |regions| code(Sets::new(items(2), regions));
    let twice = vec![SetItem::new("A", "A"), SetItem::new("A", "B")];
    assert_eq!(code(Sets::new(twice, vec![])), "duplicate_id");
    let region = || SetRegion::new(&["A", "B"]);
    assert_eq!(with(vec![region(), region()]), "duplicate_id");
    let turned = SetRegion::new(&["B", "A"]);
    assert_eq!(with(vec![region(), turned]), "duplicate_id");
    assert_eq!(with(vec![SetRegion::new(&["Q"])]), "unknown_id");
    assert_eq!(with(vec![value(&["A"], f64::NAN)]), "non_finite");
    for (a, b, both) in [(-1.0, 5.0, 2.0), (1.0, 1.0, 1e-9), (0.0, 0.0, 0.0)] {
        let code = code(in_proportion(a, b, both));
        assert!(
            ["invalid_domain", "limit_exceeded"].contains(&code),
            "{a}, {b}, {both}: {code}"
        );
    }
    assert_eq!(code(in_proportion(f64::INFINITY, 1.0, 1.0)), "non_finite");
}

/// `GMF-034`: up to four sets and 20 entries of a region. Also no set at all is not one to four.
#[test]
fn gmf034_sets_and_entries_have_limits() {
    assert_eq!((MOST_SETS, MOST_SET_ENTRIES), (4, 20));
    let five = (0..5).map(|n| SetItem::new(n.to_string(), "S")).collect();
    assert_eq!(code(Sets::new(five, vec![])), "limit_exceeded");
    for (count, wanted) in [(20, "accepted"), (21, "limit_exceeded")] {
        let region = SetRegion::new(&["A"]).entries(&vec!["x"; count]);
        assert_eq!(code(Sets::new(items(1), vec![region])), wanted);
    }
    let three = Sets::in_proportion(items(3), vec![value(&["A"], 1.0)]);
    let code = code(three);
    assert!(
        ["invalid_domain", "limit_exceeded"].contains(&code),
        "proportion is for two sets: {code}"
    );
}

/// `GMF-035`: beside the outline and outside of every set; a set within another one has its name inside.
#[test]
fn gmf035_the_name_of_a_set_stands_at_its_outline() {
    for count in 1..=3 {
        let drawing = drawn(&Sets::new(items(count), vec![]).unwrap());
        let outlines: Vec<_> = (0..count).map(|n| outline(&drawing, 1 << n)).collect();
        for (n, name) in NAMES[..count].iter().enumerate() {
            let rect = pen::text(&drawing, name);
            for outline in &outlines {
                assert!(!pen::enters(&pen::closed(outline), rect));
                assert!(!pen::inside(pen::middle(rect), outline), "{name}");
            }
            let far = pen::away(pen::middle(rect), &pen::closed(&outlines[n]));
            assert!(far < 40.0, "{name} is {far} points from its outline");
        }
    }
    let drawing = drawn(&in_proportion(50.0, 0.0, 30.0).unwrap());
    let name = pen::middle(pen::text(&drawing, "B"));
    assert!(pen::inside(name, &inner(&drawing)));
}

fn with_texts() -> Sets {
    let regions = vec![
        SetRegion::new(&["A"]).entries(&["12"]),
        SetRegion::new(&["B"]).entries(&["7"]),
        SetRegion::new(&["C"]).entries(&["9"]),
        SetRegion::new(&["A", "B"]).entries(&["a text that is much too long for it"]),
        SetRegion::new(&["A", "B", "C"]).value(3.0),
    ];
    Sets::new(items(3), regions).unwrap()
}

/// `GMF-040`, J3.1: the long text stands outside of all sets, with a line from it to its region; the short
/// ones stand in theirs.
#[test]
fn gmf040_journey_3_a_text_without_room_stands_beside_the_diagram() {
    let drawing = drawn(&with_texts());
    let shown = texts(&drawing);
    pen::assert_apart(&shown);
    for (words, bits) in [("12", 1), ("7", 2), ("9", 4), ("3", 7)] {
        let rect = pen::text(&drawing, words);
        let region = rings(&drawing, &format!("region/{bits}"));
        assert!(covers(&region, pen::middle(rect)), "{words} is elsewhere");
    }
    let shared = rings(&drawing, "region/3");
    let outlines = [1, 2, 4].map(|set| outline(&drawing, set));
    let outside: Vec<_> = shown
        .iter()
        .filter(|(words, _)| words.contains("much") || words.contains("long"))
        .collect();
    assert!(!outside.is_empty());
    for (words, rect) in &outside {
        for outline in &outlines {
            assert!(!pen::inside(pen::middle(*rect), outline), "{words}");
        }
    }
    let leads = pen::strokes(&drawing).iter().any(|(points, _)| {
        let ends = [points[0], points[points.len() - 1]];
        ends.iter().any(|end| covers(&shared, *end))
            && ends.iter().any(|end| {
                outside
                    .iter()
                    .any(|(_, rect)| pen::holds(pen::grown(*rect, 12.0), *end))
            })
    });
    assert!(leads, "no line leads from the text to its region");
}

/// `GMF-041`, J3.2.
#[test]
fn gmf041_regions_are_parts_with_the_signs_of_sets() {
    let sets = with_texts();
    let drawing = drawn(&sets);
    assert_eq!(pen::part(&drawing, "region/3").name, "A ∩ B \\ C");
    assert_eq!(pen::part(&drawing, "region/7").name, "A ∩ B ∩ C");
    assert!(pen::said(pen::part(&drawing, "region/7")).contains('3'));
    assert!(pen::said(pen::part(&drawing, "region/1")).contains("12"));
    pen::assert_german(&sets);
    let region = sets.region(&["B", "A"]).expect("the region");
    assert_eq!(region.shown_entries().len(), 1);
    assert!(
        sets.region(&["A", "C"])
            .is_none_or(|r| r.shown_entries().is_empty())
    );
}

/// `GMF-042`: a frame around all other texts and shapes.
#[test]
fn gmf042_a_frame_surrounds_sets_and_texts() {
    let drawing = drawn(&with_texts().around("Universe"));
    let name = pen::text(&drawing, "Universe");
    let frame = pen::shapes(&drawing)
        .into_iter()
        .map(|(points, _)| pen::bounds(&points))
        .max_by(|a, b| (a[2] * a[3]).total_cmp(&(b[2] * b[3])))
        .expect("a frame");
    for (words, rect) in texts(&drawing) {
        assert!(
            words == "Universe" || pen::encloses(frame, rect),
            "{words} is outside of the frame"
        );
    }
    for (points, _) in pen::shapes(&drawing) {
        assert!(pen::encloses(pen::grown(frame, 0.5), pen::bounds(&points)));
    }
    assert!(pen::overlap(pen::grown(frame, 20.0), name));
}

/// `GMF-043`: nothing is only in A or only in B.
#[test]
fn gmf043_sets_with_one_outline_share_a_name() {
    let drawing = drawn(&in_proportion(0.0, 0.0, 10.0).unwrap());
    assert!(pen::shows(&drawing, "A = B"), "{:?}", texts(&drawing));
    assert!(!pen::shows(&drawing, "A") && !pen::shows(&drawing, "B"));
}

/// `GMF-044`, J3.3: what is in A and in another set stands out, and the sets become paler.
#[test]
fn gmf044_any_regions_can_be_emphasized() {
    let sets = |marked: bool| {
        let region = |sets: &[&str]| {
            let region = SetRegion::new(sets);
            if marked { region.marked() } else { region }
        };
        let regions = vec![region(&["A", "B"]), region(&["A", "C"])];
        Sets::new(items(3), regions).unwrap()
    };
    assert!(sets(true).region(&["A", "B"]).unwrap().is_marked());
    let (plain, strong) = (drawn(&sets(false)), drawn(&sets(true)));
    let fills = |drawing: &Drawing, bits: u32| {
        let region = rings(drawing, &format!("region/{bits}"));
        let at = samples(drawing)
            .filter(|at| covers(&region, *at))
            .min_by(|a, b| {
                let inner = |p: &Point| {
                    -region
                        .iter()
                        .map(|r| pen::away(*p, r))
                        .fold(f32::MAX, f32::min)
                };
                inner(a).total_cmp(&inner(b))
            })
            .expect("a place in the region");
        let mut share = Vec::new();
        for mark in drawing.marks() {
            let (paint, hit) = match mark {
                Mark::Region { rings, paint } => (paint, covers(rings, at)),
                Mark::Outline { points, paint } => (paint, pen::inside(at, points)),
                Mark::Box { rect, paint, .. } => (paint, pen::holds(*rect, at)),
                _ => continue,
            };
            if let (true, Some(fill)) = (hit, paint.fill) {
                share.push(fill.share);
            }
        }
        share.iter().sum::<f32>()
    };
    assert!(fills(&strong, 3) > fills(&strong, 1), "A ∩ B stands out");
    assert!(fills(&strong, 1) < fills(&plain, 1), "A is not paler");
}

/// `GMF-051`, J3.2: the arrow keys reach all seven regions, and all parts of a triangle.
#[test]
fn gmf051_every_part_is_reached_by_keyboard() {
    let all = |drawing: &Drawing| {
        let parts = drawing.parts().iter();
        parts.map(|p| p.id.as_str().to_owned()).collect::<Vec<_>>()
    };
    let parts = all(&drawn(&with_texts()));
    assert_eq!(parts.len(), 7);
    let mut rt = window::open(with_texts(), (1000.0, 800.0));
    window::assert_all_reached(&mut rt, &parts);
    rt.state.state.select(Some(&id("region/3")));
    support::settle(&mut rt);
    assert!(window::line_below(&rt).contains("A ∩ B"));

    let parts = all(&drawn(&measured()));
    let mut rt = window::open(measured(), (1000.0, 800.0));
    window::assert_all_reached(&mut rt, &parts);
}
