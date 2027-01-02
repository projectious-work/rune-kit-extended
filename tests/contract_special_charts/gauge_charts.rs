//! `gauge-charts@v1`

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{
    Funnel, Gauge, Goal, GoalBand, Goals, Quality, Radar, RadarAxis, Reading, SpecialSeries, Stage,
};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::charts::{SpecialEvent, SpecialItem};
use rune_kit_extended::view::messages::SpecialMessages;

use crate::harness::{
    Image, Rt, assert_counts, assert_says, bare, beside_texts, check_empty, check_keys,
    check_narrow, check_press, check_summary, check_table, check_title_is_text, click_words, close,
    enclosed, enter, id, paint, reached, readout, said, says, shape_differs, show, table,
};
use crate::support::{press, settle};

fn bands(ends: [f64; 3]) -> Vec<GoalBand> {
    vec![
        GoalBand::new("Too low", ends[0], Quality::Poor),
        GoalBand::new("Nearly", ends[1], Quality::Fair),
        GoalBand::new("Well done", ends[2], Quality::Good),
    ]
}

fn goal(value: impl Into<Option<f64>>) -> Goal {
    Goal::new("sales", "Sales", value, [0.0, 100.0]).bands(bands([50.0, 80.0, 100.0]))
}

fn goals(value: impl Into<Option<f64>>) -> Goals {
    Goals::new(vec![goal(value)]).unwrap()
}

fn entry(key: &str) -> SpecialItem {
    SpecialItem::Entry(id(key))
}

fn value(series: &str, at: usize) -> SpecialItem {
    SpecialItem::Value {
        series: id(series),
        at,
    }
}

fn funnel() -> Funnel {
    Funnel::new(vec![
        Stage::new("visits", "Visits", 800.0),
        Stage::new("carts", "Carts", 400.0),
        Stage::new("orders", "Orders", 100.0),
    ])
    .unwrap()
}

fn axes(count: usize) -> Vec<RadarAxis> {
    (0..count)
        .map(|at| RadarAxis::new(format!("Axis {at}")))
        .collect()
}

fn radar() -> Radar {
    Radar::new(
        axes(3),
        vec![
            SpecialSeries::new("ada", "Ada", vec![Some(7.25), Some(4.5), Some(9.75)]),
            SpecialSeries::new("bob", "Bob", vec![Some(3.25), None, Some(6.5)]),
            SpecialSeries::new("cleo", "Cleo", vec![Some(5.25), Some(8.5), Some(2.75)]),
        ],
    )
    .unwrap()
}

/// `GAC-001`, J4.1: a scale needs a width, and the target lies on it.
#[test]
fn gac001_a_scale_without_width_or_a_target_outside_is_refused() {
    let flat = Goal::new("a", "A", 5.0, [5.0, 5.0]);
    assert!(matches!(
        Gauge::new(flat.clone()),
        Err(ModelError::InvalidDomain)
    ));
    assert!(matches!(
        Goals::new(vec![flat]),
        Err(ModelError::InvalidDomain)
    ));
    for target in [-0.1, 100.1] {
        let outside = Goal::new("a", "A", 5.0, [0.0, 100.0]).target(target);
        assert!(
            matches!(Gauge::new(outside), Err(ModelError::InvalidDomain)),
            "{target}"
        );
    }
    for target in [0.0, 100.0] {
        assert!(Gauge::new(Goal::new("a", "A", 5.0, [0.0, 100.0]).target(target)).is_ok());
    }
    assert!(Gauge::new(Goal::new("a", "A", None, [0.0, 100.0])).is_ok());
}

/// `GAC-001`, J4.1: bands rise and end with the scale.
#[test]
fn gac001_bands_that_fall_or_end_elsewhere_are_refused() {
    let with = |ends| Gauge::new(Goal::new("a", "A", 5.0, [0.0, 100.0]).bands(bands(ends)));
    assert!(with([20.0, 60.0, 100.0]).is_ok());
    assert!(matches!(
        with([20.0, 60.0, 90.0]),
        Err(ModelError::InvalidDomain)
    ));
    assert!(matches!(
        with([20.0, 60.0, 110.0]),
        Err(ModelError::InvalidDomain)
    ));
    assert!(matches!(
        with([60.0, 20.0, 100.0]),
        Err(ModelError::OutOfOrder { .. })
    ));
    assert!(matches!(
        with([50.0, 50.0, 100.0]),
        Err(ModelError::OutOfOrder { .. })
    ));
}

/// `GAC-002`, J1.1: along the scale from -50 to 150, 0 lies at a quarter and 50 in the middle.
#[test]
fn gac002_a_value_lies_in_proportion_along_the_scale() {
    let goal = Goal::new("a", "A", 50.0, [-50.0, 150.0]);
    for (value, along) in [(-50.0, 0.0), (0.0, 0.25), (50.0, 0.5), (150.0, 1.0)] {
        close(goal.along(value), along, 1e-12);
    }
}

/// `GAC-002`: the bar from 25 to 50 grows by half as much as from 50 to 100.
#[test]
fn gac002_a_bar_is_drawn_in_proportion() {
    let plain = |value: f64| {
        let goal = Goal::new("a", "A", value, [0.0, 100.0]);
        paint(&mut bare(Goals::new(vec![goal]).unwrap()))
    };
    let [low, middle, high] = [25.0, 50.0, 100.0].map(plain);
    let (first, second) = (
        low.changed(&middle).len() as f64,
        middle.changed(&high).len() as f64,
    );
    assert!(first > 100.0, "the bar grows with its value");
    close(second / first, 2.0, 0.4);
}

/// `GAC-002`: the arc from 25 to 50 grows by half as much as from 50 to 100.
#[test]
fn gac002_an_arc_is_drawn_in_proportion() {
    let gauge = |value: f64| bare(Gauge::new(Goal::new("a", "A", value, [0.0, 100.0])).unwrap());
    let image = |value: f64| paint(&mut gauge(value));
    let [low, middle, high] = [25.0, 50.0, 100.0].map(image);
    // The number in the gauge changes too and is left out.
    let count = |a: &Image, b: &Image| beside_texts(&gauge(100.0), a.changed(b)).len() as f64;
    let (first, second) = (count(&low, &middle), count(&middle, &high));
    assert!(first > 100.0, "the arc grows with its value");
    close(second / first, 2.0, 0.4);
}

/// `GAC-002`: a value beyond the scale is drawn at its end, and read as it is.
#[test]
fn gac002_a_value_beyond_the_scale_stands_at_its_end_and_is_read_in_full() {
    let plain = |value: f64| {
        let goal = Goal::new("a", "A", value, [0.0, 100.0]);
        Goals::new(vec![goal]).unwrap()
    };
    let [half, full, beyond] = [50.0, 100.0, 175.0].map(|v| paint(&mut bare(plain(v))));
    let bar = half.changed(&full).len();
    assert!(
        full.changed(&beyond).len() < bar / 5,
        "the bar ends with the scale"
    );

    assert!(plain(175.0).goals()[0].beyond());
    assert!(!plain(100.0).goals()[0].beyond());
    let mut rt = show(plain(175.0));
    enter(&mut rt);
    assert_says(&readout(&mut rt, Key::Home), &["175"]);
    assert_says(&table(&mut show(plain(175.0))), &["175"]);
}

/// `GAC-003`: no value is no bar, is written as missing and is counted below the chart.
#[test]
fn gac003_missing_and_odd_values_are_named_and_counted_and_never_zero() {
    let texts = SpecialMessages::default();
    let with = |second: Option<f64>, third: Option<f64>| {
        Goals::new(vec![
            goal(72.0),
            Goal::new("b", "Second", second, [-50.0, 100.0]),
            Goal::new("c", "Third", third, [-50.0, 100.0]),
        ])
        .unwrap()
    };
    let mut rt = show(with(None, None));
    let all = said(&mut rt);
    assert_says(&all, &[&texts.missing]);
    assert_counts(&all, &texts.count_missing, 2);
    // From the start of the scale at -50 to zero is a third of the bar.
    let mut window = bare(with(Some(0.0), Some(0.0)));
    let zero = paint(&mut window);
    let gone = paint(&mut bare(with(None, None)));
    let start = paint(&mut bare(with(Some(-50.0), Some(-50.0))));
    let third = beside_texts(&window, start.changed(&zero)).len();
    assert!(third > 100, "the bars begin at the start of the scale");
    assert!(
        beside_texts(&window, gone.changed(&zero)).len() > third / 2,
        "a missing value is not drawn as zero"
    );

    let mut rt = show(with(Some(1.0), Some(2.0)));
    assert!(!says(&said(&mut rt), &texts.missing));

    // A number that is not finite is a missing one, or the data are refused (`GAC-070`).
    for odd in [f64::NAN, f64::INFINITY] {
        if let Ok(gauge) = Gauge::new(goal(odd)) {
            let all = said(&mut show(gauge));
            assert!(
                says(&all, &texts.missing) || says(&all, &texts.not_finite),
                "{all:#?}"
            );
        }
    }
}

/// `GAC-004`, J1.1: 50 is the end of the first band and already belongs to the second.
#[test]
fn gac004_a_value_at_a_border_is_in_the_upper_band() {
    let named = |value: f64| goal(value).band().map(|band| band.title.clone());
    assert_eq!(named(49.9).as_deref(), Some("Too low"));
    assert_eq!(named(50.0).as_deref(), Some("Nearly"));
    assert_eq!(named(80.0).as_deref(), Some("Well done"));
    assert_eq!(named(100.0).as_deref(), Some("Well done"));
    assert!(goal(None).band().is_none());
}

/// `GAC-004`, J1.1: 72 and its band stand in the gauge and in the readout.
#[test]
fn gac004_the_band_is_named_in_words() {
    let mut rt = bare(Gauge::new(goal(72.0).target(85.0)).unwrap());
    let all = said(&mut rt);
    assert_says(&all, &["72", "Nearly"]);
    enter(&mut rt);
    assert_says(&readout(&mut rt, Key::Home), &["72", "Nearly"]);
}

/// `GAC-005`, J1.2: the target crosses the bar and is given in figures.
#[test]
fn gac005_a_target_is_drawn_and_told() {
    let with = |target: f64| Goals::new(vec![goal(72.0).target(target)]).unwrap();
    let plain = paint(&mut bare(goals(72.0)));
    assert!(
        !plain.changed(&paint(&mut bare(with(85.0)))).is_empty(),
        "the target is a line"
    );
    let mut rt = show(with(85.5));
    let mut all = said(&mut rt);
    enter(&mut rt);
    all.extend(readout(&mut rt, Key::Home));
    all.extend(table(&mut show(with(85.5))));
    assert_says(&all, &["85.5"]);
}

/// `GAC-006`: at the target or above is met; at the limit or below is met; else nothing is said.
#[test]
fn gac006_a_goal_is_met_at_its_target_and_a_limit_from_below() {
    for (value, met) in [(84.9, false), (85.0, true), (85.1, true)] {
        assert_eq!(goal(value).target(85.0).met(), Some(met), "target, {value}");
    }
    for (value, met) in [(84.9, true), (85.0, true), (85.1, false)] {
        assert_eq!(goal(value).limit(85.0).met(), Some(met), "limit, {value}");
    }
    assert_eq!(goal(None).target(85.0).met(), None);
    assert_eq!(goal(72.0).met(), None);
}

/// `GAC-010`: the largest stage has the full width, also where it is not the first.
#[test]
fn gac010_widths_follow_the_values() {
    let stages = [200.0, 400.0, 100.0].map(|v| Stage::new(format!("s{v}"), "S", v));
    let funnel = Funnel::new(stages.to_vec()).unwrap();
    let widths: Vec<f64> = funnel.figures().iter().map(|f| f.width).collect();
    for (found, wanted) in widths.iter().zip([0.5, 1.0, 0.25]) {
        close(*found, wanted, 1e-12);
    }
}

/// `GAC-011`, J2.1: 100 orders are 12.5 % of 800 visits and 25 % of 400 carts.
#[test]
fn gac011_a_stage_shows_its_value_and_both_shares() {
    let figures = funnel();
    let figures = figures.figures();
    close(figures[2].of_first.unwrap(), 0.125, 1e-12);
    close(figures[2].of_previous.unwrap(), 0.25, 1e-12);
    close(figures[1].of_first.unwrap(), 0.5, 1e-12);

    let mut rt = show(funnel());
    assert_says(&said(&mut rt), &["800", "400", "100", "50"]);
    enter(&mut rt);
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.chart.current(), Some(entry("carts")));
    assert_says(
        &readout(&mut rt, Key::Down),
        &["Orders", "100", "12.5", "25"],
    );
    assert_says(&table(&mut show(funnel())), &["12.5", "25"]);
}

/// `GAC-011`: the share is of the first stage that has a value above zero.
#[test]
fn gac011_the_first_share_skips_stages_without_a_value() {
    let funnel = Funnel::new(vec![
        Stage::new("a", "A", None),
        Stage::new("b", "B", 0.0),
        Stage::new("c", "C", 200.0),
        Stage::new("d", "D", 50.0),
    ])
    .unwrap();
    close(funnel.figures()[3].of_first.unwrap(), 0.25, 1e-12);
    close(funnel.figures()[2].of_first.unwrap(), 1.0, 1e-12);
}

/// `GAC-012`: no base, no share; a larger stage stays larger.
#[test]
fn gac012_a_share_without_a_base_is_open_and_growth_is_shown() {
    let funnel = Funnel::new(vec![
        Stage::new("a", "A", 100.0),
        Stage::new("b", "B", None),
        Stage::new("c", "C", 150.0),
        Stage::new("d", "D", 0.0),
        Stage::new("e", "E", 10.0),
    ])
    .unwrap();
    let figures = funnel.figures();
    assert_eq!(figures[2].of_previous, None, "the stage before is missing");
    assert_eq!(figures[4].of_previous, None, "the stage before is zero");
    assert_eq!(figures[1].of_first, None);
    assert_eq!(figures[1].reading, Reading::Missing);
    close(figures[2].of_first.unwrap(), 1.5, 1e-12);
    close(figures[2].width, 1.0, 1e-12);
    close(figures[0].width, 100.0 / 150.0, 1e-12);
    assert_says(&table(&mut show(funnel)), &["150"]);
}

/// `GAC-020`, J4.1: two axes are no radar.
#[test]
fn gac020_a_radar_needs_three_axes() {
    let series = |count| vec![SpecialSeries::new("a", "A", vec![Some(1.0); count])];
    assert!(matches!(
        Radar::new(axes(2), series(2)),
        Err(ModelError::InvalidDomain)
    ));
    assert!(matches!(
        Radar::new(axes(0), vec![]),
        Err(ModelError::InvalidDomain)
    ));
    assert!(Radar::new(axes(3), series(3)).is_ok());
}

/// `GAC-020`: with four axes, the values stand above, right, below and left of the middle.
#[test]
fn gac020_axes_stand_clockwise_from_the_top() {
    let all = || {
        (0..4)
            .map(|at| RadarAxis::new(format!("A{at}")).scale(0.0, 10.0))
            .collect()
    };
    let image = |at: usize| {
        // A small outline with one long tip.
        let mut values = vec![Some(2.0); 4];
        values[at] = Some(9.0);
        paint(&mut bare(
            Radar::new(all(), vec![SpecialSeries::new("a", "A", values)]).unwrap(),
        ))
    };
    let images = [0, 1, 2, 3].map(image);
    let signs: Vec<(f64, f64)> = (0..4)
        .map(|at| {
            let others: Vec<_> = (0..4).filter(|o| *o != at).map(|o| &images[o]).collect();
            crate::harness::moved_sign(&images[at], &others)
        })
        .collect();
    assert!(
        signs[0].1 < signs[2].1 && signs[3].0 < signs[1].0,
        "{signs:?}"
    );
    close(signs[0].0, signs[2].0, 6.0);
    close(signs[1].1, signs[3].1, 6.0);
}

/// `GAC-021`: from zero to the largest value, or from the smallest one where that is below zero.
#[test]
fn gac021_an_axis_runs_from_zero_or_below_to_the_largest_value() {
    let series = |id: &str, values: [f64; 3]| SpecialSeries::new(id, id, values.map(Some).to_vec());
    let mut all = axes(3);
    all[2] = RadarAxis::new("Own").scale(-1.0, 20.0);
    let radar = Radar::new(
        all,
        vec![series("a", [4.0, -5.0, 6.0]), series("b", [8.0, 10.0, 7.0])],
    );
    let radar = radar.unwrap();
    assert_eq!(radar.scales(), [[0.0, 8.0], [-5.0, 10.0], [-1.0, 20.0]]);
    close(radar.along(0, 0).unwrap(), 0.5, 1e-12);
    close(radar.along(1, 1).unwrap(), 1.0, 1e-12);
    assert!(!radar.beyond(0, 0));
}

/// `GAC-021`: numbers of ticks need one scale for all axes.
#[test]
fn gac021_tick_numbers_stand_only_where_all_scales_are_alike() {
    let with = |last: f64| {
        let axes = vec![
            RadarAxis::new("One").scale(0.0, 1000.0),
            RadarAxis::new("Two").scale(0.0, 1000.0),
            RadarAxis::new("Three").scale(0.0, last),
        ];
        Radar::new(
            axes,
            vec![SpecialSeries::new("a", "A", vec![None, None, None])],
        )
        .unwrap()
    };
    let same = paint(&mut bare(with(1000.0)));
    let other = paint(&mut bare(with(500.0)));
    let (same, other) = (same.ink(), other.ink());
    let count = |ink: &[bool]| ink.iter().filter(|i| **i).count();
    assert!(
        count(&same) > count(&other) + 20,
        "numbers on the first axis"
    );
}

/// `GAC-022`, J3.1: a missing value is open, and its outline is not filled.
#[test]
fn gac022_a_missing_value_interrupts_the_outline() {
    let radar = |first: Option<f64>| {
        let axes = (0..5)
            .map(|at| RadarAxis::new(format!("A{at}")).scale(0.0, 10.0))
            .collect();
        let mut values = vec![Some(8.0); 5];
        values[0] = first;
        Radar::new(axes, vec![SpecialSeries::new("a", "A", values)]).unwrap()
    };
    assert_eq!(radar(None).along(0, 0), None);
    let whole = paint(&mut bare(radar(Some(8.0))));
    let broken = paint(&mut bare(radar(None)));
    // The fill covers far more pixels than the two lines that go: a regular pentagon with a radius
    // of 100 points has an area of 23,776 square points.
    let count = |image: &crate::harness::Image| image.ink().iter().filter(|i| **i).count();
    assert!(
        count(&whole) > count(&broken) + 5_000,
        "only a whole outline is filled"
    );
}

/// `GAC-022`: the outline is open at the gap: it does not go on from the neighbor before to the one
/// after, so what it encloses is joined with the outside.
#[test]
fn gac022_the_neighbors_of_a_missing_value_are_not_joined() {
    let image = |values: [Option<f64>; 5]| {
        let axes = (0..5)
            .map(|at| RadarAxis::new(format!("A{at}")).scale(0.0, 10.0))
            .collect();
        let series = vec![SpecialSeries::new("a", "A", values.to_vec())];
        paint(&mut bare(Radar::new(axes, series).unwrap()))
    };
    let none = image([None; 5]);
    let inside = |values: [Option<f64>; 5]| {
        let image = image(values);
        let drawn = image.changed(&none);
        assert!(drawn.len() > 100, "the outline is drawn");
        enclosed(&image, &drawn) + drawn.len()
    };
    let eight = Some(8.0);
    // The joined outline would have about four fifths of the whole area.
    let whole = inside([eight; 5]);
    let broken = inside([eight, None, eight, eight, eight]);
    assert!(
        broken < whole / 2,
        "{broken} of {whole} pixels are enclosed"
    );
}

/// `GAC-023`, J3.2: a press on a name hides the series, reports it, and the keys skip it.
#[test]
fn gac023_the_legend_hides_a_series_and_the_keyboard_skips_it() {
    let mut rt = show(radar());
    click_words(&mut rt, "Bob");
    assert!(!rt.state.chart.is_shown(&id("bob")));
    assert!(
        matches!(&rt.state.events[..], [SpecialEvent::SeriesToggled { id: i, shown: false }] if *i == id("bob")),
        "{:?}",
        rt.state.events
    );
    enter(&mut rt);
    let all = reached(&mut rt);
    assert!(
        all.contains(&value("cleo", 0)) && all.contains(&value("ada", 2)),
        "{all:?}"
    );
    let of_bob =
        |i: &SpecialItem| matches!(i, SpecialItem::Value { series, .. } if *series == id("bob"));
    assert!(!all.iter().any(of_bob));

    click_words(&mut rt, "Bob");
    assert!(rt.state.chart.is_shown(&id("bob")));
    assert!(matches!(
        rt.state.events.last(),
        Some(SpecialEvent::SeriesToggled { shown: true, .. })
    ));
}

/// `GAC-050`, `GAC-061`, J1.2: the table has every goal, stage and value.
#[test]
fn gac050_gac061_the_table_has_everything() {
    let two = Goals::new(vec![
        goal(72.0).target(85.0),
        Goal::new("b", "Costs", 31.5, [0.0, 50.0]),
    ]);
    check_table(show(two.unwrap()), &["Sales", "72", "85", "Costs", "31.5"]);
    check_table(
        show(Gauge::new(goal(72.0).target(85.0)).unwrap()),
        &["Sales", "72", "85"],
    );
    check_table(
        show(funnel()),
        &["Visits", "800", "Carts", "400", "Orders", "100"],
    );
    let all = [
        "Ada", "Bob", "Cleo", "Axis 0", "Axis 2", "7.25", "9.75", "3.25", "6.5", "5.25", "8.5",
        "2.75",
    ];
    check_table(show(radar()), &all);
}

/// `GAC-050`: each chart has a summary in words.
#[test]
fn gac050_there_is_a_summary_for_assistive_technology() {
    let mark = "summary of the test";
    let texts = || SpecialMessages::default();
    let words = mark.to_owned();
    check_summary(
        goals(72.0),
        mark,
        SpecialMessages {
            goals_summary: words.clone(),
            ..texts()
        },
    );
    check_summary(
        funnel(),
        mark,
        SpecialMessages {
            funnel_summary: words.clone(),
            ..texts()
        },
    );
    check_summary(
        radar(),
        mark,
        SpecialMessages {
            radar_summary: words,
            ..texts()
        },
    );
}

/// `GAC-050`, `GAC-051`, `GAC-052`, `GAC-055`, J2.1: the keys of the interface.
#[test]
fn gac051_gac052_gac055_every_action_works_by_keyboard() {
    check_keys(show(funnel()), &entry("visits"), &entry("orders"), "Visits");
    check_keys(
        show(Gauge::new(goal(72.0)).unwrap()),
        &entry("sales"),
        &entry("sales"),
        "Sales",
    );
    check_keys(show(radar()), &value("ada", 0), &value("cleo", 2), "Ada");
}

/// `GAC-051`, `GAC-061`: each value is reached by keyboard; Bob has two.
#[test]
fn gac061_each_value_is_reached_by_keyboard() {
    let mut rt = show(radar());
    enter(&mut rt);
    let all = reached(&mut rt);
    for (series, at) in [
        ("ada", 0),
        ("ada", 1),
        ("ada", 2),
        ("bob", 0),
        ("bob", 2),
        ("cleo", 1),
    ] {
        assert!(all.contains(&value(series, at)), "{series} {at} in {all:?}");
    }
    let mut rt = show(funnel());
    enter(&mut rt);
    assert_eq!(
        reached(&mut rt),
        [entry("visits"), entry("carts"), entry("orders")]
    );
}

/// `GAC-052`: a press and a tap select and keep the readout; Escape clears.
#[test]
fn gac052_a_press_and_a_tap_keep_the_readout() {
    check_press(show(funnel()));
    check_press(show(radar()));
    check_press(show(Gauge::new(goal(72.0)).unwrap()));
}

/// `GAC-053`: two series with the same values differ in form, not in color alone.
#[test]
fn gac053_series_differ_by_more_than_color() {
    let same = |key: &str, title: &str| {
        SpecialSeries::new(key, title, vec![Some(5.0), Some(8.0), Some(6.0)])
    };
    let image = |hidden: &str| {
        let mut rt: Rt = bare(Radar::new(axes(3), vec![same("a", "A"), same("b", "B")]).unwrap());
        rt.state.chart.set_shown(&id(hidden), false);
        settle(&mut rt);
        paint(&mut rt)
    };
    assert!(shape_differs(&image("a"), &image("b")) >= 20);
}

/// `GAC-054`: the readout and the table give a long number in full.
#[test]
fn gac054_numbers_are_given_in_full() {
    let long = || {
        let stages = [
            Stage::new("a", "A", 1_234_567.25),
            Stage::new("b", "B", 400_123.5),
        ];
        Funnel::new(stages.to_vec()).unwrap()
    };
    let mut rt = show(long());
    enter(&mut rt);
    assert_says(&readout(&mut rt, Key::Home), &["1234567.25"]);
    assert_says(&table(&mut show(long())), &["1234567.25", "400123.5"]);
}

/// `GAC-055`: no action changes the data of the host.
#[test]
fn gac055_the_data_of_the_host_stay() {
    let mut rt = show(radar());
    let before = format!("{:?}", rt.state.chart.spec());
    enter(&mut rt);
    for key in [
        Key::Home,
        Key::Right,
        Key::Enter,
        Key::Text("t".into()),
        Key::Text("t".into()),
    ] {
        press(&mut rt, key);
    }
    assert_eq!(format!("{:?}", rt.state.chart.spec()), before);
}

/// `GAC-056`: a phone shows everything; cut words are whole in the table.
#[test]
fn gac056_the_charts_fit_into_360_points() {
    let long = "A very long name of a stage that no phone has room for in one line";
    let stages = vec![
        Stage::new("a", long, 800.0),
        Stage::new("b", "Short", 400.0),
    ];
    check_narrow(Funnel::new(stages).unwrap(), &[long, "800", "400"]);
    check_narrow(radar(), &["Ada", "7.25"]);
    check_narrow(Gauge::new(goal(72.0).target(85.0)).unwrap(), &["72", "85"]);
}

/// `GAC-060`: 100 of each kind are accepted, 101 are not.
#[test]
fn gac060_a_hundred_parts_are_accepted_and_no_more() {
    let goals = |count| {
        let all = (0..count).map(|at| Goal::new(format!("g{at}"), "G", 1.0, [0.0, 2.0]));
        Goals::new(all.collect())
    };
    let stages = |count| {
        Funnel::new(
            (0..count)
                .map(|at| Stage::new(format!("s{at}"), "S", 1.0))
                .collect(),
        )
    };
    let radar = |axis_count: usize, count: usize| {
        let series = (0..count)
            .map(|at| SpecialSeries::new(format!("r{at}"), "R", vec![Some(1.0); axis_count]));
        Radar::new(axes(axis_count), series.collect())
    };
    let bands = |count: u32| {
        let all = (1..=count).map(|at| GoalBand::new("B", f64::from(at), Quality::Fair));
        Gauge::new(Goal::new("a", "A", 1.0, [0.0, f64::from(count)]).bands(all.collect()))
    };
    assert!(goals(100).is_ok() && stages(100).is_ok() && radar(100, 100).is_ok());
    assert!(bands(100).is_ok());
    let refused = |error: ModelError, name: &str| {
        assert!(
            matches!(error, ModelError::LimitExceeded { limit } if limit == name),
            "{error:?}"
        );
    };
    refused(goals(101).unwrap_err(), "special.parts");
    refused(stages(101).unwrap_err(), "special.parts");
    refused(radar(3, 101).unwrap_err(), "special.parts");
    refused(radar(101, 1).unwrap_err(), "special.parts");
    refused(bands(101).unwrap_err(), "special.bands");
}

/// `GAC-070`: repeated identities, odd numbers and missing places give errors, never a panic.
#[test]
fn gac070_odd_data_are_refused_or_said() {
    let twice = vec![Stage::new("a", "A", 1.0), Stage::new("a", "B", 2.0)];
    assert!(matches!(Funnel::new(twice), Err(ModelError::DuplicateId { id: i }) if i == id("a")));
    assert!(matches!(
        Goals::new(vec![goal(1.0), goal(2.0)]),
        Err(ModelError::DuplicateId { .. })
    ));
    let same = SpecialSeries::new("a", "A", vec![Some(1.0); 3]);
    let twice = Radar::new(axes(3), vec![same.clone(), same]);
    assert!(matches!(twice, Err(ModelError::DuplicateId { .. })));
    for odd in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(
            Gauge::new(Goal::new("a", "A", 1.0, [0.0, odd])).is_err(),
            "{odd}"
        );
        assert!(Gauge::new(goal(1.0).target(odd)).is_err(), "{odd}");
        if let Ok(funnel) = Funnel::new(vec![Stage::new("a", "A", odd), Stage::new("b", "B", 1.0)])
        {
            assert_eq!(funnel.figures()[1].of_previous, None);
            settle(&mut show(funnel));
        }
    }
    let short = Radar::new(axes(3), vec![SpecialSeries::new("a", "A", vec![Some(1.0)])]);
    if let Ok(short) = short {
        settle(&mut show(short));
    }
    check_empty(Funnel::new(vec![]));
    check_empty(Goals::new(vec![]));
    check_empty(Radar::new(axes(3), vec![]));
}

/// `GAC-070`: a title is text only.
#[test]
fn gac070_titles_are_text_only() {
    check_title_is_text(funnel());
}
