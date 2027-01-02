//! `tally-and-lens@v1`

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{
    Detail, Shade, SpecialSpec, Tally, TallyGroup, TallyTone, Xy, XyAxis, XyMark, XySeries,
};
use rune_kit_extended::model::export::SheetCell;
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::{Key, TouchPhase};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{SpecialEvent, SpecialItem};
use rune_kit_extended::view::messages::{ChartMessages, SpecialMessages};

use crate::harness::{
    Image, Rt, SIZE, assert_says, bare, check_empty, check_keys, check_narrow, check_press,
    check_summary, check_table, check_title_is_text, click_at, close, contrast, drag, enter,
    hover_at, id, middle_of, moved_sign, new_texts, open, paint, places, reached, readout, rect_of,
    said, show,
};
use crate::support::{press, settle};

fn entry(key: &str) -> SpecialItem {
    SpecialItem::Entry(id(key))
}

fn point(at: usize) -> SpecialItem {
    SpecialItem::Value {
        series: id("a"),
        at,
    }
}

/// 30 + 15 + 15 + 0 = 60 guests.
fn survey() -> Tally {
    Tally::new(vec![
        TallyGroup::new("yes", "Gladly", 15).tone(TallyTone::Best),
        TallyGroup::new("maybe", "Perhaps", 15).tone(TallyTone::Neutral),
        TallyGroup::new("never", "Never ever", 0).tone(TallyTone::Worst),
        TallyGroup::new("open", "No answer", 30).tone(TallyTone::Open),
    ])
    .unwrap()
    .of("guests")
}

/// `TAL-001`, `TAL-003`, J1.1: a quarter, a quarter, nothing and a half, clockwise from the top.
#[test]
fn tal001_groups_follow_each_other_clockwise_from_the_top() {
    let data = survey();
    assert_eq!(data.total(), 60);
    for (at, share) in [(0, 0.25), (1, 0.25), (2, 0.0), (3, 0.5)] {
        close(data.share(at).unwrap(), share, 1e-12);
    }
    let mut rt = open(
        SpecialSpec::new("Guests", survey()),
        (400.0, 400.0),
        Kit::neutral(false),
        false,
    );
    let all = places(&mut rt, [60.0, 60.0, 340.0, 340.0], 14.0);
    let [yes, maybe, half] = ["yes", "maybe", "open"].map(|key| middle_of(&all, &entry(key)));
    assert!(yes.1 < maybe.1, "the first quarter is above the second");
    assert!(
        half.0 < yes.0 && half.0 < maybe.0,
        "the second half is on the left"
    );
    assert!(
        yes.1 < half.1 && half.1 < maybe.1,
        "its middle lies between both quarters"
    );
}

/// `TAL-003`, J1.1: name, count and share of each group.
#[test]
fn tal003_each_group_has_name_count_and_share_beside_it() {
    let mut rt = bare(survey());
    assert_says(
        &said(&mut rt),
        &["Gladly", "15", "25", "Perhaps", "No answer", "30", "50"],
    );
    // No name lies on another one.
    let names = ["Gladly", "Perhaps", "No answer", "Never ever"];
    let drawn: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| {
            e.text
                .as_deref()
                .is_some_and(|text| names.iter().any(|n| text.contains(n)))
        })
        .map(|e| e.rect)
        .collect();
    for (at, a) in drawn.iter().enumerate() {
        for b in &drawn[at + 1..] {
            let apart = a[0] + a[2] <= b[0] + 0.5
                || b[0] + b[2] <= a[0] + 0.5
                || a[1] + a[3] <= b[1] + 0.5
                || b[1] + b[3] <= a[1] + 0.5;
            assert!(apart, "{a:?} and {b:?}");
        }
    }
}

/// `TAL-004`, J1.2: at 360 points each name is there as a whole.
#[test]
fn tal004_names_are_whole_on_a_phone() {
    let spec = SpecialSpec::new("Guests", survey());
    let mut rt = open(spec, (360.0, 560.0), Kit::neutral(false), false);
    assert_says(
        &said(&mut rt),
        &["Gladly", "Perhaps", "Never ever", "No answer"],
    );
    for name in ["Gladly", "Perhaps", "Never ever", "No answer"] {
        let shown = |e: &rune_kit_extended::rune::ElementInfo| {
            e.text.as_deref().is_some_and(|text| text.contains(name))
        };
        let found = rt.elements().into_iter().find(shown);
        let [x, _, width, _] = found.unwrap_or_else(|| panic!("{name} is drawn")).rect;
        assert!(x >= 0.0 && x + width <= 360.0, "{name} is cut");
    }
}

/// `TAL-004`: a chart too small for a list is a ring; the table has the names.
#[test]
fn tal004_a_tiny_chart_keeps_its_names_in_the_table() {
    let spec = SpecialSpec::new("Guests", survey());
    let mut rt = open(spec, (120.0, 120.0), Kit::neutral(false), false);
    enter(&mut rt);
    assert_says(&readout(&mut rt, Key::Home), &["Gladly"]);
    press(&mut rt, Key::Text("t".into()));
    assert!(rt.state.chart.shows_table());
}

/// `TAL-005`: the number of all things and their noun.
#[test]
fn tal005_the_middle_says_how_many_of_what() {
    assert_eq!(survey().noun(), "guests");
    assert_says(&said(&mut bare(survey())), &["60", "guests"]);
}

/// The color that most pixels around these places have, apart from the ground.
fn main_color(image: &Image, places: &[(f32, f32)]) -> [u8; 4] {
    let ground = image.pixels[0];
    let mut counts: BTreeMap<[u8; 4], usize> = BTreeMap::new();
    for (x, y) in places {
        let (x, y) = ((x * 2.0) as usize, (y * 2.0) as usize);
        for at in (0..144).map(|i| (x - 6 + i % 12, y - 6 + i / 12)) {
            if image.at(at) != ground {
                *counts.entry(image.at(at)).or_default() += 1;
            }
        }
    }
    let most = counts.into_iter().max_by_key(|(_, count)| *count);
    most.expect("the group is drawn").0
}

/// `TAL-006`: the ring has another color for each meaning, and the words beside it differ too.
#[test]
fn tal006_the_color_follows_the_meaning() {
    let tones = [
        TallyTone::Best,
        TallyTone::Good,
        TallyTone::Neutral,
        TallyTone::Bad,
        TallyTone::Worst,
        TallyTone::Open,
    ];
    let ring = |tone| {
        let groups = vec![
            TallyGroup::new("a", "A", 6).tone(tone),
            TallyGroup::new("b", "B", 6),
        ];
        let spec = SpecialSpec::new("Guests", Tally::new(groups).unwrap());
        open(spec, (400.0, 400.0), Kit::neutral(false), false)
    };
    let looks = tones.map(|tone| {
        let all = places(&mut ring(tone), [60.0, 60.0, 340.0, 340.0], 14.0);
        let own: Vec<_> = all
            .iter()
            .filter(|(_, item)| *item == entry("a"))
            .map(|(at, _)| *at)
            .collect();
        let mut rt = ring(tone);
        (main_color(&paint(&mut rt), &own), said(&mut rt))
    });
    for (at, (color, words)) in looks.iter().enumerate() {
        for (other, (its_color, its_words)) in looks.iter().enumerate().skip(at + 1) {
            assert_ne!(color, its_color, "meanings {at} and {other}");
            assert_ne!(words, its_words, "meanings {at} and {other}");
        }
    }
}

/// `TAL-007`, J1.3: the empty group is named, and keys and pointer reach it.
#[test]
fn tal007_a_group_without_anything_stays() {
    let mut rt = bare(survey());
    assert_says(&said(&mut rt), &["Never ever"]);
    enter(&mut rt);
    let all = reached(&mut rt);
    assert_eq!(
        all,
        [entry("yes"), entry("maybe"), entry("never"), entry("open")]
    );
    press(&mut rt, Key::Escape);
    let shown = rt.elements().into_iter().find(|e| {
        e.text
            .as_deref()
            .is_some_and(|text| text.contains("Never ever"))
    });
    let [x, y, width, height] = shown.expect("the name is drawn").rect;
    click_at(&mut rt, (x + width / 2.0, y + height / 2.0));
    assert_eq!(rt.state.chart.current(), Some(entry("never")));
}

fn fixed() -> XyAxis {
    XyAxis::default().ends(0.0, 100.0)
}

fn dots(points: &[(f64, f64)]) -> Xy {
    let points: Vec<_> = points.iter().map(|(x, y)| (*x, Some(*y))).collect();
    let series = XySeries::new("a", "Points", points).mark(XyMark::Points);
    Xy::new(vec![series])
        .unwrap()
        .axes(fixed(), fixed())
        .unwrap()
}

/// The first point stands at the upper left, all others far from it.
fn scattered() -> Xy {
    let mut all = vec![(0.5, 99.5)];
    for x in 2..=10 {
        for y in [5.0, 35.0, 65.0, 95.0] {
            all.push((f64::from(x) * 10.0, y));
        }
    }
    all.extend([(1.0, 5.0), (1.0, 35.0)]);
    dots(&all)
}

const WIDE: (f32, f32) = (1000.0, 500.0);

fn with_part(data: Xy, x: [f64; 2], y: [f64; 2], size: (f32, f32)) -> Rt {
    let spec = SpecialSpec::new("Current", data)
        .detail(Detail::new(x, y).unwrap())
        .unwrap();
    open(spec, size, Kit::neutral(false), false)
}

fn corner(size: (f32, f32)) -> Rt {
    with_part(scattered(), [0.0, 1.0], [99.0, 100.0], size)
}

/// `TAL-010`: beside a wide chart, below a narrow one, the first point is there once more.
#[test]
fn tal010_a_part_is_shown_a_second_time() {
    let detail = Detail::new([0.0, 1.0], [99.0, 100.0])
        .unwrap()
        .title("Start");
    assert_eq!(
        (detail.name(), detail.ends()),
        ("Start", [[0.0, 1.0], [99.0, 100.0]])
    );
    let count = |rt: &mut Rt, area| {
        places(rt, area, 20.0)
            .iter()
            .filter(|(_, i)| *i == point(0))
            .count()
    };

    let right = [700.0, 0.0, 1000.0, 500.0];
    let plain = SpecialSpec::new("Current", scattered());
    assert_eq!(
        count(&mut open(plain, WIDE, Kit::neutral(false), false), right),
        0
    );
    assert!(count(&mut corner(WIDE), right) > 0, "beside the chart");

    let (narrow, below) = ((400.0, 900.0), [0.0, 600.0, 400.0, 900.0]);
    let plain = SpecialSpec::new("Current", scattered());
    assert_eq!(
        count(&mut open(plain, narrow, Kit::neutral(false), false), below),
        0
    );
    assert!(count(&mut corner(narrow), below) > 0, "below the chart");
}

/// `TAL-010`: a part belongs to the plane of an XY chart, `TAL-050`, J5.1.
#[test]
fn tal010_tal050_a_part_on_a_ring_or_without_width_is_refused() {
    let detail = || Detail::new([0.0, 1.0], [0.0, 1.0]).unwrap();
    let ring = SpecialSpec::new("Guests", survey()).detail(detail());
    assert!(matches!(ring, Err(ModelError::InvalidDomain)));
    let spec = SpecialSpec::new("Current", scattered());
    assert!(spec.detail_shown().is_none());
    assert!(spec.detail(detail()).unwrap().detail_shown().is_some());
    for (x, y) in [
        ([1.0, 1.0], [0.0, 1.0]),
        ([0.0, 1.0], [2.0, 2.0]),
        ([0.0, f64::NAN], [0.0, 1.0]),
    ] {
        assert!(
            matches!(Detail::new(x, y), Err(ModelError::InvalidDomain)),
            "{x:?} {y:?}"
        );
    }
    assert!(Detail::new([0.0, f64::INFINITY], [0.0, 1.0]).is_err());
}

fn in_columns(changed: &[(usize, usize)], from: usize, to: usize) -> usize {
    changed
        .iter()
        .filter(|(x, _)| (from..to).contains(x))
        .count()
}

/// `TAL-011`: another part moves the frame in the first picture.
#[test]
fn tal011_a_frame_marks_the_part() {
    let image = |x: [f64; 2]| paint(&mut with_part(scattered(), x, [40.0, 60.0], WIDE));
    // The first picture has the left 40 % of the window, 800 of 2,000 pixels.
    let changed = image([20.0, 30.0]).changed(&image([50.0, 60.0]));
    assert!(
        in_columns(&changed, 0, 800) > 50,
        "the frame is drawn in the chart"
    );
}

/// `TAL-011`: two lines go from the frame to the larger picture. They are what another part, higher
/// or lower in the plane, moves in each column between both pictures.
#[test]
fn tal011_two_lines_join_the_part_with_the_larger_picture() {
    let image = |y: [f64; 2]| paint(&mut with_part(scattered(), [20.0, 30.0], y, WIDE));
    let here = image([40.0, 60.0]);
    let (lower, higher) = (
        here.changed(&image([10.0, 30.0])),
        here.changed(&image([70.0, 90.0])),
    );
    let higher: BTreeSet<_> = higher.into_iter().collect();
    let own: BTreeSet<_> = lower.into_iter().filter(|at| higher.contains(at)).collect();
    // Right of the frame, which ends at 30 of 100, and left of the larger picture.
    let runs = |x: usize| {
        let column: Vec<usize> = own.iter().filter(|at| at.0 == x).map(|at| at.1).collect();
        let gaps = column.windows(2).filter(|pair| pair[1] > pair[0] + 2);
        usize::from(!column.is_empty()) + gaps.count()
    };
    let two = (500..780).filter(|x| runs(*x) >= 2).count();
    assert!(two > 210, "two lines in {two} of 280 columns");
}

/// `TAL-012`, J2.1: a function is asked again within the part, a thousandth of the whole.
#[test]
fn tal012_the_part_is_computed_from_the_data() {
    let asked = |part: bool| {
        let count = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&count);
        let wave = XySeries::function("a", "Wave", move |x| {
            if (50.0..50.1).contains(&x) {
                counter.fetch_add(1, Ordering::Relaxed);
            }
            50.0 + 10.0 * (x * 100.0).sin()
        });
        let data = Xy::new(vec![wave]).unwrap().axes(fixed(), fixed()).unwrap();
        if part {
            settle(&mut with_part(data, [50.0, 50.1], [30.0, 70.0], WIDE));
        } else {
            settle(&mut open(
                SpecialSpec::new("W", data),
                WIDE,
                Kit::neutral(false),
                false,
            ));
        }
        count.load(Ordering::Relaxed)
    };
    let (without, with) = (asked(false), asked(true));
    assert!(
        with >= without + 50,
        "{with} places in the part, {without} without it"
    );
}

/// `TAL-013`, J2.2: a zoom leaves the larger picture alone.
#[test]
fn tal013_zooming_changes_the_first_picture_only() {
    let mut rt = corner(WIDE);
    enter(&mut rt);
    let before = paint(&mut rt);
    let view = rt.state.chart.view();
    press(&mut rt, Key::Text("+".into()));
    assert_ne!(rt.state.chart.view(), view);
    let changed = paint(&mut rt).changed(&before);
    assert!(
        in_columns(&changed, 0, 1000) > 200,
        "the first picture is closer"
    );
    assert!(in_columns(&changed, 1600, 2000) < 20, "the other one stays");
}

/// `TAL-013`: out of view there is no frame, so that two such parts give the same first picture.
#[test]
fn tal013_a_part_out_of_view_has_no_frame() {
    let image = |x: [f64; 2], view| {
        let mut rt = with_part(scattered(), x, [40.0, 60.0], WIDE);
        rt.state.chart.set_view(view);
        paint(&mut rt)
    };
    let away = Some([[60.0, 90.0], [0.0, 100.0]]);
    let changed = image([10.0, 15.0], away).changed(&image([30.0, 35.0], away));
    assert!(in_columns(&changed, 0, 800) < 20);
    let changed = image([10.0, 15.0], None).changed(&image([30.0, 35.0], None));
    assert!(in_columns(&changed, 0, 800) > 50);
}

/// `TAL-014`, J2.3: a pointer that rests on the larger picture reads the point there.
#[test]
fn tal014_the_readout_works_in_both_pictures() {
    let mut rt = corner(WIDE);
    let all = places(&mut rt, [0.0, 0.0, 1000.0, 500.0], 25.0);
    let first: Vec<_> = all
        .iter()
        .filter(|(_, item)| *item == point(0))
        .map(|(at, _)| *at)
        .collect();
    let left = first
        .iter()
        .find(|at| at.0 < 400.0)
        .expect("in the first picture");
    let right = first
        .iter()
        .find(|at| at.0 > 600.0)
        .expect("in the larger picture");
    for at in [left, right] {
        rt.pointer_leave();
        settle(&mut rt);
        let fresh = new_texts(&mut rt, |rt| hover_at(rt, *at));
        assert_says(&fresh, &["0.5", "99.5"]);
    }
}

/// `TAL-015`: without room there is the chart alone, still with its frame.
#[test]
fn tal015_a_small_chart_has_the_frame_alone() {
    let small = (180.0, 150.0);
    let plain = SpecialSpec::new("Current", scattered());
    let plain = paint(&mut open(plain, small, Kit::neutral(false), false));
    let image = |x| paint(&mut with_part(scattered(), x, [40.0, 60.0], small));
    let changed = plain.changed(&image([30.0, 60.0]));
    assert!(!changed.is_empty(), "the frame");
    assert!(
        changed.len() < plain.pixels.len() / 10,
        "the chart itself keeps its place"
    );
}

/// `TAL-020`, `TAL-023`, J3.1: L and the button turn it on and off, and each turn is reported.
#[test]
fn tal020_tal023_the_magnifier_is_turned_by_key_button_and_host() {
    let mut rt = show(scattered());
    assert!(!rt.state.chart.magnifies());
    enter(&mut rt);
    press(&mut rt, Key::Text("l".into()));
    assert!(rt.state.chart.magnifies());
    let [x, y, width, height] = rect_of(&rt, &ChartMessages::default().magnifier);
    click_at(&mut rt, (x + width / 2.0, y + height / 2.0));
    assert!(!rt.state.chart.magnifies());
    let events = &rt.state.events;
    assert!(
        matches!(
            events[..],
            [
                SpecialEvent::MagnifierToggled(true),
                SpecialEvent::MagnifierToggled(false)
            ]
        ),
        "{events:?}"
    );
    assert!(rt.state.chart.set_magnifier(true));
    assert!(rt.state.chart.magnifies());
    assert_eq!(rt.state.events.len(), 2, "what the host does is no event");
}

/// Two points at 50, 50 and `other`, 50; the pointer rests on `at`.
fn magnified(other: f64, at: Option<(f32, f32)>) -> Image {
    let mut rt = open(
        SpecialSpec::new("P", dots(&[(50.0, 50.0), (other, 50.0)])),
        SIZE,
        Kit::neutral(false),
        false,
    );
    if let Some(at) = at {
        rt.state.chart.set_magnifier(true);
        hover_at(&mut rt, at);
    }
    paint(&mut rt)
}

/// `TAL-020`: what moves by one point of the chart moves by four in the magnifier. How large the
/// magnifier is, is not said: the second point stays within 12 points of its middle.
#[test]
fn tal020_it_shows_four_times_as_large() {
    let (a, b) = (magnified(60.0, None), magnified(80.0, None));
    let (sixty, eighty) = (moved_sign(&a, &[&b]), moved_sign(&b, &[&a]));
    let unit = (eighty.0 - sixty.0) / 20.0;
    let middle = ((sixty.0 - 10.0 * unit) / 2.0, sixty.1 / 2.0);
    let at = Some((middle.0 as f32, middle.1 as f32));
    // So many pixels to the right of the middle in the magnifier, if it is four times as large.
    let image = |pixels: f64| magnified(50.0 + pixels / 4.0 / unit, at);
    let (left, near, far) = (image(-8.0), image(8.0), image(24.0));
    // The right edge of the sign moves like its middle, whatever its size.
    let edge = |a: &Image, b: &Image| a.changed(b).iter().map(|at| at.0).max();
    let near = edge(&near, &left).expect("the point near the middle");
    let far = edge(&far, &left).expect("the point farther away");
    close(far as f64 - near as f64, 16.0, 2.5);
}

/// `TAL-020`: with the keyboard it shows what is at the current item: a neighbor of this item that
/// moves a little moves more there.
#[test]
fn tal020_it_follows_the_current_item() {
    let moved = |on: bool, key: &Key, first: f64, last: f64| {
        let image = |up: f64| {
            let data = dots(&[
                (20.0, 50.0),
                (20.5, 50.0 + first * up),
                (79.5, 50.0 + last * up),
                (80.0, 50.0),
            ]);
            let mut rt = bare(data);
            enter(&mut rt);
            rt.state.chart.set_magnifier(on);
            press(&mut rt, key.clone());
            paint(&mut rt)
        };
        image(0.4).changed(&image(0.0)).len()
    };
    for (key, first, last) in [(Key::Home, 1.0, 0.0), (Key::End, 0.0, 1.0)] {
        let (with, without) = (
            moved(true, &key, first, last),
            moved(false, &key, first, last),
        );
        assert!(with > 2 * without, "{key:?}: {with} and {without} pixels");
    }
}

/// `TAL-022`: in a large window the readout stands beside the magnifier.
#[test]
fn tal022_the_readout_stands_beside_the_magnifier() {
    let data = || SpecialSpec::new("P", dots(&[(50.0, 50.0), (51.0, 52.0)]));
    let window = || open(data(), (1000.0, 800.0), Kit::neutral(false), false);
    let (at, _) = places(&mut window(), [300.0, 200.0, 800.0, 600.0], 8.0)[0].clone();
    let mut plain = window();
    let mut off = window();
    let words = new_texts(&mut off, |rt| hover_at(rt, at));
    let mut on = window();
    on.state.chart.set_magnifier(true);
    hover_at(&mut on, at);
    let readout: Vec<[f32; 4]> = on
        .elements()
        .into_iter()
        .filter(|e| e.text.as_ref().is_some_and(|text| words.contains(text)))
        .map(|e| e.rect)
        .filter(|[_, _, width, height]| *width > 2.0 && *height > 2.0)
        .collect();
    assert!(!readout.is_empty(), "the readout is there");

    // What the magnifier alone brings: neither there without it nor part of the readout.
    let image = paint(&mut on);
    let without: BTreeSet<_> = image.changed(&paint(&mut plain)).into_iter().collect();
    let in_readout = |(x, y): (usize, usize)| {
        let (x, y) = (x as f32 / 2.0, y as f32 / 2.0);
        readout.iter().any(|[left, top, width, height]| {
            (left - 24.0..left + width + 24.0).contains(&x)
                && (top - 24.0..top + height + 24.0).contains(&y)
        })
    };
    let magnifier: Vec<_> = image
        .changed(&paint(&mut off))
        .into_iter()
        .filter(|at| without.contains(at) && !in_readout(*at))
        .collect();
    assert!(!magnifier.is_empty(), "the readout covers the magnifier");
    let side = |all: &mut dyn Iterator<Item = usize>| {
        let all: Vec<_> = all.collect();
        let ends = (all.iter().min().unwrap(), all.iter().max().unwrap());
        (*ends.0 as f32 / 2.0, *ends.1 as f32 / 2.0)
    };
    let (left, right) = side(&mut magnifier.iter().map(|at| at.0));
    let (top, bottom) = side(&mut magnifier.iter().map(|at| at.1));
    for [x, y, width, height] in readout {
        let beside = x + width <= left || x >= right || y + height <= top || y >= bottom;
        assert!(
            beside,
            "the words at {x}, {y} lie on {left}..{right}, {top}..{bottom}"
        );
    }
}

/// `TAL-021`: a drag moves the plane, or the magnifier while it is on.
#[test]
fn tal021_the_plane_stays_while_the_magnifier_is_on() {
    for on in [false, true] {
        let mut rt = bare(scattered());
        rt.state.chart.set_view(Some([[20.0, 60.0], [20.0, 60.0]]));
        rt.state.chart.set_magnifier(on);
        settle(&mut rt);
        rt.state.events.clear();
        let view = rt.state.chart.view();
        drag(&mut rt, (400.0, 300.0), (500.0, 340.0));
        assert_eq!(rt.state.chart.view() == view, on, "magnifier {on}");
        let moved = rt
            .state
            .events
            .iter()
            .any(|e| matches!(e, SpecialEvent::ViewChanged));
        assert_eq!(moved, !on, "magnifier {on}");
    }
}

/// `TAL-021`: it goes with the pointer that is held down.
#[test]
fn tal021_it_follows_a_drag() {
    let data = || dots(&[(5.0, 5.0), (95.0, 95.0)]);
    let plain = paint(&mut bare(data()));
    let mut rt = bare(data());
    rt.state.chart.set_magnifier(true);
    settle(&mut rt);
    let middle = |rt: &mut Rt| {
        let changed = paint(rt).changed(&plain);
        assert!(!changed.is_empty(), "the magnifier is there");
        changed.iter().map(|at| at.0 as f64).sum::<f64>() / changed.len() as f64 / 2.0
    };
    rt.pointer_move(250.0, 300.0);
    rt.pointer_down(250.0, 300.0);
    rt.pointer_move(300.0, 300.0);
    let first = middle(&mut rt);
    for step in 1..=10_u8 {
        rt.pointer_move(300.0 + f32::from(step) * 20.0, 300.0);
        rt.frame(1.0 / 60.0);
    }
    let second = middle(&mut rt);
    rt.pointer_up(500.0, 300.0);
    settle(&mut rt);
    close(second - first, 200.0, 60.0);
}

/// `TAL-021`, J3.2: with touch controls it stands above the finger.
#[test]
fn tal021_it_stands_above_the_finger() {
    let mut rt = bare(scattered());
    rt.set_touch_controls(true);
    rt.state.chart.set_magnifier(true);
    let before = paint(&mut rt);
    rt.touch(1, TouchPhase::Started, 300.0, 400.0, 1.0);
    rt.frame(1.0 / 60.0);
    for step in 1..=10_u8 {
        let x = 300.0 + f32::from(step) * 10.0;
        rt.touch(1, TouchPhase::Moved, x, 400.0, 1.0 + f64::from(step) / 60.0);
        rt.frame(1.0 / 60.0);
    }
    let changed = paint(&mut rt).changed(&before);
    assert!(changed.len() > 200, "the magnifier is there");
    let middle = changed.iter().map(|at| at.1 as f64).sum::<f64>() / changed.len() as f64;
    assert!(middle < 800.0, "above the finger at 400 points");
    rt.touch(1, TouchPhase::Ended, 400.0, 400.0, 1.3);
    settle(&mut rt);
}

fn lap(shade: Option<Shade>) -> Xy {
    let points = vec![
        (10.0, Some(20.0)),
        (40.0, Some(50.0)),
        (60.0, Some(50.0)),
        (90.0, Some(80.0)),
    ];
    let series = XySeries::new("a", "Lap", points).mark(XyMark::Line);
    let series = match shade {
        Some(shade) => series.shaded(shade),
        None => series,
    };
    Xy::new(vec![series])
        .unwrap()
        .axes(fixed(), fixed())
        .unwrap()
}

fn speeds() -> Shade {
    Shade::values(
        "Speed",
        "km/h",
        vec![Some(80.5), Some(120.0), Some(150.25), Some(240.75)],
    )
}

/// `TAL-030`: height, value of a point and value of a place.
#[test]
fn tal030_a_color_stands_for_one_of_three_values() {
    assert!(Shade::height().is_height());
    assert_eq!(Shade::height().at(0, [3.0, 7.0]), Some(7.0));
    let speeds = speeds();
    assert!(!speeds.is_height());
    assert_eq!((speeds.title(), speeds.unit()), ("Speed", "km/h"));
    assert_eq!(speeds.at(2, [0.0, 0.0]), Some(150.25));
    let far = Shade::rule("Far", "m", |[x, y]| x.hypot(y));
    assert_eq!(far.at(0, [3.0, 4.0]), Some(5.0));

    assert_eq!(lap(None).scale(), None);
    assert_eq!(lap(Some(speeds)).scale(), Some([80.5, 240.75]));
    assert_eq!(lap(Some(Shade::height())).scale(), Some([20.0, 80.0]));
    assert!(lap(Some(far)).series()[0].shade().is_some());
}

/// `TAL-030`: between 0 and 1 the color is that of the values between, evenly.
#[test]
fn tal030_the_color_goes_evenly_from_point_to_point() {
    let image = |points: &[(f64, f64)], values: &[f64]| {
        let points: Vec<_> = points.iter().map(|(x, y)| (*x, Some(*y))).collect();
        let values: Vec<_> = values.iter().copied().map(Some).collect();
        let series = XySeries::new("a", "A", points).mark(XyMark::Line);
        let data = Xy::new(vec![series.shaded(Shade::values("V", "", values))]).unwrap();
        paint(&mut bare(data.axes(fixed(), fixed()).unwrap()))
    };
    let two = image(&[(10.0, 50.0), (90.0, 50.0)], &[0.0, 1.0]);
    let three = image(
        &[(10.0, 50.0), (30.0, 50.0), (90.0, 50.0)],
        &[0.0, 0.25, 1.0],
    );
    let bent = image(
        &[(10.0, 50.0), (30.0, 50.0), (90.0, 50.0)],
        &[0.0, 1.0, 1.0],
    );
    assert!(two.changed(&three).len() < 20);
    assert!(two.changed(&bent).len() > 50);
}

/// The strongest color of the line in each column that it has.
fn line_colors(data: impl Fn() -> Xy, dark: bool) -> Vec<(usize, [u8; 4], f64)> {
    let image = |shown: bool| {
        let spec = SpecialSpec::new("Lap", data());
        let mut rt = open(spec, SIZE, Kit::neutral(dark), false);
        rt.state.chart.set_shown(&id("a"), shown);
        paint(&mut rt)
    };
    let (with, without) = (image(true), image(false));
    let ground = with.pixels[0];
    let mut all: BTreeMap<usize, ([u8; 4], f64)> = BTreeMap::new();
    for at in with.changed(&without) {
        let color = with.at(at);
        let strength = contrast(color, ground);
        let best = all.entry(at.0).or_insert((color, strength));
        if strength > best.1 {
            *best = (color, strength);
        }
    }
    all.into_iter()
        .map(|(x, (color, strength))| (x, color, strength))
        .collect()
}

/// `TAL-031`: along the whole scale the line has at least 3 to 1 on light and dark ground.
#[test]
fn tal031_the_whole_scale_can_be_seen() {
    for dark in [false, true] {
        let colors = line_colors(|| lap(Some(Shade::height())), dark);
        assert!(colors.len() > 500, "{} columns", colors.len());
        // The first and last columns hold the soft ends of the line.
        for (x, color, strength) in &colors[5..colors.len() - 5] {
            assert!(
                *strength >= 2.95,
                "{color:?} in column {x}, dark {dark}: {strength}"
            );
        }
    }
}

/// `TAL-032`, J4.1: readout, table, sheet and legend name the value.
#[test]
fn tal032_the_value_is_read_everywhere() {
    let mut rt = show(lap(Some(speeds())));
    assert_says(&said(&mut rt), &["Speed", "80.5", "240.75", "km/h"]);
    enter(&mut rt);
    press(&mut rt, Key::Home);
    assert_says(&readout(&mut rt, Key::Right), &["Speed", "120", "km/h"]);
    press(&mut rt, Key::Text("t".into()));
    assert_says(&said(&mut rt), &["Speed", "km/h", "120", "150.25"]);

    let sheet = rt
        .state
        .chart
        .sheet(&Zone::utc(), &SpecialMessages::default());
    let column = sheet
        .columns
        .iter()
        .position(|c| c.title.contains("Speed") && c.title.contains("km/h"));
    let column = column.unwrap_or_else(|| panic!("a column of the speed in {:?}", sheet.columns));
    let values: Vec<&SheetCell> = sheet.rows.iter().map(|row| &row[column]).collect();
    assert_eq!(values.len(), 4);
    assert!(
        matches!(values[3], SheetCell::Float(v) if (*v - 240.75).abs() < 1e-9),
        "{values:?}"
    );
}

/// `TAL-033`: beside a missing value the line is as if there were no scale.
#[test]
fn tal033_beside_a_missing_value_the_line_has_its_own_color() {
    let own = line_colors(|| lap(None), false);
    let own = own[own.len() / 2].1;
    let gaps = || Shade::values("Speed", "km/h", vec![Some(80.5), None, None, Some(240.75)]);
    let colors = line_colors(|| lap(Some(gaps())), false);
    // Between both points without a value the line is level.
    let middle = colors[colors.len() / 2].1;
    for part in 0..3 {
        assert!(
            middle[part].abs_diff(own[part]) <= 4,
            "{middle:?} instead of {own:?}"
        );
    }
}

/// `TAL-040`: readout, table, summary, keys and a narrow window, as in `scientific-charts@v1`.
#[test]
fn tal040_a_ring_is_read_by_keyboard_table_and_summary() {
    check_table(
        show(survey()),
        &[
            "Gladly",
            "Perhaps",
            "Never ever",
            "No answer",
            "15",
            "30",
            "25",
            "50",
        ],
    );
    let mark = "summary of the test";
    let texts = SpecialMessages {
        tally_summary: mark.to_owned(),
        ..SpecialMessages::default()
    };
    check_summary(survey(), mark, texts);
    check_keys(show(survey()), &entry("yes"), &entry("open"), "Gladly");
    check_press(show(survey()));
    check_narrow(survey(), &["Gladly", "Never ever", "15"]);
}

/// `TAL-040`: the same for a chart with a part shown larger and a value as color.
#[test]
fn tal040_an_xy_chart_is_read_by_keyboard_and_table() {
    check_keys(show(lap(Some(speeds()))), &point(0), &point(3), "80.5");
    check_press(corner(WIDE));
    check_narrow(lap(Some(speeds())), &["Speed", "240.75"]);
}

/// `TAL-041`, J5.1: 100 groups of the largest number; 101 groups are refused.
#[test]
fn tal041_a_hundred_groups_of_any_size_are_accepted() {
    let with = |count: usize, things: u32| {
        Tally::new(
            (0..count)
                .map(|at| TallyGroup::new(format!("g{at}"), "G", things))
                .collect(),
        )
    };
    let data = with(100, u32::MAX).unwrap();
    assert_eq!(data.total(), 429_496_729_500);
    close(data.share(7).unwrap(), 0.01, 1e-12);
    settle(&mut show(data));
    let more = with(101, 1);
    assert!(matches!(
        more,
        Err(ModelError::LimitExceeded {
            limit: "special.parts"
        })
    ));
}

/// `TAL-050`, J5.1: repeated groups, two values as color and odd numbers are refused or drawn.
#[test]
fn tal050_odd_data_are_refused_or_said() {
    let twice = Tally::new(vec![
        TallyGroup::new("a", "A", 1),
        TallyGroup::new("a", "B", 1),
    ]);
    assert!(matches!(twice, Err(ModelError::DuplicateId { id: i }) if i == id("a")));
    let shaded =
        |key: &str| XySeries::new(key, key, vec![(0.0, Some(1.0))]).shaded(Shade::height());
    assert!(matches!(
        Xy::new(vec![shaded("a"), shaded("b")]),
        Err(ModelError::InvalidDomain)
    ));
    check_empty(Tally::new(vec![]));
    let nothing = Tally::new(vec![TallyGroup::new("a", "A", 0)]).unwrap();
    assert!(nothing.share(0).is_none_or(f64::is_finite));
    settle(&mut show(nothing));
    for odd in [f64::NAN, f64::INFINITY, f64::MAX] {
        let shade = Shade::values("V", "", vec![Some(odd), Some(1.0), None, Some(-odd)]);
        let points = vec![
            (1.0, Some(1.0)),
            (2.0, Some(2.0)),
            (3.0, Some(1.0)),
            (4.0, Some(2.0)),
        ];
        if let Ok(data) = Xy::new(vec![XySeries::new("a", "A", points.clone()).shaded(shade)]) {
            settle(&mut show(data));
        }
        let rule = Shade::rule("V", "", move |_| odd);
        if let Ok(data) = Xy::new(vec![XySeries::new("a", "A", points).shaded(rule)]) {
            settle(&mut show(data));
        }
    }
    check_title_is_text(survey());
}
