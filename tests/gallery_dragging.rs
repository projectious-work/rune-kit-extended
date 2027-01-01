//! Headless tests of the values and places of the gallery that the user moves in a chart or on a map
//! (`value-dragging@v1`): each drag, pull and key is one step of the table. They write their pictures to
//! `target/gallery/dragging/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "drawings"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery};
use rune::render::cpu_boot::attach_text;
use rune::{Cursor, Env, Key, Mods, Runtime, TouchPhase};
use window::{click, focused, has, nodes, press_with, rect, save, settle};

const WIDE: (f32, f32) = (1_300.0, 860.0);
const PHONE: (f32, f32) = (360.0, 780.0);

fn open(address: &str, dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.open_address(address);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

/// What the cells say that the window shows.
fn cells(rt: &mut Runtime<Gallery>) -> Vec<String> {
    let cells = nodes(rt).into_iter();
    let cells = cells.filter(|n| n["role"] == "grid-cell");
    cells
        .map(|n| format!("{} {}", n["key"], n["name"]))
        .collect()
}

fn different(a: &[String], b: &[String]) -> usize {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).filter(|(a, b)| a != b).count()
}

/// A place of the plot at which the mouse would take a value, from the left or from the top.
fn taken(rt: &mut Runtime<Gallery>, plot: &str, from_top: bool) -> [f32; 2] {
    let place = rect(rt, plot);
    taken_in(rt, place, from_top)
}

fn taken_in(
    rt: &mut Runtime<Gallery>,
    [left, top, width, height]: [f32; 4],
    from_top: bool,
) -> [f32; 2] {
    const STEP: f32 = 7.0;
    let (along, across) = if from_top {
        (height, width)
    } else {
        (width, height)
    };
    let count = |length: f32| {
        (1..)
            .map(|i| f32::from(i as i16) * STEP)
            .take_while(move |at| *at < length)
    };
    for a in count(along) {
        for b in count(across) {
            let [x, y] = if from_top { [b, a] } else { [a, b] };
            let at = [left + x, top + y];
            rt.pointer_move(at[0], at[1]);
            rt.frame(1.0 / 60.0);
            if rt.cursor() == Cursor::Grab {
                return at;
            }
        }
    }
    panic!("no value can be taken");
}

/// Drags with the mouse and holds it there.
fn hold(rt: &mut Runtime<Gallery>, [x, y]: [f32; 2], by: [f32; 2]) {
    rt.pointer_down(x, y);
    for part in [0.3, 0.7, 1.0] {
        rt.pointer_move(x + by[0] * part, y + by[1] * part);
        settle(rt);
    }
    assert_eq!(rt.cursor(), Cursor::Grabbing);
}

fn drag(rt: &mut Runtime<Gallery>, at: [f32; 2], by: [f32; 2]) {
    hold(rt, at, by);
    rt.pointer_up(at[0] + by[0], at[1] + by[1]);
    settle(rt);
}

const CTRL: Mods = Mods {
    ctrl: true,
    ..Mods::NONE
};
const ALT: Mods = Mods {
    alt: true,
    ..Mods::NONE
};

fn undo(rt: &mut Runtime<Gallery>) {
    press_with(rt, Key::Command('z'), CTRL);
}

/// Where a chart stands, its name, whether its first value is found from the top, and how many cells a
/// drag changes.
type Case = (&'static str, &'static str, bool, usize);

const CASES: [Case; 29] = [
    ("charts/regions", "chart-regions", false, 1),
    ("charts/points", "chart-points", false, 2),
    ("charts/growth", "chart-growth", false, 1),
    ("compare/stacked", "compare-quarters", false, 1),
    ("compare/ranking", "compare-teams", true, 1),
    ("compare/dots", "compare-hours", true, 1),
    ("compare/bubbles", "compare-projects", false, 2),
    ("spreadsheet/visitors", "sheet-visitors", true, 1),
    ("spreadsheet/climate", "sheet-climate", false, 1),
    ("spreadsheet/stock", "sheet-stock", false, 1),
    ("spreadsheet/energy", "sheet-energy", false, 1),
    ("spreadsheet/river", "sheet-river", false, 1),
    ("spreadsheet/curves", "sheet-trend", false, 1),
    ("trends/forecast", "trends-forecast", false, 1),
    ("trends/against-plan", "trends-revenue", false, 1),
    ("goals-and-stages/gauge", "special-gauge", false, 1),
    ("goals-and-stages/goals", "special-goals", true, 1),
    ("goals-and-stages/funnel", "special-funnel", true, 1),
    ("goals-and-stages/radar", "special-radar", true, 1),
    ("directions/wind", "special-wind", true, 1),
    ("ranges/requests", "special-requests", true, 1),
    ("ranges/events", "special-events", true, 1),
    ("functions/spring", "special-spring", false, 1),
    ("functions/push", "special-push", false, 1),
    ("pies/profiles", "sheet-bicycles", true, 1),
    ("pies/throws", "sheet-throws", false, 1),
    ("trends/mean", "trends-requests", false, 1),
    ("trends/errors", "trends-measured", false, 3),
    ("trends/linked-zoom", "trends-memory", false, 1),
];

fn each_way(cases: &[Case]) {
    for &(address, chart, from_top, count) in cases {
        let mut rt = open(address, false, WIDE);
        let plot = format!("{chart}/plot");
        let at = taken(&mut rt, &plot, from_top);
        there_and_back(&mut rt, address, &plot, at, count);
    }
}

fn there_and_back(
    rt: &mut Runtime<Gallery>,
    address: &str,
    plot: &str,
    at: [f32; 2],
    count: usize,
) {
    let first = cells(rt);
    assert!(!first.is_empty(), "{address}");
    // At the end of its scale a value goes back only.
    let mut by = [26.0, -26.0];
    drag(rt, at, by);
    if cells(rt) == first {
        by = [-26.0, 26.0];
        drag(rt, at, by);
    }
    let moved = cells(rt);
    let changed = different(&first, &moved);
    assert!((1..=count).contains(&changed), "{address}: {changed} cells");
    assert_eq!(focused(rt), plot, "{address}");
    undo(rt);
    assert_eq!(cells(rt), first, "{address}: one step back");
    press_with(rt, Key::Command('y'), CTRL);
    assert_eq!(cells(rt), moved, "{address}: again");
    undo(rt);
    // The same value with the keys, in steps.
    drag(rt, at, by);
    let moved = cells(rt);
    let mut keys = 0;
    for key in [Key::Up, Key::Down] {
        press_with(rt, key.clone(), ALT);
        let changed = different(&moved, &cells(rt));
        assert!(changed <= count, "{address}: {key:?}");
        // At the end of its scale a value stays.
        if changed > 0 {
            keys += 1;
            undo(rt);
            assert_eq!(cells(rt), moved, "{address}: {key:?} taken back");
        }
    }
    assert!(keys > 0, "{address}: no key moves the value");
    undo(rt);
    assert_eq!(cells(rt), first, "{address}: the keys taken back");
}

/// The chart shows older rows then, so a move could reach another one.
#[test]
fn while_the_table_has_a_mistake_nothing_is_written() {
    for (address, chart, name, words) in [
        ("charts/regions", "chart-regions", "North", "South"),
        (
            "goals-and-stages/funnel",
            "special-funnel",
            "Visits",
            "Cart",
        ),
    ] {
        let mut rt = open(address, false, WIDE);
        let mut all = nodes(&mut rt).into_iter();
        let cell = all.find(|n| n["role"] == "grid-cell" && n["name"] == name);
        let [x, y, width, height]: [f32; 4] =
            serde_json::from_value(cell.unwrap()["bounds"].clone()).unwrap();
        let middle = [x + width / 2.0, y + height / 2.0];
        rt.pointer_down(middle[0], middle[1]);
        rt.pointer_up(middle[0], middle[1]);
        settle(&mut rt);
        rt.paste(words);
        settle(&mut rt);
        let tree = rt.accessibility_json().to_string();
        assert!(
            tree.contains("the last state without a mistake"),
            "{address}"
        );
        let wrong = cells(&mut rt);
        let at = taken(&mut rt, &format!("{chart}/plot"), true);
        drag(&mut rt, at, [20.0, 20.0]);
        assert_eq!(cells(&mut rt), wrong, "{address}");
    }
}

#[test]
fn a_value_of_a_full_circle_moves_its_row() {
    let mut rt = open("directions/antennas", false, WIDE);
    let plot = "special-antennas/plot";
    // The table shows its first rows, which lie clockwise from the top.
    let [left, top, width, height] = rect(&rt, plot);
    let right = [left + width / 2.0, top, width / 2.0, height];
    let at = taken_in(&mut rt, right, true);
    there_and_back(&mut rt, "directions/antennas", plot, at, 1);
}

#[test]
fn the_values_of_the_core_charts_move_and_come_back() {
    each_way(&CASES[..7]);
}

#[test]
fn the_values_of_spreadsheet_charts_and_trends_move_and_come_back() {
    each_way(&CASES[7..15]);
}

#[test]
fn the_values_of_special_charts_move_and_come_back() {
    each_way(&CASES[15..21]);
}

#[test]
fn the_values_of_the_other_special_charts_move_and_come_back() {
    each_way(&CASES[21..]);
}

/// Where values stand close together, the mouse takes only the one that is chosen (`DRV-024`).
#[test]
fn a_value_of_many_is_chosen_first() {
    let mut rt = open("charts/daily", false, WIDE);
    let plot = "chart-daily/plot";
    let first = cells(&mut rt);
    window::tab_to(&mut rt, plot);
    window::press(&mut rt, Key::Right);
    let at = taken(&mut rt, plot, false);
    drag(&mut rt, at, [0.0, -40.0]);
    assert_eq!(different(&first, &cells(&mut rt)), 1);
    undo(&mut rt);
    assert_eq!(cells(&mut rt), first);
}

#[test]
fn a_warehouse_moves_with_its_trucks() {
    let mut rt = open("maps/europe", false, WIDE);
    click(&mut rt, "maps/part/1");
    let first = cells(&mut rt);
    let at = taken(&mut rt, "maps-europe/plot", true);
    drag(&mut rt, at, [20.0, 30.0]);
    assert_eq!(different(&first, &cells(&mut rt)), 2);
    undo(&mut rt);
    assert_eq!(cells(&mut rt), first);
    press_with(&mut rt, Key::Left, ALT);
    assert_eq!(different(&first, &cells(&mut rt)), 1);
}

fn touch(rt: &mut Runtime<Gallery>, from: [f32; 2], to: [f32; 2]) {
    let mut send = |phase, part: f32, time| {
        let [x, y] = [0, 1].map(|i| from[i] + (to[i] - from[i]) * part);
        rt.touch(1, phase, x, y, time);
        rt.frame(1.0 / 60.0);
    };
    send(TouchPhase::Started, 0.0, 0.0);
    if from == to {
        // A tap is short, or it is a finger that rests.
        send(TouchPhase::Ended, 1.0, 0.08);
        return settle(rt);
    }
    for step in 1..=10_u8 {
        send(
            TouchPhase::Moved,
            f32::from(step) / 10.0,
            0.02 * f64::from(step),
        );
    }
    send(TouchPhase::Moved, 1.0, 0.6);
    send(TouchPhase::Ended, 1.0, 0.8);
    settle(rt);
}

/// A finger chooses a value with a tap and then pulls its handle; the page stays where it is.
#[test]
fn a_finger_pulls_the_handle_of_the_chosen_value() {
    for (address, chart, from_top, _) in [CASES[0], CASES[17], CASES[22]] {
        let mut rt = open(address, false, PHONE);
        rt.set_touch_controls(true);
        settle(&mut rt);
        settle(&mut rt);
        let at = taken(&mut rt, &format!("{chart}/plot"), from_top);
        let handle = format!("{chart}/grip");
        assert!(rt.find(&handle).is_none(), "{address}");
        touch(&mut rt, at, at);
        assert!(rt.find(&handle).is_some(), "{address} has no handle");
        let [x, y, width, height] = rect(&rt, &handle);
        assert!(width >= 44.0 && height >= 44.0, "{address}: {width}");
        let middle = [x + width / 2.0, y + height / 2.0];
        save(&mut rt, PHONE, "dragging", &format!("{chart}-handle"));
        touch(&mut rt, middle, [middle[0] + 30.0, middle[1] - 30.0]);
        save(&mut rt, PHONE, "dragging", &format!("{chart}-pulled"));
        let now = rect(&rt, &handle);
        assert_ne!([now[0], now[1]], [x, y], "{address}");
    }
}

#[test]
fn pictures_of_values_on_their_way() {
    for (at, by) in [
        (0, [0.0, -22.0]),
        (3, [0.0, -30.0]),
        (15, [50.0, 30.0]),
        (19, [0.0, 40.0]),
        (22, [0.0, -50.0]),
    ] {
        let (address, chart, from_top, _) = CASES[at];
        for (dark, look) in [(false, "light"), (true, "dark")] {
            let mut rt = open(address, dark, WIDE);
            let at = taken(&mut rt, &format!("{chart}/plot"), from_top);
            save(&mut rt, WIDE, "dragging", &format!("{chart}-{look}-over"));
            hold(&mut rt, at, by);
            save(&mut rt, WIDE, "dragging", &format!("{chart}-{look}-held"));
        }
    }
    let mut rt = open("maps/europe", false, WIDE);
    let at = taken(&mut rt, "maps-europe/plot", true);
    hold(&mut rt, at, [60.0, 40.0]);
    save(&mut rt, WIDE, "dragging", "maps-europe-held");
    assert!(!has(&mut rt, "nothing"));
}
