//! `edit-beside@v2`, dragging in a drawing (`EDB-030` to `EDB-034`), journey EJ3.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{
    Area, Automaton, Drawing, Paint, Picture as Plan, Sketch, Spacing, Tone, Type,
};
use rune_kit_extended::rune::{Cx, El, Key, Runtime, col};
use rune_kit_extended::view::graph::{DrawingEvent, DrawingState, DrawingView};

use crate::common::{Picture, click_at, drag, hold, id, light, middle, mods, window};
use crate::support::{press, press_with, rect, settle, swipe, tap};

const SIZE: (f32, f32) = (900.0, 640.0);
/// One column and one row of the drawing below, in points.
const UNIT: [f32; 2] = [80.0, 60.0];

/// Three discs on a grid. Two of them can be moved in steps of half a column or row.
#[derive(Clone)]
struct Spots([[f32; 2]; 3]);

const NAMES: [&str; 3] = ["a", "b", "fixed"];

impl Plan for Spots {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        // A frame, so that the size does not depend on where the discs are.
        pen.rect([0.0, 0.0, 480.0, 300.0], 0.0, Paint::clear(Tone::Ink, 0.02));
        for (name, [column, row]) in NAMES.into_iter().zip(self.0) {
            let middle = [40.0 + column * UNIT[0], 40.0 + row * UNIT[1]];
            pen.circle(middle, 18.0, Paint::full(Tone::Ink));
            pen.part(&id(name), name, "", Area::Disc(middle, 18.0));
            if name != "fixed" {
                pen.movable(&id(name), UNIT, 0.5);
            }
        }
    }
}

struct App {
    spots: Spots,
    drawing: DrawingState,
    edits: bool,
    /// Whether the application draws the parts at their new places.
    applies: bool,
    events: Vec<DrawingEvent>,
}

fn take(app: &mut App, event: &DrawingEvent) {
    if let DrawingEvent::Moved { id, by } = event
        && app.applies
    {
        let at = NAMES.iter().position(|name| *name == id.as_str()).unwrap();
        for (value, more) in app.spots.0[at].iter_mut().zip(by.get()) {
            *value += more;
        }
        app.drawing.set_picture(app.spots.clone());
    }
    app.events.push(event.clone());
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let drawing = DrawingView::new("Plan", |a: &App| &a.drawing, |a: &mut App| &mut a.drawing);
    let drawing = drawing
        .editable(app.edits)
        .on_event(|app: &mut App, event, _| take(app, &event));
    col()
        .w(SIZE.0)
        .h(SIZE.1)
        .child(drawing.build(app, &light()))
}

fn show(edits: bool, applies: bool) -> Runtime<App> {
    let spots = Spots([[0.0, 0.0], [2.0, 1.0], [4.0, 2.0]]);
    let app = App {
        drawing: DrawingState::new("d", spots.clone()),
        spots,
        edits,
        applies,
        events: Vec::new(),
    };
    window(app, view, SIZE)
}

fn part(rt: &Runtime<App>, name: &str) -> [f32; 4] {
    rect(rt, &format!("d/part/{name}"))
}

/// The place that lies this many columns and rows from the part.
fn away(rt: &Runtime<App>, name: &str, [columns, rows]: [f32; 2]) -> ((f32, f32), (f32, f32)) {
    let from = middle(part(rt, name));
    let scale = rt.state.drawing.scale();
    let to = (
        from.0 + columns * UNIT[0] * scale,
        from.1 + rows * UNIT[1] * scale,
    );
    (from, to)
}

fn moves(app: &App) -> Vec<(Id, [f32; 2])> {
    let all = app.events.iter().filter_map(|event| match event {
        DrawingEvent::Moved { id, by } => Some((id.clone(), by.get())),
        _ => None,
    });
    all.collect()
}

/// `EDB-030`, EJ3.1: the drag reports the part and how far it moved, in the steps of the drawing.
#[test]
fn edb030_a_drag_reports_the_part_and_its_way() {
    // Each way and the nearest half steps.
    for (way, by) in [
        ([1.0, 0.0], [1.0, 0.0]),
        ([0.6, 1.1], [0.5, 1.0]),
        ([1.4, 2.9], [1.5, 3.0]),
    ] {
        let mut rt = show(true, false);
        let (from, to) = away(&rt, "a", way);
        hold(&mut rt, from, to);
        assert!(moves(&rt.state).is_empty(), "not before the user lets go");
        rt.pointer_up(to.0, to.1);
        settle(&mut rt);
        assert_eq!(moves(&rt.state), [(id("a"), by)]);
    }
}

/// `EDB-030`: the outline shows at the new place during the drag and goes with it.
#[test]
fn edb030_the_outline_shows_the_new_place() {
    let mut rt = show(true, false);
    let (from, to) = away(&rt, "a", [1.0, 2.0]);
    // First a selection, so that the drag changes nothing else.
    click_at(&mut rt, from);
    let before = Picture::of(&mut rt, SIZE);
    let [_, _, width, height] = part(&rt, "a");
    hold(&mut rt, from, to);
    let during = Picture::of(&mut rt, SIZE);
    let there = [to.0 - width, to.1 - height, width * 2.0, height * 2.0];
    assert!(before.differs(&during, there) > 20);
    // The outline keeps to the steps: a little further it stands at the same place.
    rt.pointer_move(to.0 + 4.0, to.1 + 3.0);
    settle(&mut rt);
    let further = Picture::of(&mut rt, SIZE);
    assert_eq!(during.differs(&further, there), 0);
    press(&mut rt, Key::Escape);
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    let after = Picture::of(&mut rt, SIZE);
    assert_eq!(before.differs(&after, there), 0);
}

/// `EDB-030`: Escape and a drag that is broken off report nothing.
#[test]
fn edb030_a_drag_that_is_broken_off() {
    for escape in [true, false] {
        let mut rt = show(true, false);
        let (from, to) = away(&rt, "a", [1.0, 1.0]);
        hold(&mut rt, from, to);
        if escape {
            press(&mut rt, Key::Escape);
        } else {
            rt.cancel_pointer();
            settle(&mut rt);
        }
        rt.pointer_up(to.0, to.1);
        settle(&mut rt);
        assert_eq!(moves(&rt.state), []);
        // The next drag works again.
        let (from, to) = away(&rt, "a", [1.0, 1.0]);
        drag(&mut rt, from, to);
        assert_eq!(moves(&rt.state), [(id("a"), [1.0, 1.0])]);
    }
}

/// `EDB-030`: only where both the drawing and the application say so.
#[test]
fn edb030_who_allows_a_drag() {
    for (edits, name) in [(false, "a"), (true, "fixed")] {
        let mut rt = show(edits, false);
        let (from, to) = away(&rt, name, [-0.5, 1.0]);
        drag(&mut rt, from, to);
        let place = middle(part(&rt, name));
        click_at(&mut rt, place);
        press_with(&mut rt, Key::Right, mods(|m| m.alt = true));
        assert_eq!(moves(&rt.state), [], "{name}");
    }
}

/// `EDB-031`, EJ3.2: Alt with an arrow key moves by one step.
#[test]
fn edb031_alt_and_an_arrow_key() {
    let mut rt = show(true, true);
    let place = middle(part(&rt, "b"));
    click_at(&mut rt, place);
    assert_eq!(rt.state.drawing.selected(), Some(&id("b")));
    let ways = [
        (Key::Right, [0.5, 0.0]),
        (Key::Down, [0.0, 0.5]),
        (Key::Left, [-0.5, 0.0]),
        (Key::Up, [0.0, -0.5]),
    ];
    for (at, (key, by)) in ways.into_iter().enumerate() {
        press_with(&mut rt, key, mods(|m| m.alt = true));
        assert_eq!(moves(&rt.state).len(), at + 1);
        assert_eq!(moves(&rt.state)[at], (id("b"), by));
        assert_eq!(rt.state.drawing.selected(), Some(&id("b")));
    }
}

/// `EDB-032`: a finger moves the selected part only.
#[test]
fn edb032_a_finger_moves_only_what_is_selected() {
    let mut rt = show(true, false);
    let (from, to) = away(&rt, "a", [1.0, 1.0]);
    swipe(&mut rt, from, to, 1.0);
    assert_eq!(moves(&rt.state), []);
    let place = part(&rt, "a");
    tap(&mut rt, place, 5.0);
    assert_eq!(rt.state.drawing.selected(), Some(&id("a")));
    // The selected part does not let another one be moved.
    let (from, to) = away(&rt, "b", [1.0, 1.0]);
    swipe(&mut rt, from, to, 10.0);
    assert_eq!(moves(&rt.state), []);
    rt.state.drawing.select(Some(&id("a")));
    settle(&mut rt);
    let (from, to) = away(&rt, "a", [1.0, 1.0]);
    swipe(&mut rt, from, to, 20.0);
    assert_eq!(moves(&rt.state), [(id("a"), [1.0, 1.0])]);
}

/// `EDB-032`: on a part that is not selected a finger pans as it does on the ground.
#[test]
fn edb032_a_finger_pans_everywhere_else() {
    let way = |on_part: bool| {
        let mut rt = show(true, false);
        let (mut from, mut to) = away(&rt, "b", [-0.5, 0.5]);
        if !on_part {
            // Half a column and more beside it nothing stands.
            from.0 += 60.0;
            to.0 += 60.0;
        }
        let before = part(&rt, "a");
        swipe(&mut rt, from, to, 1.0);
        let after = part(&rt, "a");
        [after[0] - before[0], after[1] - before[1]]
    };
    let (part, ground) = (way(true), way(false));
    for axis in [0, 1] {
        assert!(
            (part[axis] - ground[axis]).abs() < 1.0,
            "{part:?} {ground:?}"
        );
    }
}

/// A state machine whose text the application changes, as in journey EJ3.
struct Machine {
    text: String,
    drawing: DrawingState,
}

fn machine_view(app: &Machine, _: &mut Cx<Machine>) -> El {
    let drawing = DrawingView::new(
        "Machine",
        |a: &Machine| &a.drawing,
        |a: &mut Machine| &mut a.drawing,
    );
    let drawing = drawing
        .editable(true)
        .on_event(|app: &mut Machine, event, _| {
            let DrawingEvent::Moved { id, by } = event else {
                return;
            };
            let (range, new) = Automaton::moved(&app.text, &id, by.get()).unwrap();
            app.text.replace_range(range, &new);
            let now = Automaton::parse(&app.text).unwrap();
            app.drawing.set_picture(now);
        });
    col()
        .w(SIZE.0)
        .h(SIZE.1)
        .child(drawing.build(app, &light()))
}

fn sketched(text: &str) -> Drawing {
    let measure = |_: &str, _: Type| [16.0, 16.0];
    let number = |value: f64, _: usize| value.to_string();
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    Automaton::parse(text).unwrap().sketch(&mut pen);
    pen.finish()
}

fn number(text: &str) -> Vec<f32> {
    let all = text.split(|sign: char| !(sign.is_ascii_digit() || "-.".contains(sign)));
    all.filter_map(|n| n.parse().ok()).collect()
}

/// `EDB-030`, `EDB-033`, `EDB-034`, EJ3: the text has the new place, and the others stay where they
/// are in the window, also when the drawing grows above and below.
#[test]
fn edb033_all_other_parts_stay() {
    let text = "a at 0, 0\nb at 1, 0\nc at 2, 0\n\na -> b: x\nb -> c: y\n";
    for way in [[0.0_f32, 1.0], [-1.0, -1.0], [1.0, 1.0]] {
        let app = Machine {
            text: text.to_owned(),
            drawing: DrawingState::new("d", Automaton::parse(text).unwrap()),
        };
        let mut rt = window(app, machine_view, SIZE);
        // The size of one column and row on the screen, from the drawing itself.
        let plain = sketched("a at 0, 0\nb at 1, 1");
        let corner = |name: &str| {
            let all = plain.parts();
            let part = all.iter().find(|p| p.id == id(name)).unwrap();
            part.area.bounds()
        };
        let scale = rt.state.drawing.scale();
        let unit = [0, 1].map(|axis| (corner("b")[axis] - corner("a")[axis]) * scale);
        let others = ["a", "c"].map(|name| rect(&rt, &format!("d/part/{name}")));
        let from = middle(rect(&rt, "d/part/b"));
        let to = (from.0 + way[0] * unit[0], from.1 + way[1] * unit[1]);
        drag(&mut rt, from, to);
        let lines: Vec<_> = rt.state.text.lines().collect();
        let old: Vec<_> = text.lines().collect();
        assert_eq!(number(lines[1]), [1.0 + way[0], way[1]], "{}", lines[1]);
        for line in [0, 2, 3, 4, 5] {
            assert_eq!(lines[line], old[line]);
        }
        for (name, before) in ["a", "c"].into_iter().zip(others) {
            let now = rect(&rt, &format!("d/part/{name}"));
            let moved = (now[0] - before[0]).abs() + (now[1] - before[1]).abs();
            assert!(moved < 1.0, "{name} after {way:?}: {before:?} {now:?}");
        }
        assert!((rt.state.drawing.scale() - scale).abs() < 0.001);
        // Once the user asks for the whole drawing, all of it is in sight.
        rt.state.drawing.show_all();
        settle(&mut rt);
        let [left, top, width, height] = rect(&rt, "d/pane");
        for name in ["a", "b", "c"] {
            let [x, y, wide, high] = rect(&rt, &format!("d/part/{name}"));
            assert!(x >= left - 1.0 && x + wide <= left + width + 1.0, "{name}");
            assert!(y >= top - 1.0 && y + high <= top + height + 1.0, "{name}");
        }
    }
}
