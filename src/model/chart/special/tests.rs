#![allow(clippy::unwrap_used)]
// Numbers computed by hand, which are exact here.
#![allow(clippy::float_cmp)]

use super::*;
use crate::model::chart::{AxisKind, BoxGroup, Reading};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn series(id: &str, values: &[f64]) -> SpecialSeries {
    let values: Vec<_> = values.iter().map(|&v| Some(v)).collect();
    SpecialSeries::new(id, id, values)
}

fn code<T>(result: Result<T, ModelError>) -> &'static str {
    result.err().unwrap().code()
}

fn bands() -> Vec<GoalBand> {
    vec![
        GoalBand::new("Late", 50.0, Quality::Poor),
        GoalBand::new("On track", 100.0, Quality::Good),
    ]
}

#[test]
fn a_goal_knows_its_band_and_share() {
    let goal = |value| {
        Goal::new("a", "A", value, [0.0, 100.0])
            .target(80.0)
            .bands(bands())
    };
    let title = |value| goal(value).band().map(|b| b.title.clone());
    assert_eq!(title(20.0).as_deref(), Some("Late"));
    assert_eq!(title(50.0).as_deref(), Some("On track"));
    assert_eq!(title(100.0).as_deref(), Some("On track"));
    assert_eq!(title(120.0), None);
    assert!(goal(120.0).beyond());
    assert_eq!(goal(120.0).along(120.0), 1.0);
    assert_eq!(goal(40.0).reached(), Some(0.5));
    assert_eq!(goal(f64::NAN).reached(), None);
}

#[test]
fn a_goal_with_a_broken_scale_is_refused() {
    let goal = |scale| Goal::new("a", "A", 1.0, scale);
    assert_eq!(code(Gauge::new(goal([5.0, 5.0]))), "invalid_domain");
    assert_eq!(code(Gauge::new(goal([0.0, f64::NAN]))), "invalid_domain");
    let outside = goal([0.0, 10.0]).target(11.0);
    assert_eq!(code(Gauge::new(outside)), "invalid_domain");
    let short = goal([0.0, 200.0]).bands(bands());
    assert_eq!(code(Gauge::new(short)), "invalid_domain");
    let mut turned = bands();
    turned.reverse();
    let turned = goal([0.0, 50.0]).bands(turned);
    assert_eq!(code(Gauge::new(turned)), "out_of_order");
    let twice = vec![goal([0.0, 1.0]), goal([0.0, 1.0])];
    assert_eq!(code(Goals::new(twice)), "duplicate_id");
}

#[test]
fn a_funnel_compares_with_the_first_and_the_previous_stage() {
    let stages = vec![
        Stage::new("a", "Visits", 1000.0),
        Stage::new("b", "Baskets", None),
        Stage::new("c", "Orders", 250.0),
        Stage::new("d", "Refund", -5.0),
        Stage::new("e", "Repeat", 50.0),
    ];
    let funnel = Funnel::new(stages).unwrap();
    let f = funnel.figures();
    assert_eq!(f[1].reading, Reading::Missing);
    assert_eq!(f[1].of_first, None);
    assert_eq!((f[2].of_first, f[2].of_previous), (Some(0.25), Some(0.25)));
    assert_eq!((f[3].width, f[3].of_first), (0.0, None));
    assert_eq!((f[4].of_first, f[4].of_previous), (Some(0.05), Some(0.2)));
}

#[test]
fn a_radar_axis_reaches_from_zero_to_its_largest_value() {
    let axes = || {
        vec![
            RadarAxis::new("a"),
            RadarAxis::new("b"),
            RadarAxis::new("c").scale(1.0, 5.0),
        ]
    };
    let two = vec![series("x", &[4.0, 0.0, 3.0]), series("y", &[2.0, 0.0])];
    let radar = Radar::new(axes(), two).unwrap();
    assert_eq!(radar.scales(), [[0.0, 4.0], [0.0, 1.0], [1.0, 5.0]]);
    assert_eq!(radar.along(1, 0), Some(0.5));
    assert_eq!(radar.along(0, 2), Some(0.5));
    // A value that the series does not have is missing.
    assert_eq!(radar.along(1, 2), None);
    let long = vec![series("x", &[1.0; 4])];
    assert_eq!(code(Radar::new(axes(), long)), "limit_exceeded");
    assert_eq!(
        code(Radar::new(vec![RadarAxis::new("a")], Vec::new())),
        "invalid_domain"
    );
}

#[test]
fn a_density_has_the_area_one_and_its_peak_at_the_values() {
    let values: Vec<_> = (0..200).map(|i| Some(f64::from(i % 20))).collect();
    let same = vec![Some(3.0); 5];
    let groups = vec![
        BoxGroup::new(Id::new("a"), "A", values),
        BoxGroup::new(Id::new("b"), "B", same),
        BoxGroup::new(Id::new("c"), "C", vec![None, Some(f64::INFINITY)]),
    ];
    let d = Distribution::new(groups).unwrap();
    let curve = d.groups()[0].curve.as_ref().unwrap();
    let step = curve.place(1) - curve.place(0);
    let area: f64 = curve.density.iter().map(|v| v * step).sum();
    assert!((area - 1.0).abs() < 0.01, "{area}");
    assert!(curve.at(9.5) > curve.at(-1.0));
    assert_eq!(curve.at(1e9), 0.0);
    assert_eq!(d.groups()[1].curve, None);
    assert_eq!(d.groups()[2].figures.missing, 1);
    assert_eq!(d.groups()[2].figures.not_finite, 1);
    let one = || vec![BoxGroup::new(Id::new("a"), "A", vec![Some(1.0)])];
    let d = Distribution::with_bandwidth(one(), 0.5).unwrap();
    assert!(d.groups()[0].curve.is_some());
    assert_eq!(
        code(Distribution::with_bandwidth(one(), 0.0)),
        "invalid_domain"
    );
}

#[test]
fn the_parts_of_a_marimekko_add_up() {
    let two = vec![series("x", &[30.0, 10.0]), series("y", &[10.0, -4.0])];
    let m = Marimekko::new(vec!["A".into(), "B".into()], two).unwrap();
    assert_eq!((m.totals(), m.total()), (&[40.0, 10.0][..], 50.0));
    assert_eq!((m.cells()[0].of_column, m.cells()[0].of_all), (0.75, 0.6));
    assert_eq!(
        (m.cells()[3].reading, m.cells()[3].of_all),
        (Reading::Value(-4.0), 0.0)
    );
    let huge = vec![series("x", &[f64::MAX, f64::MAX])];
    let names = vec!["A".into(), "B".into()];
    assert_eq!(code(Marimekko::new(names, huge)), "overflow");
}

#[test]
fn a_horizon_row_fills_band_after_band() {
    let rows = vec![series("x", &[0.0, 4.0, -6.0])];
    let h = Horizon::new(vec![0.0, 1.0, 2.0], AxisKind::Linear, rows).unwrap();
    assert_eq!(h.band_height(), 2.0);
    assert_eq!(
        [0, 1, 2].map(|b| h.filled(5.0, b)),
        [[1.0, 0.0], [1.0, 0.0], [0.5, 0.0]]
    );
    assert_eq!(h.filled(-3.0, 1), [0.0, 0.5]);
    assert_eq!(code(h.clone().bands(5)), "invalid_domain");
    assert_eq!(h.base(4.0).unwrap().band_height(), 10.0 / 3.0);
    let turned = Horizon::new(vec![1.0, 0.0], AxisKind::Linear, Vec::new());
    assert_eq!(code(turned), "out_of_order");
}

#[test]
fn records_are_filtered_by_ranges() {
    let variables = || vec![Variable::new("a"), Variable::new("b").scale(0.0, 10.0)];
    let records = vec![
        Record::new("1", "1", vec![Some(1.0), Some(5.0)]),
        Record::new("2", "2", vec![Some(3.0), Some(12.0)]),
        Record::new("3", "3", vec![Some(2.0)]),
    ];
    let r = Records::new(variables(), Vec::new(), records).unwrap();
    assert_eq!(r.scales()[0], [1.0, 3.0]);
    assert_eq!(
        (r.along(2, 0), r.along(1, 1), r.along(2, 1)),
        (Some(0.5), None, None)
    );
    let ranges = [None, Some([0.0, 20.0])];
    assert_eq!([0, 1, 2].map(|i| r.inside(i, &ranges)), [true, true, false]);
    let stray = vec![Record::new("1", "1", Vec::new()).group(1)];
    assert_eq!(
        code(Records::new(variables(), Vec::new(), stray)),
        "unknown_id"
    );
}

#[test]
fn a_correlation_is_one_for_a_line_and_missing_for_a_constant() {
    let row = |i: i32| {
        let v = f64::from(i);
        Record::new(
            i.to_string(),
            "",
            vec![Some(v), Some(5.0 - 2.0 * v), Some(1.0)],
        )
    };
    let names = ["a", "b", "c"].map(Variable::new).to_vec();
    let r = Records::new(names, Vec::new(), (0..9).map(row).collect()).unwrap();
    assert!(near(r.correlation(0, 1).unwrap(), -1.0));
    assert_eq!(r.correlation(0, 2), None);
}

fn slope() -> Field {
    let places = || vec![0.0, 1.0, 2.0, 3.0];
    let values: Vec<_> = (0..16).map(|i| Some(f64::from(i % 4))).collect();
    Field::new(places(), places(), values).unwrap()
}

#[test]
fn a_contour_follows_its_level_and_the_bands_cover_the_field() {
    let field = slope().levels(vec![0.5, 1.0, 2.5]).unwrap();
    for contour in field.contours() {
        assert!(!contour.pieces.is_empty());
        let on = |p: &[f64; 2]| near(p[0], contour.level);
        assert!(contour.pieces.iter().flatten().all(on));
        let long: f64 = contour
            .pieces
            .iter()
            .map(|[a, b]| (a[1] - b[1]).abs())
            .sum();
        assert!(near(long, 3.0), "{long}");
    }
    let area = |t: &[[f64; 2]; 3]| {
        let [a, b, c] = t;
        ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() / 2.0
    };
    let all: f64 = field
        .bands()
        .iter()
        .flat_map(|b| &b.triangles)
        .map(area)
        .sum();
    assert!(near(all, 9.0), "{all}");
}

#[test]
fn a_field_leaves_holes_and_refuses_broken_grids() {
    let mut values = vec![Some(1.0); 9];
    values[4] = None;
    let places = || vec![0.0, 1.0, 2.0];
    let holes = Field::new(places(), places(), values).unwrap();
    assert!(holes.bands().iter().all(|b| b.triangles.is_empty()));
    assert_eq!(holes.reading(1, 1), Reading::Missing);
    let refused = |x: Vec<f64>, count| code(Field::new(x, places(), vec![Some(0.0); count]));
    assert_eq!(refused(vec![0.0, 0.0], 6), "out_of_order");
    assert_eq!(refused(vec![0.0], 3), "invalid_domain");
    assert_eq!(refused(vec![0.0, 1.0], 5), "invalid_domain");
    assert_eq!(refused(vec![0.0; 10_000], 5), "limit_exceeded");
}

#[test]
fn a_tone_stands_at_its_frequency_with_zero_decibels() {
    let rate = 1024.0;
    let tone = |i: i32| (std::f64::consts::TAU * 128.0 * f64::from(i) / rate).sin();
    let samples: Vec<f64> = (0..4096).map(tone).collect();
    let field = spectrogram(&samples, rate, 128).unwrap();
    let row = field.y().iter().position(|&hz| hz == 128.0).unwrap();
    let level = field.reading(5, row).value().unwrap();
    assert!(level.abs() < 1e-6, "{level}");
    assert!(field.reading(5, row + 8).value().unwrap() < -100.0);
    assert_eq!(code(spectrogram(&samples, rate, 100)), "invalid_domain");
    assert_eq!(
        code(spectrogram(&samples[..64], rate, 128)),
        "invalid_domain"
    );
    let long = spectrogram(&vec![0.0; 1_000_000], rate, 64).unwrap();
    assert!(long.x().len() <= 150);
}

#[test]
fn hexagons_count_every_point_once() {
    let mut points: Vec<[f64; 2]> = (0..1000)
        .map(|i| [f64::from(i % 37), f64::from(i % 23)])
        .collect();
    points.push([f64::NAN, 1.0]);
    let h = Hexbin::new(&points, 10).unwrap();
    assert_eq!(h.cells().iter().map(|c| c.count).sum::<usize>(), 1000);
    assert_eq!(h.counts(), [1000, 1]);
    assert_eq!(code(Hexbin::new(&points, 3)), "invalid_domain");
    let one = Hexbin::new(&[[2.0, 2.0]], 10).unwrap();
    assert_eq!((one.cells().len(), one.most()), (1, 1));
    assert!(Hexbin::new(&[], 10).unwrap().cells().is_empty());
}

#[test]
fn angles_turn_as_on_a_compass_or_as_in_mathematics() {
    let points = vec![(0.0, Some(5.0)), (90.0, None)];
    let polar = Polar::new(vec![PolarSeries::new("a", "A", PolarMark::Line, points)]).unwrap();
    assert_eq!(polar.ends(), [0.0, 5.0]);
    assert_eq!(polar.turn(90.0), 0.25);
    assert_eq!(polar.turn(-90.0), 0.75);
    assert_eq!(polar.turn(-1e-18), 0.0);
    let polar = polar.zero(PolarZero::Right).scale(-40.0, 0.0).unwrap();
    assert_eq!(polar.turn(90.0), 0.0);
    assert_eq!((polar.along(-10.0), polar.beyond(5.0)), (0.75, true));
}

#[test]
fn a_mixture_becomes_shares() {
    let shares = |parts| TernaryPoint::new("a", "A", parts).shares();
    assert_eq!(shares([1.0, 1.0, 2.0]), Some([0.25, 0.25, 0.5]));
    assert_eq!(shares([f64::MAX, f64::MAX, 0.0]), Some([0.5, 0.5, 0.0]));
    assert_eq!(shares([0.0; 3]), None);
    assert_eq!(shares([1.0, -1.0, 1.0]), None);
}

#[test]
fn impedances_have_the_reflections_of_the_textbook() {
    let smith = Smith::new(50.0, Vec::new()).unwrap();
    assert_eq!(smith.reflection([50.0, 0.0]), Some([0.0, 0.0]));
    assert_eq!(smith.reflection([0.0, 0.0]), Some([-1.0, 0.0]));
    let [re, im] = smith.reflection([0.0, 50.0]).unwrap();
    assert!(near(re, 0.0) && near(im, 1.0), "{re} {im}");
    let [re, im] = smith.reflection([100.0, 0.0]).unwrap();
    assert!(near(re, 1.0 / 3.0) && near(im, 0.0));
    assert!(near(Smith::standing_wave([re, im]).unwrap(), 2.0));
    assert_eq!(Smith::standing_wave([-1.0, 0.0]), None);
    assert_eq!(smith.reflection([-1.0, 0.0]), None);
    let far = smith.reflection([f64::MAX, f64::MAX]).unwrap();
    assert!(far.iter().all(|v| v.is_finite()));
    assert_eq!(code(Smith::new(0.0, Vec::new())), "invalid_domain");
}

#[test]
fn a_limit_is_met_below_it_and_a_target_above_it() {
    let goal = |value: Option<f64>| Goal::new("g", "G", value, [0.0, 10.0]);
    assert_eq!(goal(Some(6.0)).target(5.0).met(), Some(true));
    assert_eq!(goal(Some(4.0)).target(5.0).met(), Some(false));
    assert_eq!(goal(Some(4.0)).limit(5.0).met(), Some(true));
    assert_eq!(goal(Some(6.0)).limit(5.0).met(), Some(false));
    assert_eq!(goal(Some(5.0)).limit(5.0).met(), Some(true));
    assert_eq!(goal(None).limit(5.0).met(), None);
    assert_eq!(goal(Some(f64::NAN)).target(5.0).met(), None);
    assert_eq!(goal(Some(5.0)).met(), None);
}

fn formula(text: &str, x: f64) -> f64 {
    Formula::new(text).unwrap().at(x)
}

#[test]
fn xyc_a_formula_is_computed_as_people_read_it() {
    for (text, x, value) in [
        ("1 + 2 * 3", 0.0, 7.0),
        ("(1 + 2) * 3", 0.0, 9.0),
        ("-x^2", 3.0, -9.0),
        ("2^3^2", 0.0, 512.0),
        ("2^-1", 0.0, 0.5),
        ("2x", 4.0, 8.0),
        ("3 sin(x)", std::f64::consts::FRAC_PI_2, 3.0),
        ("2(x + 1)(x - 1)", 3.0, 16.0),
        ("x²", 5.0, 25.0),
        ("8 / 2 / 2", 0.0, 2.0),
        ("5 - 2 - 1", 0.0, 2.0),
        ("2e3", 0.0, 2000.0),
        ("2.5e-1 x", 4.0, 1.0),
        ("cos(2 pi)", 0.0, 1.0),
        ("ln(e)", 0.0, 1.0),
        ("log(1000)", 0.0, 3.0),
        ("max(x, 2, 7)", 5.0, 7.0),
        ("min(x, 2)", 5.0, 2.0),
        ("sign(x)", 0.0, 0.0),
        ("--x", 2.0, 2.0),
        ("3 − x · 2", 1.0, 1.0),
    ] {
        assert!(
            near(formula(text, x), value),
            "{text}: {}",
            formula(text, x)
        );
    }
    assert!(formula("1/x", 0.0).is_infinite());
    assert!(formula("sqrt(x)", -1.0).is_nan());
    let both = Formula::with("x - 2 y", &["x", "y"]).unwrap();
    assert!(near(both.value(&[5.0, 1.0]), 3.0));
    assert!(both.at(5.0).is_nan());
}

#[test]
fn xyc_a_text_that_is_no_formula_says_where() {
    use FormulaError::{Empty, TooDeep, TooLong, Unexpected, UnknownName};
    for (text, error) in [
        ("", Empty),
        ("  ", Empty),
        ("2 +", Unexpected { at: 3 }),
        ("(x", Unexpected { at: 2 }),
        ("x)", Unexpected { at: 1 }),
        ("sin x", Unexpected { at: 4 }),
        ("2 3", Unexpected { at: 2 }),
        ("1.2.3", Unexpected { at: 0 }),
        ("1e999", Unexpected { at: 0 }),
        ("x $ 2", Unexpected { at: 2 }),
        ("2 * y", UnknownName { at: 4 }),
        ("max()", Unexpected { at: 4 }),
    ] {
        assert_eq!(Formula::new(text), Err(error), "{text}");
    }
    assert_eq!(Formula::new(&"x".repeat(501)), Err(TooLong));
    for deep in ["(", "-(", "sin(", "2^"] {
        let text = deep.repeat(70) + "1" + &")".repeat(70);
        assert_eq!(Formula::new(&text), Err(TooDeep), "{deep}");
    }
    assert!(Formula::new(&("1".to_owned() + &"+1".repeat(249))).is_ok());
}

#[test]
fn rgc_the_scale_holds_all_values_and_starts_at_zero() {
    let names = || ["Half".to_owned(), "95 of 100".to_owned()];
    let row = |id: &str, a, b| Dumbbell::new(id, id, a, b);
    let rows = vec![
        row("a", Some(200.0), Some(1_800.0)),
        row("b", None, Some(f64::NAN)),
    ];
    let made = Dumbbells::new(rows, names()).unwrap();
    assert_eq!(made.ends(), [0.0, 2_000.0]);
    let below = Dumbbells::new(vec![row("a", Some(-3.0), Some(12.0))], names()).unwrap();
    assert!(below.ends()[0] <= -3.0 && below.ends()[1] >= 12.0);
    let twice = vec![row("a", None, None), row("a", None, None)];
    assert_eq!(code(Dumbbells::new(twice, names())), "duplicate_id");
    assert_eq!(code(made.clone().scale(5.0, 5.0)), "invalid_domain");
    assert!(made.scale(0.0, 1_000.0).unwrap().beyond(1_800.0));
    // Of 0 to 100 half are at most 50, and 95 of 100 at most 95.
    let values: Vec<Option<f64>> = (0..=100).rev().map(|v| Some(f64::from(v))).collect();
    let groups = vec![
        BoxGroup::new(Id::new("g"), "G", values),
        BoxGroup::new(Id::new("none"), "None", vec![None, Some(f64::NAN)]),
    ];
    let made = Dumbbells::of_values(groups, [0.5, 0.95], names()).unwrap();
    assert_eq!(
        (made.rows()[0].from, made.rows()[0].to),
        (Some(50.0), Some(95.0))
    );
    assert_eq!((made.rows()[1].from, made.rows()[1].to), (None, None));
    assert_eq!(
        code(Dumbbells::of_values(Vec::new(), [0.5, 1.5], names())),
        "invalid_domain"
    );
}

#[test]
fn rgc_events_are_sorted_and_counted() {
    let row = |at: &[f64]| EventRow::new("a", "A", at.to_vec());
    let made = Events::new(vec![row(&[3.0, f64::NAN, 1.0])], AxisKind::Linear).unwrap();
    assert_eq!(made.rows()[0].at, [1.0, 3.0]);
    assert_eq!((made.scale(), made.not_finite()), ([1.0, 3.0], 1));
    assert_eq!(
        code(Events::new(vec![row(&[]), row(&[])], AxisKind::Linear)),
        "duplicate_id"
    );
    assert_eq!(
        code(Events::new(vec![row(&[1.0])], AxisKind::Log)),
        "invalid_domain"
    );
    assert_eq!(
        code(Events::new(vec![row(&vec![0.0; 20_001])], AxisKind::Linear)),
        "limit_exceeded"
    );
}

#[test]
fn xyc_the_ends_show_all_points_and_the_shape_of_a_function() {
    let points = vec![(0.0, Some(0.0)), (10.0, Some(5.0)), (5.0, None)];
    let made = Xy::new(vec![XySeries::new("a", "A", points.clone())]).unwrap();
    assert_eq!(made.home(), [[-0.5, 10.5], [-0.25, 5.25]]);
    // Near its poles the tangent is cut, or nothing else could be seen.
    let made = Xy::new(vec![XySeries::function("t", "tan", f64::tan)]).unwrap();
    let [x, [low, high]] = made.home();
    assert_eq!(x, [-10.0, 10.0]);
    assert!(
        low < -5.0 && low > -40.0 && high > 5.0 && high < 40.0,
        "{low} {high}"
    );
    // A wave is shown whole.
    let made = Xy::new(vec![XySeries::function("s", "sin", f64::sin)]).unwrap();
    let [_, [low, high]] = made.home();
    assert!(near(low, -1.1) || (low + 1.1).abs() < 0.01, "{low} {high}");
    let log = XyAxis::default().log();
    let made = Xy::new(vec![XySeries::new("a", "A", points)]).unwrap();
    let made = made.axes(log, log).unwrap();
    assert!(made.home()[0][0] > 0.0);
    assert!(!made.shows(0.0, 1.0));
    assert_eq!(code(made.equal()), "invalid_domain");
}

#[test]
fn xyc_a_series_that_cannot_be_drawn_is_refused() {
    let point = |x| XySeries::new("a", "A", vec![(x, Some(1.0))]);
    assert_eq!(code(Xy::new(vec![point(f64::NAN)])), "non_finite");
    assert_eq!(code(Xy::new(vec![point(1.0), point(2.0)])), "duplicate_id");
    assert_eq!(
        code(Xy::new(vec![point(1.0).within(0.0, 1.0)])),
        "invalid_domain"
    );
    assert_eq!(
        code(Xy::new(vec![point(1.0).filled(0.0, 1.0)])),
        "invalid_domain"
    );
    let course = XySeries::course("c", "C", [1.0, 1.0], |t| [t, t]);
    assert_eq!(code(Xy::new(vec![course])), "invalid_domain");
    let many = XySeries::new("a", "A", vec![(0.0, None); 20_001]);
    assert_eq!(code(Xy::new(vec![many])), "limit_exceeded");
    let made = || Xy::new(vec![point(1.0)]).unwrap();
    let axis = XyAxis::default;
    assert_eq!(
        code(made().axes(axis().ends(2.0, 1.0), axis())),
        "invalid_domain"
    );
    assert_eq!(
        code(made().axes(axis().ends(0.0, 1.0).log(), axis())),
        "invalid_domain"
    );
}

#[test]
fn xyc_a_function_is_listed_at_round_places() {
    let square = XySeries::function("q", "x²", |x| x * x).within(0.0, 1.0);
    let made = Xy::new(vec![square]).unwrap();
    let made = made.axes(XyAxis::default().ends(-1.0, 1.0), XyAxis::default());
    let made = made.unwrap();
    let listed = made.listed(0);
    assert_eq!(listed.len(), 51);
    assert!(
        near(listed[15].0, 0.3) && near(listed[15].1.unwrap(), 0.09),
        "{:?}",
        listed[15]
    );
    assert_eq!(made.series()[0].at(-0.5), None);
}

#[test]
fn xyc_the_cumulative_share_rises_to_one() {
    let values = [
        Some(2.0),
        None,
        Some(1.0),
        Some(2.0),
        Some(5.0),
        Some(f64::NAN),
    ];
    let made = Xy::new(vec![XySeries::cumulative("c", "C", &values)]).unwrap();
    let steps = [(1.0, 0.0), (1.0, 0.25), (2.0, 0.75), (5.0, 1.0)];
    assert_eq!(made.listed(0), steps.map(|(x, y)| (x, Some(y))));
}

#[test]
fn xyc_lines_follow_the_vectors() {
    // Around the middle every line is a circle.
    let made = Flow::of([-1.0, 1.0], [-1.0, 1.0], [21, 21], |x, y| [-y, x]).unwrap();
    assert!(made.lines().len() > 5);
    for line in made.lines() {
        let far = |p: &[f64; 2]| (p[0] - 0.5).hypot(p[1] - 0.5);
        let first = far(&line[0]);
        assert!(line.iter().all(|p| (far(p) - first).abs() < 0.02));
    }
    assert!(near(made.strongest(), 2_f64.sqrt()));
    assert_eq!(Flow::angle([0.0, -2.0]), Some(270.0));
    assert_eq!(Flow::angle([0.0, 0.0]), None);
    let still = Flow::of([0.0, 1.0], [0.0, 1.0], [3, 3], |_, _| [0.0, 0.0]).unwrap();
    assert!(still.lines().is_empty());
    let odd = Flow::of([0.0, 1.0], [0.0, 1.0], [3, 3], |x, _| [f64::NAN, x]).unwrap();
    assert_eq!(odd.vector(1, 1), None);
    assert_eq!(
        code(Flow::new(vec![0.0], vec![0.0, 1.0], vec![None; 2])),
        "invalid_domain"
    );
    assert_eq!(
        code(Flow::new(vec![1.0, 0.0], vec![0.0, 1.0], vec![None; 4])),
        "out_of_order"
    );
    assert_eq!(
        code(Flow::new(vec![0.0, 1.0], vec![0.0, 1.0], vec![None; 3])),
        "invalid_domain"
    );
    let many = Flow::of([0.0, 1.0], [0.0, 1.0], [101, 100], |_, _| [1.0, 0.0]);
    assert_eq!(code(many), "limit_exceeded");
}

#[test]
fn xyc_what_has_no_value_stays_without_one() {
    for text in ["min(ln(x), 1)", "max(1, ln(x))", "ln(x)^0", "1^ln(x)"] {
        let formula = Formula::new(text).unwrap();
        assert!(formula.at(-1.0).is_nan(), "{text}");
        assert!(formula.at(2.0).is_finite(), "{text}");
    }
}

#[test]
fn tal_a_ring_has_a_segment_for_each_thing() {
    let group = |id: &str, count| TallyGroup::new(id, id, count);
    let made = Tally::new(vec![group("a", 1), group("b", 0), group("c", 3)]).unwrap();
    assert_eq!(made.total(), 4);
    assert_eq!(made.share(2), Some(0.75));
    assert_eq!(made.share(3), None);
    let turns = [0, 1, 2].map(|at| made.turns(at));
    assert_eq!(turns, [[0.0, 0.25], [0.25, 0.25], [0.25, 1.0]]);
    let none = Tally::new(vec![group("a", 0)]).unwrap();
    assert_eq!((none.total(), none.share(0)), (0, None));
    let most = Tally::new(vec![group("a", u32::MAX), group("b", u32::MAX)]).unwrap();
    assert_eq!(most.total(), 2 * u64::from(u32::MAX));
    let twice = Tally::new(vec![group("a", 1), group("a", 1)]);
    assert_eq!(code(twice), "duplicate_id");
    let many = (0..101).map(|i| group(&i.to_string(), 1)).collect();
    assert_eq!(code(Tally::new(many)), "limit_exceeded");
}

#[test]
fn tal_a_part_lies_on_the_axes_of_a_plane() {
    assert_eq!(code(Detail::new([1.0, 1.0], [0.0, 1.0])), "invalid_domain");
    assert_eq!(
        code(Detail::new([0.0, f64::NAN], [0.0, 1.0])),
        "invalid_domain"
    );
    let detail = || Detail::new([0.0, 1.0], [0.5, 1.0]).unwrap();
    let ring = SpecialSpec::new("", Tally::new(Vec::new()).unwrap());
    assert_eq!(code(ring.detail(detail())), "invalid_domain");
    let plane = || Xy::new(vec![XySeries::function("f", "f", f64::exp)]).unwrap();
    let spec = SpecialSpec::new("", plane()).detail(detail()).unwrap();
    assert_eq!(spec.detail_shown(), Some(&detail()));
    let log = plane().axes(XyAxis::default().log(), XyAxis::default());
    let spec = SpecialSpec::new("", log.unwrap()).detail(detail());
    assert_eq!(code(spec), "invalid_domain");
}

#[test]
fn tal_a_color_has_a_scale_from_what_is_shown() {
    let line =
        |shade| XySeries::new("a", "A", vec![(0.0, Some(1.0)), (1.0, Some(3.0))]).shaded(shade);
    let scale = |series| Xy::new(vec![series]).unwrap().scale();
    assert_eq!(scale(line(Shade::height())), Some([1.0, 3.0]));
    let values = |v: Vec<Option<f64>>| Shade::values("Speed", "km/h", v);
    assert_eq!(
        scale(line(values(vec![Some(5.0), Some(9.0)]))),
        Some([5.0, 9.0])
    );
    // One value alone has room around it, and none has a scale too.
    assert_eq!(scale(line(values(vec![Some(4.0), None]))), Some([2.0, 6.0]));
    assert_eq!(
        scale(line(values(vec![None, Some(f64::NAN)]))),
        Some([0.0, 1.0])
    );
    let slope = XySeries::function("f", "f", |x| x).shaded(Shade::rule("x", "", |[x, _]| 2.0 * x));
    let [low, high] = scale(slope).unwrap();
    assert!((low + 20.0).abs() < 1e-6 && (high - 20.0).abs() < 1e-6);
    assert_eq!(
        code(Xy::new(vec![line(values(vec![None]))])),
        "invalid_domain"
    );
    let other = XySeries::function("b", "B", f64::sin).shaded(Shade::height());
    let two = Xy::new(vec![line(Shade::height()), other]);
    assert_eq!(code(two), "invalid_domain");
}
