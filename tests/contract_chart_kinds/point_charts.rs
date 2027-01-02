//! `point-charts@v1` (`PTC`).

use rune_kit_extended::model::chart::{Bubble, ChartSpec, Mark, Series, SharePart};
use rune_kit_extended::model::plot::{PaintRole, Primitive};
use rune_kit_extended::rune::{Key, Runtime, hex};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    Change, ChartState, DonutEvent, DonutState, SlopeEvent, SlopeState,
};
use rune_kit_extended::view::messages::{ChartMessages, Messages};
use rune_kit_extended::view::tokens::ChartTokens;

use crate::desk::{
    Desk, Shown, all, apart, click_at, code, colorful, described, donut, donut_mut, everything,
    fixed, has_current, heard, id, key, limit, named, near, no_text_on_text, nothing_leaves,
    numbered, one_tab_stop, pixels, place_of, plot, press_and_hear, push_button, reach, run,
    series, shares, signs, slope, slope_mut, small, texts, tooltip, x_at, y_at,
};
use crate::support::{press, settle};

// --- Bubbles ---

fn bubbles(sizes: &[(f64, Option<f64>, f64)]) -> ChartSpec {
    let samples: Vec<_> = sizes
        .iter()
        .map(|&(x, y, size)| Bubble { x, y, size })
        .collect();
    numbered()
        .series(Series::bubbles(id("projects"), "Projects", &samples))
        .size_title("Budget")
}

/// `PTC-001`, J3: the areas have the ratio of the values, with an error below 1 percent.
#[test]
fn ptc001_the_area_of_a_bubble_is_in_proportion() {
    let rt = Desk::spec(bubbles(&[
        (1.0, Some(1.0), 100.0),
        (2.0, Some(2.0), 25.0),
        (3.0, Some(1.5), 50.0),
    ]))
    .open();
    let drawn = signs(plot(&rt));
    assert_eq!(drawn.len(), 3);
    let area = |at: usize| f64::from(drawn[at].2) * f64::from(drawn[at].2);
    // 25 / 100 and 50 / 100.
    near(area(1) / area(0), 0.25, 0.25 * 0.01);
    near(area(2) / area(0), 0.5, 0.5 * 0.01);
}

/// `PTC-001`: the largest bubble has one size, whatever its value.
#[test]
fn ptc001_the_largest_bubble_has_a_fixed_size() {
    let largest = |value: f64| {
        let rt = Desk::spec(bubbles(&[
            (1.0, Some(1.0), value),
            (2.0, Some(2.0), value / 4.0),
        ]))
        .open();
        signs(plot(&rt)).iter().map(|s| s.2).fold(0.0, f32::max)
    };
    near(f64::from(largest(4.0)), f64::from(largest(4000.0)), 0.01);
}

/// `PTC-001`, J3: tooltip and table say the value under the title of the host.
#[test]
fn ptc001_the_size_is_said_under_its_title() {
    let mut rt = Desk::spec(bubbles(&[(1.0, Some(7.0), 320.0), (2.0, Some(8.0), 25.0)])).open();
    reach(&mut rt, has_current);
    let said = tooltip(&rt);
    assert!(
        said.contains("Budget") && said.contains("320") && said.contains('7'),
        "{said}"
    );
    press(&mut rt, key("t"));
    let table = everything(&mut rt);
    assert!(
        table.contains("Budget") && table.contains("320") && table.contains("25"),
        "{table}"
    );
}

/// `PTC-002`: a size below zero or not finite is refused, a sample without `y` has no bubble.
#[test]
fn ptc002_bad_sizes_are_refused() {
    let of = |size| {
        ChartState::new(
            "c",
            bubbles(&[(1.0, Some(1.0), 4.0), (2.0, Some(1.0), size)]),
        )
    };
    assert_eq!(code(of(-0.5)), "invalid_domain");
    assert_eq!(code(of(f64::NAN)), "non_finite");
    assert_eq!(code(of(f64::INFINITY)), "non_finite");
    assert_eq!(code(of(0.0)), "no error");
    let rt = Desk::spec(bubbles(&[
        (1.0, Some(1.0), 4.0),
        (2.0, None, 4.0),
        (3.0, Some(2.0), 4.0),
    ]))
    .open();
    assert_eq!(signs(plot(&rt)).len(), 2);
}

// --- Donut ---

/// The ring in the window: its middle, and how far from there a press finds a piece.
struct Ring {
    middle: (f32, f32),
    radius: f32,
}

impl Ring {
    /// A place on the ring, in degrees clockwise from the top.
    fn at(&self, degrees: f32) -> (f32, f32) {
        let (sin, cos) = degrees.to_radians().sin_cos();
        (
            self.middle.0 + sin * self.radius,
            self.middle.1 - cos * self.radius,
        )
    }
}

/// Finds the ring from outside: the sum stands in its middle, and a press on a piece makes a part current.
fn ring(rt: &mut Runtime<Desk>, sum: &str) -> Ring {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| e.text.as_deref().is_some_and(|t| t.contains(sum)));
    let rect = found
        .unwrap_or_else(|| panic!("the sum {sum} is not in {:?}", texts(rt)))
        .rect;
    let middle = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    let size = rt.state.size;
    let hits: Vec<f32> = (4_u8..120)
        .map(|step| f32::from(step) * 4.0)
        .filter(|r| {
            let at = Ring { middle, radius: *r }.at(45.0);
            if at.0 >= size.0 || at.1 <= 0.0 {
                return false;
            }
            rt.state.donut.clear();
            click_at(rt, at);
            !rt.state.donut.is_empty()
        })
        .collect();
    assert!(!hits.is_empty(), "no press beside the sum finds a piece");
    // The pieces are between the first and the last place that answered, without the list far outside.
    let end = hits
        .windows(2)
        .position(|two| two[1] - two[0] > 4.5)
        .unwrap_or(hits.len() - 1);
    let radius = f32::midpoint(hits[0], hits[end]);
    press(rt, Key::Escape);
    rt.pointer_leave();
    settle(rt);
    rt.state.donut.clear();
    Ring { middle, radius }
}

fn current(rt: &Runtime<Desk>) -> Option<String> {
    donut(&rt.state).current().map(ToString::to_string)
}

fn chosen(s: &Desk) -> bool {
    donut(s).current().is_some()
}

const COSTS: [(&str, &str, f64); 4] = [
    ("rent", "Rent", 100.0),
    ("food", "Food", 101.0),
    ("none", "Nothing", 0.0),
    ("pay", "Wages", 199.0),
];

/// `PTC-010`, J1: the pieces run clockwise from the top, each as long as its share; the sum is in the middle.
#[test]
fn ptc010_pieces_run_clockwise_from_the_top() {
    let mut rt = Desk::parts(&COSTS).open();
    near(donut(&rt.state).total(), 400.0, 1e-9);
    let ring = ring(&mut rt, "400");
    // Rent 0 to 90 degrees, food to 90 + 91 = 181, wages to 360.
    for (degrees, part) in [
        (12.0, "rent"),
        (72.0, "rent"),
        (108.0, "food"),
        (163.0, "food"),
        (199.0, "pay"),
        (270.0, "pay"),
        (348.0, "pay"),
    ] {
        click_at(&mut rt, ring.at(degrees));
        assert_eq!(current(&rt).as_deref(), Some(part), "at {degrees} degrees");
    }
}

fn seven() -> Vec<(&'static str, &'static str, f64)> {
    vec![
        ("a", "Ada", 300.0),
        ("b", "Bob", 20.0),
        ("c", "Cid", 200.0),
        ("d", "Dan", 180.0),
        ("e", "Eve", 160.0),
        ("f", "Fay", 130.0),
        ("g", "Gus", 11.0),
        ("z", "Zed", 0.0),
    ]
}

/// `PTC-011`: of seven parts the smallest are one gray piece at the end; the table has every part, also those of zero.
#[test]
fn ptc011_more_than_six_parts_end_with_one_gray_piece() {
    let parts = seven();
    let mut rt = Desk::parts(&parts).open();
    // 300 + 20 + 200 + 180 + 160 + 130 + 11 = 1001, written with or without a group sign.
    let ring = ring(&mut rt, "001");
    // Five pieces have 970 of 1001 parts, so the rest begins at 970 / 1001 * 360 = 348.9 degrees.
    let drawn = pixels(&mut rt);
    let (rest, first) = (drawn.at(ring.at(354.5)), drawn.at(ring.at(30.0)));
    assert!(
        colorful(rest) * 2 < colorful(first),
        "the rest {rest:?} is not gray beside {first:?}"
    );
    // Bob is the second of the host, but small: after Ada follows Cid, from 300 / 1001 * 360 = 107.9 degrees on.
    click_at(&mut rt, ring.at(114.0));
    assert_eq!(current(&rt).as_deref(), Some("c"));
    let texts = ChartMessages::default();
    assert!(everything(&mut rt).contains(&fixed(&texts.donut_rest)));
    assert_eq!(donut(&rt.state).sheet(&texts).rows.len(), 8);
    donut_mut(&mut rt.state).set_table(true);
    settle(&mut rt);
    let table = everything(&mut rt);
    for (_, title, _) in &parts {
        assert!(
            table.contains(title),
            "{title} is not in the table: {table}"
        );
    }
}

/// `PTC-011`: of exactly six parts the smallest is gray under its own name.
#[test]
fn ptc011_the_smallest_of_six_is_gray_under_its_name() {
    let parts: Vec<_> = seven().into_iter().filter(|p| p.0 != "g").collect();
    let mut rt = Desk::parts(&parts).open();
    // The sum is 990; Bob has 20 of it at the end: from 970 / 990 * 360 = 352.7 degrees on.
    let ring = ring(&mut rt, "990");
    let drawn = pixels(&mut rt);
    let (least, first) = (drawn.at(ring.at(356.5)), drawn.at(ring.at(30.0)));
    assert!(
        colorful(least) * 2 < colorful(first),
        "{least:?} is not gray beside {first:?}"
    );
    click_at(&mut rt, ring.at(356.5));
    assert_eq!(current(&rt).as_deref(), Some("b"));
    assert!(texts(&rt).iter().any(|t| t.contains("Bob")));
}

/// `PTC-012`: each bad part has its error.
#[test]
fn ptc012_bad_parts_are_refused() {
    let of = |parts: &[(&str, &str, f64)]| DonutState::new("c", "Costs", shares(parts));
    assert_eq!(
        code(of(&[("a", "A", 1.0), ("a", "B", 2.0)])),
        "duplicate_id"
    );
    assert_eq!(
        code(of(&[("a", "A", 1.0), ("b", "B", f64::NAN)])),
        "non_finite"
    );
    assert_eq!(
        code(of(&[("a", "A", 1.0), ("b", "B", f64::INFINITY)])),
        "non_finite"
    );
    assert_eq!(
        code(of(&[("a", "A", 1.0), ("b", "B", -1.0)])),
        "invalid_domain"
    );
    assert_eq!(
        code(of(&[("a", "A", f64::MAX), ("b", "B", f64::MAX)])),
        "invalid_domain"
    );
    let mut state = of(&[("a", "A", 1.0)]).unwrap();
    assert_eq!(
        code(state.set_parts(shares(&[("b", "B", -1.0)]))),
        "invalid_domain"
    );
    assert_eq!(state.parts().len(), 1);
}

/// `PTC-013`: without a value above zero the ring is gray and the description says so.
#[test]
fn ptc013_without_values_the_ring_is_gray() {
    for parts in [vec![], vec![("a", "Ada", 0.0), ("b", "Bob", 0.0)]] {
        let mut rt = Desk::parts(&parts).open();
        assert_eq!(pixels(&mut rt).with_color(), 0, "a color in an empty ring");
        let said = described(&mut rt, "Costs");
        assert!(
            said.contains(&fixed(&ChartMessages::default().donut_empty)),
            "{said}"
        );
    }
    assert!(
        pixels(&mut Desk::parts(&COSTS).open()).with_color() > 100,
        "a ring with values has colors"
    );
}

/// `PTC-014`: the list stands beside the ring, below it in a narrow area, and gives way to a readout where neither has room.
#[test]
fn ptc014_the_list_finds_its_place() {
    let mut wide = Desk::parts(&COSTS).open();
    let middle = ring(&mut wide, "400").middle;
    let (x, _) = place_of(&wide, "Rent");
    assert!(
        (x - middle.0).abs() > 60.0,
        "the list is not beside the ring"
    );
    let shown = texts(&wide).join("\n");
    for part in ["Rent", "100", "25", "Food", "Wages", "199"] {
        assert!(shown.contains(part), "{part} is not in {shown}");
    }

    let mut narrow = Desk::parts(&COSTS).sized(260.0, 560.0).open();
    let middle = ring(&mut narrow, "400").middle;
    let (_, y) = place_of(&narrow, "Rent");
    assert!(y > middle.1 + 40.0, "the list is not below the ring");

    let mut tiny = Desk::parts(&COSTS).sized(150.0, 130.0).open();
    assert!(
        !texts(&tiny).iter().any(|t| t.contains("Food")),
        "no room for the list"
    );
    reach(&mut tiny, chosen);
    press(&mut tiny, Key::Right);
    assert_eq!(current(&tiny).as_deref(), Some("food"));
    assert!(
        texts(&tiny).iter().any(|t| t.contains("Food")),
        "the readout names the current part: {:?}",
        texts(&tiny)
    );
}

/// `PTC-015`: a press on a piece and on its line choose the same part, which stands out in the middle too.
#[test]
fn ptc015_ring_and_list_choose_the_same_part() {
    let mut rt = Desk::parts(&COSTS).open();
    let ring = ring(&mut rt, "400");
    let before = pixels(&mut rt);
    click_at(&mut rt, ring.at(45.0));
    assert_eq!(current(&rt).as_deref(), Some("rent"));
    let from_ring = rt.state.donut.clone();
    assert!(
        matches!(from_ring.as_slice(), [DonutEvent::Activated(Some(part))] if part.as_str() == "rent"),
        "{from_ring:?}"
    );
    press(&mut rt, Key::Escape);
    rt.state.donut.clear();
    let line = place_of(&rt, "Rent");
    click_at(&mut rt, line);
    assert_eq!(current(&rt).as_deref(), Some("rent"));
    assert_eq!(format!("{from_ring:?}"), format!("{:?}", rt.state.donut));
    rt.pointer_leave();
    settle(&mut rt);
    let close = |rect: [f32; 4]| {
        (rect[0] + rect[2] / 2.0 - ring.middle.0).abs() < 50.0
            && (rect[1] + rect[3] / 2.0 - ring.middle.1).abs() < 40.0
    };
    let all = rt.elements();
    let inside: Vec<_> = all
        .iter()
        .filter(|e| close(e.rect))
        .filter_map(|e| e.text.clone())
        .collect();
    assert!(
        inside
            .iter()
            .any(|t| t.contains("Rent") || t.contains("100") || t.contains("25")),
        "the middle says {inside:?}"
    );
    let after = pixels(&mut rt);
    let changed = |at: (f32, f32)| {
        let around = (-14_i8..=14).flat_map(|dx| {
            (-14_i8..=14).map(move |dy| (at.0 + f32::from(dx), at.1 + f32::from(dy)))
        });
        around
            .filter(|p| p.0 >= 0.0 && p.1 >= 0.0)
            .any(|p| apart(before.at(p), after.at(p)) > 8)
    };
    assert!(changed(line), "the line in the list looks as before");
    let beside = (-9_i8..=9).any(|step| {
        changed(ring.at(45.0 + f32::from(step) * 5.0))
            || changed(ring.at(225.0 + f32::from(step) * 5.0))
    });
    assert!(beside, "the ring looks as before");
}

/// `PTC-016`: with a finger each line of the list is at least 44 points high.
#[test]
fn ptc016_lines_have_room_for_a_finger() {
    let rt = Desk::parts(&COSTS).touched().open();
    let (rent, food) = (place_of(&rt, "Rent"), place_of(&rt, "Food"));
    assert!(
        food.1 - rent.1 >= 43.9,
        "the lines are {} points apart",
        food.1 - rent.1
    );
}

/// `PTC-017`: a part keeps its color when the host replaces the parts.
#[test]
fn ptc017_a_part_keeps_its_color() {
    let mut rt = Desk::parts(&[("a", "Ada", 50.0), ("b", "Bob", 30.0), ("c", "Cid", 27.0)]).open();
    // The sum is 107 before and after, so the ring stays where it is.
    let ring = ring(&mut rt, "107");
    let before = pixels(&mut rt);
    donut_mut(&mut rt.state)
        .set_parts(shares(&[
            ("c", "Cid", 60.0),
            ("a", "Ada", 30.0),
            ("b", "Bob", 17.0),
        ]))
        .unwrap();
    settle(&mut rt);
    let after = pixels(&mut rt);
    // Middles in degrees, 360 / 107 for each unit: Ada 25 and 60 + 15 = 75, Bob 50 + 15 = 65 and 98.5, Cid 93.5 and 30.
    for (old, new) in [(25.0, 75.0), (65.0, 98.5), (93.5, 30.0)] {
        let (old, new) = (
            before.at(ring.at(old * 360.0 / 107.0)),
            after.at(ring.at(new * 360.0 / 107.0)),
        );
        assert!(apart(old, new) <= 6, "{old:?} became {new:?}");
    }
}

// --- Connected points ---

/// `PTC-020`: one line from the lowest to the highest point of each category, below the points.
#[test]
fn ptc020_a_line_connects_the_points_of_a_category() {
    let spec = named(&["A", "B"])
        .series(series("low", Mark::Points, all(&[10.0, 40.0])))
        .series(series("mid", Mark::Points, all(&[20.0, 30.0])))
        .series(series("top", Mark::Points, run(&[Some(50.0), None])))
        .connected();
    assert!(spec.is_connected());
    let rt = Desk::spec(spec).open();
    let plot = plot(&rt);
    let shapes = plot.scene().primitives();
    let first_sign = shapes
        .iter()
        .position(|s| matches!(s, Primitive::Marker { .. }))
        .unwrap();
    for (category, low, high) in [(0.0, 10.0, 50.0), (1.0, 30.0, 40.0)] {
        let drawn = signs(plot);
        let x = drawn
            .iter()
            .map(|s| s.1[0])
            .find(|x| (*x < plot.scene().size().0 / 2.0) == (category == 0.0))
            .unwrap();
        let joins = |from: [f32; 2], to: [f32; 2]| {
            let (up, down) = (f64::from(from[1].min(to[1])), f64::from(from[1].max(to[1])));
            (from[0] - x).abs() < 1.0
                && (to[0] - x).abs() < 1.0
                && (up - y_at(plot, high)).abs() < 1.5
                && (down - y_at(plot, low)).abs() < 1.5
        };
        let line = shapes.iter().position(|s| match s {
            Primitive::Segment { from, to, .. } => joins(*from, *to),
            Primitive::Polyline { points, .. } => joins(points[0], points[points.len() - 1]),
            Primitive::Rect { rect, .. } => joins([x, rect[1]], [x, rect[1] + rect[3]]),
            _ => false,
        });
        assert!(
            line.is_some_and(|at| at < first_sign),
            "no line from {low} to {high} below the points: {shapes:?}"
        );
    }
}

/// `PTC-020`: only categories with nothing but points can be connected.
#[test]
fn ptc020_other_charts_cannot_be_connected() {
    let points = || series("a", Mark::Points, all(&[1.0, 2.0]));
    assert_eq!(
        code(ChartState::new(
            "c",
            named(&["A", "B"]).series(points()).connected()
        )),
        "no error"
    );
    assert_eq!(
        code(ChartState::new(
            "c",
            numbered().series(points()).connected()
        )),
        "invalid_domain"
    );
    let with_bars = named(&["A", "B"])
        .series(points())
        .series(series("b", Mark::Bars, all(&[1.0, 2.0])))
        .connected();
    assert_eq!(code(ChartState::new("c", with_bars)), "invalid_domain");
}

// --- Slope chart ---

fn change(key: &str, before: f64, after: f64) -> Change {
    Change::new(id(key), crate::desk::title_of(key), before, after)
}

fn slopes(changes: Vec<Change>) -> Desk {
    let times = ["2020".to_owned(), "2024".to_owned()];
    Desk::new(Shown::Slope(Box::new(
        SlopeState::new("c", "Cities", times, changes).unwrap(),
    )))
}

fn cities() -> Vec<Change> {
    vec![
        change("kiel", 62.0, 81.0),
        change("ulm", 90.0, 21.0),
        change("bonn", 11.0, 51.0),
    ]
}

fn line(s: &Desk) -> Option<&str> {
    slope(s)
        .current()
        .map(rune_kit_extended::model::base::Id::as_str)
}

/// The middles of the labels with this text, those at the left first.
fn labels(rt: &Runtime<Desk>, text: &str) -> Vec<(f32, f32)> {
    let all = rt
        .elements()
        .into_iter()
        .filter(|e| e.text.as_deref().is_some_and(|t| t.contains(text)));
    let mut all: Vec<_> = all
        .map(|e| (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0))
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all
}

/// `PTC-030`, J2: every line goes from the first to the second value on one scale, under the names of both times.
#[test]
fn ptc030_lines_go_between_two_times_on_one_scale() {
    let mut rt = slopes(cities()).open();
    let (left, right) = (labels(&rt, "2020")[0], labels(&rt, "2024")[0]);
    assert!(left.0 < right.0 && (left.1 - right.1).abs() < 2.0);
    // Values 62 and 90 at the left, 81 and 21 at the right: one scale for all four places.
    let at = |text: &str| labels(&rt, text)[0];
    let (a, b, c, d) = (at("62"), at("90"), at("81"), at("21"));
    assert!(a.0 < b.0 + 60.0 && a.0 < c.0 && b.0 < d.0);
    assert!(
        a.1 > left.1 && b.1 > left.1,
        "the values stand under the times"
    );
    let unit = f64::from(a.1 - b.1) / (90.0 - 62.0);
    near(f64::from(c.1 - b.1), unit * (90.0 - 81.0), 2.5);
    near(f64::from(d.1 - b.1), unit * (90.0 - 21.0), 2.5);
    // Half of the way the line of Kiel is at (62 + 81) / 2 = 71.5, and nothing is at 40, where no line passes.
    let middle = f32::midpoint(left.0, right.0);
    let drawn = pixels(&mut rt);
    let ground = drawn.at((middle, b.1 + small(unit * (90.0 - 41.0))));
    let on_line = (-3_i8..=3).map(|d| drawn.at((middle, b.1 + small(unit * 18.5) + f32::from(d))));
    assert!(
        on_line
            .max_by_key(|c| apart(*c, ground))
            .is_some_and(|c| apart(c, ground) > 30),
        "no line at 71.5"
    );
}

/// `PTC-031`, J2: a line says its name, both values and the difference with its sign.
#[test]
fn ptc031_a_line_says_the_difference_with_its_sign() {
    let mut rt = slopes(cities()).open();
    reach(&mut rt, |s| slope(s).current().is_some());
    let at_kiel = everything(&mut rt);
    assert_eq!(line(&rt.state), Some("kiel"));
    assert!(at_kiel.contains("+19"), "{at_kiel}");
    heard(&mut rt);
    press(&mut rt, Key::End);
    assert_eq!(line(&rt.state), Some("ulm"));
    let said = heard(&mut rt);
    // 21 - 90 = -69, with a minus sign or a hyphen.
    for part in ["Ulm", "90", "21"] {
        assert!(said.contains(part), "{part} is not in {said}");
    }
    assert!(
        said.contains("\u{2212}69") || said.contains("-69"),
        "{said}"
    );
    // The pointer on the line of Kiel, half of the way.
    let (left, right) = (labels(&rt, "2020")[0], labels(&rt, "2024")[0]);
    let (from, to) = (labels(&rt, "62")[0], labels(&rt, "81")[0]);
    press(&mut rt, Key::Escape);
    crate::desk::hover(
        &mut rt,
        (f32::midpoint(left.0, right.0), f32::midpoint(from.1, to.1)),
    );
    assert!(
        everything(&mut rt).contains("+19"),
        "the pointer on the line says the difference"
    );
}

/// `PTC-032`: marked lines have colors, all others are gray.
#[test]
fn ptc032_only_marked_lines_have_a_color() {
    let level = |key: &str, value: f64| change(key, value, value);
    let changes = vec![
        level("aa", 15.0).marked(),
        level("bb", 35.0),
        level("cc", 55.0).marked(),
        level("dd", 75.0),
    ];
    assert!(changes[0].marked && !changes[1].marked);
    let mut rt = slopes(changes).open();
    let (left, right) = (labels(&rt, "2020")[0], labels(&rt, "2024")[0]);
    let drawn = pixels(&mut rt);
    let mut colors = Vec::new();
    for (value, marked) in [("15", true), ("35", false), ("55", true), ("75", false)] {
        let y = labels(&rt, value)[0].1;
        let color = drawn.most_colorful((f32::midpoint(left.0, right.0), y), 12);
        assert_eq!(colorful(color) > 70, marked, "{value} has {color:?}");
        colors.push(color);
    }
    assert!(
        apart(colors[0], colors[2]) > 60,
        "two marked lines look alike: {colors:?}"
    );
}

/// `PTC-032`: of six marked lines five have the look of series, with patterns, and the sixth is gray.
///
/// The shapes at the ends are not compared, because the contract does not say where they stand.
#[test]
fn ptc032_five_marked_lines_look_like_series() {
    let values = [15.0, 30.0, 45.0, 60.0, 75.0, 90.0];
    let changes = values
        .iter()
        .zip(["aa", "bb", "cc", "dd", "ee", "ff"])
        .map(|(value, key)| change(key, *value, *value).marked());
    let mut rt = slopes(changes.collect()).sized(800.0, 700.0).open();
    let (left, right) = (labels(&rt, "2020")[0].0, labels(&rt, "2024")[0].0);
    let drawn = pixels(&mut rt);
    let colored = |x: f32, y: f32| colorful(drawn.most_colorful((x, y), 6)) > 70;
    let middle = f32::midpoint(left, right);
    let heights: Vec<_> = values
        .iter()
        .map(|value| labels(&rt, &value.to_string())[0].1)
        .collect();
    let with_color: Vec<_> = heights
        .iter()
        .filter(|y| (-6_i8..=6).any(|dx| colored(middle + f32::from(dx), **y)))
        .collect();
    assert_eq!(with_color.len(), 5, "lines with a color at {with_color:?}");
    // How much of the middle half of each line is drawn: a dashed line has gaps.
    let quarter = (right - left) / 4.0;
    let steps = || {
        (0_u16..)
            .map(f32::from)
            .take_while(|x| *x < 2.0 * quarter)
            .map(|x| left + quarter + x)
    };
    let drawn_part: Vec<_> = with_color
        .iter()
        .map(|y| {
            let on =
                |x: &f32| (-6_i8..=6).any(|dy| colorful(drawn.at((*x, **y + f32::from(dy)))) > 50);
            steps().filter(on).count() * 100 / steps().count()
        })
        .collect();
    let (least, most) = (drawn_part.iter().min(), drawn_part.iter().max());
    assert!(
        most.unwrap() - least.unwrap() > 10,
        "all lines have one pattern, drawn in percent: {drawn_part:?}"
    );
}

/// `PTC-033`: names and values stand at both ends, and a long name is shortened.
#[test]
fn ptc033_names_stand_at_both_ends() {
    let long =
        "A city with a name that is much too long to stand beside the end of a line in a chart";
    let mut changes = cities();
    changes.push(Change::new(id("long"), long, 40.0, 70.0));
    let mut rt = slopes(changes).open();
    let middle = f32::midpoint(labels(&rt, "2020")[0].0, labels(&rt, "2024")[0].0);
    for text in ["Kiel", "Ulm", "Bonn", "A city"] {
        let found = labels(&rt, text);
        assert!(
            found.iter().any(|l| l.0 < middle) && found.iter().any(|l| l.0 > middle),
            "{text} is at {found:?}"
        );
    }
    assert!(
        labels(&rt, "62").iter().any(|l| l.0 < middle)
            && labels(&rt, "81").iter().any(|l| l.0 > middle)
    );
    let cut = rt
        .elements()
        .into_iter()
        .filter(|e| e.text.as_deref().is_some_and(|t| t.starts_with("A city")));
    assert!(
        cut.into_iter()
            .all(|e| e.text_cut || e.text.unwrap().contains('…')),
        "the long name is not shortened"
    );
    nothing_leaves(&rt);
    press(&mut rt, Key::Tab);
}

/// `PTC-034`: labels move apart; where not all have room, the current and the marked ones come first.
#[test]
fn ptc034_labels_never_cover_each_other() {
    let close = vec![
        change("aa", 50.0, 50.0),
        change("bb", 50.1, 50.1),
        change("cc", 50.2, 50.2),
        change("dd", 90.0, 10.0),
    ];
    let rt = slopes(close).open();
    no_text_on_text(&rt);
    for name in ["Aa", "Bb", "Cc", "Dd"] {
        assert!(!labels(&rt, name).is_empty(), "{name} has room");
    }

    let many: Vec<_> = (0_u8..60)
        .map(|at| {
            let one = Change::new(
                id(&format!("n{at}")),
                format!("City{at:02}"),
                50.0 + f64::from(at) * 0.01,
                50.0 + f64::from(at) * 0.01,
            );
            if at == 31 { one.marked() } else { one }
        })
        .chain([change("edge", 0.0, 100.0)])
        .collect();
    let mut rt = slopes(many).sized(700.0, 300.0).open();
    no_text_on_text(&rt);
    assert!(labels(&rt, "City").len() < 120, "not all have room");
    assert!(
        !labels(&rt, "City31").is_empty(),
        "the marked line has its name"
    );
    reach(&mut rt, |s| slope(s).current().is_some());
    for _ in 0..20 {
        press(&mut rt, Key::Down);
    }
    let now = slope(&rt.state)
        .changes()
        .iter()
        .find(|c| Some(&c.id) == slope(&rt.state).current())
        .unwrap()
        .title
        .clone();
    assert!(
        labels(&rt, &now).len() >= 2,
        "the current line {now} has its name at both ends"
    );
    assert!(!labels(&rt, "City31").is_empty());
    no_text_on_text(&rt);
}

/// `PTC-035`: the keys go from the highest to the lowest second value.
#[test]
fn ptc035_keys_follow_the_second_values() {
    let mut rt = slopes(cities()).open();
    reach(&mut rt, |s| slope(s).current().is_some());
    let mut order = vec![line(&rt.state).unwrap().to_owned()];
    for _ in 0..2 {
        press(&mut rt, Key::Down);
        order.push(line(&rt.state).unwrap().to_owned());
    }
    // 81, 51 and 21.
    assert_eq!(order, ["kiel", "bonn", "ulm"]);
}

// --- Both components ---

/// `PTC-040`, J1: the keys of the donut.
#[test]
fn ptc040_the_donut_by_keyboard() {
    let mut rt = Desk::parts(&COSTS).open();
    one_tab_stop(&rt);
    reach(&mut rt, chosen);
    assert_eq!(current(&rt).as_deref(), Some("rent"));
    press(&mut rt, Key::Right);
    assert_eq!(current(&rt).as_deref(), Some("food"));
    press(&mut rt, Key::Left);
    assert_eq!(current(&rt).as_deref(), Some("rent"));
    press(&mut rt, Key::End);
    assert_eq!(current(&rt).as_deref(), Some("pay"));
    rt.state.donut.clear();
    press(&mut rt, Key::Enter);
    assert!(
        matches!(rt.state.donut.as_slice(), [DonutEvent::Activated(Some(part))] if part.as_str() == "pay"),
        "{:?}",
        rt.state.donut
    );
    press(&mut rt, Key::Escape);
    assert_eq!((current(&rt), rt.state.escaped), (None, 0));
    press(&mut rt, Key::Escape);
    assert_eq!(
        rt.state.escaped, 1,
        "Escape without a current part reaches what is around"
    );
    rt.state.donut.clear();
    press(&mut rt, key("t"));
    assert!(donut(&rt.state).shows_table());
    push_button(&mut rt, &Messages::default().chart_table);
    assert!(!donut(&rt.state).shows_table());
    assert!(
        matches!(
            rt.state.donut.as_slice(),
            [
                DonutEvent::TableToggled(true),
                DonutEvent::TableToggled(false)
            ]
        ),
        "{:?}",
        rt.state.donut
    );
}

/// `PTC-040`: the keys of the slope chart.
#[test]
fn ptc040_the_slope_chart_by_keyboard() {
    let mut rt = slopes(cities()).open();
    one_tab_stop(&rt);
    reach(&mut rt, |s| slope(s).current().is_some());
    press(&mut rt, Key::End);
    assert_eq!(line(&rt.state), Some("ulm"));
    press(&mut rt, Key::Up);
    assert_eq!(line(&rt.state), Some("bonn"));
    rt.state.slope.clear();
    press(&mut rt, Key::Enter);
    assert!(
        matches!(rt.state.slope.as_slice(), [SlopeEvent::Activated(city)] if city.as_str() == "bonn"),
        "{:?}",
        rt.state.slope
    );
    press(&mut rt, Key::Escape);
    assert_eq!((line(&rt.state), rt.state.escaped), (None, 0));
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.escaped, 1);
    rt.state.slope.clear();
    press(&mut rt, key("t"));
    assert!(slope(&rt.state).shows_table());
    push_button(&mut rt, &Messages::default().chart_table);
    assert!(!slope(&rt.state).shows_table());
    assert!(matches!(
        rt.state.slope.as_slice(),
        [
            SlopeEvent::TableToggled(true),
            SlopeEvent::TableToggled(false)
        ]
    ));
    slope_mut(&mut rt.state)
        .set_changes(vec![change("rom", 1.0, 2.0)])
        .unwrap();
    assert_eq!(slope(&rt.state).changes().len(), 1);
}

/// `PTC-041`: both describe themselves and announce the current item, with the texts and colors of the kit.
#[test]
fn ptc041_texts_and_colors_come_from_the_kit() {
    let mut rt = Desk::parts(&COSTS).open();
    let said = described(&mut rt, "Costs");
    assert!(
        said.contains(&fixed(&ChartMessages::default().donut_summary)) && said.contains("400"),
        "{said}"
    );
    reach(&mut rt, chosen);
    let next = press_and_hear(&mut rt, Key::Right);
    assert!(next.contains("Food") && next.contains("101"), "{next}");

    let mut desk = Desk::parts(&COSTS);
    desk.german = true;
    let mut series = Kit::neutral(false).ext::<ChartTokens>().into_owned();
    series.series[0] = hex("#ff00ff").unwrap();
    desk.tokens = Some(series.clone());
    let mut rt = desk.open();
    assert!(described(&mut rt, "Costs").contains(&fixed(&ChartMessages::german().donut_summary)));
    assert!(
        pixels(&mut rt).count([255, 0, 255]) > 50,
        "the ring has the color of the tokens"
    );

    let mut desk = slopes(vec![
        change("kiel", 62.0, 62.0).marked(),
        change("ulm", 90.0, 21.0),
    ]);
    desk.german = true;
    desk.tokens = Some(series);
    let mut rt = desk.open();
    let said = described(&mut rt, "Cities");
    assert!(
        said.contains(&fixed(&ChartMessages::german().slope_summary)),
        "{said}"
    );
    assert!(
        pixels(&mut rt).count([255, 0, 255]) > 20,
        "the marked line has the color of the tokens"
    );
    reach(&mut rt, |s| slope(s).current().is_some());
    let next = press_and_hear(&mut rt, Key::End);
    assert!(
        next.contains("Ulm") && next.contains("90") && next.contains("21"),
        "{next}"
    );
}

/// `PTC-042`, `PTC-014`: nothing leaves the chart at 390 points and in any width from 20 to 1400.
#[test]
fn ptc042_nothing_leaves_the_chart() {
    for (width, height) in [
        (20.0, 300.0),
        (60.0, 300.0),
        (150.0, 200.0),
        (390.0, 600.0),
        (390.0, 300.0),
        (800.0, 300.0),
        (1400.0, 500.0),
    ] {
        nothing_leaves(&Desk::parts(&seven()).sized(width, height).open());
    }
    let rt = slopes(cities()).sized(390.0, 500.0).open();
    nothing_leaves(&rt);
    no_text_on_text(&rt);
}

/// `PTC-050`: 1000 parts and 200 lines are accepted, one more is refused.
#[test]
fn ptc050_the_limits() {
    let parts = |count: u16| {
        (0..count)
            .map(|at| SharePart::new(id(&format!("p{at}")), "Part", 1.0))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        limit(DonutState::new("c", "Costs", parts(1000))),
        "no error"
    );
    assert_eq!(
        limit(DonutState::new("c", "Costs", parts(1001))),
        "donut.parts"
    );
    let lines = |count: u16| {
        (0..count)
            .map(|at| Change::new(id(&format!("l{at}")), "Line", 1.0, 2.0))
            .collect::<Vec<_>>()
    };
    let times = || ["A".to_owned(), "B".to_owned()];
    assert_eq!(
        limit(SlopeState::new("c", "Lines", times(), lines(200))),
        "no error"
    );
    assert_eq!(
        limit(SlopeState::new("c", "Lines", times(), lines(201))),
        "slope.lines"
    );
}

/// J1: a lead goes through the parts with the arrow keys and opens the table for the small ones.
#[test]
fn ptc_j1_costs() {
    let mut rt = Desk::parts(&seven()).open();
    reach(&mut rt, chosen);
    let first = current(&rt);
    let heard = press_and_hear(&mut rt, Key::Right);
    assert!(
        heard.contains("Cid") && heard.contains("200"),
        "the largest parts come in the order of the host: {heard}"
    );
    assert_ne!(first, current(&rt));
    press(&mut rt, key("t"));
    let table = everything(&mut rt);
    assert!(
        table.contains("Gus") && table.contains("11") && table.contains("Zed"),
        "{table}"
    );
}

/// J3: a person compares projects by effort, gain and budget.
#[test]
fn ptc_j3_projects() {
    let mut rt = Desk::spec(bubbles(&[(3.0, Some(40.0), 90.0), (5.0, Some(20.0), 10.0)])).open();
    let plot = plot(&rt);
    let drawn = signs(plot);
    near(f64::from(drawn[0].1[0]), x_at(plot, 3.0), 1.0);
    near(f64::from(drawn[0].1[1]), y_at(plot, 40.0), 1.0);
    assert!(matches!(
        drawn[0].0,
        PaintRole::Series(_) | PaintRole::Area(_)
    ));
    reach(&mut rt, has_current);
    let heard = press_and_hear(&mut rt, Key::Right);
    assert!(
        heard.contains('5') && heard.contains("20") && heard.contains("10"),
        "{heard}"
    );
}
