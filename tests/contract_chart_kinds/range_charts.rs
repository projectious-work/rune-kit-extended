//! `range-charts@v1` (`RGC`).

use std::sync::Arc;

use rune_kit_extended::model::chart::{
    AxisKind, BoxGroup, Dumbbell, Dumbbells, EventRow, Events, SpecialSpec,
};
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::charts::{SpecialEvent, SpecialItem};
use rune_kit_extended::view::messages::SpecialMessages;

use crate::desk::{
    Desk, Pixels, apart, code, colorful, described, everything, fixed, heard, id, key, limit, near,
    no_text_on_text, nothing_leaves, pixels, press_and_hear, reach, special, special_mut, texts,
};
use crate::support::{press, settle};

fn names() -> [String; 2] {
    ["Usual".to_owned(), "High".to_owned()]
}

fn rows(rows: &[(&str, Option<f64>, Option<f64>)]) -> Dumbbells {
    let row = |(title, from, to): &(&str, Option<f64>, Option<f64>)| {
        Dumbbell::new(title.to_lowercase(), *title, *from, *to)
    };
    Dumbbells::new(rows.iter().map(row).collect(), names()).unwrap()
}

fn slow() -> Dumbbells {
    rows(&[
        ("Login", Some(120.0), Some(340.0)),
        ("Search", Some(210.0), Some(437.0)),
        ("Report", Some(60.0), Some(290.0)),
    ])
}

fn shown(data: Dumbbells) -> Desk {
    Desk::special_spec(SpecialSpec::new("Special", data).unit("ms"))
}

fn has_item(s: &Desk) -> bool {
    special(s).current().is_some()
}

fn rect_of(rt: &Runtime<Desk>, text: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| e.text.as_deref().is_some_and(|t| t.contains(text)));
    found
        .unwrap_or_else(|| panic!("{text} is not in {:?}", texts(rt)))
        .rect
}

/// The places along x where a picture has colors, a few points around this height.
fn colored(drawn: &Pixels, y: f32, from: f32, to: f32) -> Vec<f32> {
    let places = (0_u16..)
        .map(|at| from + f32::from(at))
        .take_while(|x| *x < to);
    places
        .filter(|x| (-4_i8..=4).any(|d| colorful(drawn.at((*x, y + f32::from(d)))) > 60))
        .collect()
}

/// Where the points of a row begin and end, between its name and its values.
pub fn points_of(rt: &Runtime<Desk>, drawn: &Pixels, title: &str) -> (f32, f32, f32) {
    let name = rect_of(rt, title);
    let y = name[1] + name[3] / 2.0;
    let beside = rt
        .elements()
        .into_iter()
        .filter(|e| e.text.is_some() && (e.rect[1] + e.rect[3] / 2.0 - y).abs() < 6.0);
    let right = beside
        .map(|e| e.rect[0])
        .filter(|x| *x > name[0] + name[2] + 30.0)
        .fold(rt.state.size.0, f32::min);
    let all = colored(drawn, y, name[0] + name[2] + 1.0, right);
    (
        *all.first()
            .unwrap_or_else(|| panic!("no point in the row {title}")),
        all[all.len() - 1],
        y,
    )
}

/// `RGC-001`, `RGC-023`, J1: a hollow and a filled point on one scale for all rows.
#[test]
fn rgc001_points_stand_on_one_scale() {
    let mut rt = shown(slow()).open();
    let drawn = pixels(&mut rt);
    let found = ["Login", "Search", "Report"].map(|t| points_of(&rt, &drawn, t));
    // The left ends are the first values 120, 210, 60, the right ends the second ones 340, 437, 290.
    let unit = f64::from(found[1].0 - found[0].0) / 90.0;
    assert!(unit > 0.3);
    near(f64::from(found[0].0 - found[2].0), 60.0 * unit, 2.5);
    near(f64::from(found[1].1 - found[0].1), 97.0 * unit, 2.5);
    near(f64::from(found[0].1 - found[2].1), 50.0 * unit, 2.5);
    for (first, last, y) in found {
        // Between the points is a line, so the widths of both are at most some points; look at their middles.
        let filled = |from: f32| {
            let places = (1_i8..=12).flat_map(|dx| {
                (-6_i8..=6).map(move |dy| (from + f32::from(dx), y + f32::from(dy)))
            });
            places.filter(|at| colorful(drawn.at(*at)) > 60).count()
        };
        assert!(
            filled(first) < filled(last - 13.0),
            "the first point is not hollow or the second not filled"
        );
        let line = (-2_i8..=2).any(|d| {
            apart(
                drawn.at((f32::midpoint(first, last), y + f32::from(d))),
                drawn.at((f32::midpoint(first, last), y + 9.0)),
            ) > 15
        });
        assert!(line, "no line between the points");
        let track = |x: f32| {
            (-2_i8..=2).any(|d| apart(drawn.at((x, y + f32::from(d))), drawn.at((x, y + 9.0))) > 4)
        };
        assert!(
            track(first - 8.0) && track(last + 8.0),
            "no line carries the row"
        );
    }
}

/// `RGC-002`: both values stand beside the row with their unit, the second one stronger.
#[test]
fn rgc002_values_stand_beside_the_row() {
    let mut rt = shown(rows(&[
        ("Login", Some(111.0), Some(111.0)),
        ("Search", Some(20.0), Some(40.0)),
    ]))
    .open();
    let drawn = pixels(&mut rt);
    let name = rect_of(&rt, "Login");
    let row: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| {
            e.text.is_some() && (e.rect[1] + e.rect[3] / 2.0 - name[1] - name[3] / 2.0).abs() < 8.0
        })
        .collect();
    let said = row
        .iter()
        .filter_map(|e| e.text.clone())
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(said.matches("111").count(), 2, "{said}");
    assert!(said.contains("ms"), "{said}");
    // Two texts of the same number: the stronger one has more ink.
    let values: Vec<_> = row
        .iter()
        .filter(|e| e.text.as_deref().is_some_and(|t| t.contains("111")))
        .collect();
    if let [first, second] = values.as_slice() {
        let ink = |rect: [f32; 4]| {
            let ground = drawn.at((rect[0] + rect[2] + 2.0, rect[1] + 1.0));
            let columns = (0_u8..)
                .map(|x| rect[0] + f32::from(x))
                .take_while(|x| *x < rect[0] + rect[2]);
            let places = columns.flat_map(|x| {
                (0_u8..)
                    .map(move |y| (x, rect[1] + f32::from(y)))
                    .take_while(|p| p.1 < rect[1] + rect[3])
            });
            places.map(|at| apart(drawn.at(at), ground)).sum::<u32>()
        };
        assert!(
            ink(second.rect) > ink(first.rect),
            "the second value is not stronger"
        );
    }
}

/// `RGC-003`: the scale begins at zero and ends at a round number, unless the host sets its ends.
#[test]
fn rgc003_the_scale() {
    let [from, to] = slow().ends();
    near(from, 0.0, 1e-12);
    assert!((437.0..=1000.0).contains(&to), "{to}");
    near(to / 10.0, (to / 10.0).round(), 1e-9);
    assert!(rows(&[("A", Some(-30.0), Some(40.0))]).ends()[0] <= -30.0);

    let own = slow().scale(100.0, 400.0).unwrap();
    assert_eq!(own.ends(), [100.0, 400.0]);
    assert_eq!(
        [99.0, 100.0, 400.0, 401.0].map(|v| own.beyond(v)),
        [true, false, false, true]
    );
    // 437 and 60 are beyond: two values.
    let mut rt = shown(own).open();
    let note = everything(&mut rt);
    let words = fixed(&SpecialMessages::default().count_beyond);
    assert!(
        note.lines().any(|l| l.contains(&words) && l.contains('2')),
        "{words} is not in {note}"
    );
    // 437 stands at the end, where 400 stands.
    let drawn = pixels(&mut rt);
    let (_, at_end, _) = points_of(&rt, &drawn, "Search");
    let mut full = shown(
        rows(&[
            ("Login", Some(120.0), Some(340.0)),
            ("Search", Some(210.0), Some(400.0)),
        ])
        .scale(100.0, 400.0)
        .unwrap(),
    )
    .open();
    let drawn = pixels(&mut full);
    let (_, last, _) = points_of(&full, &drawn, "Search");
    near(f64::from(at_end), f64::from(last), 6.0);
}

/// `RGC-004`: the names of both points stand in the legend; empty names make none.
#[test]
fn rgc004_the_legend_names_both_points() {
    let mut rt = shown(slow()).open();
    assert!(
        texts(&rt).iter().any(|t| t.contains("Usual"))
            && texts(&rt).iter().any(|t| t.contains("High"))
    );
    assert!(everything(&mut rt).contains("Usual"));
    let with = pixels(&mut rt).with_color();
    let one = vec![Dumbbell::new("a", "Login", Some(100.0), Some(300.0))];
    let mut named = shown(Dumbbells::new(one.clone(), names()).unwrap()).open();
    let mut empty = shown(Dumbbells::new(one, [String::new(), String::new()]).unwrap()).open();
    assert!(with > 0);
    let (with, without) = (
        pixels(&mut named).with_color(),
        pixels(&mut empty).with_color(),
    );
    assert!(
        without < with,
        "signs of a legend without names: {without} and {with} pixels with colors"
    );
}

/// `RGC-005`, J4: one value alone is shown, the missing one is named, and equal values are both visible.
#[test]
fn rgc005_missing_and_equal_values() {
    let data = |from, to| rows(&[("Login", from, to)]).scale(0.0, 100.0).unwrap();
    let near_the_point = |from, to| {
        let mut rt = shown(data(from, to)).open();
        let words = everything(&mut rt).to_lowercase();
        let drawn = pixels(&mut rt);
        let (first, last, y) = points_of(&rt, &drawn, "Login");
        let middle = f32::midpoint(first, last);
        let around = (-14_i8..=14).flat_map(|dx| {
            (-10_i8..=10).map(move |dy| (middle + f32::from(dx), y + f32::from(dy)))
        });
        (
            around.map(|at| drawn.at(at)).collect::<Vec<_>>(),
            last - first,
            words,
        )
    };
    let missing = fixed(&SpecialMessages::default().missing).to_lowercase();
    let (both, _, words) = near_the_point(Some(50.0), Some(50.0));
    assert!(!words.contains(&missing), "{words}");
    for (from, to) in [(Some(50.0), None), (None, Some(50.0))] {
        let (one, width, words) = near_the_point(from, to);
        assert!(width < 25.0, "more than one point, {width} points wide");
        assert!(
            words.contains(&missing) && words.contains("50"),
            "{missing} is not in {words}"
        );
        let differ = both
            .iter()
            .zip(&one)
            .filter(|(a, b)| apart(**a, **b) > 30)
            .count();
        assert!(differ > 5, "two equal values look like one");
    }
    assert_eq!(
        Dumbbell::new("a", "A", Some(2.0), Some(7.0)).difference(),
        Some(5.0)
    );
    assert_eq!(Dumbbell::new("a", "A", None, Some(7.0)).difference(), None);
}

fn raw(key: &str, values: Vec<Option<f64>>) -> BoxGroup {
    BoxGroup::new(id(key), "Group", Arc::from(values))
}

/// `RGC-006`, J4: both values are shares of the raw values, as computed by hand.
#[test]
fn rgc006_values_from_raw_values() {
    let values = vec![
        Some(80.0),
        None,
        Some(10.0),
        Some(f64::INFINITY),
        Some(100.0),
        Some(20.0),
        Some(f64::NAN),
        Some(40.0),
    ];
    let of = |shares| Dumbbells::of_values(vec![raw("a", values.clone())], shares, names());
    // Left are 10, 20, 40, 80, 100. A quarter of the four steps is 20; 0.9 * 4 = 3.6 is 80 + 0.6 * 20 = 92.
    let found = of([0.25, 0.9]).unwrap();
    near(found.rows()[0].from.unwrap(), 20.0, 1e-9);
    near(found.rows()[0].to.unwrap(), 92.0, 1e-9);
    let ends = of([0.0, 1.0]).unwrap();
    assert_eq!(
        (ends.rows()[0].from, ends.rows()[0].to),
        (Some(10.0), Some(100.0))
    );
    for shares in [
        [0.5, 1.5],
        [-0.1, 0.5],
        [f64::NAN, 0.5],
        [0.5, f64::INFINITY],
    ] {
        assert_eq!(code(of(shares)), "invalid_domain", "{shares:?}");
    }
}

/// `RGC-007`, J2: charts of one width with the same ends have their points at the same places.
#[test]
fn rgc007_single_rows_can_be_compared() {
    let place = |title: &str, from: f64, to: f64| {
        let data = rows(&[(title, Some(from), Some(to))])
            .scale(0.0, 1000.0)
            .unwrap()
            .axis(false);
        assert!(!data.has_axis());
        let mut rt = shown(data).sized(500.0, 120.0).open();
        nothing_leaves(&rt);
        let shown = texts(&rt).join("\n");
        assert!(
            !shown.contains("1000") && !shown.contains("1,000"),
            "a scale in {shown}"
        );
        let drawn = pixels(&mut rt);
        let found = points_of(&rt, &drawn, title);
        (f64::from(found.0), f64::from(found.1))
    };
    let (first, second) = (
        place("Ada", 200.0, 600.0),
        place("A longer name", 200.0, 600.0),
    );
    near(first.0, second.0, 1.5);
    near(first.1, second.1, 1.5);
    let third = place("Bob", 200.0, 800.0);
    near(first.0, third.0, 1.5);
    // 200 to 600 and 600 to 800: the second point goes on by half of the distance, without the two radii.
    let radii = (first.1 - first.0) - 2.0 * (third.1 - first.1);
    assert!((4.0..30.0).contains(&radii), "{first:?} {third:?}");
}

// --- Events ---

fn stops() -> Events {
    let machine = |key: &str, at: &[f64]| EventRow::new(key.to_lowercase(), key, at.to_vec());
    let all = vec![
        machine("Press", &[300.0, 0.0, 200.0]),
        machine("Saw", &[201.0, 400.0]),
        machine("Drill", &[199.0]),
    ];
    Events::new(all, AxisKind::Linear).unwrap()
}

/// `RGC-010`, J3: each event is a short upright line in its row, on one scale from the first to the last.
#[test]
fn rgc010_events_are_lines_on_one_scale() {
    assert_eq!(stops().scale(), [0.0, 400.0]);
    let mut rt = Desk::data(stops()).open();
    let drawn = pixels(&mut rt);
    let found = ["Press", "Saw", "Drill"].map(|title| {
        let name = rect_of(&rt, title);
        let all = colored(
            &drawn,
            name[1] + name[3] / 2.0,
            name[0] + name[2] + 1.0,
            799.0,
        );
        let mut lines: Vec<Vec<f32>> = Vec::new();
        for x in all {
            match lines.last_mut() {
                Some(line) if x - line[line.len() - 1] < 1.5 => line.push(x),
                _ => lines.push(vec![x]),
            }
        }
        assert!(
            lines.iter().all(|l| l.len() <= 6),
            "a line is wide: {lines:?}"
        );
        lines
            .iter()
            .map(|l| f64::from(f32::midpoint(l[0], l[l.len() - 1])))
            .collect::<Vec<_>>()
    });
    assert_eq!(found.each_ref().map(Vec::len), [3, 2, 1], "{found:?}");
    let at = |value: f64| found[0][0] + (found[1][1] - found[0][0]) * value / 400.0;
    for (line, value) in [
        (found[0][1], 200.0),
        (found[0][2], 300.0),
        (found[1][0], 201.0),
        (found[2][0], 199.0),
    ] {
        near(line, at(value), 2.0);
    }
}

/// `RGC-011`: events are read in the order of their time; values that are not finite are counted.
#[test]
fn rgc011_events_are_read_in_order() {
    let odd = vec![EventRow::new(
        "a",
        "Press",
        vec![311.0, f64::NAN, 127.0, 219.0, f64::INFINITY],
    )];
    let events = Events::new(odd, AxisKind::Linear).unwrap();
    assert_eq!((events.not_finite(), events.scale()), (2, [127.0, 311.0]));
    let mut rt = Desk::data(events).open();
    let words = fixed(&SpecialMessages::default().not_finite);
    let note = everything(&mut rt);
    assert!(
        note.lines().any(|l| l.contains(&words) && l.contains('2')),
        "{words} is not in {note}"
    );
    reach(&mut rt, has_item);
    assert!(everything(&mut rt).contains("127"));
    let (second, third) = (
        press_and_hear(&mut rt, Key::Right),
        press_and_hear(&mut rt, Key::Right),
    );
    assert!(
        second.contains("219") && third.contains("311"),
        "{second} / {third}"
    );
}

// --- Reading and input ---

fn entry(s: &Desk) -> String {
    match special(s).current() {
        Some(SpecialItem::Entry(id)) => id.to_string(),
        other => panic!("the current item is {other:?}"),
    }
}

/// `RGC-020`, `RGC-031`, J1: readout, table and summary.
#[test]
fn rgc020_readout_table_and_summary() {
    let mut rt = shown(slow()).open();
    let said = described(&mut rt, "Special");
    assert!(
        said.contains(&fixed(&SpecialMessages::default().dumbbells_summary)),
        "{said}"
    );
    reach(&mut rt, has_item);
    heard(&mut rt);
    let second = press_and_hear(&mut rt, Key::Down);
    assert_eq!(entry(&rt.state), "search");
    // 437 - 210 = 227.
    let readout = texts(&rt).join("\n");
    for part in ["Search", "210", "437", "227"] {
        assert!(readout.contains(part), "{part} is not in {readout}");
    }
    assert!(
        second.contains("Search") && second.contains("210") && second.contains("437"),
        "{second}"
    );
    press(&mut rt, key("t"));
    assert!(special(&rt.state).shows_table());
    assert!(matches!(
        rt.state.special.last(),
        Some(SpecialEvent::TableToggled(true))
    ));
    let table = everything(&mut rt);
    for part in [
        "Login", "120", "340", "Search", "210", "437", "Report", "60", "290",
    ] {
        assert!(table.contains(part), "{part} is not in {table}");
    }

    let mut rt = Desk::data(stops()).open();
    let said = described(&mut rt, "Special");
    assert!(
        said.contains(&fixed(&SpecialMessages::default().events_summary)),
        "{said}"
    );
    special_mut(&mut rt.state).set_table(true);
    settle(&mut rt);
    let table = everything(&mut rt);
    for part in ["Press", "Saw", "Drill", "300", "200", "201", "400", "199"] {
        assert!(table.contains(part), "{part} is not in {table}");
    }
}

/// `RGC-021`: the keys, and one event for Enter.
#[test]
fn rgc021_the_keys() {
    let mut rt = shown(slow()).open();
    reach(&mut rt, has_item);
    assert_eq!(entry(&rt.state), "login");
    for (key, wanted) in [
        (Key::Down, "search"),
        (Key::Right, "report"),
        (Key::Up, "search"),
        (Key::Left, "login"),
        (Key::End, "report"),
        (Key::Home, "login"),
    ] {
        let said = press_and_hear(&mut rt, key.clone());
        assert_eq!(entry(&rt.state), wanted, "{key:?}");
        assert!(!said.is_empty(), "{key:?} is not announced");
    }
    rt.state.special.clear();
    press(&mut rt, Key::Enter);
    let events = &rt.state.special;
    assert!(
        matches!(events.as_slice(), [SpecialEvent::Activated(SpecialItem::Entry(row))] if row.as_str() == "login"),
        "{events:?}"
    );
    press(&mut rt, Key::Escape);
    assert!(!has_item(&rt.state));
}

/// `RGC-031`: every row and every event can be reached by keyboard.
#[test]
fn rgc031_everything_is_reached_by_keyboard() {
    let mut rt = Desk::data(stops()).open();
    reach(&mut rt, has_item);
    let mut seen = vec![format!("{:?}", special(&rt.state).current())];
    for _ in 0..3 {
        for key in [
            Key::Right,
            Key::Right,
            Key::Right,
            Key::Right,
            Key::Right,
            Key::Right,
            Key::Down,
        ] {
            press(&mut rt, key);
            seen.push(format!("{:?}", special(&rt.state).current()));
        }
        press(&mut rt, Key::Home);
        press(&mut rt, Key::Down);
        seen.push(format!("{:?}", special(&rt.state).current()));
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 6, "{seen:?}");
}

/// `RGC-022`: at 360 points the names stand above their rows, and no text lies on another.
#[test]
fn rgc022_it_is_usable_at_360_points() {
    let long = "The report of all departments over the whole year with every single cost";
    let data = rows(&[
        ("Login", Some(120.0), Some(340.0)),
        (long, Some(210.0), Some(437.0)),
    ]);
    let mut rt = shown(data).sized(360.0, 400.0).open();
    nothing_leaves(&rt);
    no_text_on_text(&rt);
    let name = rect_of(&rt, "Login");
    let drawn = pixels(&mut rt);
    assert!(
        colored(&drawn, name[1] + name[3] / 2.0, 1.0, 359.0).len() < 3,
        "points in the line of the name"
    );
    let below = (0_u8..40)
        .any(|d| !colored(&drawn, name[1] + name[3] + f32::from(d), 1.0, 359.0).is_empty());
    assert!(below, "no points below the name");
    no_text_on_text(&Desk::data(stops()).sized(360.0, 300.0).open());
    no_text_on_text(&shown(slow()).sized(700.0, 120.0).open());
}

/// `RGC-030`, `RGC-040`: the limits, one below and one above.
#[test]
fn rgc030_the_limits() {
    let many = |count: u16| {
        (0..count)
            .map(|at| Dumbbell::new(format!("r{at}"), "Row", Some(1.0), Some(2.0)))
            .collect::<Vec<_>>()
    };
    assert_eq!(limit(Dumbbells::new(many(100), names())), "no error");
    assert_eq!(limit(Dumbbells::new(many(101), names())), "special.parts");
    let values = |count: usize| {
        Dumbbells::of_values(vec![raw("a", vec![Some(1.0); count])], [0.5, 0.9], names())
    };
    assert_eq!(limit(values(100_000)), "no error");
    assert_eq!(limit(values(100_001)), "special.many");
    let events = |count: usize| {
        Events::new(
            vec![EventRow::new("a", "A", vec![1.0; count])],
            AxisKind::Linear,
        )
    };
    assert_eq!(limit(events(20_000)), "no error");
    assert_eq!(limit(events(20_001)), "special.values");
    let machines = |count: u16| {
        Events::new(
            (0..count)
                .map(|at| EventRow::new(format!("m{at}"), "M", vec![1.0]))
                .collect(),
            AxisKind::Linear,
        )
    };
    assert_eq!(limit(machines(100)), "no error");
    assert_eq!(limit(machines(101)), "special.parts");
}

/// `RGC-040`, J4: hostile data give an error or a chart that says so, never a stop.
#[test]
fn rgc040_hostile_data() {
    let twice = vec![
        Dumbbell::new("a", "A", Some(1.0), None),
        Dumbbell::new("a", "B", None, Some(1.0)),
    ];
    assert_eq!(code(Dumbbells::new(twice, names())), "duplicate_id");
    assert_eq!(
        code(Events::new(
            vec![
                EventRow::new("a", "A", vec![]),
                EventRow::new("a", "B", vec![])
            ],
            AxisKind::Linear
        )),
        "duplicate_id"
    );
    for (from, to) in [
        (5.0, 5.0),
        (6.0, 5.0),
        (f64::NAN, 1.0),
        (0.0, f64::INFINITY),
    ] {
        assert_eq!(
            code(slow().scale(from, to)),
            "invalid_domain",
            "{from} to {to}"
        );
    }
    let empty = fixed(&SpecialMessages::default().empty);
    for data in [
        Dumbbells::new(vec![], names()),
        Dumbbells::new(vec![Dumbbell::new("a", "A", None, None)], names()),
    ] {
        let mut rt = shown(data.unwrap()).open();
        let said = everything(&mut rt);
        assert!(
            said.contains(&empty)
                || said
                    .to_lowercase()
                    .contains(&fixed(&SpecialMessages::default().missing).to_lowercase()),
            "{said}"
        );
    }
    let mut rt = Desk::data(Events::new(vec![], AxisKind::Linear).unwrap()).open();
    assert!(everything(&mut rt).contains(&empty));
    for odd in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        f64::MIN,
    ] {
        if let Ok(data) = Dumbbells::new(
            vec![Dumbbell::new("a", "<b>Row</b>", Some(odd), Some(1.0))],
            names(),
        ) {
            let rt = shown(data).open();
            assert!(
                texts(&rt).iter().any(|t| t.contains("<b>Row</b>")),
                "a title is text only"
            );
        }
        if let Ok(data) = Events::new(
            vec![EventRow::new("a", "A", vec![odd, 1.0])],
            AxisKind::Linear,
        ) {
            drop(Desk::data(data).open());
        }
    }
}

/// J1: a person finds the slow requests by keyboard and in the table.
#[test]
fn rgc_j1_slow_requests() {
    let titles = ["Login", "Search", "Report", "Upload", "Export", "Logout"];
    let data: Vec<_> = titles
        .iter()
        .zip(1_u8..)
        .map(|(t, at)| (*t, Some(f64::from(at) * 17.0), Some(f64::from(at) * 53.0)))
        .collect();
    let mut rt = shown(rows(&data)).open();
    reach(&mut rt, |s| special(s).current().is_some());
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    // The second row has 34 and 106, 72 apart.
    let readout = texts(&rt).join("\n");
    assert!(
        entry(&rt.state) == "search" && readout.contains("72"),
        "{readout}"
    );
    press(&mut rt, key("t"));
    let table = everything(&mut rt);
    assert!(
        titles.iter().all(|t| table.contains(t)) && table.contains("318"),
        "{table}"
    );
}

/// J3: the stops of five machines over a day show the time of trouble.
#[test]
fn rgc_j3_machines() {
    // Seconds of a day from 1 July 2026, 00:00 UTC; at noon all five stop.
    let day = 1_782_864_000.0;
    let machine = |at: u8| {
        let noon = day + 43_200.0 + f64::from(at) * 60.0;
        EventRow::new(
            format!("m{at}"),
            format!("Machine {at}"),
            vec![
                day + f64::from(at) * 3000.0,
                noon,
                day + 86_000.0 - f64::from(at) * 900.0,
            ],
        )
    };
    let events = Events::new((1..=5).map(machine).collect(), AxisKind::Linear).unwrap();
    let mut rt = Desk::data(events).open();
    let drawn = pixels(&mut rt);
    let name = rect_of(&rt, "Machine 1");
    let close = (1..=5).all(|at| {
        let row = rect_of(&rt, &format!("Machine {at}"));
        let all = colored(
            &drawn,
            row[1] + row[3] / 2.0,
            name[0] + name[2] + 1.0,
            799.0,
        );
        let first = colored(
            &drawn,
            name[1] + name[3] / 2.0,
            name[0] + name[2] + 1.0,
            799.0,
        );
        // Around the middle of the scale each machine has a line near that of the first.
        let middle = first[first.len() / 2];
        all.iter().any(|x| (x - middle).abs() < 12.0)
    });
    assert!(close, "the stops at noon are not close together");
}
