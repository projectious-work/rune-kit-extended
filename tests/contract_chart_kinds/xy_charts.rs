//! `xy-charts@v1` (`XYC`).

use std::f64::consts::{E, PI};
use std::sync::{Arc, Mutex};

use rune_kit_extended::model::chart::{
    Flow, Formula, FormulaError, SpecialSpec, Xy, XyAxis, XyMark, XySeries,
};
use rune_kit_extended::rune::{GesturePhase, Key, MagnifyEvent, Runtime};
use rune_kit_extended::view::charts::{SpecialEvent, SpecialItem};
use rune_kit_extended::view::messages::{Messages, SpecialMessages};

use crate::desk::{
    Desk, apart, click_at, code, described, drag, everything, fixed, heard, hover, key, limit,
    near, no_text_on_text, nothing_leaves, pixels, press_and_hear, push_button, reach, special,
    special_mut, texts,
};
use crate::plane::{Plane, fixed_ends, numbers, plane_of, view};
use crate::support::{press, settle};

const SIZE: (f32, f32) = (800.0, 500.0);

fn points(key: &str, all: &[(f64, f64)]) -> XySeries {
    let all: Vec<_> = all.iter().map(|&(x, y)| (x, Some(y))).collect();
    XySeries::new(key, crate::desk::title_of(key), all)
}

/// The plane from 0 to 4 in both directions, with one series called `A`.
fn small_plane() -> Plane {
    plane_of(&["A"], [0.0, 4.0], [0.0, 4.0], SIZE)
}

fn small_chart(series: XySeries) -> Desk {
    fixed_ends(vec![series], [0.0, 4.0], [0.0, 4.0], SIZE)
}

// --- Points and curves ---

/// `XYC-001`, J3: a line joins the pairs in the order of the host, crosses itself and has gaps.
#[test]
fn xyc001_a_line_follows_the_order_of_the_host() {
    let plane = small_plane();
    let mut rt = small_chart(
        points("a", &[(1.0, 1.0), (3.0, 3.0), (3.0, 1.0), (1.0, 3.0)]).mark(XyMark::Line),
    )
    .open();
    let drawn = pixels(&mut rt);
    for (x, y) in [(1.5, 1.5), (2.5, 2.5), (3.0, 2.0), (2.5, 1.5), (1.5, 2.5)] {
        assert!(plane.ink(&drawn, x, y, 2), "no line at {x}, {y}");
    }
    for (x, y) in [(1.0, 2.0), (2.0, 1.0), (2.0, 3.0)] {
        assert!(!plane.ink(&drawn, x, y, 3), "a line at {x}, {y}");
    }
    let gap = vec![
        (1.0, Some(1.0)),
        (2.0, Some(1.0)),
        (2.5, None),
        (3.0, Some(1.0)),
        (3.8, Some(1.0)),
    ];
    let mut rt = small_chart(XySeries::new("a", "A", gap).mark(XyMark::Line)).open();
    let drawn = pixels(&mut rt);
    assert!(plane.ink(&drawn, 1.5, 1.0, 2) && plane.ink(&drawn, 3.4, 1.0, 2));
    assert!(
        !plane.ink(&drawn, 2.5, 1.0, 3),
        "the line goes on over a pair without a value"
    );
}

/// `XYC-002`: signs, a line, both, steps and stems.
#[test]
fn xyc002_a_series_is_drawn_as_the_host_says() {
    let plane = small_plane();
    let draw = |mark| {
        let series = points("a", &[(1.0, 1.0), (3.0, 3.0)]).mark(mark);
        assert_eq!(series.drawn_as(), mark);
        pixels(&mut small_chart(series).open())
    };
    let (signs, line, both) = (draw(XyMark::Points), draw(XyMark::Line), draw(XyMark::Both));
    let at_point = |drawn| plane.inked(drawn, plane.at(3.0, 3.0), 8);
    assert!(at_point(&signs) > 0 && !plane.ink(&signs, 2.0, 2.0, 3));
    assert!(plane.ink(&line, 2.0, 2.0, 2));
    assert!(
        plane.ink(&both, 2.0, 2.0, 2) && at_point(&both) > at_point(&line),
        "both are not a line with signs"
    );

    let steps = draw(XyMark::Steps);
    assert!(
        !plane.ink(&steps, 1.5, 1.5, 3) && !plane.ink(&steps, 2.5, 2.5, 3),
        "steps go straight from point to point"
    );
    // The step can be at the first point, in the middle or at the second one.
    let way = |all: [(f64, f64); 2]| all.iter().all(|(x, y)| plane.ink(&steps, *x, *y, 2));
    assert!(
        way([(1.5, 1.0), (3.0, 2.0)])
            || way([(1.0, 2.0), (1.5, 3.0)])
            || way([(1.5, 1.0), (2.5, 3.0)])
    );

    let stems = draw(XyMark::Stems);
    assert!(
        plane.ink(&stems, 1.0, 0.5, 2) && plane.ink(&stems, 3.0, 1.5, 2) && at_point(&stems) > 0
    );
    assert!(!plane.ink(&stems, 2.0, 2.0, 3));
}

/// `XYC-003`: for each value the share of all values that does not exceed it.
#[test]
fn xyc003_the_cumulative_share() {
    let series = XySeries::cumulative(
        "a",
        "A",
        &[
            Some(30.0),
            Some(10.0),
            None,
            Some(20.0),
            Some(20.0),
            Some(f64::NAN),
        ],
    );
    let data = Xy::new(vec![series]).unwrap();
    // Of the four values 10, 20, 20, 30 one is at most 10, three are at most 20, four at most 30.
    for (value, share) in [(10.0, 0.25), (20.0, 0.75), (30.0, 1.0)] {
        let found = data
            .listed(0)
            .iter()
            .filter(|p| (p.0 - value).abs() < 1e-9)
            .filter_map(|p| p.1)
            .fold(0.0, f64::max);
        near(found, share, 1e-9);
    }
    assert!(
        data.listed(0)
            .iter()
            .filter_map(|p| p.1)
            .all(|y| (0.0..=1.0).contains(&y))
    );
}

/// `XYC-004`: a course is a curve whose both numbers come from one parameter.
#[test]
fn xyc004_a_course_is_a_curve() {
    let circle = XySeries::course("a", "A", [0.0, 2.0 * PI], |t| {
        [2.0 + t.cos(), 2.0 + t.sin()]
    });
    let drawn = pixels(&mut small_chart(circle).open());
    let plane = small_plane();
    // cos 45 degrees = 0.7071.
    for (x, y) in [
        (3.0, 2.0),
        (1.0, 2.0),
        (2.0, 3.0),
        (2.0, 1.0),
        (2.7071, 2.7071),
        (1.2929, 1.2929),
    ] {
        assert!(
            plane.ink(&drawn, x, y, 2),
            "the circle does not pass {x}, {y}"
        );
    }
    assert!(!plane.ink(&drawn, 2.0, 2.0, 6));
}

// --- Functions ---

type Asked = Arc<Mutex<Vec<f64>>>;

/// A function that keeps the places where it was computed.
fn watched(f: impl Fn(f64) -> f64 + Send + Sync + 'static) -> (XySeries, Asked) {
    let asked = Asked::default();
    let inner = Arc::clone(&asked);
    let series = XySeries::function("a", "A", move |x| {
        inner.lock().unwrap().push(x);
        f(x)
    });
    (series, asked)
}

/// `XYC-010`, J2: a function is computed for the part that is shown, and more closely where it bends.
#[test]
fn xyc010_a_function_is_computed_for_the_view() {
    let (series, asked) = watched(|x| (x * 40.0).tanh());
    let mut rt = fixed_ends(vec![series], [-10.0, 10.0], [-2.0, 2.0], SIZE).open();
    let count = |from: f64, to: f64| {
        asked
            .lock()
            .unwrap()
            .iter()
            .filter(|x| (from..to).contains(*x))
            .count()
    };
    let (bend, flat) = (count(-0.2, 0.2), count(6.0, 6.4));
    assert!(
        bend > flat * 2,
        "{bend} values at the bend, {flat} where it is flat"
    );

    asked.lock().unwrap().clear();
    assert!(special_mut(&mut rt.state).set_view(Some([[3.0, 3.1], [-2.0, 2.0]])));
    settle(&mut rt);
    let seen = asked.lock().unwrap().clone();
    let inside = seen.iter().filter(|x| (3.0..=3.1).contains(*x)).count();
    assert!(
        inside > 20 && inside * 2 > seen.len(),
        "{inside} of {} values are in the view",
        seen.len()
    );
}

/// `XYC-010`: the number of evaluations is bounded, however wild a function is.
///
/// The contract names no number. A million for one picture is far more than any screen needs.
#[test]
fn xyc010_evaluations_are_bounded() {
    let (series, asked) = watched(|x| ((x * 1e9).sin() * 1e9).sin() / (x * 1e5).sin());
    let mut rt = fixed_ends(vec![series], [-10.0, 10.0], [-2.0, 2.0], SIZE).open();
    assert!(asked.lock().unwrap().len() < 1_000_000);
    asked.lock().unwrap().clear();
    for _ in 0..5 {
        settle(&mut rt);
    }
    assert!(asked.lock().unwrap().len() < 1_000_000);
}

/// `XYC-011`, J1: a line is interrupted at poles, at jumps and where there is no value.
#[test]
fn xyc011_no_line_over_a_pole_or_a_jump() {
    let plane = plane_of(&["A"], [-4.0, 4.0], [-4.0, 4.0], SIZE);
    let draw = |f: fn(f64) -> f64| {
        let series = XySeries::function("a", "A", f);
        pixels(&mut fixed_ends(vec![series], [-4.0, 4.0], [-4.0, 4.0], SIZE).open())
    };
    let pole = draw(|x| 1.0 / x);
    assert!(plane.ink(&pole, 1.0, 1.0, 2) && plane.ink(&pole, -1.0, -1.0, 2));
    for y in [-3.0, -1.5, 0.3, 1.5, 3.0] {
        assert!(!plane.ink(&pole, 0.0, y, 3), "a line at the pole, at {y}");
    }
    let odd_pole = draw(|x| 1.0 / (x - 0.123_456_7));
    assert!((0_i8..5).all(|at| !plane.ink(&odd_pole, 0.123_456_7, f64::from(at) * 1.5 - 3.1, 2)));
    let jump = draw(|x| if x < 1.3 { -2.0 } else { 2.0 });
    assert!(plane.ink(&jump, 0.0, -2.0, 2) && plane.ink(&jump, 2.0, 2.0, 2));
    assert!(
        [-1.0, 0.0, 1.0]
            .iter()
            .all(|y| !plane.ink(&jump, 1.3, *y, 4)),
        "a line joins both sides of a jump"
    );
    let root = draw(f64::sqrt);
    assert!(plane.ink(&root, 2.25, 1.5, 2) && !plane.ink(&root, -1.0, 0.0, 3));
    let hole = draw(|x| if x.abs() < 0.5 { f64::NAN } else { 1.0 });
    assert!(plane.ink(&hole, 1.0, 1.0, 2) && !plane.ink(&hole, 0.0, 1.0, 3));
}

/// `XYC-012`, J1: a pole does not flatten the rest.
#[test]
fn xyc012_a_pole_does_not_flatten_the_rest() {
    let series = XySeries::function("a", "A", |x| 1.0 / x).within(-10.0, 10.0);
    let [_, [bottom, top]] = Xy::new(vec![series]).unwrap().home();
    // From 1 to 10 the function goes from 1 to 0.1. This part has at least a hundredth of the height.
    assert!(
        bottom < 0.0 && top > 0.0 && top - bottom < 90.0,
        "{bottom} to {top}"
    );
    let calm = XySeries::function("a", "A", |x| x * 3.0).within(0.0, 10.0);
    let [_, [bottom, top]] = Xy::new(vec![calm]).unwrap().home();
    assert!(
        bottom <= 0.0 && (30.0..36.0).contains(&top),
        "{bottom} to {top}"
    );
}

/// `XYC-013`: the area between a function and zero is filled where the host says so.
#[test]
fn xyc013_an_area_is_filled() {
    let series = XySeries::function("a", "A", |_| 3.0).filled(1.0, 2.0);
    assert_eq!(series.area(), Some([1.0, 2.0]));
    let drawn = pixels(&mut small_chart(series).open());
    let plane = small_plane();
    // A filled area can be pale, so its color is compared with that beside it.
    let color = |x: f64, y: f64| drawn.at(plane.at(x, y));
    for y in [0.3, 1.3, 2.7] {
        assert!(
            apart(color(1.3, y), color(3.3, y)) > 12,
            "nothing is filled at {y}"
        );
        assert!(apart(color(0.7, y), color(3.3, y)) < 6, "filled outside");
    }
    assert!(
        apart(color(1.3, 3.5), color(3.3, 3.5)) < 6,
        "filled above the function"
    );
}

/// `XYC-014`, J3: at the pointer stand the exact place and the value of each function there.
#[test]
fn xyc014_the_pointer_gives_place_and_values() {
    let all = vec![
        XySeries::function("a", "A", |x| x * x / 4.0),
        XySeries::function("b", "B", |x| 4.0 - x),
    ];
    let mut rt = fixed_ends(all, [0.0, 4.0], [0.0, 4.0], SIZE).open();
    let plane = plane_of(&["A", "B"], [0.0, 4.0], [0.0, 4.0], SIZE);
    let before = texts(&rt);
    hover(&mut rt, plane.at(3.0, 2.2));
    // A value can be the same text as a number of an axis, so texts are counted.
    let now = texts(&rt);
    let count = |all: &[String], text: &String| all.iter().filter(|t| *t == text).count();
    let shown: Vec<_> = now
        .iter()
        .filter(|t| count(&now, t) > count(&before, t))
        .cloned()
        .collect();
    let found = numbers(&shown.join("\n"));
    // 9 / 4 = 2.25 and 4 - 3 = 1, within the error of a point of the window.
    for wanted in [3.0, 2.25, 1.0] {
        assert!(
            found.iter().any(|n| (n - wanted).abs() < 0.025),
            "{wanted} is not in {shown:?}"
        );
    }
}

// --- Formulas ---

/// `XYC-020`, J1: numbers, constants, functions, signs and their order.
///
/// The contract does not name the base of `log`. The likely reading beside `ln` is 10.
#[test]
fn xyc020_formulas_are_computed() {
    let of = |text: &str, x: f64| {
        Formula::new(text)
            .unwrap_or_else(|e| panic!("{text}: {e:?}"))
            .at(x)
    };
    for (text, x, wanted) in [
        ("2 sin(x) + x/3", PI / 2.0, 2.0 + PI / 6.0),
        ("-x^2", 3.0, -9.0),
        ("2^3^2", 0.0, 512.0),
        ("2^-1", 0.0, 0.5),
        ("1 - 2 - 3", 0.0, -4.0),
        ("12 / 3 / 2", 0.0, 2.0),
        ("1 + 2 * 3", 0.0, 7.0),
        ("(1 + 2) 3", 0.0, 9.0),
        ("2x", 7.0, 14.0),
        ("2(x + 1)(x - 1)", 3.0, 16.0),
        ("3pi", 0.0, 3.0 * PI),
        ("2π", 0.0, 2.0 * PI),
        ("e", 0.0, E),
        ("2e-3 * 1000", 0.0, 2.0),
        ("0.5 + 0.25", 0.0, 0.75),
        ("min(3, x) + max(3, x)", 8.0, 11.0),
    ] {
        near(of(text, x), wanted, 1e-9);
    }
    for (text, wanted) in [
        ("sin(pi/6)", 0.5),
        ("cos(pi/3)", 0.5),
        ("tan(pi/4)", 1.0),
        ("asin(1)", PI / 2.0),
        ("acos(1)", 0.0),
        ("atan(1)", PI / 4.0),
        ("sinh(0)", 0.0),
        ("cosh(0)", 1.0),
        ("tanh(0)", 0.0),
        ("exp(1)", E),
        ("ln(e^2)", 2.0),
        ("log(1000)", 3.0),
        ("sqrt(49)", 7.0),
        ("abs(-3)", 3.0),
        ("floor(-1.5)", -2.0),
        ("ceil(-1.5)", -1.0),
        ("round(2.7)", 3.0),
        ("sign(-9)", -1.0),
    ] {
        near(of(text, 0.0), wanted, 1e-9);
    }
    let two = Formula::with("a * b - b", &["a", "b"]).unwrap();
    near(two.value(&[5.0, 3.0]), 12.0, 1e-9);
    assert_eq!(two.text(), "a * b - b");
}

/// `XYC-021`, J1: any other text gives an error that says where it is wrong.
#[test]
fn xyc021_other_texts_are_refused() {
    let wrong = |text: &str| {
        Formula::new(text)
            .err()
            .unwrap_or_else(|| panic!("{text} is a formula"))
    };
    assert!(
        matches!(wrong(""), FormulaError::Empty) && matches!(wrong("   "), FormulaError::Empty)
    );
    assert!(
        matches!(wrong("2 + bar"), FormulaError::UnknownName { at: 4 }),
        "{:?}",
        wrong("2 + bar")
    );
    assert!(matches!(
        wrong("system(1)"),
        FormulaError::UnknownName { at: 0 }
    ));
    assert!(
        matches!(wrong("2 3"), FormulaError::Unexpected { at: 2 }),
        "{:?}",
        wrong("2 3")
    );
    assert!(matches!(wrong("1 $ 2"), FormulaError::Unexpected { at: 2 }));
    // The text ends where a value is missing.
    assert!(
        matches!(wrong("2 +"), FormulaError::Unexpected { at: 2..=3 }),
        "{:?}",
        wrong("2 +")
    );
    for text in [
        "(1",
        "1)",
        "sin",
        "sin()",
        "sin(1, 2)",
        "1 + * 2",
        "x = 3",
        "x; 2",
        "1..2",
        "\"a\"",
        "x.y",
        // After a name the sign cannot be left out.
        "x x",
        "\u{0}",
    ] {
        let _ = wrong(text);
    }
    assert!(matches!(
        Formula::with("x", &["t"]).err(),
        Some(FormulaError::UnknownName { at: 0 })
    ));
}

/// `XYC-022`, J5: 500 characters and a depth of 60 are accepted, more is refused.
///
/// The contract does not say whether the value in the inner bracket is a depth of its own, so 60
/// brackets themselves are left open.
#[test]
fn xyc022_formulas_are_limited() {
    let long = format!("1{}", "+x".repeat(249)) + " ";
    assert_eq!(long.chars().count(), 500);
    near(Formula::new(&long).unwrap().at(2.0), 499.0, 1e-9);
    assert!(matches!(
        Formula::new(&(long + " ")).err(),
        Some(FormulaError::TooLong)
    ));
    let deep = |depth: usize| Formula::new(&format!("{}x{}", "(".repeat(depth), ")".repeat(depth)));
    near(deep(59).unwrap().at(7.0), 7.0, 1e-9);
    assert!(matches!(deep(61).err(), Some(FormulaError::TooDeep)));
}

// --- Axes ---

/// `XYC-030`, J5: a logarithmic axis, which shows only values above zero and counts the others.
#[test]
fn xyc030_a_logarithmic_axis() {
    let log = || XyAxis::default().ends(0.1, 1000.0).log();
    let three = || XyAxis::default().ends(0.0, 4.0);
    // At the logarithms 0 and 2, so 10 is in the middle.
    let open = |all: &[(f64, f64)]| {
        Desk::data(
            Xy::new(vec![points("a", all).mark(XyMark::Points)])
                .unwrap()
                .axes(log(), three())
                .unwrap(),
        )
    };
    let plane = Plane::of([(0.0, 1.0), (2.0, 3.0)], |(x, y)| {
        open(&[(10_f64.powf(x), y)])
    });
    let drawn = pixels(&mut open(&[(1.0, 2.0), (10.0, 2.0), (100.0, 2.0)]).open());
    for x in [0.0, 1.0, 2.0] {
        assert!(
            plane.ink(&drawn, x, 2.0, 2),
            "no point at ten to the power of {x}"
        );
    }

    let odd = || {
        Xy::new(vec![points(
            "a",
            &[(-5.0, 1.0), (0.0, 1.0), (-1.0, 2.0), (10.0, 2.0)],
        )])
        .unwrap()
    };
    let data = odd().axes(log(), three()).unwrap();
    assert!(data.shows(10.0, 2.0) && !data.shows(0.0, 1.0) && !data.shows(-5.0, 1.0));
    let note = everything(&mut Desk::data(data).open());
    let texts = SpecialMessages::default();
    let words = [
        &texts.count_negative,
        &texts.count_beyond,
        &texts.count_outside,
        &texts.count_no_place,
    ]
    .map(|t| fixed(t));
    assert!(
        note.lines()
            .any(|l| l.contains('3') && words.iter().any(|w| l.contains(w.as_str()))),
        "{words:?} is not in {note}"
    );
    for (from, to) in [(0.0, 10.0), (-1.0, 10.0)] {
        assert_eq!(
            code(odd().axes(XyAxis::default().ends(from, to).log(), three())),
            "invalid_domain"
        );
    }
}

/// `XYC-031`: both axes can cross at zero, count in parts of π and have units of equal length.
#[test]
fn xyc031_axes_cross_count_in_pi_and_are_equal() {
    let at_zero = |cross: bool| {
        let data = |p: (f64, f64)| {
            let axis = || XyAxis::default().ends(-4.0, 4.0);
            let data = Xy::new(vec![points("a", &[p]).mark(XyMark::Points)])
                .unwrap()
                .axes(axis(), axis())
                .unwrap();
            let data = if cross { data.through_zero() } else { data };
            assert_eq!(data.is_through_zero(), cross);
            Desk::data(data)
        };
        let plane = Plane::of([(-2.0, -2.0), (2.0, 2.0)], data);
        let drawn = pixels(&mut data((-2.0, -2.0)).open());
        let line = |x: f64, y: f64| {
            let (px, py) = plane.at(x, y);
            let ground = drawn.at((px + 9.0, py + 9.0));
            (-2_i8..=2)
                .map(|d| apart(drawn.at((px + f32::from(d), py + f32::from(d))), ground))
                .max()
                .unwrap()
        };
        (line(0.0, 2.6), line(2.6, 0.0))
    };
    let (crossed, edge) = (at_zero(true), at_zero(false));
    assert!(
        crossed.0 > edge.0 + 20 && crossed.1 > edge.1 + 20,
        "axes at zero {crossed:?}, a grid {edge:?}"
    );

    let wave = XySeries::function("a", "A", f64::sin);
    let in_pi = XyAxis::default().ends(-2.0 * PI, 2.0 * PI).in_pi();
    assert!(in_pi.is_in_pi());
    let data = Xy::new(vec![wave])
        .unwrap()
        .axes(in_pi, XyAxis::default())
        .unwrap();
    let rt = Desk::data(data).open();
    assert!(
        texts(&rt).iter().filter(|t| t.contains('π')).count() >= 2,
        "{:?}",
        texts(&rt)
    );

    let data = Xy::new(vec![points("a", &[(0.0, 0.0), (10.0, 2.0)])])
        .unwrap()
        .equal()
        .unwrap();
    assert!(data.is_equal());
    let plane = Plane::of([(2.0, 0.5), (8.0, 1.5)], |p| {
        let all = points("a", &[(0.0, 0.0), (10.0, 2.0), p]).mark(XyMark::Points);
        Desk::data(Xy::new(vec![all]).unwrap().equal().unwrap())
    });
    let (origin, right, up) = (plane.at(0.0, 0.0), plane.at(1.0, 0.0), plane.at(0.0, 1.0));
    near(
        f64::from(right.0 - origin.0),
        f64::from(origin.1 - up.1),
        1.5,
    );
}

/// `XYC-031`: an axis that crosses at zero stays at the edge while zero is out of view.
#[test]
fn xyc031_an_axis_stays_at_the_edge() {
    let data = |ends: [f64; 2], p: (f64, f64)| {
        let axis = || XyAxis::default().ends(ends[0], ends[1]);
        let data = Xy::new(vec![points("a", &[p]).mark(XyMark::Points)])
            .unwrap()
            .axes(axis(), axis())
            .unwrap();
        Desk::data(data.through_zero())
    };
    // How strong the line is at a place, against the ground to the upper right of it.
    let line = |ends: [f64; 2], pair: [(f64, f64); 2], x: f64, y: f64| {
        let plane = Plane::of(pair, |p| data(ends, p));
        let drawn = pixels(&mut data(ends, pair[0]).open());
        let (px, py) = plane.at(x, y);
        let ground = drawn.at((px + 9.0, py - 9.0));
        (-2_i8..=2)
            .map(|d| apart(drawn.at((px + f32::from(d), py + f32::from(d))), ground))
            .max()
            .unwrap()
    };
    let (inner, outer) = ([(-2.0, -2.0), (2.0, 2.0)], [(4.0, 4.0), (8.0, 8.0)]);
    let at_zero = [
        line([-4.0, 4.0], inner, 0.0, 2.6),
        line([-4.0, 4.0], inner, 2.6, 0.0),
    ];
    let at_edge = [
        line([2.0, 10.0], outer, 2.0, 6.6),
        line([2.0, 10.0], outer, 6.6, 2.0),
    ];
    for (edge, zero) in at_edge.into_iter().zip(at_zero) {
        assert!(
            f64::from(edge) >= f64::from(zero) * 0.7,
            "no axis at the edge: {at_edge:?}, at zero {at_zero:?}"
        );
    }
}

/// `XYC-032`: five percent of air around the data, except below what grows out of zero.
#[test]
fn xyc032_air_around_the_data() {
    let home = |mark| {
        Xy::new(vec![points("a", &[(0.0, 20.0), (10.0, 40.0)]).mark(mark)])
            .unwrap()
            .home()
    };
    for mark in [XyMark::Points, XyMark::Line, XyMark::Both] {
        let [[left, right], [bottom, top]] = home(mark);
        // 5 % of 10 is 0.5, 5 % of 20 is 1.
        for (found, wanted) in [(left, -0.5), (right, 10.5), (bottom, 19.0), (top, 41.0)] {
            near(found, wanted, 1e-6);
        }
    }
    // Stems grow out of zero: nothing below it, and 5 % of 40 above.
    let [_, [bottom, top]] = home(XyMark::Stems);
    near(bottom, 0.0, 1e-9);
    near(top, 42.0, 1e-6);
}

// --- Moving and zooming ---

fn cloud() -> Desk {
    small_chart(points("a", &[(1.0, 1.0), (2.0, 3.0), (3.0, 2.0)]).mark(XyMark::Points))
}

fn is_view(rt: &Runtime<Desk>, wanted: [f64; 4], by: f64) {
    let found = view(rt);
    assert!(
        found.iter().zip(wanted).all(|(a, b)| (a - b).abs() <= by),
        "{found:?} is not {wanted:?}"
    );
}

fn changes(rt: &Runtime<Desk>) -> usize {
    rt.state
        .special
        .iter()
        .filter(|e| matches!(e, SpecialEvent::ViewChanged))
        .count()
}

/// `XYC-040`, `XYC-041`, J2: a drag moves the plane and reports once; 0 and a button show all again.
#[test]
fn xyc040_a_drag_moves_the_plane() {
    let plane = small_plane();
    let mut rt = cloud().open();
    let home = view(&rt);
    drag(&mut rt, plane.at(2.0, 2.0), plane.at(1.0, 2.5));
    // What was at 2 and 2 is now at 1 and 2.5: the part begins 1 later and 0.5 lower.
    is_view(
        &rt,
        [home[0] + 1.0, home[1] + 1.0, home[2] - 0.5, home[3] - 0.5],
        0.03,
    );
    assert_eq!(changes(&rt), 1, "{:?}", rt.state.special);
    press(&mut rt, key("0"));
    is_view(&rt, home, 1e-9);
    assert_eq!(changes(&rt), 2);

    push_button(&mut rt, &Messages::default().chart_zoom_in);
    let near_by = view(&rt);
    assert!(near_by[1] - near_by[0] < home[1] - home[0]);
    push_button(&mut rt, &Messages::default().chart_zoom_out);
    assert!(view(&rt)[1] - view(&rt)[0] > near_by[1] - near_by[0]);
    push_button(&mut rt, &Messages::default().chart_zoom_in);
    push_button(&mut rt, &Messages::default().chart_show_all);
    is_view(&rt, home, 1e-9);
}

/// What is at this place of the window now, when the plane showed `home` at first.
fn below(plane: &Plane, rt: &Runtime<Desk>, home: [f64; 4], at: (f32, f32)) -> (f64, f64) {
    let (low, high) = (plane.at(home[0], home[2]), plane.at(home[1], home[3]));
    let now = view(rt);
    let part = |at: f32, from: f32, to: f32| f64::from((at - from) / (to - from));
    (
        now[0] + part(at.0, low.0, high.0) * (now[1] - now[0]),
        now[2] + part(at.1, low.1, high.1) * (now[3] - now[2]),
    )
}

/// `XYC-040`, J2: wheel and pinch keep the place below the pointer.
#[test]
fn xyc040_zooming_keeps_the_place_below_the_pointer() {
    let plane = small_plane();
    let mut rt = cloud().open();
    let home = view(&rt);
    let at = plane.at(3.0, 1.0);
    // The chart has the focus after a press.
    click_at(&mut rt, at);
    rt.state.special.clear();
    rt.wheel(at.0, at.1, -120.0);
    settle(&mut rt);
    let width = view(&rt)[1] - view(&rt)[0];
    assert!(
        (width - home[1] + home[0]).abs() > 0.01,
        "the wheel does not zoom"
    );
    let (x, y) = below(&plane, &rt, home, at);
    near(x, 3.0, 0.03);
    near(y, 1.0, 0.03);
    assert!(changes(&rt) >= 1);

    let mut rt = cloud().open();
    for (phase, by) in [
        (GesturePhase::Began, 0.0),
        (GesturePhase::Moved, 0.3),
        (GesturePhase::Moved, 0.3),
        (GesturePhase::Ended, 0.0),
    ] {
        rt.magnify_event(MagnifyEvent::new(by).at(at.0, at.1).phase(phase));
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    assert!(
        view(&rt)[1] - view(&rt)[0] < (home[1] - home[0]) * 0.8,
        "two fingers apart show less of the plane"
    );
    let (x, y) = below(&plane, &rt, home, at);
    near(x, 3.0, 0.03);
    near(y, 1.0, 0.03);
    assert_eq!(changes(&rt), 1, "one pinch is one change");
}

/// `XYC-040`, `XYC-061`: the keys + and - zoom.
#[test]
fn xyc040_keys_zoom() {
    let mut rt = cloud().open();
    reach(&mut rt, |s| special(s).current().is_some());
    rt.state.special.clear();
    let width = |rt: &Runtime<Desk>| view(rt)[1] - view(rt)[0];
    let first = width(&rt);
    press(&mut rt, key("+"));
    let second = width(&rt);
    press(&mut rt, key("-"));
    assert!(second < first && width(&rt) > second);
    assert_eq!(changes(&rt), 2);
}

/// `XYC-041`: the host reads and sets the view; new data that take the same room keep it.
#[test]
fn xyc041_the_host_has_the_view() {
    let of =
        |middle: f64| points("a", &[(0.0, 0.0), (5.0, middle), (10.0, 10.0)]).mark(XyMark::Points);
    let mut rt = Desk::data(Xy::new(vec![of(3.0)]).unwrap()).open();
    let wanted = [[2.0, 4.0], [1.0, 5.0]];
    assert!(special_mut(&mut rt.state).set_view(Some(wanted)));
    settle(&mut rt);
    is_view(&rt, [2.0, 4.0, 1.0, 5.0], 1e-9);
    special_mut(&mut rt.state)
        .set_spec(SpecialSpec::new("Special", Xy::new(vec![of(8.0)]).unwrap()));
    settle(&mut rt);
    is_view(&rt, [2.0, 4.0, 1.0, 5.0], 1e-9);
    special_mut(&mut rt.state).set_view(None);
    settle(&mut rt);
    is_view(&rt, [-0.5, 10.5, -0.5, 10.5], 1e-6);
}

/// `XYC-042`: an item chosen by keyboard outside the view is brought into view.
#[test]
fn xyc042_the_current_item_is_brought_into_view() {
    let all: Vec<_> = (0_u8..=20)
        .map(|at| (f64::from(at), f64::from(at % 5)))
        .collect();
    let mut rt = Desk::data(Xy::new(vec![points("a", &all).mark(XyMark::Points)]).unwrap()).open();
    reach(&mut rt, |s| special(s).current().is_some());
    special_mut(&mut rt.state).set_view(Some([[0.0, 2.0], [-1.0, 5.0]]));
    settle(&mut rt);
    press(&mut rt, Key::End);
    let now = view(&rt);
    // The last point is at 20 and 20 % 5 = 0.
    assert!(
        now[0] <= 20.0 && now[1] >= 20.0 && now[2] <= 0.0 && now[3] >= 0.0,
        "{now:?}"
    );
}

// --- Vector fields ---

fn arrows(left: Option<[f64; 2]>, right: Option<[f64; 2]>) -> Flow {
    let mut all = vec![None; 9];
    (all[3], all[5]) = (left, right);
    Flow::new(vec![0.0, 1.0, 2.0], vec![0.0, 1.0, 2.0], all).unwrap()
}

/// `XYC-050`, `XYC-051`: the length of an arrow is the strength, and a missing vector leaves a hole.
#[test]
fn xyc050_the_length_of_an_arrow_is_the_strength() {
    let strongest = Some([2.0, 0.0]);
    let empty = pixels(&mut Desk::data(arrows(strongest, None)).open());
    let length = |right: [f64; 2]| {
        let mut rt = Desk::data(arrows(strongest, Some(right))).open();
        let drawn = pixels(&mut rt);
        let places =
            (100_u16..470).flat_map(|y| (300_u16..800).map(move |x| (f32::from(x), f32::from(y))));
        let changed: Vec<_> = places
            .filter(|p| apart(drawn.at(*p), empty.at(*p)) > 30)
            .collect();
        let ends = |of: fn(&(f32, f32)) -> f32| {
            let all = changed.iter().map(of);
            all.clone().fold(f32::MIN, f32::max) - all.fold(f32::MAX, f32::min)
        };
        (f64::from(ends(|p| p.0)), f64::from(ends(|p| p.1)))
    };
    let (full, half, upward) = (length([2.0, 0.0]), length([1.0, 0.0]), length([0.0, 2.0]));
    assert!(
        full.0 > full.1 && upward.1 > upward.0,
        "arrows do not point along their vectors: {full:?} {upward:?}"
    );
    near(half.0 / full.0, 0.5, 0.12);

    let flow = arrows(strongest, None);
    assert_eq!(
        (flow.vector(0, 1), flow.vector(2, 1), flow.strongest()),
        (strongest, None, 2.0)
    );
    near(Flow::strength([3.0, 4.0]), 5.0, 1e-12);
    assert_eq!(Flow::angle([0.0, 0.0]), None);
}

fn turning() -> Flow {
    Flow::of([-1.0, 1.0], [-1.0, 1.0], [21, 21], |x, y| [-y, x]).unwrap()
}

/// `XYC-050`, J4: a switch and the key V change between arrows and streamlines.
#[test]
fn xyc050_the_picture_can_be_changed() {
    let texts_of = SpecialMessages::default();
    let mut rt = Desk::data(turning()).open();
    let arrows = pixels(&mut rt);
    assert!(everything(&mut rt).contains(&fixed(&texts_of.longest_arrow)));
    reach(&mut rt, |s| special(s).current().is_some());
    rt.state.special.clear();
    press(&mut rt, key("v"));
    assert!(
        matches!(rt.state.special.as_slice(), [SpecialEvent::ShapeChanged(1)]),
        "{:?}",
        rt.state.special
    );
    assert_eq!(special(&rt.state).shape(), 1);
    let streams = pixels(&mut rt);
    let differ =
        (100_u16..400).flat_map(|y| (100_u16..700).map(move |x| (f32::from(x), f32::from(y))));
    assert!(
        differ
            .filter(|p| apart(arrows.at(*p), streams.at(*p)) > 30)
            .count()
            > 500
    );
    assert!(everything(&mut rt).contains(&fixed(&texts_of.widest_line)));
    push_switch(&mut rt, &texts_of.arrows);
    assert_eq!(special(&rt.state).shape(), 0);
}

/// Presses what has this name, whatever kind of switch it is.
fn push_switch(rt: &mut Runtime<Desk>, name: &str) {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| e.accessible_name.as_deref() == Some(name) && e.role != "image");
    let [x, y, w, h] = found
        .unwrap_or_else(|| panic!("nothing is named {name}"))
        .rect;
    click_at(rt, (x + w / 2.0, y + h / 2.0));
}

/// `XYC-050`: streamlines are wider where the field is stronger.
#[test]
fn xyc050_streamlines_are_wider_where_it_is_stronger() {
    // The flow goes to the right, ten times as strong at the top as at the bottom.
    let flow = Flow::of([0.0, 1.0], [0.0, 1.0], [11, 11], |_, y| {
        [1.0 + 9.0 * y, 0.0]
    })
    .unwrap();
    let mut rt = Desk::data(flow).open();
    special_mut(&mut rt.state).set_shape(1);
    settle(&mut rt);
    let drawn = pixels(&mut rt);
    // The thickness of colored pieces on columns, at the top and at the bottom of the picture.
    let mut pieces: Vec<(u16, u16)> = Vec::new();
    for x in [250.0, 330.0, 410.0, 490.0, 570.0] {
        let mut thick = 0;
        for y in 60_u16..450 {
            if crate::desk::colorful(drawn.at((x, f32::from(y)))) > 40 {
                thick += 1;
            } else if thick > 0 {
                pieces.push((y, thick));
                thick = 0;
            }
        }
    }
    let (top, bottom) = (
        pieces.iter().map(|p| p.0).min().unwrap(),
        pieces.iter().map(|p| p.0).max().unwrap(),
    );
    let middle = u16::midpoint(top, bottom);
    let mean = |upper: bool| {
        let of: Vec<_> = pieces
            .iter()
            .filter(|p| (p.0 < middle) == upper)
            .map(|p| f64::from(p.1))
            .collect();
        of.iter().sum::<f64>() / f64::from(u32::try_from(of.len()).unwrap())
    };
    assert!(
        mean(true) > mean(false) * 1.2,
        "{} at the top, {} at the bottom",
        mean(true),
        mean(false)
    );
}

/// `XYC-051`: where a vector is missing, the picture has no arrow.
#[test]
fn xyc051_a_missing_vector_leaves_a_hole() {
    let strongest = Some([2.0, 0.0]);
    let full = pixels(&mut Desk::data(arrows(strongest, Some([2.0, 0.0]))).open());
    let holed = pixels(&mut Desk::data(arrows(strongest, None)).open());
    let arrow: Vec<_> = (100_u16..470)
        .flat_map(|y| (300_u16..800).map(move |x| (f32::from(x), f32::from(y))))
        .filter(|p| apart(full.at(*p), holed.at(*p)) > 30)
        .collect();
    assert!(!arrow.is_empty(), "both pictures are alike");
    let colored = |drawn: &crate::desk::Pixels| {
        arrow
            .iter()
            .filter(|p| crate::desk::colorful(drawn.at(**p)) > 40)
            .count()
    };
    assert!(colored(&full) > 0, "an arrow has no color");
    assert_eq!(colored(&holed), 0, "something stands in the hole");
}

/// `XYC-051`: the legend gives the strength of the longest arrow.
#[test]
fn xyc051_the_legend_gives_the_strength() {
    let mut rt = Desk::data(arrows(Some([30.0, 40.0]), Some([5.0, 12.0]))).open();
    let legend = texts(&rt).join("\n");
    // 30 and 40 give 50.
    assert!(
        legend.contains(&fixed(&SpecialMessages::default().longest_arrow)) && legend.contains("50"),
        "{legend}"
    );
    special_mut(&mut rt.state).set_shape(1);
    settle(&mut rt);
    let legend = texts(&rt).join("\n");
    assert!(
        legend.contains(&fixed(&SpecialMessages::default().widest_line)) && legend.contains("50"),
        "{legend}"
    );
}

/// `XYC-052`: streamlines follow the vectors, keep a distance and end after one full turn.
#[test]
fn xyc052_streamlines_follow_the_vectors() {
    let straight = Flow::of([0.0, 1.0], [0.0, 1.0], [11, 11], |_, _| [1.0, 0.0]).unwrap();
    assert!(straight.lines().len() > 3);
    let (low, high) = straight
        .lines()
        .iter()
        .flatten()
        .fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));
    let mut heights = Vec::new();
    for line in straight.lines() {
        let spread = line
            .iter()
            .map(|p| (p[1] - line[0][1]).abs())
            .fold(0.0, f64::max);
        assert!(
            spread < (high - low) * 1e-3,
            "a line leaves its direction by {spread}"
        );
        let rising = line.windows(2).all(|two| two[1][0] >= two[0][0])
            || line.windows(2).all(|two| two[1][0] <= two[0][0]);
        assert!(rising, "a line goes back");
        heights.push((
            line[0][1],
            line.iter().map(|p| p[0]).fold(f64::MAX, f64::min),
            line.iter().map(|p| p[0]).fold(f64::MIN, f64::max),
        ));
    }
    for (at, a) in heights.iter().enumerate() {
        for b in &heights[at + 1..] {
            let side_by_side = a.1.max(b.1) < a.2.min(b.2) - 1e-9;
            assert!(
                !side_by_side || (a.0 - b.0).abs() > (high - low) * 0.01,
                "two lines touch: {a:?} {b:?}"
            );
        }
    }
    for line in turning().lines() {
        let angles: Vec<_> = line
            .windows(2)
            .map(|two| (two[1][1] - two[0][1]).atan2(two[1][0] - two[0][0]))
            .collect();
        let turn = |two: &[f64]| (two[1] - two[0] + 3.0 * PI).rem_euclid(2.0 * PI) - PI;
        let whole: f64 = angles.windows(2).map(turn).sum();
        assert!(whole.abs() < 2.0 * PI * 1.1, "a line turns by {whole}");
    }
}

/// `XYC-052`: in a field that turns, each piece of a line goes along the vector there.
#[test]
fn xyc052_lines_go_along_a_turning_field() {
    let flow = turning();
    let mut pieces = 0;
    for line in flow.lines() {
        for two in line.windows(2) {
            let way = [two[1][0] - two[0][0], two[1][1] - two[0][1]];
            let middle = [
                f64::midpoint(two[0][0], two[1][0]),
                f64::midpoint(two[0][1], two[1][1]),
            ];
            let Some(vector) = flow.between(middle) else {
                continue;
            };
            let (length, strength) = (Flow::strength(way), Flow::strength(vector));
            // Near the middle of the field there is no direction.
            if length < 1e-9 || strength < 0.1 {
                continue;
            }
            let along = (way[0] * vector[0] + way[1] * vector[1]) / (length * strength);
            assert!(
                along.abs() > 0.95,
                "a line at {middle:?} goes {way:?}, the vector there is {vector:?}"
            );
            pieces += 1;
        }
    }
    assert!(pieces > 20, "only {pieces} pieces are compared");
}

// --- Reading and input ---

/// `XYC-060`, J3: readout, table with every point, a function at round places, and a summary.
#[test]
fn xyc060_readout_table_and_summary() {
    let all = vec![
        points("a", &[(1.5, 23.0), (2.5, 31.0)]),
        XySeries::function("b", "B", |x| 10.0 * x),
    ];
    let mut rt = fixed_ends(all, [0.0, 4.0], [0.0, 40.0], SIZE).open();
    let said = described(&mut rt, "Special");
    assert!(
        said.contains(&fixed(&SpecialMessages::default().xy_summary)),
        "{said}"
    );
    reach(&mut rt, |s| special(s).current().is_some());
    let readout = texts(&rt).join("\n");
    assert!(
        readout.contains("1.5") && readout.contains("23"),
        "{readout}"
    );
    press(&mut rt, key("t"));
    let table = everything(&mut rt);
    let found = numbers(&table);
    for wanted in [1.5, 23.0, 2.5, 31.0] {
        assert!(found.contains(&wanted), "{wanted} is not in {table}");
    }
    // The function at the round places 1, 2 and 3.
    for wanted in [10.0, 20.0, 30.0] {
        assert!(found.contains(&wanted), "{wanted} is not in {table}");
    }

    let mut rt = Desk::data(arrows(Some([30.0, 40.0]), Some([5.0, 12.0]))).open();
    let said = described(&mut rt, "Special");
    assert!(
        said.contains(&fixed(&SpecialMessages::default().flow_summary)),
        "{said}"
    );
    special_mut(&mut rt.state).set_table(true);
    settle(&mut rt);
    let table = numbers(&everything(&mut rt));
    assert!(table.contains(&50.0) && table.contains(&13.0), "{table:?}");
}

fn current(rt: &Runtime<Desk>) -> String {
    format!("{:?}", special(&rt.state).current())
}

/// `XYC-061`: the keys go to points and series, and each new item is announced.
#[test]
fn xyc061_the_keys() {
    let all = vec![
        points("a", &[(1.0, 11.0), (2.0, 12.0), (3.0, 13.0)]),
        points("b", &[(1.0, 21.0), (2.0, 22.0)]),
    ];
    let mut rt = Desk::data(Xy::new(all).unwrap()).open();
    reach(&mut rt, |s| special(s).current().is_some());
    let at = |rt: &Runtime<Desk>| match special(&rt.state).current() {
        Some(SpecialItem::Value { series, at }) => (series.to_string(), at),
        other => panic!("the current item is {other:?}"),
    };
    assert_eq!(at(&rt), ("a".to_owned(), 0));
    let said = press_and_hear(&mut rt, Key::Right);
    assert_eq!(at(&rt), ("a".to_owned(), 1));
    assert!(said.contains("12"), "{said}");
    press(&mut rt, Key::Left);
    assert_eq!(at(&rt), ("a".to_owned(), 0));
    press(&mut rt, Key::Down);
    assert_eq!(at(&rt).0, "b");
    press(&mut rt, Key::Up);
    assert_eq!(at(&rt).0, "a");
    press(&mut rt, Key::End);
    press(&mut rt, Key::Home);
    assert_eq!(at(&rt), ("a".to_owned(), 0));
    rt.state.special.clear();
    press(&mut rt, Key::Enter);
    assert!(
        matches!(rt.state.special.as_slice(), [SpecialEvent::Activated(_)]),
        "{:?}",
        rt.state.special
    );
    press(&mut rt, Key::Escape);
    assert!(special(&rt.state).current().is_none());
    heard(&mut rt);
}

/// `XYC-062`: two series differ in the form of their signs and of their lines, not only in color.
#[test]
fn xyc062_series_differ_by_more_than_color() {
    let plane = plane_of(&["A", "B"], [0.0, 4.0], [0.0, 4.0], SIZE);
    let form = |mark: XyMark, data: &[(f64, f64)], second: bool| {
        let (here, far) = (
            points("x", data).mark(mark),
            points("y", &[(0.4, 3.6)]).mark(mark),
        );
        let named = |series: XySeries, key: &str| {
            let all: Vec<_> = Xy::new(vec![series]).unwrap().listed(0).to_vec();
            XySeries::new(key, crate::desk::title_of(key), all).mark(mark)
        };
        let all = if second {
            vec![named(far, "a"), named(here, "b")]
        } else {
            vec![named(here, "a"), named(far, "b")]
        };
        let drawn = pixels(&mut fixed_ends(all, [0.0, 4.0], [0.0, 4.0], SIZE).open());
        let (x, y) = plane.at(3.0, 1.0);
        let places = (-60_i8..=60)
            .flat_map(|dx| (-9_i8..=9).map(move |dy| (x + f32::from(dx), y + f32::from(dy))));
        places
            .map(|at| plane.inked(&drawn, at, 0) > 0)
            .collect::<Vec<_>>()
    };
    for (mark, data) in [
        (XyMark::Points, vec![(3.0, 1.0)]),
        (XyMark::Line, vec![(2.0, 1.0), (4.0, 1.0)]),
    ] {
        let (first, second) = (form(mark, &data, false), form(mark, &data, true));
        assert!(first.contains(&true) && second.contains(&true));
        let differ = first.iter().zip(&second).filter(|(a, b)| a != b).count();
        assert!(
            differ > 5,
            "{mark:?}: the first and the second series have the same form"
        );
    }
}

/// `XYC-063`: the charts are usable at 360 points, and no label lies on another.
#[test]
fn xyc063_it_is_usable_at_360_points() {
    let wave = || {
        XySeries::function("a", "A function with a rather long title", |x| {
            x.sin() * 100_000.0
        })
    };
    for cross in [false, true] {
        let data = Xy::new(vec![wave(), points("b", &[(1.0, 5.0)])])
            .unwrap()
            .axes(XyAxis::default().ends(-7.0, 7.0).in_pi(), XyAxis::default());
        let data = if cross {
            data.unwrap().through_zero()
        } else {
            data.unwrap()
        };
        let rt = Desk::data(data).sized(360.0, 320.0).open();
        nothing_leaves(&rt);
        no_text_on_text(&rt);
    }
    let rt = Desk::data(turning()).sized(360.0, 320.0).open();
    nothing_leaves(&rt);
    no_text_on_text(&rt);
}

// --- Quality and security ---

/// `XYC-070`, J5: 20,000 points and 10,000 vectors are accepted, more are refused.
#[test]
fn xyc070_the_limits() {
    let many = |count: usize| Xy::new(vec![XySeries::new("a", "A", vec![(1.0, Some(1.0)); count])]);
    assert_eq!(limit(many(20_000)), "no error");
    assert_eq!(limit(many(20_001)), "special.values");
    let series = |count: u8| {
        Xy::new(
            (0..count)
                .map(|at| points(&format!("s{at}"), &[(1.0, 1.0)]))
                .collect(),
        )
    };
    assert_eq!(limit(series(100)), "no error");
    assert_eq!(limit(series(101)), "special.parts");
    // 100 * 100 = 10,000 and 73 * 137 = 10,001.
    let field =
        |columns, rows| Flow::of([0.0, 1.0], [0.0, 1.0], [columns, rows], |_, _| [1.0, 0.0]);
    assert_eq!(limit(field(100, 100)), "no error");
    assert_eq!(limit(field(73, 137)), "special.vectors");
}

/// `XYC-071`: every point and every vector is reached by keyboard.
#[test]
fn xyc071_everything_is_reached_by_keyboard() {
    let walk = |desk: Desk, rows: usize, steps: usize| {
        let mut rt = desk.open();
        reach(&mut rt, |s| special(s).current().is_some());
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..rows {
            for _ in 0..steps {
                seen.insert(current(&rt));
                press(&mut rt, Key::Right);
            }
            for _ in 0..steps {
                press(&mut rt, Key::Left);
                seen.insert(current(&rt));
            }
            press(&mut rt, Key::Down);
        }
        for _ in 0..rows {
            press(&mut rt, Key::Up);
            seen.insert(current(&rt));
        }
        seen.len()
    };
    let all = vec![
        points("a", &[(3.0, 1.0), (1.0, 2.0), (2.0, 3.0)]),
        points("b", &[(1.0, 5.0), (9.0, 9.0)]),
    ];
    assert_eq!(walk(Desk::data(Xy::new(all).unwrap()), 2, 3), 5);
    let flow = Flow::of([0.0, 1.0], [0.0, 1.0], [3, 3], |x, y| [1.0 + x, y]).unwrap();
    assert_eq!(walk(Desk::data(flow), 3, 3), 9);
}

/// `XYC-080`, J5: hostile data give an error or a chart that says so.
#[test]
fn xyc080_hostile_data() {
    assert_eq!(
        code(Xy::new(vec![points("a", &[]), points("a", &[])])),
        "duplicate_id"
    );
    assert_eq!(
        code(Flow::new(
            vec![0.0, 2.0, 1.0],
            vec![0.0, 1.0],
            vec![None; 6]
        )),
        "out_of_order"
    );
    assert_ne!(
        code(Flow::new(vec![0.0, 1.0], vec![0.0, 1.0], vec![None; 3])),
        "no error"
    );
    assert_ne!(
        code(Flow::new(
            vec![0.0, f64::NAN],
            vec![0.0, 1.0],
            vec![None; 4]
        )),
        "no error"
    );
    for (from, to) in [
        (1.0, 1.0),
        (2.0, 1.0),
        (f64::NAN, 1.0),
        (0.0, f64::INFINITY),
    ] {
        let data = Xy::new(vec![points("a", &[(1.0, 1.0)])]).unwrap();
        assert_eq!(
            code(data.axes(XyAxis::default().ends(from, to), XyAxis::default())),
            "invalid_domain",
            "{from} to {to}"
        );
    }
    let empty = fixed(&SpecialMessages::default().empty);
    for series in [
        vec![],
        vec![points("a", &[])],
        vec![XySeries::function("a", "A", |_| f64::NAN)],
    ] {
        let mut rt = Desk::data(Xy::new(series).unwrap()).open();
        let said = everything(&mut rt);
        assert!(said.contains(&empty), "{empty} is not in {said}");
    }
    let odd = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        f64::MIN,
        f64::MIN_POSITIVE,
        0.0,
    ];
    for a in odd {
        for b in odd {
            let series = XySeries::new(
                "a",
                "<b>A</b>",
                vec![(a, Some(b)), (b, Some(a)), (1.0, None)],
            );
            if let Ok(data) = Xy::new(vec![series]) {
                let rt = Desk::data(data).open();
                assert!(
                    texts(&rt).iter().all(|t| !t.contains("NaN")),
                    "{a} and {b}: {:?}",
                    texts(&rt)
                );
            }
        }
        if let Ok(flow) = Flow::new(
            vec![0.0, 1.0],
            vec![0.0, 1.0],
            vec![Some([a, 1.0]), None, Some([1.0, a]), Some([a, a])],
        ) {
            let mut rt = Desk::data(flow).open();
            special_mut(&mut rt.state).set_shape(1);
            settle(&mut rt);
        }
    }
    for text in [
        "((((", "^^", "sin(sin(", ")(", "9e999", "x^x^x^x", "1/0", "ln(-1)", "💥", "ａ", "-",
    ] {
        if let Ok(formula) = Formula::new(text) {
            drop(Desk::data(Xy::new(vec![XySeries::formula("a", formula)]).unwrap()).open());
        }
    }
}

/// J1, J2: a person writes `1/x`, looks closer and shows all again.
#[test]
fn xyc_j1_j2_plot_a_function_and_look_closer() {
    let axes = || XyAxis::default().ends(-4.0, 4.0);
    let formula = Formula::new("1/x").unwrap();
    let data = Xy::new(vec![XySeries::formula("a", formula)])
        .unwrap()
        .axes(axes(), axes())
        .unwrap();
    assert!(data.series()[0].is_function());
    let mut rt = Desk::data(data).open();
    assert!(
        texts(&rt).iter().any(|t| t.contains("1/x")),
        "a formula is titled by its text: {:?}",
        texts(&rt)
    );
    let home = view(&rt);
    push_button(&mut rt, &Messages::default().chart_zoom_in);
    push_button(&mut rt, &Messages::default().chart_zoom_in);
    drag(&mut rt, (400.0, 250.0), (340.0, 250.0));
    assert!(
        view(&rt) != home && changes(&rt) == 3,
        "{:?}",
        rt.state.special
    );
    press(&mut rt, key("0"));
    is_view(&rt, home, 1e-9);
}
