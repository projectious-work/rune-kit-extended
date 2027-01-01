//! Headless tests of parts that are dragged in the drawings of the gallery (`drag-parts@v1`). They write
//! their pictures to `target/gallery/drag-parts/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "drawings"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::attach_text;
use rune::{Env, Key, Mods, Runtime, TouchPhase};
use window::{click, nodes, press, press_with, rect, save, settle, type_text};

const PICTURES: &str = "drag-parts";
const WIDE: (f32, f32) = (1_300.0, 860.0);
const PHONE: (f32, f32) = (360.0, 780.0);

/// A page with the key of its parts, a drawing and the key of that.
struct Case {
    page: &'static str,
    key: &'static str,
    sample: usize,
    drawing: &'static str,
}

const fn case(page: &'static str, key: &'static str, sample: usize, drawing: &'static str) -> Case {
    Case {
        page,
        key,
        sample,
        drawing,
    }
}

const NET: Case = case("state-machines", "machines", 2, "net-processes");
const LAMP: Case = case("circuits", "circuits", 0, "circuit-lamp");
const LATCH: Case = case("circuits", "circuits", 3, "logic-latch");
const PAIR: Case = case("feynman", "feynman", 0, "feynman-pair");
const TRIANGLE: Case = case("geometry", "geometry", 0, "geometry-triangle");
const ANIMALS: Case = case("geometry", "geometry", 6, "geometry-animals");
const SQUARE: Case = case("proofs", "proofs", 0, "proof-pullback");
const GARDEN: Case = case("mind-maps", "mind-maps", 0, "mind-maps");

impl Case {
    fn open(&self, dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
        let mut gallery = Gallery::new();
        if dark {
            gallery.set_appearance(Appearance::Dark);
        }
        gallery.set_page(Page::from_id(self.page).unwrap());
        let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
        rt.set_srgb_blend(true);
        attach_text(&mut rt.text.atlas);
        settle(&mut rt);
        settle(&mut rt);
        if self.sample > 0 {
            click(&mut rt, &format!("{}/pick/0", self.key));
            for _ in 0..self.sample {
                press(&mut rt, Key::Right);
            }
            // The line beside the buttons changes the height of the pane.
            for _ in 0..4 {
                settle(&mut rt);
            }
        }
        rt
    }

    fn part(&self, rt: &Runtime<Gallery>, id: &str) -> [f32; 4] {
        rect(
            rt,
            &format!("{}/part/{}", self.drawing, id.replace('/', "%2F")),
        )
    }

    fn middle(&self, rt: &Runtime<Gallery>, id: &str) -> [f32; 2] {
        let [x, y, w, h] = self.part(rt, id);
        [x + w / 2.0, y + h / 2.0]
    }

    fn said(&self, rt: &Runtime<Gallery>) -> String {
        let details = rt.element_details(&format!("{}/said", self.key)).unwrap();
        details.displayed_text().unwrap_or_default().to_owned()
    }

    /// Drags from one place to another and takes a picture on the way.
    fn pull(&self, rt: &mut Runtime<Gallery>, from: [f32; 2], to: [f32; 2]) {
        rt.pointer_down(from[0], from[1]);
        settle(rt);
        for part in [0.2, 0.6, 1.0] {
            let [x, y] = [0, 1].map(|i| from[i] + (to[i] - from[i]) * part);
            rt.pointer_move(x, y);
            settle(rt);
        }
        save(rt, WIDE, PICTURES, &format!("{}-drag", self.drawing));
        rt.pointer_up(to[0], to[1]);
        settle(rt);
        save(rt, WIDE, PICTURES, &format!("{}-dragged", self.drawing));
    }
}

/// The text of the only editor of a page.
fn text(rt: &mut Runtime<Gallery>) -> String {
    let all = nodes(rt);
    let field = all.iter().find(|n| n["role"] == "multiline-text-input");
    field.unwrap()["value"].as_str().unwrap().to_owned()
}

fn lines_that_changed(before: &str, after: &str) -> Vec<String> {
    let new = after
        .lines()
        .filter(|line| !before.lines().any(|old| old == *line));
    new.map(str::to_owned).collect()
}

const ALT: Mods = Mods {
    alt: true,
    shift: false,
    ctrl: false,
    cmd: false,
    logo: false,
};

/// Each kind: what a drag writes, that the others stay where they are, and the same way by a key.
#[test]
fn a_drag_writes_the_place_into_the_text() {
    for (case, part, by, other, writes) in [
        (
            NET,
            "busy1",
            [60.0, 0.0],
            "busy2",
            "place busy1 \"Working 1\" at ",
        ),
        (LAMP, "M1", [48.0, 0.0], "U1", "M1 motor "),
        (
            LATCH,
            "lower",
            [0.0, 40.0],
            "upper",
            "lower nor upper, S at ",
        ),
        (PAIR, "b", [0.0, -50.0], "a", "b vertex at "),
        (TRIANGLE, "point/2", [70.0, 0.0], "point/0", "C at "),
        (SQUARE, "X", [90.0, 0.0], "Y", "X \"$X$\" at "),
    ] {
        let name = case.drawing;
        let mut rt = case.open(false, WIDE);
        let first = text(&mut rt);
        // The line about what is chosen can change the height of the pane.
        let [x, y] = case.middle(&rt, part);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(&mut rt);
        let from = case.middle(&rt, part);
        let still = case.middle(&rt, other);
        case.pull(&mut rt, from, [from[0] + by[0], from[1] + by[1]]);
        let moved = text(&mut rt);
        let changed = lines_that_changed(&first, &moved);
        assert!(
            changed.iter().any(|line| line.starts_with(writes)),
            "{name}: {moved}"
        );
        assert!(
            case.said(&rt).starts_with("Moved: "),
            "{name}: {}",
            case.said(&rt)
        );
        let now = case.middle(&rt, other);
        // In a logic diagram a wire that takes another way can need more room before a column.
        let free = if name == LATCH.drawing { 25.0 } else { 1.5 };
        let near = [0, 1].iter().all(|i| (now[*i] - still[*i]).abs() < free);
        assert!(near, "{name}: {other} went from {still:?} to {now:?}");
        let there = case.middle(&rt, part);
        for i in 0..2 {
            let off = there[i] - from[i] - by[i];
            assert!(off.abs() < 45.0, "{name}: {from:?} {by:?} {there:?}");
        }
        // The same with keys, and one step back for each.
        press_with(&mut rt, Key::Down, ALT);
        assert_ne!(text(&mut rt), moved, "{name}");
        click(&mut rt, &format!("{}/text/undo", case.key));
        assert_eq!(text(&mut rt), moved, "{name}");
        click(&mut rt, &format!("{}/text/undo", case.key));
        assert_eq!(text(&mut rt), first, "{name}");
    }
}

/// An entry of a set and a concept of a mind map go onto another part.
#[test]
fn a_part_is_dropped_on_another_one() {
    for (case, part, onto, writes) in [
        (
            ANIMALS,
            "entry/Fox",
            "region/3",
            "in M, S: Dolphin, Whale, Fox",
        ),
        (ANIMALS, "entry/Trout", "region/0", "outside: Eagle, Trout"),
        (GARDEN, "Tomatoes", "Spring", "    Tomatoes"),
    ] {
        let name = case.drawing;
        let mut rt = case.open(false, WIDE);
        let first = text(&mut rt);
        let (from, to) = (case.middle(&rt, part), case.middle(&rt, onto));
        // Nothing lies there.
        case.pull(&mut rt, from, [from[0], from[1] - 2_000.0]);
        assert_eq!(text(&mut rt), first);
        // Nor does a short way lead out of where it is, such as to what lies around a set.
        for by in [[14.0, 14.0], [-14.0, 0.0], [0.0, 14.0]] {
            case.pull(&mut rt, from, [from[0] + by[0], from[1] + by[1]]);
            assert_eq!(text(&mut rt), first, "{name}: {by:?}");
        }
        case.pull(&mut rt, from, to);
        let moved = text(&mut rt);
        assert!(moved.contains(writes), "{name}: {moved}");
        assert_ne!(moved, first, "{name}");
        let word = part.trim_start_matches("entry/");
        assert_eq!(case.said(&rt), format!("Moved: {word}"));
        // It is still the selected one and goes on by a key.
        let ways = [Key::Left, Key::Right, Key::Up, Key::Down];
        let goes = ways.into_iter().any(|key| {
            press_with(&mut rt, key, ALT);
            text(&mut rt) != moved
        });
        assert!(goes, "{name}");
    }
}

/// With Alt and the arrow keys every region can be reached.
#[test]
fn an_entry_reaches_every_region_by_keys() {
    let mut rt = ANIMALS.open(false, WIDE);
    let [x, y] = ANIMALS.middle(&rt, "entry/Fox");
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    let mut seen = Vec::new();
    for key in [Key::Right, Key::Right, Key::Left, Key::Left, Key::Down] {
        press_with(&mut rt, key, ALT);
        let now = text(&mut rt);
        let line = now.lines().find(|line| line.contains("Fox")).unwrap();
        seen.push(line.split(':').next().unwrap().to_owned());
    }
    for region in ["in M", "in S", "in M, S", "outside"] {
        assert!(seen.iter().any(|one| one == region), "{region}: {seen:?}");
    }
}

/// The pane follows what is held at its edge, and the part lands below the pointer.
#[test]
fn the_pane_follows_at_its_edge() {
    let mut rt = LAMP.open(false, WIDE);
    let first = text(&mut rt);
    let pane = rect(&rt, "circuit-lamp/pane");
    let [x, y] = LAMP.middle(&rt, "C1");
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    // Nearer, so that the drawing is larger than the pane.
    for _ in 0..3 {
        press(&mut rt, Key::Text("+".into()));
    }
    let [x, y] = LAMP.middle(&rt, "C1");
    assert!(x > pane[0] && x < pane[0] + pane[2], "{x} {pane:?}");
    let edge = pane[0] + 6.0;
    rt.pointer_down(x, y);
    settle(&mut rt);
    let before = LAMP.middle(&rt, "H1");
    let mut after = before;
    for step in 0..40_u8 {
        rt.pointer_move(edge, y + f32::from(step % 2));
        settle(&mut rt);
        after = LAMP.middle(&rt, "H1");
        if after[0] > before[0] + 20.0 {
            break;
        }
    }
    assert!(after[0] > before[0] + 20.0, "{before:?} {after:?}");
    rt.pointer_up(edge, y);
    settle(&mut rt);
    assert_ne!(text(&mut rt), first);
    let [now, _] = LAMP.middle(&rt, "C1");
    assert!((now - edge).abs() < 45.0, "{now} {edge}");
}

/// A latch keeps its value while its parts are dragged.
#[test]
fn a_latch_remembers_while_it_is_arranged() {
    let mut rt = LATCH.open(false, WIDE);
    let label = |rt: &mut Runtime<Gallery>| {
        let all = nodes(rt);
        let is = |n: &&serde_json::Value| {
            let name = n["name"].as_str().unwrap_or_default();
            n["role"] == "list-box-option" && name.starts_with("Q:")
        };
        all.iter().find(is).map(|n| n["name"].to_string())
    };
    click(&mut rt, "circuits/do/set/S");
    let before = label(&mut rt);
    let from = LATCH.middle(&rt, "lower");
    LATCH.pull(&mut rt, from, [from[0], from[1] + 40.0]);
    assert!(before.is_some());
    assert_eq!(label(&mut rt), before);
}

/// Enter goes on as far in as the line before it.
#[test]
fn a_new_line_stands_as_far_in() {
    let mut rt = GARDEN.open(false, WIDE);
    click(&mut rt, "mind-maps/text/text");
    let ctrl = Mods {
        ctrl: true,
        alt: false,
        ..ALT
    };
    press_with(&mut rt, Key::End, ctrl);
    type_text(&mut rt, "    Mulch");
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "Rest");
    assert!(text(&mut rt).ends_with("\n    Mulch\n    Rest"));
}

#[test]
fn the_pages_fit_a_dark_window_and_a_finger() {
    for (case, part, by) in [
        (LAMP, "S1", [0.0, 40.0]),
        (ANIMALS, "entry/Fox", [60.0, 0.0]),
    ] {
        let mut rt = case.open(true, WIDE);
        let [x, y] = case.middle(&rt, part);
        rt.pointer_down(x, y);
        for share in [0.5, 1.0] {
            rt.pointer_move(x + by[0] * 2.0 * share, y + by[1] * 2.0 * share);
            settle(&mut rt);
        }
        save(&mut rt, WIDE, PICTURES, &format!("{}-dark", case.drawing));

        let mut rt = case.open(false, PHONE);
        let pull = |rt: &mut Runtime<Gallery>, by: [f32; 2], start: f64| {
            let [x, y] = case.middle(rt, part);
            let mut touch = |phase, way: f32, time| {
                rt.touch(1, phase, x + way * by[0], y + way * by[1], start + time);
                rt.frame(1.0 / 60.0);
            };
            touch(TouchPhase::Started, 0.0, 0.0);
            for step in 1..=10_u8 {
                touch(
                    TouchPhase::Moved,
                    f32::from(step) / 10.0,
                    0.02 * f64::from(step),
                );
            }
            // A finger that rests is no tap, and one that stops does not fling.
            let rest = if by == [0.0; 2] { 0.0 } else { 0.4 };
            touch(TouchPhase::Moved, 1.0, 0.21 + rest);
            touch(TouchPhase::Ended, 1.0, 0.22 + rest);
            settle(rt);
        };
        // The first tap also brings the pane to rest after the page has opened.
        pull(&mut rt, [0.0, 0.0], 0.0);
        pull(&mut rt, [0.0, 0.0], 3.0);
        assert!(
            case.said(&rt).starts_with("Selected: "),
            "{}",
            case.said(&rt)
        );
        pull(&mut rt, by, 6.0);
        save(&mut rt, PHONE, PICTURES, &format!("{}-phone", case.drawing));
        assert!(case.said(&rt).starts_with("Moved: "), "{}", case.said(&rt));
    }
}
