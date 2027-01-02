//! `drag-parts@v1`: how a user drags parts in the view of a drawing.

use std::collections::{BTreeMap, BTreeSet};

use rune_kit::Kit;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{
    Circuit, CommutativeDiagram, FeynmanDiagram, Figure, Logic, Mindmap, PetriNet, Sets,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, TouchPhase, col};
use rune_kit_extended::view::graph::DrawingEvent;
use rune_kit_extended::view::patterns::{SourceDraft, SourceEditor};

use crate::common::*;
use crate::support;
use crate::window::*;

const SIZE: (f32, f32) = (900.0, 600.0);
const PICTURE: (u32, u32) = (900, 600);
const ARROWS: [Key; 4] = [Key::Left, Key::Right, Key::Up, Key::Down];

const PLAN: &str = "M motor 4, 0 -> 8, 0\nL lamp 0, 8 -> 4, 8\nR resistor 14, 8 -> 18, 8\nwire 8, 0 -> 18, 0 -> 18, 8";

#[track_caller]
fn assert_moved(host: &Host, name: &str, [x, y]: [f32; 2]) {
    match host.changes()[..] {
        [DrawingEvent::Moved { id, by }] => {
            let by = by.get();
            assert_eq!(id.as_str(), name);
            assert!(
                (by[0] - x).abs() < 0.01 && (by[1] - y).abs() < 0.01,
                "{by:?}, not {x}, {y}"
            );
        }
        ref other => panic!("{other:?}"),
    }
}

/// `DRP-003`, RJ1.1: the outline goes in the steps in which the part moves, and the drop reports these.
#[test]
fn drp003_an_outline_goes_in_steps() {
    let mut rt = open(Host::of(read::<Circuit>(PLAN)), SIZE);
    // A step of a circuit has 24 points.
    let step = 24.0 * rt.state.drawing.scale();
    let at = part_at(&rt, KEY, "M");
    let from = center(at);
    drag(&mut rt, from, (0.0, 0.0));
    hold(&mut rt, from, (2.0 * step, 3.0 * step));
    let exact = pixels(&mut rt, PICTURE);
    rt.pointer_move(from.0 + 2.3 * step, from.1 + 2.7 * step);
    support::settle(&mut rt);
    let between = pixels(&mut rt, PICTURE);
    let all = [0.0, 0.0, SIZE.0, SIZE.1];
    assert_eq!(
        differing(&exact, &between, PICTURE.0, all),
        0,
        "the outline stands in whole steps"
    );
    rt.pointer_move(from.0 + 4.0 * step, from.1 + 3.0 * step);
    support::settle(&mut rt);
    let next = pixels(&mut rt, PICTURE);
    // Around the first place of the outline something else is to be seen now.
    let outline = [
        at[0] + 2.0 * step - 4.0,
        at[1] + 3.0 * step - 4.0,
        at[2] + 8.0,
        at[3] + 8.0,
    ];
    assert!(
        differing(&exact, &next, PICTURE.0, outline) > 0,
        "no outline"
    );
    assert!(rt.state.changes().is_empty());
    rt.pointer_move(from.0 + 2.3 * step, from.1 + 2.7 * step);
    rt.pointer_up(from.0 + 2.3 * step, from.1 + 2.7 * step);
    support::settle(&mut rt);
    assert_moved(&rt.state, "M", [2.0, 3.0]);
}

/// `DRP-001` and `EDB-030`: Escape, a place where it stands and a drawing that is only shown report nothing.
#[test]
fn drp001_what_is_broken_off_changes_nothing() {
    let mut rt = open(Host::of(read::<Circuit>(PLAN)), SIZE);
    let step = 24.0 * rt.state.drawing.scale();
    let from = center(part_at(&rt, KEY, "M"));
    hold(&mut rt, from, (3.0 * step, 0.0));
    support::press(&mut rt, Key::Escape);
    rt.pointer_up(from.0 + 3.0 * step, from.1);
    support::settle(&mut rt);
    assert!(rt.state.changes().is_empty(), "{:?}", rt.state.events);
    drag(&mut rt, from, (0.2 * step, 0.2 * step));
    assert!(rt.state.changes().is_empty(), "{:?}", rt.state.events);

    let mut rt = open(Host::of(read::<Circuit>(PLAN)).fixed(), SIZE);
    let from = center(part_at(&rt, KEY, "M"));
    drag(&mut rt, from, (3.0 * step, 0.0));
    assert!(rt.state.changes().is_empty(), "{:?}", rt.state.events);
}

/// `DRP-001`, `DRP-003`: the new drawing has the part where its outline was, and all others stay in the window.
#[test]
fn drp001_the_part_lands_where_it_was_dragged() {
    let take = |host: &mut Host, event: &DrawingEvent| {
        if let DrawingEvent::Moved { id, by } = event {
            host.take::<Circuit>(Circuit::moved(&host.text, id, by.get()));
        }
    };
    let mut rt = open(Host::written::<Circuit>(PLAN, take), SIZE);
    let step = 24.0 * rt.state.drawing.scale();
    let (motor, lamp) = (part_at(&rt, KEY, "M"), part_at(&rt, KEY, "L"));
    // To the left and up, so that the drawing begins at another place.
    drag(&mut rt, center(motor), (-6.0 * step, -2.0 * step));
    assert!(
        rt.state.text.starts_with("M motor -2, -2 -> 2, -2\n"),
        "{}",
        rt.state.text
    );
    let (now, still) = (center(part_at(&rt, KEY, "M")), part_at(&rt, KEY, "L"));
    assert!(
        near(still[0], lamp[0]) && near(still[1], lamp[1]),
        "{lamp:?} {still:?}"
    );
    let want = (center(motor).0 - 6.0 * step, center(motor).1 - 2.0 * step);
    assert!(
        (now.0 - want.0).abs() < 1.0 && (now.1 - want.1).abs() < 1.0,
        "{now:?} {want:?}"
    );
}

/// `DRP-004`, RJ1.3: a part that is held near the edge pans the drawing with each move, and stays below the pointer.
#[test]
fn drp004_the_drawing_follows_at_the_edge() {
    let mut rt = open(Host::of(read::<Circuit>(PLAN)), SIZE);
    let step = 24.0 * rt.state.drawing.scale();
    let [left, top, width, height] = support::rect(&rt, "d/pane");
    for side in [
        (left + width - 3.0, top + height / 2.0),
        (left + width / 2.0, top + height - 3.0),
    ] {
        rt.state.events.clear();
        let from = center(part_at(&rt, KEY, "L"));
        let before = part_at(&rt, KEY, "M");
        hold(&mut rt, from, (side.0 - from.0, side.1 - from.1));
        let mut last = part_at(&rt, KEY, "M");
        for turn in 0..6_u8 {
            // Along the edge, so that the pointer itself goes no further out.
            let shake = f32::from(turn % 2);
            let along = if side.0 > left + width - 4.0 {
                (side.0, side.1 + shake)
            } else {
                (side.0 + shake, side.1)
            };
            rt.pointer_move(along.0, along.1);
            support::settle(&mut rt);
            let now = part_at(&rt, KEY, "M");
            assert!(
                now[0] < last[0] - 0.1 || now[1] < last[1] - 0.1,
                "{last:?} {now:?}"
            );
            last = now;
        }
        rt.pointer_up(side.0, side.1);
        support::settle(&mut rt);
        let panned = [last[0] - before[0], last[1] - before[1]];
        let want = [
            (side.0 - from.0 - panned[0]) / step,
            (side.1 - from.1 - panned[1]) / step,
        ];
        match rt.state.changes()[..] {
            [DrawingEvent::Moved { by, .. }] => {
                let by = by.get();
                // Half a step for the rounding, and a little for the last move.
                assert!(
                    (by[0] - want[0]).abs() < 1.1 && (by[1] - want[1]).abs() < 1.1,
                    "{by:?} {want:?}"
                );
            }
            ref other => panic!("{other:?}"),
        }
        rt.update(|host, _| host.drawing.show_all());
        support::settle(&mut rt);
    }
}

/// `DRP-005`: parts without a place of their own cannot be dragged.
#[test]
fn drp005_a_part_without_a_place_stays() {
    let mut rt = open(
        Host::of(read::<PetriNet>("place a\ntransition t\na -> t")),
        SIZE,
    );
    let from = center(part_at(&rt, KEY, "a"));
    drag(&mut rt, from, (120.0, 90.0));
    alt(&mut rt, Key::Right);
    assert!(rt.state.changes().is_empty(), "{:?}", rt.state.events);

    let text = "A at 0, 0\nB at 8, 0\nM between A, B 0.5\nsegment A, B\nscale 40";
    let mut rt = open(Host::of(read::<Figure>(text)), SIZE);
    let from = center(part_at(&rt, KEY, "point/2"));
    drag(&mut rt, from, (120.0, 90.0));
    assert!(rt.state.changes().is_empty(), "{:?}", rt.state.events);
}

/// `DRP-001`, quality (operability): Alt with an arrow key moves each kind of part by one step in its direction.
#[test]
fn drp001_keys_move_each_kind_of_part() {
    fn check<N: Notation + 'static>(text: &str, name: &str, most: f32) {
        for (key, [x, y]) in
            ARROWS
                .into_iter()
                .zip([[-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0]])
        {
            let mut rt = open(Host::of(read::<N>(text)), SIZE);
            select(&mut rt, name);
            alt(&mut rt, key);
            match rt.state.changes()[..] {
                [DrawingEvent::Moved { id, by }] => {
                    let by = by.get();
                    assert_eq!(id.as_str(), name);
                    let along = by[0] * x + by[1] * y;
                    assert!(along > 0.0 && along <= most + 0.001, "{by:?} in\n{text}");
                    assert!((by[0] * y).abs() + (by[1] * x).abs() < 0.001, "{by:?}");
                }
                ref other => panic!("{other:?}"),
            }
        }
    }
    check::<PetriNet>("place a at 1, 1\ntransition t at 3, 1\na -> t", "a", 1.0);
    // `DRP-011`: it can stand between two columns.
    check::<CommutativeDiagram>("A at 1, 1\nB at 3, 1\nA -> B", "A", 0.5);
    check::<FeynmanDiagram>("a in at 1, 1\nb out at 3, 1\na -> b", "a", 1.0);
    check::<Circuit>("R resistor 4, 4 -> 8, 4", "R", 1.0);
    check::<Logic>(
        "a input at 1, 4\nb input at 1, 12\ng and a, b at 3, 8",
        "g",
        1.0,
    );
    // 0.1 units have five points here.
    check::<Figure>(
        "A at 1, 1\nB at 5, 1\nsegment A, B\nscale 50",
        "point/0",
        0.1,
    );
}

/// `DRP-040`, RJ3: a point goes in steps of 1, 2 or 5 times a power of ten that are at least four points wide.
#[test]
fn drp040_a_point_moves_in_round_steps() {
    // Points for a unit, what the pointer does in units, and the nearest step: 50 × 0.1 = 5 points;
    // 30 × 0.2 = 6, as 0.1 has only 3; 15 × 0.5 = 7.5, as 0.2 has 3; 3 × 2 = 6, as 1 has 3.
    for (scale, width, by, want) in [
        (50.0, 6.0, 0.33, 0.3),
        (30.0, 8.0, 0.33, 0.4),
        (15.0, 20.0, 1.3, 1.5),
        (3.0, 90.0, 6.7, 6.0),
    ] {
        let text = format!(
            "A at 0, 0\nB at {width}, 0\nC at 0, {}\npolygon A, B, C\nscale {scale}",
            width / 2.0
        );
        let mut rt = open(Host::of(read::<Figure>(&text)), SIZE);
        let unit = scale * rt.state.drawing.scale();
        let from = center(part_at(&rt, KEY, "point/0"));
        drag(&mut rt, from, (by * unit, 0.0));
        assert_moved(&rt.state, "point/0", [want, 0.0]);
    }
}

/// `DRP-003`, quality (operability): a finger drags the selected part at 360 points, and no other one.
#[test]
fn drp003_a_finger_drags_the_selected_part() {
    let host = Host::of(read::<Circuit>("M motor 0, 0 -> 4, 0\nL lamp 0, 6 -> 4, 6"));
    let mut rt = open(
        host.kit(Kit::neutral(false).with_touch_controls(true)),
        (360.0, 640.0),
    );
    let step = 24.0 * rt.state.drawing.scale();
    let from = center(part_at(&rt, KEY, "M"));
    support::swipe(
        &mut rt,
        from,
        (from.0 + 2.0 * step, from.1 + 2.0 * step),
        1.0,
    );
    assert!(
        rt.state.changes().is_empty(),
        "it was not selected: {:?}",
        rt.state.events
    );
    rt.update(|host, _| host.drawing.show_all());
    support::settle(&mut rt);
    let at = part_at(&rt, KEY, "M");
    support::tap(&mut rt, at, 3.0);
    assert_eq!(rt.state.drawing.selected().map(Id::as_str), Some("M"));
    let from = center(part_at(&rt, KEY, "M"));
    let step = 24.0 * rt.state.drawing.scale();
    support::swipe(
        &mut rt,
        from,
        (from.0 + 2.0 * step, from.1 + 2.0 * step),
        5.0,
    );
    assert_moved(&rt.state, "M", [2.0, 2.0]);

    // A touch that the system takes away changes nothing.
    rt.state.events.clear();
    let (x, y) = center(part_at(&rt, KEY, "M"));
    rt.touch(1, TouchPhase::Started, x, y, 8.0);
    for turn in 1..=10_u8 {
        rt.touch(
            1,
            TouchPhase::Moved,
            x + f32::from(turn) * step / 5.0,
            y,
            8.0 + f64::from(turn) / 60.0,
        );
        rt.frame(1.0 / 60.0);
    }
    rt.touch(1, TouchPhase::Cancelled, x + 2.0 * step, y, 8.3);
    support::settle(&mut rt);
    assert!(rt.state.changes().is_empty(), "{:?}", rt.state.events);
}

// --- Parts that belong to another one ---

const TWO: &str = "a set \"Birds\"\nb set \"Swimmers\"\nin a: Robin\nin b: Pike";

/// `DRP-052`, RJ4.1: the region on which an entry would land stands out, and the drop names it.
#[test]
fn drp052_where_it_lands_stands_out() {
    let mut rt = open(Host::of(read::<Sets>(TWO)), SIZE);
    let from = center(part_at(&rt, KEY, "entry/Robin"));
    drag(&mut rt, from, (0.0, 0.0));
    let [x, y, w, h] = part_at(&rt, KEY, "region/3");
    let to = center([x, y, w, h]);
    let before = pixels(&mut rt, PICTURE);
    // A piece of the shared region above the outline of the word.
    let piece = [to.0 - 4.0, y + h * 0.2, 8.0, h * 0.1];
    let corner = (SIZE.0 - 30.0, SIZE.1 - 60.0);
    hold(&mut rt, from, (corner.0 - from.0, corner.1 - from.1));
    let elsewhere = pixels(&mut rt, PICTURE);
    assert_eq!(differing(&before, &elsewhere, PICTURE.0, piece), 0);
    rt.pointer_move(to.0, to.1);
    support::settle(&mut rt);
    let over = pixels(&mut rt, PICTURE);
    assert!(
        differing(&before, &over, PICTURE.0, piece) > 0,
        "nothing stands out"
    );
    rt.pointer_up(to.0, to.1);
    support::settle(&mut rt);
    match rt.state.changes()[..] {
        [DrawingEvent::Dropped { id, onto }] => {
            assert_eq!((id.as_str(), onto.as_str()), ("entry/Robin", "region/3"))
        }
        ref other => panic!("{other:?}"),
    }
}

/// `DRP-052`: a drop elsewhere, or where the entry is already, changes nothing.
#[test]
fn drp052_a_drop_elsewhere_changes_nothing() {
    let mut rt = open(Host::of(read::<Sets>(TWO)), SIZE);
    let from = center(part_at(&rt, KEY, "entry/Robin"));
    // There is no frame, so nothing is outside.
    drag(
        &mut rt,
        from,
        (SIZE.0 - 30.0 - from.0, SIZE.1 - 60.0 - from.1),
    );
    drag(&mut rt, from, (0.0, 14.0));
    let shared = center(part_at(&rt, KEY, "region/3"));
    hold(&mut rt, from, (shared.0 - from.0, shared.1 - from.1));
    support::press(&mut rt, Key::Escape);
    rt.pointer_up(from.0, from.1);
    support::settle(&mut rt);
    assert!(rt.state.changes().is_empty(), "{:?}", rt.state.events);

    let map = "Garden {#g}\n  Spring {#s}\n  Summer {#u}\n    Tomatoes {#t}\n      Sow {#w}";
    let mut rt = open(Host::of(read::<Mindmap>(map)), SIZE);
    for onto in ["u", "w"] {
        let (from, to) = (
            center(part_at(&rt, KEY, "t")),
            center(part_at(&rt, KEY, onto)),
        );
        drag(&mut rt, from, (to.0 - from.0, to.1 - from.1));
        assert!(
            rt.state.changes().is_empty(),
            "{onto}: {:?}",
            rt.state.events
        );
    }
    let (from, to) = (
        center(part_at(&rt, KEY, "t")),
        center(part_at(&rt, KEY, "s")),
    );
    drag(&mut rt, from, (to.0 - from.0, to.1 - from.1));
    match rt.state.changes()[..] {
        [DrawingEvent::Dropped { id, onto }] => {
            assert_eq!((id.as_str(), onto.as_str()), ("t", "s"))
        }
        ref other => panic!("{other:?}"),
    }
}

fn take_sets(host: &mut Host, event: &DrawingEvent) {
    if let DrawingEvent::Dropped { id, onto } = event {
        host.take::<Sets>(Sets::moved_onto(&host.text, id, onto));
    }
}

/// `DRP-053`: with Alt and an arrow key an entry goes to the nearest region in that direction.
#[test]
fn drp053_an_arrow_key_goes_to_the_nearest_region() {
    let mut rt = open(Host::written::<Sets>(TWO, take_sets), SIZE);
    select(&mut rt, "entry/Robin");
    // The first set is on the left, so on the right of it is what both share, and then the second one.
    let (a, b) = (
        center(part_at(&rt, KEY, "region/1")).0,
        center(part_at(&rt, KEY, "region/2")).0,
    );
    let (ahead, back) = if a < b {
        (Key::Right, Key::Left)
    } else {
        (Key::Left, Key::Right)
    };
    for (key, line) in [
        (ahead.clone(), "in a, b: Robin"),
        (ahead, "in b: Pike, Robin"),
        (back, "in a, b: Robin"),
    ] {
        alt(&mut rt, key);
        assert!(
            rt.state.text.lines().any(|l| l == line),
            "{line} in\n{}",
            rt.state.text
        );
        // `DRP-054`
        assert_eq!(
            rt.state.drawing.selected().map(Id::as_str),
            Some("entry/Robin")
        );
    }
}

/// `DRP-053`, `DRP-054`, RJ4.2: every region is reachable with the arrow keys from every other one.
#[test]
fn drp053_every_region_is_reachable() {
    for (count, frame) in [(2_usize, true), (3, false), (3, true)] {
        let mut text: String = ["a", "b", "c"][..count]
            .iter()
            .map(|n| format!("{n} set\n"))
            .collect();
        if frame {
            text += "around \"All\"\n";
        }
        let first = usize::from(!frame);
        let regions: Vec<usize> = (first..1 << count).collect();
        let region_of = |text: &str| {
            let sets = read::<Sets>(text);
            let names = ["a", "b", "c"];
            let inside = |mask: usize| -> Vec<&str> {
                (0..count)
                    .filter(|bit| mask & (1 << bit) != 0)
                    .map(|bit| names[bit])
                    .collect()
            };
            let has = |mask: &usize| {
                sets.region(&inside(*mask))
                    .is_some_and(|r| r.shown_entries() == ["Fox"])
            };
            (0..1 << count)
                .find(has)
                .unwrap_or_else(|| panic!("Fox in\n{text}"))
        };
        let start = format!("{text}in a: Fox\n");
        let mut next: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
        for region in &regions {
            let text = match Sets::moved_onto(
                &start,
                &id("entry/Fox"),
                &id(&format!("region/{region}")),
            ) {
                Some(change) => changed(&start, &change),
                None => start.clone(),
            };
            assert_eq!(region_of(&text), *region);
            for key in ARROWS {
                let mut rt = open(Host::written::<Sets>(&text, take_sets), SIZE);
                select(&mut rt, "entry/Fox");
                alt(&mut rt, key);
                assert_eq!(
                    rt.state.drawing.selected().map(Id::as_str),
                    Some("entry/Fox")
                );
                next.entry(*region)
                    .or_default()
                    .insert(region_of(&rt.state.text));
            }
        }
        for from in &regions {
            let mut seen = BTreeSet::from([*from]);
            let mut open = vec![*from];
            while let Some(at) = open.pop() {
                open.extend(next[&at].iter().filter(|to| seen.insert(**to)));
            }
            assert_eq!(
                seen.len(),
                regions.len(),
                "from region {from} of {count}: {next:?}"
            );
        }
    }
}

/// `DRP-051`, `DRP-053`, `DRP-054`: a concept goes onto another one with the keys and stays selected.
#[test]
fn drp053_a_concept_goes_with_the_keys() {
    let take = |host: &mut Host, event: &DrawingEvent| {
        if let DrawingEvent::Dropped { id, onto } = event {
            host.take::<Mindmap>(Mindmap::moved_onto(&host.text, id, onto));
        }
    };
    let map = "Garden {#g}\n  Spring {#s}\n    Tulips {#p}\n  Summer {#u}\n    Tomatoes {#t}\n  Autumn {#a}\n    Kale {#k}";
    let mut dropped = 0;
    for key in ARROWS {
        let mut rt = open(Host::written::<Mindmap>(map, take), SIZE);
        select(&mut rt, "t");
        let places: Vec<(&str, (f32, f32))> = ["g", "s", "p", "t", "a", "k"]
            .into_iter()
            .map(|n| (n, center(part_at(&rt, KEY, n))))
            .collect();
        let at = places[3].1;
        alt(&mut rt, key.clone());
        assert_eq!(rt.state.drawing.selected().map(Id::as_str), Some("t"));
        if let [DrawingEvent::Dropped { onto, .. }] = rt.state.changes()[..] {
            dropped += 1;
            let to = places.iter().find(|(n, _)| *n == onto.as_str()).unwrap().1;
            let ahead = match key {
                Key::Left => to.0 < at.0,
                Key::Right => to.0 > at.0,
                Key::Up => to.1 < at.1,
                _ => to.1 > at.1,
            };
            assert!(ahead, "{key:?} goes to {onto:?} in {places:?}");
        }
    }
    assert!(dropped > 0);
}

// --- The editor ---

struct Page {
    kit: Kit,
    draft: SourceDraft,
}

fn page(page: &Page, _: &mut Cx<Page>) -> El {
    let mut layer = Vec::new();
    let editor = SourceEditor::new("e", "Text", &page.draft)
        .on_change(|page: &mut Page| Some(&mut page.draft), |_, _| {});
    let editor = editor.build_in(&page.kit, &mut layer);
    col().w_full().h_full().child(editor).children(layer)
}

/// `DRP-060`, RJ5.2: after Enter the next line begins with the same space, as one step of undo.
#[test]
fn drp060_the_next_line_stands_as_far_in() {
    for (text, space) in [
        ("    Tulips", "    "),
        ("\t  Tulips", "\t  "),
        ("Tulips", ""),
    ] {
        let state = Page {
            kit: Kit::neutral(false),
            draft: SourceDraft::new(text),
        };
        let mut rt = Runtime::new(state, page, (700.0, 500.0), Env::new(false, 1.0));
        support::settle(&mut rt);
        support::click(&mut rt, "e/text");
        support::press(&mut rt, Key::End);
        assert_eq!(rt.state.draft.caret(), text.len());
        support::press(&mut rt, Key::Enter);
        assert_eq!(rt.state.draft.text(), format!("{text}\n{space}"));
        support::press_with(
            &mut rt,
            Key::Command('z'),
            Mods {
                cmd: true,
                ..Mods::default()
            },
        );
        assert_eq!(rt.state.draft.text(), text, "one step of undo");
        support::press(&mut rt, Key::End);
        support::press(&mut rt, Key::Enter);
        support::type_text(&mut rt, "Roses");
        assert_eq!(rt.state.draft.text(), format!("{text}\n{space}Roses"));
    }
}
