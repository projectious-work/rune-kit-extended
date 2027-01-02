//! `band-charts@v1` (`BND`).

use rune_kit_extended::model::chart::{BandSample, ChartSpec, Mark, Series};
use rune_kit_extended::model::plot::{PaintRole, PlotState, Primitive};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::charts::ChartState;

use crate::desk::{
    Desk, activated, all, apart, bars, chart, chart_mut, code, everything, filled_at, fills,
    has_current, height_at, id, in_window, key, lines, middle, named, near, numbered, pairs,
    pixels, plot, press_and_hear, reach, run, series, small, title_of, tooltip, x_at, y_at,
};
use crate::support::{press, settle};

fn band(key: &str, ranges: &[Option<(f64, f64)>]) -> Series {
    let places = (0_u32..).map(f64::from);
    let samples: Vec<_> = places
        .zip(ranges)
        .map(|(x, range)| BandSample { x, range: *range })
        .collect();
    Series::band(id(key), title_of(key), &samples)
}

fn forecast() -> ChartSpec {
    let ranges = [
        Some((10.0, 30.0)),
        Some((20.0, 50.0)),
        None,
        Some((15.0, 45.0)),
        Some((25.0, 35.0)),
    ];
    numbered().series(band("range", &ranges))
}

/// How far a filled area reaches at this value of x, in values of y from low to high.
fn reaches(plot: &PlotState, x: f64) -> Vec<(f64, f64)> {
    // Values from heights: 0 and 10 give the scale.
    let (zero, ten) = (y_at(plot, 0.0), y_at(plot, 10.0));
    let value = |y: f64| (y - zero) / (ten - zero) * 10.0;
    filled_at(plot, x_at(plot, x))
        .into_iter()
        .map(|[top, low]| (value(low), value(top)))
        .collect()
}

/// `BND-001`, J1: the area lies between both values, with a line at both edges.
#[test]
fn bnd001_a_band_fills_between_its_edges() {
    let rt = Desk::spec(forecast()).open();
    let plot = plot(&rt);
    // Half of the way from 0 to 1: (10 + 20) / 2 = 15 and (30 + 50) / 2 = 40.
    for (x, low, high) in [(0.1, 11.0, 32.0), (0.5, 15.0, 40.0), (3.5, 20.0, 40.0)] {
        let found = reaches(plot, x);
        assert_eq!(found.len(), 1, "{found:?}");
        near(found[0].0, low, 0.5);
        near(found[0].1, high, 0.5);
        let edges: Vec<f64> = lines(plot)
            .iter()
            .filter_map(|(_, line)| height_at(line, x_at(plot, x)))
            .collect();
        for value in [low, high] {
            assert!(
                edges.iter().any(|y| (y - y_at(plot, value)).abs() < 1.5),
                "no line at {value}: {edges:?}"
            );
        }
    }
}

/// `BND-001`: every range can be read by keyboard and in the table.
#[test]
fn bnd001_both_values_are_said() {
    let mut rt = Desk::spec(forecast()).open();
    reach(&mut rt, has_current);
    for (at, (low, high)) in [
        (0, ("10", "30")),
        (1, ("20", "50")),
        (3, ("15", "45")),
        (4, ("25", "35")),
    ] {
        assert_eq!(activated(&mut rt), ("range".to_owned(), at));
        let said = tooltip(&rt);
        assert!(said.contains(low) && said.contains(high), "{said}");
        let heard = press_and_hear(&mut rt, Key::Right);
        assert!(at == 4 || !heard.is_empty());
    }
    press(&mut rt, key("t"));
    let table = everything(&mut rt);
    for value in ["10", "30", "20", "50", "15", "45", "25", "35"] {
        assert!(
            table.contains(value),
            "{value} is not in the table: {table}"
        );
    }
}

/// `BND-002`: a sample without a range leaves a gap.
#[test]
fn bnd002_a_missing_range_leaves_a_gap() {
    let rt = Desk::spec(forecast()).open();
    let plot = plot(&rt);
    for x in [1.2, 1.9, 2.0, 2.1, 2.8] {
        assert!(filled_at(plot, x_at(plot, x)).is_empty(), "an area at {x}");
        assert!(
            lines(plot)
                .iter()
                .all(|(_, line)| height_at(line, x_at(plot, x)).is_none()),
            "a line at {x}"
        );
    }
}

/// `BND-003`: ranges that are not finite or the wrong way round are refused.
#[test]
fn bnd003_bad_ranges_are_refused() {
    for range in [
        (f64::NAN, 1.0),
        (1.0, f64::INFINITY),
        (f64::NEG_INFINITY, 1.0),
        (2.0, 1.0),
    ] {
        let refused = ChartState::new(
            "c",
            numbered().series(band("range", &[Some((1.0, 2.0)), Some(range)])),
        );
        assert_ne!(code(refused), "no error", "{range:?}");
        let with_errors = series("a", Mark::Bars, all(&[1.0])).errors([Some(range)]);
        assert_ne!(
            code(ChartState::new("c", named(&["A"]).series(with_errors))),
            "no error",
            "{range:?}"
        );
    }
    assert_eq!(
        code(ChartState::new(
            "c",
            numbered().series(band("range", &[Some((2.0, 2.0))]))
        )),
        "no error"
    );
}

fn role_of_line(plot: &PlotState, value: f64, x: f64) -> PaintRole {
    let at = |line: &[[f32; 2]]| {
        height_at(line, x_at(plot, x)).is_some_and(|y| (y - y_at(plot, value)).abs() < 1.0)
    };
    lines(plot)
        .into_iter()
        .find(|(_, line)| at(line))
        .map(|(role, _)| role)
        .unwrap()
}

/// `BND-004`: a series takes the color of another one, and bad ones give their errors.
#[test]
fn bnd004_a_series_has_the_color_of_another() {
    let like = |of: &str| {
        numbered()
            .series(series("other", Mark::Line, all(&[1.0, 1.0])))
            .series(series("orders", Mark::Line, all(&[5.0, 5.0])))
            .series(series("plan", Mark::Line, all(&[9.0, 9.0])).colored_like(id(of)))
    };
    let rt = Desk::spec(like("orders")).open();
    let plot = plot(&rt);
    let (other, orders, plan) = (
        role_of_line(plot, 1.0, 0.5),
        role_of_line(plot, 5.0, 0.5),
        role_of_line(plot, 9.0, 0.5),
    );
    assert_eq!(orders, plan);
    assert_ne!(other, orders);

    assert_eq!(code(ChartState::new("c", like("nothing"))), "unknown_id");
    assert_eq!(code(ChartState::new("c", like("plan"))), "invalid_domain");
    let chain = like("orders")
        .series(series("last", Mark::Line, all(&[3.0, 3.0])).colored_like(id("plan")));
    assert_eq!(code(ChartState::new("c", chain)), "invalid_domain");
    let bars = |mark, of: &str| {
        named(&["A"])
            .series(series("one", mark, all(&[1.0])))
            .series(series("two", Mark::Bars, all(&[1.0])).colored_like(id(of)))
    };
    assert_eq!(
        code(ChartState::new("c", bars(Mark::Points, "one"))),
        "invalid_domain"
    );
}

/// `BND-005`: two deviations around the mean of each four values, as computed by hand.
///
/// The contract does not say whether the sum is divided by the count or by one less. The likely
/// reading is the count, as the values of the window are all that the band is about.
#[test]
fn bnd005_the_deviation_band_as_computed_by_hand() {
    let of = series("price", Mark::Line, all(&[2.0, 4.0, 4.0, 6.0, 10.0]));
    let band = Series::deviation(id("band"), "Band", &of, 4, 2.0).unwrap();
    let samples = band.samples.len();
    assert!(samples == 5 || samples == 2, "{samples} samples");
    let ranges: Vec<_> = (0..samples).filter_map(|at| band.range(at)).collect();
    // 2, 4, 4, 6: mean 4, squares 4 + 0 + 0 + 4 = 8, 8 / 4 = 2, root 1.414213562, twice 2.828427125.
    // 4, 4, 6, 10: mean 6, squares 4 + 4 + 0 + 16 = 24, 24 / 4 = 6, root 2.449489743, twice 4.898979486.
    let expected = [
        (1.171_572_875, 6.828_427_125),
        (1.101_020_514, 10.898_979_486),
    ];
    assert_eq!(
        ranges.len(),
        2,
        "the band begins with the fourth value: {ranges:?}"
    );
    for (found, by_hand) in ranges.iter().zip(expected) {
        near(found.0, by_hand.0, 1e-6);
        near(found.1, by_hand.1, 1e-6);
    }
    let first = (0..samples).find(|at| band.range(*at).is_some()).unwrap();
    near(band.samples.get(first).unwrap().x, 3.0, 1e-9);
}

fn against_plan() -> ChartSpec {
    // Revenue 10, 30, 10 and plan 20, 20, 20: the lines cross at 0.5 and 1.5.
    numbered()
        .series(series("revenue", Mark::Line, all(&[10.0, 30.0, 10.0])))
        .series(series("plan", Mark::Line, all(&[20.0, 20.0, 20.0])))
        .difference(id("revenue"), id("plan"))
}

fn roles_at(plot: &PlotState, x: f64) -> Vec<PaintRole> {
    let at = x_at(plot, x);
    let wide = |(upper, lower): &crate::desk::Edges| {
        height_at(upper, at)
            .zip(height_at(lower, at))
            .is_some_and(|(a, b)| (a - b).abs() > 0.2)
    };
    fills(plot)
        .into_iter()
        .filter(|(_, edges)| wide(edges))
        .map(|(role, _)| role)
        .collect()
}

/// `BND-010`, J2: one color above and another one below, which change exactly where the lines cross.
#[test]
fn bnd010_the_color_changes_where_the_lines_cross() {
    let rt = Desk::spec(against_plan()).open();
    let plot = plot(&rt);
    let (below, above) = (roles_at(plot, 0.2), roles_at(plot, 1.0));
    assert_eq!((below.len(), above.len()), (1, 1));
    assert_ne!(below, above);
    for (x, role) in [
        (0.48, &below),
        (0.52, &above),
        (1.48, &above),
        (1.52, &below),
        (1.9, &below),
    ] {
        assert_eq!(&roles_at(plot, x), role, "at {x}");
    }
    let found = reaches(plot, 1.0);
    near(found[0].0, 20.0, 0.5);
    near(found[0].1, 30.0, 0.5);
    let spec = against_plan();
    let both = spec.compared().unwrap();
    assert_eq!((both.of.as_str(), both.to.as_str()), ("revenue", "plan"));
}

/// `BND-010`, J2: the tooltip says by how much the lines differ.
#[test]
fn bnd_j2_reads_by_how_much() {
    let spec = numbered()
        .series(series("revenue", Mark::Line, all(&[13.0, 37.0])))
        .series(series("plan", Mark::Line, all(&[20.0, 20.0])))
        .difference(id("revenue"), id("plan"));
    let mut rt = Desk::spec(spec).open();
    reach(&mut rt, has_current);
    press(&mut rt, Key::Right);
    // 37 - 20 = 17.
    let said = everything(&mut rt);
    assert!(said.contains("17"), "{said}");
}

/// `BND-011`: no area where a line is missing, and none when one of them is hidden.
#[test]
fn bnd011_a_missing_or_hidden_line_has_no_difference() {
    let spec = numbered()
        .series(series(
            "revenue",
            Mark::Line,
            run(&[Some(10.0), Some(12.0), None, Some(14.0), Some(11.0)]),
        ))
        .series(series("plan", Mark::Line, all(&[20.0; 5])))
        .difference(id("revenue"), id("plan"));
    let mut rt = Desk::spec(spec).open();
    for (x, areas) in [(0.5, 1), (1.5, 0), (2.0, 0), (2.5, 0), (3.5, 1)] {
        assert_eq!(roles_at(plot(&rt), x).len(), areas, "at {x}");
    }
    for hidden in ["revenue", "plan"] {
        chart_mut(&mut rt.state).set_shown(&id(hidden), false);
        settle(&mut rt);
        assert!(roles_at(plot(&rt), 0.5).is_empty(), "{hidden} is hidden");
        chart_mut(&mut rt.state).set_shown(&id(hidden), true);
        settle(&mut rt);
        assert_eq!(roles_at(plot(&rt), 0.5).len(), 1);
    }
}

/// `BND-012`: only two lines with values at the same places have a difference.
#[test]
fn bnd012_other_series_have_no_difference() {
    let of = |second: Series, to: &str| {
        let first = series("a", Mark::Line, all(&[1.0, 2.0]));
        code(ChartState::new(
            "c",
            numbered()
                .series(first)
                .series(second)
                .difference(id("a"), id(to)),
        ))
    };
    assert_eq!(
        of(series("b", Mark::Line, all(&[2.0, 1.0])), "b"),
        "no error"
    );
    assert_ne!(
        of(series("b", Mark::Points, all(&[2.0, 1.0])), "b"),
        "no error"
    );
    assert_ne!(
        of(
            series("b", Mark::Line, pairs(&[(0.0, 2.0), (1.5, 1.0)])),
            "b"
        ),
        "no error"
    );
    assert_ne!(
        of(series("b", Mark::Line, all(&[2.0, 1.0, 3.0])), "b"),
        "no error"
    );
    assert_ne!(
        of(series("b", Mark::Line, all(&[2.0, 1.0])), "nothing"),
        "no error"
    );
}

fn versions() -> ChartSpec {
    let values = series("time", Mark::Bars, all(&[40.0, 50.0, 20.0]));
    named(&["Old", "New", "Other"]).series(values.errors([
        Some((31.0, 77.0)),
        Some((42.0, 58.0)),
        None,
    ]))
}

/// A straight line from one place to another.
type Stroke = [[f32; 2]; 2];

/// The lines that stand upright at this place along x, as top and bottom, and the short ones across.
fn strokes(plot: &PlotState) -> (Vec<Stroke>, Vec<Stroke>) {
    let mut all = Vec::new();
    for shape in plot.scene().primitives() {
        match shape {
            Primitive::Segment { from, to, .. } => all.push([*from, *to]),
            Primitive::Polyline { points, .. } => {
                all.extend(points.windows(2).map(|p| [p[0], p[1]]))
            }
            Primitive::Rect {
                rect: [x, y, w, h], ..
            } if *w <= 4.0 && h > w => all.push([[x + w / 2.0, *y], [x + w / 2.0, y + h]]),
            Primitive::Rect {
                rect: [x, y, w, h], ..
            } if *h <= 4.0 => all.push([[*x, y + h / 2.0], [x + w, y + h / 2.0]]),
            _ => {}
        }
    }
    all.into_iter()
        .partition(|[a, b]| (a[0] - b[0]).abs() < 0.1)
}

/// `BND-020`, J3: a line from the lowest to the highest value with short ends, inside the axis.
#[test]
fn bnd020_an_error_bar_reaches_over_its_range() {
    let rt = Desk::spec(versions()).open();
    let plot = plot(&rt);
    let (upright, across) = strokes(plot);
    let bars = &bars(plot)[0];
    for (at, low, high) in [(0, 31.0, 77.0), (1, 42.0, 58.0)] {
        let x = middle(bars[at])[0];
        let (top, bottom) = (y_at(plot, high), y_at(plot, low));
        let found = upright.iter().any(|[a, b]| {
            let (up, down) = (f64::from(a[1].min(b[1])), f64::from(a[1].max(b[1])));
            (a[0] - x).abs() < 1.5 && (up - top).abs() < 2.0 && (down - bottom).abs() < 2.0
        });
        assert!(found, "no line from {low} to {high} at {x}: {upright:?}");
        for y in [top, bottom] {
            let end = across.iter().any(|[a, b]| {
                let (left, right) = (a[0].min(b[0]), a[0].max(b[0]));
                (f64::from(a[1]) - y).abs() < 2.0
                    && left < x
                    && right > x
                    && right - left <= bars[at][2]
            });
            assert!(end, "no short end at {y}: {across:?}");
        }
    }
    let other = middle(bars[2])[0];
    assert!(
        !upright.iter().any(|[a, _]| (a[0] - other).abs() < 1.5),
        "a value without a range has no error bar"
    );
    assert!(y_at(plot, 77.0) >= 0.0, "the axis reaches around the range");
}

/// `BND-020`: the axis reaches around the range on both sides, also below the values and below zero.
#[test]
fn bnd020_the_axis_reaches_below_a_low_value() {
    for mark in [Mark::Bars, Mark::Points] {
        let values = series("time", mark, all(&[40.0, 50.0]));
        let spec = named(&["Old", "New"]).series(values.errors([Some((-35.0, 95.0)), None]));
        let rt = Desk::spec(spec).open();
        let plot = plot(&rt);
        let (top, bottom) = (y_at(plot, 95.0), y_at(plot, -35.0));
        let height = f64::from(plot.scene().size().1);
        assert!(
            top >= 0.0 && bottom <= height,
            "{mark:?}: the range is at {top} to {bottom} of {height}"
        );
    }
}

/// `BND-020`: tooltip and table say the range with the value.
#[test]
fn bnd020_the_range_is_said_with_the_value() {
    let mut rt = Desk::spec(versions()).open();
    reach(&mut rt, has_current);
    let said = tooltip(&rt);
    for value in ["40", "31", "77"] {
        assert!(said.contains(value), "{value} is not in {said}");
    }
    press(&mut rt, key("t"));
    let table = everything(&mut rt);
    for value in ["40", "31", "77", "50", "42", "58", "20"] {
        assert!(
            table.contains(value),
            "{value} is not in the table: {table}"
        );
    }
}

/// `BND-021`: the error bar differs from the bar that it stands on and from the ground, light and dark.
#[test]
fn bnd021_the_error_bar_is_told_apart() {
    for dark in [false, true] {
        let mut desk = Desk::spec(versions());
        desk.dark = dark;
        let mut rt = desk.open();
        let plot = plot(&rt);
        let bar = bars(plot)[0][0];
        let x = middle(bar)[0];
        let (on_bar, above) = (small(y_at(plot, 35.0)), small(y_at(plot, 70.0)));
        let places = [on_bar, above].map(|y| {
            (
                in_window(&rt, [x, y]),
                in_window(&rt, [x + bar[2] * 0.3, y]),
            )
        });
        let drawn = pixels(&mut rt);
        for (on, beside) in places {
            let ground = drawn.at(beside);
            let line = (-2_i8..=2)
                .map(|d| apart(drawn.at((on.0 + f32::from(d), on.1)), ground))
                .max()
                .unwrap();
            assert!(
                line > 90,
                "the error bar is {line} away from what is beside it, dark: {dark}"
            );
        }
    }
}

/// `BND-030`: any numbers are drawn or refused, and never stop the program.
#[test]
fn bnd030_any_numbers_are_drawn_or_refused() {
    let odd = [
        f64::MIN,
        f64::MAX,
        -0.0,
        f64::MIN_POSITIVE,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1.0,
    ];
    for a in odd {
        for b in odd {
            let values = || series("a", Mark::Line, all(&[a, b]));
            let specs = [
                numbered().series(band("range", &[Some((a, b)), None, Some((b, a))])),
                numbered()
                    .series(values())
                    .series(series("b", Mark::Line, all(&[b, a])))
                    .difference(id("a"), id("b")),
                named(&["A", "B"])
                    .series(series("a", Mark::Bars, all(&[a, b])).errors([Some((a, b)), None])),
            ];
            for spec in specs {
                if let Ok(state) = ChartState::new("c", spec) {
                    let rt = Desk::new(crate::desk::Shown::Core(Box::new(state))).open();
                    for shape in chart(&rt.state).plot().scene().primitives() {
                        assert!(
                            !format!("{shape:?}").contains("NaN"),
                            "{shape:?} for {a} and {b}"
                        );
                    }
                }
            }
            if let Ok(made) = Series::deviation(id("d"), "D", &values(), 2, 2.0) {
                let finite = |at| {
                    made.range(at)
                        .is_none_or(|(low, high)| !low.is_nan() && !high.is_nan())
                };
                assert!((0..made.samples.len()).all(finite), "{a} and {b}");
            }
        }
    }
}

/// J1: a planner sees orders and the range of the next weeks in one color.
#[test]
fn bnd_j1_forecast() {
    let orders = series(
        "orders",
        Mark::Line,
        run(&[Some(20.0), Some(24.0), None, None]),
    );
    let likely = band(
        "likely",
        &[
            None,
            Some((24.0, 24.0)),
            Some((18.0, 33.0)),
            Some((12.0, 47.0)),
        ],
    );
    let mut rt = Desk::spec(
        numbered()
            .series(orders)
            .series(likely.colored_like(id("orders"))),
    )
    .open();
    let found = reaches(plot(&rt), 2.5);
    // (18 + 12) / 2 = 15 and (33 + 47) / 2 = 40.
    near(found[0].0, 15.0, 0.7);
    near(found[0].1, 40.0, 0.7);
    reach(&mut rt, has_current);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::End);
    let said = tooltip(&rt);
    assert!(said.contains("12") && said.contains("47"), "{said}");
}

/// J3: an engineer sees that the ranges of two versions overlap and reads them.
#[test]
fn bnd_j3_measurement() {
    let mut rt = Desk::spec(versions()).open();
    reach(&mut rt, has_current);
    let first = tooltip(&rt);
    press(&mut rt, Key::Right);
    let second = tooltip(&rt);
    assert!(
        first.contains("77") && second.contains("42"),
        "{first} / {second}"
    );
    let heard = press_and_hear(&mut rt, Key::Left);
    assert!(heard.contains("31") && heard.contains("77"), "{heard}");
}
