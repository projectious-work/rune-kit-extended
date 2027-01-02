//! `polar-charts@v1`

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{
    Polar, PolarMark, PolarSeries, PolarZero, Smith, SmithPoint, SmithSeries, Ternary, TernaryPoint,
};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::charts::SpecialItem;
use rune_kit_extended::view::messages::SpecialMessages;

use crate::harness::{
    Image, Rt, assert_counts, assert_says, bare, check_empty, check_keys, check_narrow,
    check_press, check_summary, check_table, check_title_is_text, close, enter, id, moved_sign,
    paint, plain, reached, readout, rect_of, said, says, shape_differs, show, table,
};
use crate::support::{press, settle};

fn value(series: &str, at: usize) -> SpecialItem {
    SpecialItem::Value {
        series: id(series),
        at,
    }
}

fn entry(key: &str) -> SpecialItem {
    SpecialItem::Entry(id(key))
}

fn series(key: &str, mark: PolarMark, points: &[(f64, f64)]) -> PolarSeries {
    let points = points
        .iter()
        .map(|(angle, value)| (*angle, Some(*value)))
        .collect();
    PolarSeries::new(key, key.to_uppercase(), mark, points)
}

fn wind() -> Polar {
    Polar::new(vec![
        series(
            "day",
            PolarMark::Sectors,
            &[(0.0, 4.5), (90.0, 12.25), (180.0, 7.5), (270.0, 2.5)],
        ),
        series(
            "night",
            PolarMark::Line,
            &[(0.0, 3.5), (90.0, 8.5), (180.0, 1.5), (270.0, 6.5)],
        ),
    ])
    .unwrap()
}

fn parts() -> [String; 3] {
    ["Sand", "Silt", "Clay"].map(str::to_owned)
}

fn one_group() -> Vec<String> {
    vec!["All".to_owned()]
}

fn soils() -> Ternary {
    Ternary::new(
        parts(),
        vec!["Hill".into(), "Valley".into()],
        vec![
            TernaryPoint::new("one", "One", [0.5, 0.25, 0.25]),
            TernaryPoint::new("two", "Two", [1.0, 1.0, 8.0]).group(1),
            TernaryPoint::new("three", "Three", [20.0, 60.0, 20.0]).group(1),
        ],
    )
    .unwrap()
}

fn loads() -> Smith {
    Smith::new(
        50.0,
        vec![
            SmithSeries::new(
                "before",
                "Before",
                vec![
                    SmithPoint::new(100.0, 150.0, 0.0),
                    SmithPoint::new(200.0, 25.0, 40.5),
                ],
            ),
            SmithSeries::new("after", "After", vec![SmithPoint::new(100.0, 50.0, 0.0)]),
        ],
    )
    .unwrap()
}

/// One image with one sign for each of the points, everything else alike.
fn signs(images: &[Image]) -> Vec<(f64, f64)> {
    (0..images.len())
        .map(|at| {
            let others: Vec<&Image> = (0..images.len())
                .filter(|o| *o != at)
                .map(|o| &images[o])
                .collect();
            moved_sign(&images[at], &others)
        })
        .collect()
}

fn polar_signs(zero: PolarZero, points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let images: Vec<Image> = points
        .iter()
        .map(|point| {
            let data = Polar::new(vec![series("a", PolarMark::Points, &[*point])]).unwrap();
            paint(&mut bare(data.scale(0.0, 10.0).unwrap().zero(zero)))
        })
        .collect();
    signs(&images)
}

fn between(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (f64::midpoint(a.0, b.0), f64::midpoint(a.1, b.1))
}

/// `PLC-001`, J1.1: with a compass 0 degrees is up, 90 right, 180 down and 270 left.
#[test]
fn plc001_a_compass_starts_at_the_top_and_goes_clockwise() {
    let all = polar_signs(
        PolarZero::Compass,
        &[(0.0, 8.0), (90.0, 8.0), (180.0, 8.0), (270.0, 8.0)],
    );
    let middle = between(all[0], all[2]);
    let far = middle.1 - all[0].1;
    assert!(far > 50.0, "0 degrees is above the middle");
    for (at, wanted) in [
        (0, (0.0, -far)),
        (1, (far, 0.0)),
        (2, (0.0, far)),
        (3, (-far, 0.0)),
    ] {
        close(all[at].0 - middle.0, wanted.0, 3.0);
        close(all[at].1 - middle.1, wanted.1, 3.0);
    }
}

/// `PLC-001`: otherwise 0 degrees is right, and 90 is up.
#[test]
fn plc001_zero_at_the_right_goes_against_the_clock() {
    let all = polar_signs(
        PolarZero::Right,
        &[(0.0, 8.0), (90.0, 8.0), (180.0, 8.0), (270.0, 8.0)],
    );
    let middle = between(all[0], all[2]);
    let far = all[0].0 - middle.0;
    assert!(far > 50.0, "0 degrees is right of the middle");
    for (at, wanted) in [(1, (0.0, -far)), (2, (-far, 0.0)), (3, (0.0, far))] {
        close(all[at].0 - middle.0, wanted.0, 3.0);
        close(all[at].1 - middle.1, wanted.1, 3.0);
    }
    let data = Polar::new(vec![series("a", PolarMark::Points, &[(0.0, 1.0)])]).unwrap();
    assert_eq!(data.zero(PolarZero::Right).zero_at(), PolarZero::Right);
}

/// `PLC-001`: 405 and -315 degrees are 45 degrees.
#[test]
fn plc001_angles_go_on_around_the_circle() {
    let image = |angle: f64| {
        let data = Polar::new(vec![series("a", PolarMark::Points, &[(angle, 8.0)])]).unwrap();
        paint(&mut bare(data.scale(0.0, 10.0).unwrap()))
    };
    let here = image(45.0);
    assert!(here.changed(&image(405.0)).len() < 10);
    assert!(here.changed(&image(-315.0)).len() < 10);
    assert!(here.changed(&image(90.0)).len() > 20);
}

/// `PLC-002`, J1.1: 4 of 10 is half as far from the middle as 8 of 10.
#[test]
fn plc002_the_distance_is_proportional_to_the_value() {
    let all = polar_signs(
        PolarZero::Compass,
        &[(90.0, 8.0), (270.0, 8.0), (90.0, 4.0), (90.0, 2.0)],
    );
    let middle = between(all[0], all[1]);
    let far = all[0].0 - middle.0;
    close((all[2].0 - middle.0) / far, 0.5, 0.03);
    close((all[3].0 - middle.0) / far, 0.25, 0.03);
}

/// `PLC-002`: from zero to the largest value, or from the smallest one where that is below zero.
#[test]
fn plc002_the_scale_starts_at_zero_or_below() {
    let with = |low: f64| {
        Polar::new(vec![series(
            "a",
            PolarMark::Line,
            &[(0.0, low), (90.0, 8.0)],
        )])
        .unwrap()
    };
    assert_eq!(with(3.0).ends(), [0.0, 8.0]);
    assert_eq!(with(-2.0).ends(), [-2.0, 8.0]);
    close(with(3.0).along(2.0), 0.25, 1e-12);
    close(with(-2.0).along(3.0), 0.5, 1e-12);
    let own = with(3.0).scale(-10.0, 10.0).unwrap();
    assert_eq!(own.ends(), [-10.0, 10.0]);
    close(own.along(5.0), 0.75, 1e-12);
}

/// `PLC-002`: 17.5 on a scale to 10 stands at its end and is read as 17.5.
#[test]
fn plc002_a_value_beyond_the_scale_stands_at_the_end_and_is_read_in_full() {
    let data = |value: f64| {
        let data = Polar::new(vec![series("a", PolarMark::Points, &[(90.0, value)])]).unwrap();
        data.scale(0.0, 10.0).unwrap()
    };
    assert!(data(1.0).beyond(17.5) && !data(1.0).beyond(10.0));
    let end = paint(&mut bare(data(10.0)));
    assert!(
        end.changed(&paint(&mut bare(data(17.5)))).len() < 60,
        "both stand at the end"
    );
    assert!(end.changed(&paint(&mut bare(data(5.0)))).len() > 60);
    let mut rt = show(data(17.5));
    enter(&mut rt);
    assert_says(&readout(&mut rt, Key::Home), &["90", "17.5"]);
}

/// `PLC-003`: sectors of two series share the room of an angle; those of two angles never meet.
#[test]
fn plc003_sectors_stand_side_by_side() {
    let all = |second: f64, angles: [f64; 2]| {
        let make = |key: &str, value: f64| {
            series(
                key,
                PolarMark::Sectors,
                &[(angles[0], value), (angles[1], value)],
            )
        };
        let data = Polar::new(vec![make("a", 8.0), make("b", second)]).unwrap();
        paint(&mut bare(data.scale(0.0, 10.0).unwrap()))
    };
    // If sectors of the second series lay on those of the first, the smaller first ones would be
    // hidden or the second would change no more than a rim.
    let none = {
        let empty = PolarSeries::new(
            "a",
            "A",
            PolarMark::Sectors,
            vec![(0.0, None), (90.0, None)],
        );
        let other = PolarSeries::new(
            "b",
            "B",
            PolarMark::Sectors,
            vec![(0.0, None), (90.0, None)],
        );
        paint(&mut bare(
            Polar::new(vec![empty, other])
                .unwrap()
                .scale(0.0, 10.0)
                .unwrap(),
        ))
    };
    let both = all(8.0, [0.0, 90.0]).changed(&none).len() as f64;
    let first = all(0.0, [0.0, 90.0]).changed(&none).len() as f64;
    close(both / first, 2.0, 0.3);
}

/// `PLC-003`: three sectors, two of them 10 degrees apart, do not cover each other.
#[test]
fn plc003_sectors_of_different_angles_do_not_cover_each_other() {
    let image = |values: [Option<f64>; 3]| {
        let points = [0.0, 10.0, 180.0].into_iter().zip(values).collect();
        let data = Polar::new(vec![PolarSeries::new("a", "A", PolarMark::Sectors, points)]);
        paint(&mut bare(data.unwrap().scale(0.0, 10.0).unwrap()))
    };
    let none = image([None, None, None]);
    let count = |values| image(values).changed(&none).len() as f64;
    let v = Some(9.0);
    let (first, second) = (count([v, None, None]), count([None, v, None]));
    close(count([v, v, None]) / (first + second), 1.0, 0.1);
}

/// `PLC-003`: a hole in a line, a sign for a value between two holes, and no angle without number.
#[test]
fn plc003_a_missing_value_interrupts_a_line() {
    let image = |values: [Option<f64>; 5]| {
        let points = [0.0, 40.0, 80.0, 120.0, 160.0]
            .into_iter()
            .zip(values)
            .collect();
        let data = Polar::new(vec![PolarSeries::new("a", "A", PolarMark::Line, points)]);
        paint(&mut bare(data.unwrap().scale(0.0, 10.0).unwrap()))
    };
    let v = Some(8.0);
    let none = image([None; 5]);
    let whole = image([v; 5]).changed(&none).len();
    let gap = image([v, v, None, v, v]).changed(&none).len();
    let alone = image([None, None, v, None, None]).changed(&none).len();
    assert!(
        gap * 4 < whole * 3,
        "{gap} of {whole} pixels: two of four pieces are left"
    );
    assert!(alone > 10 && alone < whole / 2, "a lonely value is a sign");
    for odd in [f64::NAN, f64::INFINITY] {
        let data = Polar::new(vec![series(
            "a",
            PolarMark::Line,
            &[(0.0, 1.0), (odd, 1.0)],
        )]);
        assert!(matches!(data, Err(ModelError::NonFinite { .. })), "{odd}");
    }
}

fn ternary(points: [f64; 3]) -> Ternary {
    Ternary::new(
        parts(),
        one_group(),
        vec![TernaryPoint::new("a", "A", points)],
    )
    .unwrap()
}

/// `PLC-010`, J2.1: equal parts lie in the middle of the three corners, half and half on a side.
#[test]
fn plc010_a_mixture_stands_where_its_shares_put_it() {
    let mixtures = [
        [8.0, 1.0, 1.0],
        [1.0, 8.0, 1.0],
        [1.0, 1.0, 8.0],
        [1.0, 1.0, 1.0],
        [4.5, 4.5, 1.0],
    ];
    let all = signs(&mixtures.map(|m| paint(&mut bare(ternary(m)))));
    let mean = |parts: [f64; 3]| {
        let of =
            |pick: fn(&(f64, f64)) -> f64| (0..3).map(|at| parts[at] * pick(&all[at])).sum::<f64>();
        (of(|at| at.0), of(|at| at.1))
    };
    assert!(
        (all[0].0 - all[1].0).hypot(all[0].1 - all[1].1) > 100.0,
        "{all:?}"
    );
    let middle = mean([1.0 / 3.0; 3]);
    close(all[3].0, middle.0, 3.0);
    close(all[3].1, middle.1, 3.0);
    let side = mean([0.5, 0.5, 0.0]);
    close(all[4].0, side.0, 3.0);
    close(all[4].1, side.1, 3.0);
}

/// `PLC-010`, J2.1: kilograms and shares of the same mixture give the same place.
#[test]
fn plc010_any_unit_will_do() {
    let shares = TernaryPoint::new("a", "A", [30.0, 60.0, 30.0])
        .shares()
        .unwrap();
    for (found, wanted) in shares.into_iter().zip([0.25, 0.5, 0.25]) {
        close(found, wanted, 1e-12);
    }
    let kilograms = paint(&mut bare(ternary([30.0, 60.0, 30.0])));
    assert!(
        kilograms
            .changed(&paint(&mut bare(ternary([0.25, 0.5, 0.25]))))
            .len()
            < 10
    );
}

/// `PLC-011`: such a mixture has no place, but a line in the table and in the count.
#[test]
fn plc011_a_mixture_without_shares_is_listed_and_counted() {
    let odd = [
        [-1.0, 2.0, 3.0],
        [0.0, 0.0, 0.0],
        [f64::NAN, 1.0, 1.0],
        [1.0, f64::INFINITY, 1.0],
    ];
    for parts in odd {
        assert_eq!(
            TernaryPoint::new("a", "A", parts).shares(),
            None,
            "{parts:?}"
        );
    }
    let make =
        || {
            let mut points = vec![TernaryPoint::new("good", "Good", [1.0, 1.0, 2.0])];
            points.extend(odd.iter().enumerate().map(|(at, parts)| {
                TernaryPoint::new(format!("odd{at}"), format!("Odd {at}"), *parts)
            }));
            Ternary::new(parts(), one_group(), points).unwrap()
        };
    let words = said(&mut show(make()));
    assert_counts(&words, &SpecialMessages::default().count_no_place, 4);
    assert_says(
        &table(&mut show(make())),
        &["Good", "Odd 0", "Odd 1", "Odd 2", "Odd 3"],
    );
    // Two mixtures without a place give the same picture: neither is drawn.
    let bad = Ternary::new(
        parts(),
        one_group(),
        vec![TernaryPoint::new("a", "A", odd[0])],
    )
    .unwrap();
    let worse = Ternary::new(
        parts(),
        one_group(),
        vec![TernaryPoint::new("a", "A", odd[1])],
    )
    .unwrap();
    assert!(
        paint(&mut bare(bad))
            .changed(&paint(&mut bare(worse)))
            .len()
            < 10
    );
}

/// `PLC-012`: the three parts are named at the corners.
#[test]
fn plc012_each_part_is_named() {
    assert_says(&said(&mut bare(soils())), &["Sand", "Silt", "Clay"]);
}

/// `PLC-012`: each name stands at the corner of its part, and each side has numbers of its own.
#[test]
fn plc012_names_stand_at_their_corners_and_shares_along_the_sides() {
    let mixtures = [[98.0, 1.0, 1.0], [1.0, 98.0, 1.0], [1.0, 1.0, 98.0]];
    let corners = signs(&mixtures.map(|m| paint(&mut bare(ternary(m)))))
        .into_iter()
        .map(|(x, y)| (x / 2.0, y / 2.0))
        .collect::<Vec<_>>();
    let rt = bare(ternary([1.0, 1.0, 1.0]));
    let middle =
        |[x, y, width, height]: [f32; 4]| (f64::from(x + width / 2.0), f64::from(y + height / 2.0));
    let far = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1);
    for (at, name) in parts().iter().enumerate() {
        let here = middle(rect_of(&rt, name));
        for (other, corner) in corners.iter().enumerate() {
            assert!(
                other == at || far(here, corners[at]) < far(here, *corner),
                "{name} stands at corner {other}"
            );
        }
    }
    // The way over a place on a side is as long as the side.
    let detour = |at: (f64, f64), side: usize| {
        let (a, b) = (corners[side], corners[(side + 1) % 3]);
        far(at, a) + far(at, b) - far(a, b)
    };
    let mut numbers = [0; 3];
    for element in rt.elements() {
        let is_number = |text: &String| {
            plain(text)
                .trim_end_matches('%')
                .parse::<f64>()
                .is_ok_and(|share| (0.0..=100.0).contains(&share))
        };
        if element.text.as_ref().is_some_and(is_number) {
            let at = middle(element.rect);
            let side = (0..3).min_by(|a, b| detour(at, *a).total_cmp(&detour(at, *b)));
            numbers[side.unwrap()] += 1;
        }
    }
    assert!(
        numbers.iter().all(|count| *count > 0),
        "numbers along the sides: {numbers:?}"
    );
}

/// `PLC-020`: 150 ohms at 50 are z = 3, (3 - 1) / (3 + 1) = 0.5; j50 is z = j, (j - 1) / (j + 1) = j.
#[test]
fn plc020_the_reflection_follows_from_the_reference() {
    let smith = loads();
    close(smith.reference(), 50.0, 0.0);
    let cases = [
        ([150.0, 0.0], [0.5, 0.0]),
        ([50.0, 0.0], [0.0, 0.0]),
        ([0.0, 0.0], [-1.0, 0.0]),
        ([0.0, 50.0], [0.0, 1.0]),
        ([0.0, -50.0], [0.0, -1.0]),
        // z = 1 + j: j / (2 + j) = (1 + 2j) / 5.
        ([50.0, 50.0], [0.2, 0.4]),
    ];
    for (impedance, wanted) in cases {
        let found = smith.reflection(impedance).unwrap();
        close(found[0], wanted[0], 1e-12);
        close(found[1], wanted[1], 1e-12);
    }
}

/// `PLC-020`, J4.1: the reference is above zero.
#[test]
fn plc020_a_reference_that_is_not_above_zero_is_refused() {
    for reference in [0.0, -50.0, f64::NAN] {
        assert!(
            matches!(
                Smith::new(reference, vec![]),
                Err(ModelError::InvalidDomain)
            ),
            "{reference}"
        );
    }
}

/// `PLC-020`: reflections -0.6, 0.6 and 0.6j stand left, right and above, all equally far.
#[test]
fn plc020_an_impedance_is_drawn_by_its_reflection() {
    // z = (1 + g) / (1 - g): 0.25, 4 and (1 + 0.6j) / (1 - 0.6j) = (0.64 + 1.2j) / 1.36.
    let impedances = [
        [12.5, 0.0],
        [200.0, 0.0],
        [50.0 * 0.64 / 1.36, 50.0 * 1.2 / 1.36],
    ];
    let all = signs(&impedances.map(|[resistance, reactance]| {
        let point = SmithPoint::new(None, resistance, reactance);
        let data = Smith::new(50.0, vec![SmithSeries::new("a", "A", vec![point])]).unwrap();
        paint(&mut bare(data))
    }));
    let middle = between(all[0], all[1]);
    let far = all[1].0 - middle.0;
    assert!(far > 50.0, "{all:?}");
    close(all[2].0, middle.0, 3.0);
    close(middle.1 - all[2].1, far, 3.0);
}

/// `PLC-021`, J4.1: a negative resistance and odd numbers are listed and counted.
#[test]
fn plc021_an_odd_impedance_is_listed_and_counted() {
    let smith = loads();
    for odd in [[-5.5, 10.0], [f64::NAN, 0.0], [10.0, f64::INFINITY]] {
        assert_eq!(smith.reflection(odd), None, "{odd:?}");
    }
    let make = || {
        let points = vec![
            SmithPoint::new(100.0, 75.0, 0.0),
            SmithPoint::new(200.0, -5.5, 10.0),
            SmithPoint::new(300.0, f64::NAN, 0.0),
        ];
        Smith::new(50.0, vec![SmithSeries::new("a", "A", points)]).unwrap()
    };
    assert_counts(
        &said(&mut show(make())),
        &SpecialMessages::default().count_no_place,
        2,
    );
    assert_says(&table(&mut show(make())), &["100", "200", "300", "-5.5"]);
}

/// `PLC-022`, J3.1: a reflection of 0.5 gives (1 + 0.5) / (1 - 0.5) = 3.
#[test]
fn plc022_frequency_impedance_reflection_and_ratio_are_given() {
    close(Smith::standing_wave([0.5, 0.0]).unwrap(), 3.0, 1e-12);
    close(Smith::standing_wave([0.3, -0.4]).unwrap(), 3.0, 1e-12);
    close(Smith::standing_wave([0.0, 0.0]).unwrap(), 1.0, 1e-12);
    assert_eq!(Smith::standing_wave([-1.0, 0.0]), None, "a full reflection");
    assert_eq!(Smith::standing_wave([0.0, 1.0]), None, "a full reflection");

    let mut rt = show(loads());
    enter(&mut rt);
    assert_says(&readout(&mut rt, Key::Home), &["100", "150", "0.5", "3"]);
    assert_says(&readout(&mut rt, Key::Right), &["200", "25", "40.5"]);
    assert_says(
        &table(&mut show(loads())),
        &["100", "150", "0.5", "200", "25", "40.5"],
    );
}

/// `PLC-050`, `PLC-061`: the tables have every value and mixture.
#[test]
fn plc050_plc061_the_table_has_everything() {
    let all = [
        "DAY", "NIGHT", "270", "4.5", "12.25", "7.5", "2.5", "3.5", "8.5", "1.5", "6.5",
    ];
    check_table(show(wind()), &all);
    check_table(
        show(soils()),
        &[
            "One", "Two", "Three", "Hill", "Valley", "Sand", "Silt", "Clay",
        ],
    );
    check_table(show(loads()), &["Before", "After", "150", "40.5"]);
}

/// `PLC-050`: each chart has a summary in words.
#[test]
fn plc050_there_is_a_summary_for_assistive_technology() {
    let mark = "summary of the test";
    let words = mark.to_owned();
    let texts = || SpecialMessages::default();
    check_summary(
        wind(),
        mark,
        SpecialMessages {
            polar_summary: words.clone(),
            ..texts()
        },
    );
    check_summary(
        soils(),
        mark,
        SpecialMessages {
            ternary_summary: words.clone(),
            ..texts()
        },
    );
    check_summary(
        loads(),
        mark,
        SpecialMessages {
            smith_summary: words,
            ..texts()
        },
    );
}

/// `PLC-051`, `PLC-052`, `PLC-055`: the keys of the interface.
#[test]
fn plc051_plc052_plc055_every_action_works_by_keyboard() {
    check_keys(show(wind()), &value("day", 0), &value("night", 3), "DAY");
    check_keys(show(soils()), &entry("one"), &entry("three"), "One");
    check_keys(
        show(loads()),
        &value("before", 0),
        &value("after", 0),
        "Before",
    );
}

/// `PLC-061`: each value is reached by keyboard.
#[test]
fn plc061_each_value_is_reached_by_keyboard() {
    let mut rt = show(wind());
    enter(&mut rt);
    let all = reached(&mut rt);
    for at in 0..4 {
        assert!(
            all.contains(&value("day", at)) && all.contains(&value("night", at)),
            "{all:?}"
        );
    }
    let mut rt = show(soils());
    enter(&mut rt);
    let all = reached(&mut rt);
    assert!(
        ["one", "two", "three"]
            .iter()
            .all(|key| all.contains(&entry(key))),
        "{all:?}"
    );
    let mut rt = show(loads());
    enter(&mut rt);
    let all = reached(&mut rt);
    for item in [value("before", 0), value("before", 1), value("after", 0)] {
        assert!(all.contains(&item), "{item:?} in {all:?}");
    }
}

/// `PLC-052`: a press and a tap select and keep the readout.
#[test]
fn plc052_a_press_and_a_tap_keep_the_readout() {
    check_press(show(wind()));
    check_press(show(soils()));
    check_press(show(loads()));
}

fn alone(mut rt: Rt, hidden: &str) -> Image {
    rt.state.chart.set_shown(&id(hidden), false);
    settle(&mut rt);
    paint(&mut rt)
}

/// `PLC-053`: two lines, two groups and two loads with the same values differ in form.
#[test]
fn plc053_series_and_groups_differ_by_more_than_color() {
    let points = [(0.0, 5.0), (90.0, 8.0), (200.0, 6.0)];
    let line = |key| series(key, PolarMark::Line, &points);
    let lines = || bare(Polar::new(vec![line("a"), line("b")]).unwrap());
    assert!(shape_differs(&alone(lines(), "a"), &alone(lines(), "b")) >= 20);

    let mixture = |group: usize| {
        let point = TernaryPoint::new("a", "A", [1.0, 1.0, 1.0]).group(group);
        let groups = vec!["Hill".into(), "Valley".into()];
        paint(&mut bare(
            Ternary::new(parts(), groups, vec![point]).unwrap(),
        ))
    };
    assert!(shape_differs(&mixture(0), &mixture(1)) >= 8);

    let load = |key: &str| {
        SmithSeries::new(
            key,
            key,
            vec![
                SmithPoint::new(1.0, 20.0, 5.0),
                SmithPoint::new(2.0, 90.0, 40.0),
            ],
        )
    };
    let loads = || bare(Smith::new(50.0, vec![load("a"), load("b")]).unwrap());
    assert!(shape_differs(&alone(loads(), "a"), &alone(loads(), "b")) >= 8);
}

/// `PLC-054`: long numbers are given in full.
#[test]
fn plc054_numbers_are_given_in_full() {
    let long = || {
        let points = [(12.5, 1_234_567.25), (90.0, 400_123.5)];
        Polar::new(vec![series("a", PolarMark::Line, &points)]).unwrap()
    };
    let mut rt = show(long());
    enter(&mut rt);
    assert_says(&readout(&mut rt, Key::Home), &["12.5", "1234567.25"]);
    assert_says(&table(&mut show(long())), &["1234567.25", "400123.5"]);
}

/// `PLC-055`: no action changes the data of the host.
#[test]
fn plc055_the_data_of_the_host_stay() {
    let mut rt = show(wind());
    let before = format!("{:?}", rt.state.chart.spec());
    enter(&mut rt);
    for key in [
        Key::Home,
        Key::Right,
        Key::Enter,
        Key::Escape,
        Key::Text("t".into()),
    ] {
        press(&mut rt, key);
    }
    assert_eq!(format!("{:?}", rt.state.chart.spec()), before);
}

/// `PLC-056`: a phone shows everything; cut words are whole in the table.
#[test]
fn plc056_the_charts_fit_into_360_points() {
    let long = "A very long name of a place that no phone has room for in one line";
    let points = vec![TernaryPoint::new("a", long, [1.0, 2.0, 1.0])];
    check_narrow(
        Ternary::new(parts(), one_group(), points).unwrap(),
        &[long, "Sand", "Silt", "Clay"],
    );
    check_narrow(wind(), &["DAY", "NIGHT", "12.25"]);
    check_narrow(loads(), &["Before", "After", "40.5"]);
}

/// `PLC-060`: 20,000 values in 100 series are accepted, one more of either is not.
#[test]
fn plc060_the_limits_are_accepted_and_no_more() {
    let with = |count: usize, values: usize| {
        let points: Vec<_> = (0..values).map(|at| (at as f64, Some(1.0))).collect();
        let all = (0..count)
            .map(|at| PolarSeries::new(format!("s{at}"), "S", PolarMark::Line, points.clone()));
        Polar::new(all.collect())
    };
    let refused = |error: ModelError, name: &str| {
        assert!(
            matches!(error, ModelError::LimitExceeded { limit } if limit == name),
            "{error:?}"
        );
    };
    assert!(with(100, 200).is_ok());
    refused(with(1, 20_001).unwrap_err(), "special.values");
    refused(with(101, 1).unwrap_err(), "special.parts");
    let point = |at: usize| SmithPoint::new(at as f64, 50.0, 0.0);
    let smith = |count| {
        Smith::new(
            50.0,
            vec![SmithSeries::new("a", "A", (0..count).map(point).collect())],
        )
    };
    assert!(smith(20_000).is_ok());
    refused(smith(20_001).unwrap_err(), "special.values");
}

/// `PLC-070`: repeated identities and odd data give errors or a chart, never a panic.
#[test]
fn plc070_odd_data_are_refused_or_said() {
    let twice = [1, 2].map(|_| series("a", PolarMark::Line, &[(0.0, 1.0)]));
    assert!(
        matches!(Polar::new(twice.to_vec()), Err(ModelError::DuplicateId { id: i }) if i == id("a"))
    );
    let point = || TernaryPoint::new("a", "A", [1.0; 3]);
    let twice = Ternary::new(parts(), one_group(), vec![point(), point()]);
    assert!(matches!(twice, Err(ModelError::DuplicateId { .. })));
    let load = || SmithSeries::new("a", "A", vec![]);
    assert!(matches!(
        Smith::new(50.0, vec![load(), load()]),
        Err(ModelError::DuplicateId { .. })
    ));
    let unknown = Ternary::new(parts(), vec!["Hill".into()], vec![point().group(1)]);
    assert!(matches!(unknown, Err(ModelError::UnknownId { .. })));
    for ends in [[5.0, 5.0], [0.0, f64::NAN], [0.0, f64::INFINITY]] {
        assert!(wind().scale(ends[0], ends[1]).is_err(), "{ends:?}");
    }
    for odd in [f64::NAN, f64::INFINITY, f64::MAX, f64::MIN] {
        if let Ok(data) = Polar::new(vec![series(
            "a",
            PolarMark::Sectors,
            &[(0.0, odd), (1.0, 1.0)],
        )]) {
            let words = said(&mut show(data));
            assert!(says(&words, "A"));
        }
        if let Ok(data) = Polar::new(vec![series("a", PolarMark::Line, &[(f64::MAX, 1.0)])]) {
            settle(&mut show(data));
        }
    }
    check_empty(Polar::new(vec![]));
    check_empty(Ternary::new(parts(), one_group(), vec![]));
    check_empty(Smith::new(50.0, vec![]));
    check_title_is_text(soils());
}
