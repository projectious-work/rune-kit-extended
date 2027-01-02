//! `distribution-charts@v1`

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{
    AxisKind, BoxGroup, Distribution, Horizon, Marimekko, SpecialSeries,
};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::charts::{SpecialEvent, SpecialItem};
use rune_kit_extended::view::messages::SpecialMessages;

use crate::harness::{
    assert_counts, assert_says, bare, check_empty, check_keys, check_narrow, check_press,
    check_summary, check_table, check_title_is_text, click_words, close, enter, id, moved_sign,
    paint, reached, readout, said, says, shape_differs, show, table,
};
use crate::support::{press, settle};

fn group(key: &str, values: impl IntoIterator<Item = f64>) -> BoxGroup {
    BoxGroup::new(
        id(key),
        key.to_uppercase(),
        values.into_iter().map(Some).collect::<Vec<_>>(),
    )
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

fn groups() -> Distribution {
    Distribution::new(vec![
        group("low", [1.0, 2.0, 3.0, 4.0, 5.0]),
        // Two peaks, at 2 and at 8.
        group("two", [1.8, 2.0, 2.0, 2.2, 7.8, 8.0, 8.0, 8.2]),
        group("high", [6.0, 7.0, 8.0, 9.0, 10.0]),
    ])
    .unwrap()
}

/// North 72 + 18 = 90, South 9 + 21 = 30, together 120.
fn shares() -> Marimekko {
    Marimekko::new(
        vec!["North".into(), "South".into()],
        vec![
            SpecialSeries::new("tea", "Tea", vec![Some(72.0), Some(9.0)]),
            SpecialSeries::new("milk", "Milk", vec![Some(18.0), Some(21.0)]),
        ],
    )
    .unwrap()
}

fn row(key: &str, values: &[Option<f64>]) -> SpecialSeries {
    SpecialSeries::new(key, key.to_uppercase(), values.to_vec())
}

fn courses() -> Horizon {
    let rows = vec![
        row("up", &[Some(1.0), Some(2.5), Some(4.0), Some(3.0)]),
        row("down", &[Some(-1.0), Some(-3.5), None, Some(-2.0)]),
    ];
    Horizon::new(vec![0.0, 1.0, 2.0, 3.0], AxisKind::Linear, rows).unwrap()
}

fn bell(z: f64) -> f64 {
    (-0.5 * z * z).exp() / (2.0 * std::f64::consts::PI).sqrt()
}

/// `DIC-001`: with a width of 0.5 the density of {0, 1} in the middle is
/// (bell(1) + bell(-1)) / (2 * 0.5) = 0.48394.
#[test]
fn dic001_the_density_is_a_sum_of_gaussian_bells() {
    let one = Distribution::with_bandwidth(vec![group("a", [0.0, 1.0])], 0.5).unwrap();
    let group = &one.groups()[0];
    assert_eq!(group.bandwidth, Some(0.5));
    let curve = group.curve.as_ref().unwrap();
    close(curve.at(0.5), 0.483_94, 0.01);
    close(curve.at(0.0), (bell(0.0) + bell(2.0)) / (2.0 * 0.5), 0.01);
}

/// `DIC-001`: fifty times -1 and fifty times 1 have a deviation of 1.005 and quartiles two apart,
/// 2 / 1.34 = 1.49. Silverman's rule takes the smaller of both: 0.9 * 1.005 * 100^(-1/5) = 0.360.
#[test]
fn dic001_the_width_follows_silverman_for_each_group() {
    let wide = (0..100).map(|at| if at % 2 == 0 { -1.0 } else { 1.0 });
    let narrow = (0..100).map(|at| if at % 2 == 0 { -0.1 } else { 0.1 });
    let all = Distribution::new(vec![group("wide", wide), group("narrow", narrow)]).unwrap();
    close(all.groups()[0].bandwidth.unwrap(), 0.360, 0.004);
    close(all.groups()[1].bandwidth.unwrap(), 0.036, 0.000_4);
}

/// `DIC-001`, J1.1: a group with two peaks has two, with a valley between them.
#[test]
fn dic001_two_peaks_are_seen_and_the_same_data_give_the_same_curve() {
    let all = Distribution::with_bandwidth(
        groups()
            .groups()
            .iter()
            .map(|g| group(g.figures.id.as_str(), g.values.iter().copied()))
            .collect(),
        0.5,
    )
    .unwrap();
    let curve = all.groups()[1].curve.clone().unwrap();
    assert!(curve.at(2.0) > 4.0 * curve.at(5.0) && curve.at(8.0) > 4.0 * curve.at(5.0));
    let (first, second) = (groups(), groups());
    for (a, b) in first.groups().iter().zip(second.groups()) {
        let (a, b) = (a.curve.as_ref().unwrap(), b.curve.as_ref().unwrap());
        assert_eq!((a.ends, &a.density), (b.ends, &b.density));
    }
}

/// `DIC-001`: values that are all alike have no curve, only their median.
#[test]
fn dic001_a_group_of_equal_values_shows_its_median_alone() {
    let make = || Distribution::new(vec![group("same", [4.25; 6]), group("b", [1.0, 9.0, 5.0])]);
    let all = make().unwrap();
    assert!(all.groups()[0].curve.is_none());
    close(
        all.groups()[0].figures.spread.as_ref().unwrap().median,
        4.25,
        1e-12,
    );
    let mut rt = show(make().unwrap());
    enter(&mut rt);
    assert_says(&readout(&mut rt, Key::Home), &["4.25"]);
}

/// `DIC-002`: the scale of density ends at the highest peak of all curves.
#[test]
fn dic002_all_curves_share_one_scale() {
    let all = groups();
    let highest = all
        .groups()
        .iter()
        .filter_map(|g| g.curve.as_ref())
        .map(|curve| curve.density.iter().copied().fold(0.0, f64::max))
        .fold(0.0, f64::max);
    close(all.peak(), highest, highest * 1e-9);
}

/// `DIC-002`: the area below each curve is one, so equal areas mean equal shares.
#[test]
fn dic002_each_curve_has_the_same_area() {
    let all = Distribution::with_bandwidth(
        vec![
            group("a", [1.0, 2.0, 3.0]),
            group("b", [0.0, 10.0, 20.0, 30.0]),
        ],
        0.5,
    )
    .unwrap();
    for group in all.groups() {
        let curve = group.curve.as_ref().unwrap();
        // The bells are followed for 4 widths beyond the values; outside there is less than 0.01 %.
        let (from, to) = (curve.ends[0].max(-3.0), curve.ends[1].min(33.0));
        let steps = 20_000_u32;
        let step = (to - from) / f64::from(steps);
        let area: f64 = (0..steps)
            .map(|at| curve.at(from + (f64::from(at) + 0.5) * step) * step)
            .sum();
        close(area, 1.0, 0.03);
    }
}

/// `DIC-003`, J1.2: V leads through three pictures and keeps the current group.
#[test]
fn dic003_v_changes_the_picture_and_keeps_the_group() {
    let mut rt = show(groups());
    enter(&mut rt);
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Down);
    let current = rt.state.chart.current();
    assert_eq!(current, Some(entry("two")));
    let mut pictures = vec![paint(&mut rt)];
    for shape in [1, 2] {
        press(&mut rt, Key::Text("v".into()));
        assert_eq!(rt.state.chart.shape(), shape);
        assert_eq!(rt.state.chart.current(), current);
        pictures.push(paint(&mut rt));
    }
    assert!(
        matches!(
            rt.state.events[..],
            [SpecialEvent::ShapeChanged(1), SpecialEvent::ShapeChanged(2)]
        ),
        "{:?}",
        rt.state.events
    );
    assert!(pictures[0].changed(&pictures[1]).len() > 500);
    assert!(pictures[1].changed(&pictures[2]).len() > 500);
}

/// `DIC-003`: the switch in the toolbar names the three pictures and changes them.
#[test]
fn dic003_a_switch_changes_the_picture() {
    let mut rt = show(groups());
    let texts = SpecialMessages::default();
    assert_says(
        &said(&mut rt),
        &[&texts.violins, &texts.ridges, &texts.swarm],
    );
    click_words(&mut rt, &texts.swarm);
    assert_eq!(rt.state.chart.shape(), 2);
    assert!(
        matches!(rt.state.events[..], [SpecialEvent::ShapeChanged(2)]),
        "{:?}",
        rt.state.events
    );
}

/// `DIC-004`: of 1 to 5 the median is 3, the quartiles are 2 and 4.
#[test]
fn dic004_count_median_quartiles_and_ends_are_given() {
    let all = groups();
    let figures = &all.groups()[0].figures;
    let spread = figures.spread.as_ref().unwrap();
    assert_eq!(figures.count, 5);
    assert_eq!([spread.q1, spread.median, spread.q3], [2.0, 3.0, 4.0]);

    let odd = || Distribution::new(vec![group("odd", [1.25, 2.25, 3.25, 4.25, 5.25])]).unwrap();
    let wanted = ["5", "3.25", "2.25", "4.25", "1.25", "5.25"];
    let mut rt = show(odd());
    enter(&mut rt);
    assert_says(&readout(&mut rt, Key::Home), &wanted);
    assert_says(&table(&mut show(odd())), &wanted);
}

/// `DIC-004`: with the quartiles 2 and 8 fixed, only the median moves from 4 to 6.
#[test]
fn dic004_violins_and_ridgelines_show_the_median() {
    for shape in 0..2 {
        // With a width of 1000 the curves are as good as flat, so that only the mark differs.
        let image = |middle: f64| {
            let data = vec![group("a", [0.0, 2.0, middle, 8.0, 10.0])];
            let mut rt = bare(Distribution::with_bandwidth(data, 1000.0).unwrap());
            rt.state.chart.set_shape(shape);
            paint(&mut rt)
        };
        assert!(
            image(4.0).changed(&image(6.0)).len() > 20,
            "picture {shape}"
        );
    }
}

/// `DIC-004`: with the median and the ends fixed, only the middle half goes from 2 to 8 or from 4 to
/// 6.
#[test]
fn dic004_a_violin_shows_the_middle_half() {
    let image = |quarter: f64| {
        let data = vec![group("a", [0.0, quarter, 5.0, 10.0 - quarter, 10.0])];
        let mut rt = bare(Distribution::with_bandwidth(data, 1000.0).unwrap());
        rt.state.chart.set_shape(0);
        paint(&mut rt)
    };
    assert!(image(2.0).changed(&image(4.0)).len() > 20);
}

/// `DIC-004`: the median of 0, 4, 6 and 10 is 5, where no point stands; with one more 10 it is 6.
#[test]
fn dic004_a_swarm_shows_the_median() {
    let image = |values: &[f64]| {
        let mut rt = bare(Distribution::new(vec![group("a", values.iter().copied())]).unwrap());
        rt.state.chart.set_shape(2);
        paint(&mut rt)
    };
    let [low, high] = [[2.5, 7.5], [7.5, 2.5]]
        .map(|[here, there]| moved_sign(&swarm(&[here]), &[&swarm(&[there])]));
    let across = (high.0 - low.0).abs() > (high.1 - low.1).abs();
    let five = if across {
        f64::midpoint(low.0, high.0)
    } else {
        f64::midpoint(low.1, high.1)
    };
    let all = image(&[0.0, 4.0, 6.0, 10.0]).changed(&image(&[0.0, 4.0, 6.0, 10.0, 10.0]));
    let there = all
        .iter()
        .filter(|(x, y)| ((if across { *x } else { *y }) as f64 - five).abs() < 5.0);
    assert!(there.count() > 5, "a mark at the median");
}

fn swarm(extra: &[f64]) -> crate::harness::Image {
    // Many values of 5 keep the median and the quartiles at 5, whatever is added.
    let values = [0.0, 10.0]
        .into_iter()
        .chain([5.0; 9])
        .chain(extra.iter().copied());
    let mut rt = bare(Distribution::new(vec![group("a", values)]).unwrap());
    rt.state.chart.set_shape(2);
    paint(&mut rt)
}

/// `DIC-005`: 3.75 stands a quarter of the way from 2.5 to 7.5.
#[test]
fn dic005_each_point_stands_at_its_true_value() {
    let images = [2.5, 3.75, 7.5].map(|value| swarm(&[value]));
    let [low, between, high] = [[0, 1, 2], [1, 0, 2], [2, 0, 1]]
        .map(|[at, b, c]| moved_sign(&images[at], &[&images[b], &images[c]]));
    let across = (high.0 - low.0).abs() > (high.1 - low.1).abs();
    let along = |at: (f64, f64)| if across { at.0 } else { at.1 };
    close(
        (along(between) - along(low)) / (along(high) - along(low)),
        0.25,
        0.03,
    );
}

/// `DIC-005`: seven more points of the same value are seven more signs.
#[test]
fn dic005_points_do_not_cover_each_other() {
    let count = |image: crate::harness::Image| image.ink().iter().filter(|i| **i).count() as f64;
    let none = count(swarm(&[]));
    let one = count(swarm(&[7.5])) - none;
    let eight = count(swarm(&[7.5; 8])) - none;
    assert!(
        eight > 6.0 * one,
        "{eight} pixels for eight points, {one} for one"
    );
}

/// `DIC-006`: what is no number is counted, and an empty group keeps its row.
#[test]
fn dic006_missing_values_are_counted_and_an_empty_group_stays() {
    let texts = SpecialMessages::default();
    let values = vec![Some(1.0), None, Some(f64::NAN), Some(3.0), None, None];
    let all = vec![
        BoxGroup::new(id("a"), "Gaps", values),
        BoxGroup::new(id("b"), "Nothing", vec![None]),
    ];
    let data = Distribution::new(all).unwrap();
    assert_eq!(data.groups()[0].values, [1.0, 3.0]);
    assert_eq!(data.groups()[0].figures.missing, 3);
    assert_eq!(data.groups()[0].figures.not_finite, 1);
    let mut rt = show(data);
    let words = said(&mut rt);
    assert_counts(&words, &texts.count_missing, 4);
    assert_counts(&words, &texts.count_not_finite, 1);
    enter(&mut rt);
    assert_eq!(reached(&mut rt), [entry("a"), entry("b")]);
    assert_says(&readout_of_last(&mut rt), &["Nothing"]);
}

fn readout_of_last(rt: &mut crate::harness::Rt) -> Vec<String> {
    press(rt, Key::Escape);
    readout(rt, Key::End)
}

/// `DIC-010`, J2.1: 72 of 90 are 80 % of North and 60 % of all 120.
#[test]
fn dic010_areas_follow_the_values() {
    let data = shares();
    assert_eq!(data.totals(), [90.0, 30.0]);
    close(data.total(), 120.0, 1e-12);
    let found: Vec<_> = data
        .cells()
        .iter()
        .filter(|c| c.reading.value() == Some(60.0))
        .collect();
    assert_eq!(found.len(), 1);
    close(found[0].of_column, 0.75, 1e-12);
    close(found[0].of_all, 0.5, 1e-12);

    let mut rt = show(shares());
    enter(&mut rt);
    let words = readout(&mut rt, Key::Home);
    assert_says(&words, &["72", "80", "60"]);
    assert_eq!(rt.state.chart.current(), Some(value("tea", 0)));
}

/// `DIC-010`: one part changes its color with the order of the series; its pixels are its area.
#[test]
fn dic010_the_drawn_area_is_proportional() {
    // Without names nothing but the parts has ink; a part without value leaves its room empty.
    let image = |of: [f64; 4]| {
        let data = Marimekko::new(
            vec![String::new(), String::new()],
            vec![
                SpecialSeries::new("a", "", vec![Some(of[0]), Some(of[1])]),
                SpecialSeries::new("b", "", vec![Some(of[2]), Some(of[3])]),
            ],
        );
        paint(&mut bare(data.unwrap()))
    };
    // Exchanging the parts of the first column, 3 of 4 wide, moves the border from a fifth to four
    // fifths: 0.75 * 0.6 = 0.45 of the plane. In the second column it is 0.25 * 0.6 = 0.15.
    let start = image([12.0, 4.0, 48.0, 16.0]);
    let first = start.changed(&image([48.0, 4.0, 12.0, 16.0])).len() as f64;
    let second = start.changed(&image([12.0, 16.0, 48.0, 4.0])).len() as f64;
    close(first / second, 3.0, 0.35);
}

/// `DIC-011`: -5 takes no room, is counted and stands in the table.
#[test]
fn dic011_only_values_above_zero_take_room() {
    let make = || {
        Marimekko::new(
            vec!["North".into(), "South".into()],
            vec![
                SpecialSeries::new("tea", "Tea", vec![Some(60.0), None]),
                SpecialSeries::new("milk", "Milk", vec![Some(-5.5), Some(30.0)]),
            ],
        )
        .unwrap()
    };
    assert_eq!(make().totals(), [60.0, 30.0]);
    close(make().total(), 90.0, 1e-12);
    let texts = SpecialMessages::default();
    let words = said(&mut show(make()));
    assert_counts(&words, &texts.count_negative, 1);
    assert_counts(&words, &texts.count_missing, 1);
    assert_says(&table(&mut show(make())), &["-5.5"]);
}

/// `DIC-011`: twice the largest number is no number any more.
#[test]
fn dic011_a_sum_beyond_every_number_is_refused() {
    let columns = vec!["A".to_owned()];
    let series = ["a", "b"].map(|key| SpecialSeries::new(key, key, vec![Some(f64::MAX)]));
    assert!(matches!(
        Marimekko::new(columns, series.to_vec()),
        Err(ModelError::Overflow)
    ));
}

/// `DIC-012`: North has 75 % of all, Tea 80 % of North and 30 % of South.
#[test]
fn dic012_shares_of_columns_and_parts_are_written_where_they_fit() {
    let words = said(&mut show(shares()));
    assert_says(
        &words,
        &[
            "North", "South", "75", "25", "Tea", "80", "20", "Milk", "30", "70",
        ],
    );
    // A part of one thousandth has no room for its name and share.
    let tiny = Marimekko::new(
        vec!["North".into()],
        vec![
            SpecialSeries::new("big", "Big", vec![Some(999.0)]),
            SpecialSeries::new("tiny", "Tiny", vec![Some(1.0)]),
        ],
    );
    let mut rt = bare(tiny.unwrap());
    let drawn: Vec<_> = rt.elements().into_iter().filter_map(|e| e.text).collect();
    assert!(!says(&drawn, "Tiny"), "{drawn:?}");
    settle(&mut rt);
}

/// `DIC-020`, J4.1: one to four bands.
#[test]
fn dic020_a_row_has_one_to_four_bands_of_one_height() {
    for bands in 1..=4 {
        let data = courses().bands(bands).unwrap();
        assert_eq!(data.band_count(), bands);
        // The value farthest from the base 0 is 4.
        assert!(
            data.band_height() * bands as f64 >= 4.0 - 1e-9,
            "all values fit into the bands"
        );
    }
    for bands in [0, 5, usize::MAX] {
        assert!(
            matches!(courses().bands(bands), Err(ModelError::InvalidDomain)),
            "{bands}"
        );
    }
}

/// `DIC-020`: a value fills each band from its foot, all rows by one height.
#[test]
fn dic020_a_value_fills_band_after_band() {
    let data = courses().base(0.0).unwrap().bands(2).unwrap();
    let height = data.band_height();
    close(part(data.filled(height * 1.5, 0)), 1.0, 1e-9);
    close(part(data.filled(height * 1.5, 1)), 0.5, 1e-9);
    close(part(data.filled(height * 0.25, 0)), 0.25, 1e-9);
    close(part(data.filled(height * 0.25, 1)), 0.0, 1e-9);
}

fn part(ends: [f64; 2]) -> f64 {
    (ends[1] - ends[0]).abs()
}

/// `DIC-021`, J3.1: what rises stands at the bottom, what falls hangs from the top, in another color.
#[test]
fn dic021_values_rise_from_the_bottom_and_hang_from_the_top() {
    // The other row makes a band 4 high, so that 2 fills half of it.
    let half = |value: f64| {
        let rows = vec![row("a", &[Some(value); 5]), row("b", &[Some(4.0); 5])];
        let data = Horizon::new(vec![0.0, 1.0, 2.0, 3.0, 4.0], AxisKind::Linear, rows).unwrap();
        paint(&mut bare(data.base(0.0).unwrap().bands(1).unwrap()))
    };
    let none = half(0.0);
    let middle = |image: &crate::harness::Image| {
        let all = image.changed(&none);
        assert!(!all.is_empty());
        all.iter().map(|at| at.1 as f64).sum::<f64>() / all.len() as f64
    };
    let (above, below) = (half(2.0), half(-2.0));
    assert!(
        middle(&above) > middle(&below) + 4.0,
        "above stands low, below hangs high"
    );
    let color = |image: &crate::harness::Image| {
        let all = image.changed(&none);
        image.at(all[all.len() / 2])
    };
    assert_ne!(color(&above), color(&below), "each side has its color");
}

/// `DIC-021`: with four bands of one value the legend names the ends, and the picture gets darker.
#[test]
fn dic021_the_legend_gives_the_values_of_each_band() {
    let rows = vec![row("a", &[Some(40.0), Some(10.0), Some(-20.0)])];
    let data = Horizon::new(vec![0.0, 1.0, 2.0], AxisKind::Linear, rows).unwrap();
    let data = data.base(0.0).unwrap().bands(4).unwrap();
    let height = data.band_height();
    let words = said(&mut show(data));
    for band in [1.0, 2.0, 3.0] {
        assert_says(&words, &[&format!("{}", height * band)]);
    }
}

/// `DIC-021`: the deeper a value reaches, the darker is its color on light ground.
#[test]
fn dic021_each_further_band_is_darker() {
    let image = |value: f64| {
        let rows = vec![row("a", &[Some(value); 5]), row("b", &[Some(4.0); 5])];
        let data = Horizon::new(vec![0.0, 1.0, 2.0, 3.0, 4.0], AxisKind::Linear, rows).unwrap();
        paint(&mut bare(data.base(0.0).unwrap().bands(4).unwrap()))
    };
    let none = image(0.0);
    // Full bands: 1, 2, 3 and 4 of 4.
    let light: Vec<u32> = [1.0, 2.0, 3.0, 4.0]
        .map(|value| {
            let image = image(value);
            let all = image.changed(&none);
            let [r, g, b, _] = image.at(all[all.len() / 2]);
            u32::from(r) + u32::from(g) + u32::from(b)
        })
        .to_vec();
    assert!(light.windows(2).all(|pair| pair[1] < pair[0]), "{light:?}");
}

/// `DIC-022`: a missing value is a hole, and one between two holes a narrow bar.
#[test]
fn dic022_a_missing_value_is_a_gap_and_a_lonely_one_a_bar() {
    let image = |values: [Option<f64>; 5]| {
        let rows = vec![row("a", &values), row("b", &[Some(4.0); 5])];
        let data = Horizon::new(vec![0.0, 1.0, 2.0, 3.0, 4.0], AxisKind::Linear, rows).unwrap();
        paint(&mut bare(data.base(0.0).unwrap().bands(1).unwrap()))
    };
    let v = Some(4.0);
    let none = image([None; 5]);
    let whole = image([v; 5]).changed(&none).len();
    let gap = image([v, v, None, v, v]).changed(&none).len();
    let alone = image([None, None, v, None, None]).changed(&none).len();
    // Two of four steps are left beside the gap.
    close(gap as f64 / whole as f64, 0.5, 0.15);
    assert!(alone > 0 && alone < whole / 4, "{alone} of {whole}");
}

/// `DIC-023`, J4.1: places rise and are numbers.
#[test]
fn dic023_places_have_to_rise() {
    let with = |x: [f64; 3]| {
        Horizon::new(
            x.to_vec(),
            AxisKind::Linear,
            vec![row("a", &[Some(1.0); 3])],
        )
        .map(|_| ())
    };
    assert!(with([0.0, 1.0, 2.0]).is_ok());
    assert!(matches!(
        with([0.0, 2.0, 1.0]),
        Err(ModelError::OutOfOrder { .. })
    ));
    assert!(matches!(
        with([0.0, 1.0, 1.0]),
        Err(ModelError::OutOfOrder { .. })
    ));
    assert!(matches!(
        with([0.0, f64::NAN, 2.0]),
        Err(ModelError::NonFinite { .. })
    ));
    assert!(matches!(
        with([0.0, 1.0, f64::INFINITY]),
        Err(ModelError::NonFinite { .. })
    ));
}

/// `DIC-050`, `DIC-061`: the tables have every group, part and value.
#[test]
fn dic050_dic061_the_table_has_everything() {
    check_table(show(groups()), &["LOW", "TWO", "HIGH", "3", "5", "8"]);
    check_table(
        show(shares()),
        &["North", "South", "Tea", "Milk", "72", "18", "9", "21"],
    );
    check_table(show(courses()), &["UP", "DOWN", "2.5", "-3.5", "-2"]);
}

/// `DIC-050`: each chart has a summary in words.
#[test]
fn dic050_there_is_a_summary_for_assistive_technology() {
    let mark = "summary of the test";
    let words = mark.to_owned();
    let texts = || SpecialMessages::default();
    check_summary(
        groups(),
        mark,
        SpecialMessages {
            distribution_summary: words.clone(),
            ..texts()
        },
    );
    check_summary(
        shares(),
        mark,
        SpecialMessages {
            marimekko_summary: words.clone(),
            ..texts()
        },
    );
    check_summary(
        courses(),
        mark,
        SpecialMessages {
            horizon_summary: words,
            ..texts()
        },
    );
}

/// `DIC-051`, `DIC-052`, `DIC-055`: the keys of the interface.
#[test]
fn dic051_dic052_dic055_every_action_works_by_keyboard() {
    check_keys(show(groups()), &entry("low"), &entry("high"), "LOW");
    check_keys(show(shares()), &value("tea", 0), &value("milk", 1), "Tea");
    check_keys(show(courses()), &value("up", 0), &value("down", 3), "UP");
}

/// `DIC-061`: each part and value is reached by keyboard.
#[test]
fn dic061_each_part_and_value_is_reached_by_keyboard() {
    let mut rt = show(shares());
    enter(&mut rt);
    let all = reached(&mut rt);
    for (series, at) in [("tea", 0), ("tea", 1), ("milk", 0), ("milk", 1)] {
        assert!(all.contains(&value(series, at)), "{series} {at} in {all:?}");
    }
    let mut rt = show(courses());
    enter(&mut rt);
    let all = reached(&mut rt);
    for at in 0..4 {
        assert!(all.contains(&value("up", at)), "{at} in {all:?}");
        assert!(
            at == 2 || all.contains(&value("down", at)),
            "{at} in {all:?}"
        );
    }
}

/// `DIC-052`: a press and a tap select and keep the readout.
#[test]
fn dic052_a_press_and_a_tap_keep_the_readout() {
    check_press(show(groups()));
    check_press(show(shares()));
    check_press(show(courses()));
}

/// `DIC-053`: both sides of the base differ in form, not in color alone.
#[test]
fn dic053_both_sides_of_the_base_differ_by_more_than_color() {
    let image = |sign: f64| {
        let rows = vec![
            row("a", &[Some(sign), Some(2.0 * sign), Some(sign)]),
            row("b", &[Some(4.0); 3]),
        ];
        let data = Horizon::new(vec![0.0, 1.0, 2.0], AxisKind::Linear, rows).unwrap();
        paint(&mut bare(data.base(0.0).unwrap().bands(1).unwrap()))
    };
    assert!(shape_differs(&image(1.0), &image(-1.0)) >= 50);
}

/// `DIC-054`: long numbers are given in full.
#[test]
fn dic054_numbers_are_given_in_full() {
    let long = || {
        let series = vec![SpecialSeries::new(
            "a",
            "A",
            vec![Some(1_234_567.25), Some(400_123.5)],
        )];
        Marimekko::new(vec!["One".into(), "Two".into()], series).unwrap()
    };
    let mut rt = show(long());
    enter(&mut rt);
    assert_says(&readout(&mut rt, Key::Home), &["1234567.25"]);
    assert_says(&table(&mut show(long())), &["1234567.25", "400123.5"]);
}

/// `DIC-055`: no action changes the data of the host.
#[test]
fn dic055_the_data_of_the_host_stay() {
    let mut rt = show(groups());
    let before = format!("{:?}", rt.state.chart.spec());
    enter(&mut rt);
    for key in [
        Key::Home,
        Key::Text("v".into()),
        Key::Down,
        Key::Enter,
        Key::Text("t".into()),
    ] {
        press(&mut rt, key);
    }
    assert_eq!(format!("{:?}", rt.state.chart.spec()), before);
}

/// `DIC-056`: a phone shows everything; cut words are whole in the table.
#[test]
fn dic056_the_charts_fit_into_360_points() {
    let long = "A very long name of a region that no phone has room for in one line";
    let series = vec![SpecialSeries::new(
        "a",
        "Apples",
        vec![Some(5.5), Some(1.5)],
    )];
    let data = Marimekko::new(vec![long.to_owned(), "South".into()], series).unwrap();
    check_narrow(data, &[long, "South", "Apples", "5.5"]);
    check_narrow(groups(), &["LOW", "TWO", "HIGH"]);
    check_narrow(courses(), &["UP", "DOWN", "-3.5"]);
}

/// `DIC-060`, J4.1: each limit holds, and one more is refused.
#[test]
fn dic060_the_limits_are_accepted_and_no_more() {
    let refused = |error: ModelError, name: &str| {
        assert!(
            matches!(error, ModelError::LimitExceeded { limit } if limit == name),
            "{error:?}"
        );
    };
    let values = |count: u32| (0..count).map(|at| f64::from(at % 97));
    assert!(
        Distribution::new(vec![group("a", values(60_000)), group("b", values(40_000))]).is_ok()
    );
    let more = Distribution::new(vec![group("a", values(60_000)), group("b", values(40_001))]);
    refused(more.unwrap_err(), "special.many");

    let horizon = |places: u32, rows: usize| {
        let x: Vec<f64> = (0..places).map(f64::from).collect();
        let all = (0..rows)
            .map(|at| SpecialSeries::new(format!("r{at}"), "R", vec![Some(1.0); places as usize]));
        Horizon::new(x, AxisKind::Linear, all.collect())
    };
    assert!(horizon(5_000, 4).is_ok());
    refused(horizon(5_001, 1).unwrap_err(), "special.places");
    refused(horizon(5_000, 5).unwrap_err(), "special.values");
    refused(horizon(2, 101).unwrap_err(), "special.parts");
    assert!(horizon(2, 100).is_ok());
}

/// `DIC-070`: repeated identities and odd data give errors or a chart, never a panic.
#[test]
fn dic070_odd_data_are_refused_or_said() {
    let twice = Distribution::new(vec![group("a", [1.0]), group("a", [2.0])]);
    assert!(matches!(twice, Err(ModelError::DuplicateId { id: i }) if i == id("a")));
    let twice = vec![row("a", &[Some(1.0)]), row("a", &[Some(2.0)])];
    let twice = Horizon::new(vec![0.0], AxisKind::Linear, twice);
    assert!(matches!(twice, Err(ModelError::DuplicateId { .. })));
    for width in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(
            Distribution::with_bandwidth(vec![group("a", [1.0, 2.0])], width).is_err(),
            "{width}"
        );
    }
    assert!(courses().base(f64::NAN).is_err());
    for odd in [f64::NAN, f64::INFINITY, f64::MAX, f64::MIN] {
        let values = vec![Some(odd), Some(1.0)];
        if let Ok(data) = Distribution::new(vec![BoxGroup::new(id("a"), "A", values.clone())]) {
            settle(&mut show(data));
        }
        let rows = vec![SpecialSeries::new("a", "A", values)];
        if let Ok(data) = Horizon::new(vec![0.0, 1.0], AxisKind::Linear, rows) {
            settle(&mut show(data));
        }
    }
    check_empty(Distribution::new(vec![]));
    check_empty(Marimekko::new(vec![], vec![]));
    check_empty(Horizon::new(vec![], AxisKind::Linear, vec![]));
    check_title_is_text(shares());
}
