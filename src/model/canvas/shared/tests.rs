//! Several windows that draw at the same time.

#![allow(clippy::unwrap_used)]

use std::rc::Rc;

use super::*;
use crate::model::base::{ModelError, Received, Sent, Shared};
use crate::model::canvas::{
    Attachment, Head, Hue, Mind, Note, Object, Order, Table, Topic, Words, moved, settle,
};

type Window = Shared<Canvas>;

fn id(name: &str) -> Id {
    Id::new(name)
}

fn shape(name: &str, x: f32) -> Element {
    Element::new(id(name), Form::Rectangle, [x, 0.0, 80.0, 40.0])
}

fn arrow(name: &str, from: &str, to: &str) -> Element {
    let mut arrow = Element::line(
        id(name),
        &[[80.0, 20.0], [300.0, 20.0]],
        [Head::None, Head::Arrow],
    );
    if let Form::Line(line) = &mut arrow.form {
        line.ends = [from, to].map(|to| {
            Some(Attachment {
                to: id(to),
                at: [0.5, 0.5],
                gap: 4.0,
            })
        });
    }
    arrow
}

/// Two boxes and an arrow between them.
fn board() -> Canvas {
    let mut canvas = Canvas::new();
    let all = [shape("a", 0.0), shape("b", 300.0), arrow("line", "a", "b")];
    canvas.add_all(all).unwrap();
    settle(&mut canvas, &[id("a"), id("b")]);
    canvas
}

fn window(name: &str, canvas: &Canvas) -> Window {
    let mut own = canvas.clone();
    own.set_mark(Some(mark(&id(name), 0)));
    Shared::new(id(name), own)
}

fn two(canvas: &Canvas) -> [Window; 2] {
    ["ann", "ben"].map(|name| window(name, canvas))
}

/// One step of a user.
fn step(window: &mut Window, f: impl FnOnce(&mut Canvas)) {
    let mut new = window.data().clone();
    f(&mut new);
    if let Some(change) = CanvasChange::between(window.data(), &new) {
        assert!(window.change(change, false));
        assert!(
            window.data().same(&new),
            "the step gives what the user made"
        );
    }
}

fn shift(window: &mut Window, name: &str, by: [f32; 2]) {
    step(window, |canvas| {
        canvas.change(&[id(name)], |e| *e = moved(e, by));
        settle(canvas, &[id(name)]);
    });
}

fn color(window: &mut Window, name: &str, hue: Hue) {
    step(window, |canvas| {
        canvas.change(&[id(name)], |e| e.look.ink = CanvasColor::Named(hue));
    });
}

/// The server gives everything to everybody, those of the first window first, through the text.
fn pass(windows: &mut [Window]) {
    loop {
        let sent: Vec<_> = windows.iter_mut().filter_map(Window::outgoing).collect();
        if sent.is_empty() {
            break;
        }
        for message in sent {
            let read = read_message(&write_message(&message)).unwrap();
            assert_eq!(read, message);
            for window in &mut *windows {
                let done = window.receive(read.clone());
                assert!(matches!(done, Received::Own | Received::Others(_)));
            }
        }
    }
    agree(windows);
}

fn agree(windows: &[Window]) {
    for window in windows {
        assert!(window.is_settled());
        assert_eq!(windows[0].data(), window.data());
    }
}

fn order(window: &Window) -> Vec<&str> {
    window.data().elements().map(|e| e.id.as_str()).collect()
}

fn get<'a>(window: &'a Window, name: &str) -> &'a Element {
    window.data().get(&id(name)).unwrap()
}

#[test]
fn cnv300_a_step_goes_to_the_others_as_a_change() {
    let mut both = two(&board());
    let [ann, _] = &mut both;
    step(ann, |canvas| {
        canvas.add(shape("new", 500.0)).unwrap();
        canvas.reorder(&[id("line")], Order::Back);
        canvas.remove(&[id("b")]);
        canvas.ground = Some(CanvasColor::Rgb([1, 2, 3]));
    });
    pass(&mut both);
    assert_eq!(order(&both[1]), ["line", "a", "new"]);
    assert_eq!(ends(get(&both[1], "line")).count(), 1);
    assert!(CanvasChange::between(both[0].data(), both[1].data()).is_none());
}

#[test]
fn cnv301_changes_of_other_parts_of_an_element_both_count() {
    let mut both = two(&board());
    color(&mut both[0], "a", Hue::Red);
    shift(&mut both[1], "a", [10.0, 0.0]);
    step(&mut both[1], |canvas| {
        canvas.change(&[id("a")], |e| e.label = Some(Words::new("Hello")));
    });
    pass(&mut both);
    let a = get(&both[0], "a");
    assert_eq!(a.look.ink, CanvasColor::Named(Hue::Red));
    assert_eq!(
        (a.area[0], a.words().unwrap().text.as_str()),
        (10.0, "Hello")
    );
}

#[test]
fn cnv301_of_two_changes_of_the_same_the_later_one_counts_everywhere() {
    let mut both = two(&board());
    color(&mut both[0], "a", Hue::Red);
    color(&mut both[1], "a", Hue::Blue);
    pass(&mut both);
    let ink = get(&both[0], "a").look.ink;
    assert_eq!(ink, CanvasColor::Named(Hue::Blue));
}

#[test]
fn cnv301_what_one_removes_does_not_come_back_through_a_change_of_another() {
    let mut both = two(&board());
    step(&mut both[0], |canvas| canvas.remove(&[id("a")]));
    color(&mut both[1], "a", Hue::Blue);
    pass(&mut both);
    assert_eq!(order(&both[1]), ["b", "line"]);
}

#[test]
fn cnv301_an_arrow_holds_on_when_two_move_what_is_at_its_ends() {
    let mut both = two(&board());
    shift(&mut both[0], "a", [0.0, 200.0]);
    shift(&mut both[1], "b", [100.0, -90.0]);
    pass(&mut both);
    let mut whole = both[0].data().clone();
    settle(&mut whole, &[id("a"), id("b")]);
    assert_eq!(&whole, both[0].data(), "both ends are where they belong");
    let points = get(&both[0], "line").points();
    assert!(points[0][1] > 100.0 && points[1][1] < 0.0, "{points:?}");
}

#[test]
fn cnv301_elements_that_two_put_on_top_are_both_there() {
    let mut both = two(&board());
    for (at, window) in both.iter_mut().enumerate() {
        let names = [0, 1].map(|n| format!("{at}-{n}"));
        step(window, |canvas| {
            canvas.add_all(names.map(|name| shape(&name, 0.0))).unwrap();
        });
    }
    step(&mut both[1], |canvas| {
        canvas.reorder(&[id("1-1")], Order::Back)
    });
    pass(&mut both);
    assert_eq!(
        order(&both[0]),
        ["1-1", "a", "b", "line", "0-0", "0-1", "1-0"]
    );
}

#[test]
fn cnv302_undo_takes_back_only_the_own_steps() {
    let mut both = two(&board());
    shift(&mut both[0], "a", [50.0, 0.0]);
    pass(&mut both);
    shift(&mut both[1], "b", [0.0, 70.0]);
    color(&mut both[1], "a", Hue::Red);
    pass(&mut both);
    both[0].undo();
    pass(&mut both);
    let (a, b) = (get(&both[1], "a"), get(&both[1], "b"));
    assert_eq!((a.area[0], b.area[1]), (0.0, 70.0));
    assert_eq!(a.look.ink, CanvasColor::Named(Hue::Red));
    let mut whole = both[0].data().clone();
    settle(&mut whole, &[id("a"), id("b")]);
    assert_eq!(&whole, both[0].data(), "the arrow follows");
    both[0].redo();
    pass(&mut both);
    assert_eq!(get(&both[1], "a").area[0], 50.0);
}

#[test]
fn cnv302_undo_leaves_what_someone_else_has_set_since() {
    let mut both = two(&board());
    step(&mut both[0], |canvas| {
        canvas.change(&[id("a"), id("b")], |e| *e = moved(e, [0.0, 5.0]));
        canvas.add(shape("mine", 0.0)).unwrap();
        canvas.add(shape("ours", 0.0)).unwrap();
        settle(canvas, &[id("a"), id("b")]);
    });
    pass(&mut both);
    shift(&mut both[1], "a", [0.0, 40.0]);
    color(&mut both[1], "ours", Hue::Red);
    pass(&mut both);
    both[0].undo();
    pass(&mut both);
    assert_eq!(get(&both[0], "a").area[1], 45.0, "theirs");
    assert_eq!(get(&both[0], "b").area[1], 0.0, "back");
    assert_eq!(order(&both[0]), ["a", "b", "line", "ours"]);
}

#[test]
fn cnv302_what_was_removed_comes_back_with_its_arrows_and_its_place() {
    let mut both = two(&board());
    step(&mut both[0], |canvas| canvas.remove(&[id("a")]));
    pass(&mut both);
    step(&mut both[1], |canvas| {
        canvas.add(shape("top", 0.0)).unwrap()
    });
    pass(&mut both);
    both[0].undo();
    pass(&mut both);
    assert_eq!(order(&both[1]), ["a", "b", "line", "top"]);
    assert_eq!(ends(get(&both[1], "line")).count(), 2);
}

#[test]
fn cnv303_what_the_user_is_doing_stays() {
    let old = board();
    let mut both = two(&old);
    color(&mut both[1], "a", Hue::Red);
    shift(&mut both[1], "a", [0.0, 90.0]);
    step(&mut both[1], |canvas| {
        canvas.remove(&[id("b")]);
        canvas.add(shape("new", 0.0)).unwrap();
    });
    let changes = both[1].outgoing().unwrap().changes;
    // The user drags `a`, and has just drawn something.
    let mut mine = old.clone();
    mine.change(&[id("a")], |e| *e = moved(e, [33.0, 0.0]));
    mine.add(shape("draft", 0.0)).unwrap();
    let mut before = old;
    for change in &changes {
        change.put(&mut mine, Some(&before));
        change.put(&mut before, None);
    }
    let a = mine.get(&id("a")).unwrap();
    assert_eq!(a.area[..2], [33.0, 0.0]);
    assert_eq!(a.look.ink, CanvasColor::Named(Hue::Red));
    assert!(mine.get(&id("draft")).is_some() && mine.get(&id("new")).is_some());
    assert!(mine.get(&id("b")).is_none());
    // Who writes in an element that goes keeps it.
    let mut mine = before.clone();
    mine.change(&[id("new")], |e| e.label = Some(Words::new("Hel")));
    let mut without = before.clone();
    without.remove(&[id("new")]);
    let gone = CanvasChange::between(&before, &without).unwrap();
    gone.put(&mut mine, Some(&before));
    assert_eq!(mine.get(&id("new")).unwrap().words().unwrap().text, "Hel");
}

#[test]
fn cnv300_two_windows_never_give_the_same_name() {
    let both = two(&board());
    let [a, b] = both.each_ref().map(|w| w.data().free_id("box"));
    assert_ne!(a, b);
    assert!(!a.as_str().contains("ann"));
    assert_eq!(board().free_id("box"), id("box-4"), "alone as before");
    let copies = both.map(|w| {
        let mut canvas = w.data().clone();
        crate::model::canvas::duplicate(&mut canvas, &[id("a")], [9.0, 9.0])
    });
    assert_ne!(copies[0], copies[1]);
}

/// A change after the way through its text.
fn again(change: &CanvasChange) -> CanvasChange {
    let message = Sent {
        site: id("ann"),
        number: 1,
        base: 0,
        changes: vec![change.clone()],
    };
    let mut read = read_message(&write_message(&message)).unwrap();
    assert_eq!(read, message);
    read.changes.remove(0)
}

/// Numbers without a pattern, the same each time.
struct Dice(u64);

impl Dice {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 16).unwrap() % end
    }
}

fn form(dice: &mut Dice, canvas: &Canvas) -> Element {
    let place = [dice.below(900) as f32, dice.below(700) as f32];
    let area = [place[0], place[1], 90.0, 60.0];
    let one = |dice: &mut Dice| {
        let there: Vec<&Element> = canvas.elements().filter(|e| e.holds_arrows()).collect();
        there
            .get(dice.below(there.len().max(1)))
            .map(|e| e.id.to_string())
    };
    let new = canvas.free_id("new");
    let form = match dice.below(7) {
        0 | 1 => {
            if let [Some(from), Some(to)] = [one(dice), one(dice)] {
                return arrow(new.as_str(), &from, &to);
            }
            Form::Ellipse
        }
        2 => Form::Frame("Part".into()),
        3 => Form::Object(Box::new(Object::Note(Note::default()))),
        4 => Form::Object(Box::new(Object::Table(Table::new(2, 2).unwrap()))),
        5 => Form::Object(Box::new(Object::Mind(Mind::new(Topic::default())))),
        _ => Form::Diamond,
    };
    Element::new(new, form, area)
}

/// Any step of a user.
fn play(dice: &mut Dice, canvas: &mut Canvas) {
    let ids: Vec<Id> = canvas.elements().map(|e| e.id.clone()).collect();
    let some: Vec<Id> = ids.into_iter().filter(|_| dice.below(4) == 0).collect();
    let by = [
        dice.below(200) as f32 - 100.0,
        dice.below(200) as f32 - 100.0,
    ];
    match dice.below(12) {
        0..=2 => {
            let new = form(dice, canvas);
            let name = new.id.clone();
            canvas.add(new).unwrap();
            settle(canvas, &[name]);
        }
        3 | 4 => {
            canvas.change(&some, |e| *e = moved(e, by));
            settle(canvas, &some);
            crate::model::canvas::refit(canvas, &some);
        }
        5 => canvas.remove(&some[..some.len().min(2)]),
        6 => {
            let ways = [Order::Front, Order::Forward, Order::Backward, Order::Back];
            canvas.reorder(&some, ways[dice.below(4)]);
        }
        7 => {
            let hue = Hue::ALL[dice.below(Hue::ALL.len())];
            canvas.change(&some, |e| e.look.ink = CanvasColor::Named(hue));
            if by[0] > 80.0 {
                canvas.ground = Some(CanvasColor::Named(hue));
            }
        }
        8 => {
            let text = format!("Text {}", dice.below(99));
            canvas.change(&some, |e| {
                if e.takes_label() {
                    e.label = Some(Words::new(text.clone()));
                }
            });
        }
        9 => {
            crate::model::canvas::group(canvas, &some);
        }
        10 => {
            crate::model::canvas::duplicate(canvas, &some[..some.len().min(3)], by);
        }
        _ => {
            for name in &some {
                if canvas
                    .get(name)
                    .is_some_and(|e| matches!(e.form, Form::Frame(_)))
                {
                    let shown = canvas.clone();
                    canvas.deck.move_to(&shown, name, dice.below(3));
                    canvas.deck.set_notes(name.clone(), "Slowly").unwrap();
                    canvas.deck.leave_out(name.clone(), dice.below(2) == 0);
                }
            }
        }
    }
}

/// `CNV-301`: whatever they do, and however late a message comes, all have the same in the end.
#[test]
fn cnv301_all_windows_end_with_the_same_drawing() {
    for seed in 1..=60_u64 {
        let mut dice = Dice(seed * 0x9e37_79b9);
        let names = ["ann", "ben", "cem"];
        let mut windows = names.map(|name| window(name, &board()));
        // What the server has put in order, and how much of it each window has.
        let mut log: Vec<Sent<CanvasChange>> = Vec::new();
        let mut seen = [0; 3];
        for _ in 0..80 {
            let who = dice.below(3);
            match dice.below(9) {
                0..=3 => {
                    let mut new = windows[who].data().clone();
                    play(&mut dice, &mut new);
                    if let Some(change) = CanvasChange::between(windows[who].data(), &new) {
                        windows[who].change(change, dice.below(5) == 0);
                    }
                }
                4 => drop(windows[who].undo()),
                5 => drop(windows[who].redo()),
                6 => {
                    if let Some(message) = windows[who].outgoing() {
                        log.push(read_message(&write_message(&message)).unwrap());
                    }
                }
                _ => {
                    if let Some(message) = log.get(seen[who]) {
                        windows[who].receive(message.clone());
                        seen[who] += 1;
                    }
                }
            }
        }
        loop {
            for (window, seen) in windows.iter_mut().zip(&mut seen) {
                while let Some(message) = log.get(*seen) {
                    window.receive(message.clone());
                    *seen += 1;
                }
            }
            let sent: Vec<_> = windows.iter_mut().filter_map(Window::outgoing).collect();
            if sent.is_empty() {
                break;
            }
            log.extend(sent);
        }
        agree(&windows);
        let data = windows[0].data();
        // Nothing holds on to what is gone.
        for element in data.elements() {
            assert!(
                ends(element)
                    .chain(&element.frame)
                    .all(|to| data.get(to).is_some())
            );
            element.check().unwrap();
        }
        // Who joins has the same as well.
        let text = write_snapshot(&windows[1].snapshot());
        let start = read_snapshot(&text).unwrap();
        let own = windows[1].snapshot();
        let differs = CanvasChange::between(&own.data, &start.data);
        assert_eq!(differs, None, "seed {seed}");
        assert!(own.recent == start.recent, "seed {seed}");
        assert_eq!(start, own, "seed {seed}");
    }
}

#[test]
fn cnv304_a_change_reads_back_as_it_was() {
    let mut canvas = board();
    let mut dice = Dice(7);
    for _ in 0..200 {
        let mut new = canvas.clone();
        play(&mut dice, &mut new);
        if let Some(change) = CanvasChange::between(&canvas, &new) {
            let read = again(&change);
            assert!(canvas.apply(&read) || !canvas.same(&new));
        }
    }
    let mut new = canvas.clone();
    let image = CanvasImage {
        mime: "image/png".into(),
        bytes: Rc::from([1_u8, 2, 3]),
    };
    new.add_image(id("picture"), image.clone()).unwrap();
    new.add(Element::new(
        id("image"),
        Form::Image(id("picture")),
        [0.0; 4],
    ))
    .unwrap();
    let change = CanvasChange::between(&canvas, &new).unwrap();
    let read = again(&change);
    assert!(canvas.apply(&read));
    assert_eq!(canvas.image(&id("picture")), Some(&image));
    assert!(canvas.same(&new));
}

#[test]
fn cnv305_a_broken_text_is_refused_and_never_stops_the_program() {
    let mut both = two(&board());
    step(&mut both[0], |canvas| {
        canvas.add(arrow("next", "b", "a")).unwrap();
        settle(canvas, &[id("next")]);
        canvas
            .add(Element::new(
                id("f"),
                Form::Frame("F".into()),
                [0.0, 0.0, 9.0, 9.0],
            ))
            .unwrap();
        canvas.change(&[id("a")], |e| e.frame = Some(id("f")));
        canvas.deck.set_notes(id("f"), "Hello").unwrap();
        canvas.reorder(&[id("a")], Order::Front);
    });
    let good = write_message(&both[0].outgoing().unwrap());
    let refused = |text: &str| read_message(text).unwrap_err().code();
    assert_eq!(refused("hello"), "invalid_domain");
    assert_eq!(
        refused(&good.replace("\"canvas\":1", "\"canvas\":2")),
        "unsupported_version"
    );
    let long = good.replace("\"ann\"", &format!("\"{}\"", "x".repeat(300)));
    assert_eq!(refused(&long), "limit_exceeded");
    let mut dice = Dice(99);
    let odd = [
        "null",
        "-1",
        "1e300",
        "\"\"",
        "[]",
        "{}",
        "true",
        "\"b\"",
        "[null,null]",
        "9e15",
    ];
    let mut read = 0;
    for _ in 0..4_000 {
        // Another value in the place of one, or a part of the text gone.
        let mut text = good.clone();
        for _ in 0..=dice.below(2) {
            let mut from = dice.below(text.len());
            while !text.is_char_boundary(from) {
                from -= 1;
            }
            let Some(start) = text[from..].find([':', '[', ',']).map(|at| from + at + 1) else {
                continue;
            };
            let end = text[start..]
                .find([',', '}', ']'])
                .map_or(text.len(), |at| start + at);
            text.replace_range(start..end, odd[dice.below(odd.len())]);
        }
        let Ok(message) = read_message(&text) else {
            continue;
        };
        read += 1;
        let mut canvas = board();
        for change in &message.changes {
            canvas.apply(change);
        }
        for element in canvas.elements() {
            element.check().unwrap();
        }
    }
    assert!(read > 100, "the test reaches the drawing: {read}");
}

#[test]
fn cnv305_a_full_canvas_takes_no_more_elements() {
    let mut canvas = Canvas::new();
    let many = (0..ELEMENTS).map(|at| shape(&format!("e{at}"), at as f32));
    canvas.add_all(many).unwrap();
    let mut full = Canvas::new();
    full.add_all(["x", "y"].map(|name| shape(name, 0.0)))
        .unwrap();
    let mut change = CanvasChange::between(&Canvas::new(), &full).unwrap();
    assert!(!canvas.apply(&change));
    canvas.remove(&[id("e7")]);
    assert!(canvas.apply(&change));
    assert_eq!(canvas.elements().len(), ELEMENTS);
    let error = ModelError::LimitExceeded {
        limit: "canvas_elements",
    };
    assert_eq!(canvas.add(shape("z", 0.0)), Err(error));
    // One person moves everything, others go on: still quick enough for each frame.
    let mut both = two(&canvas);
    let all: Vec<Id> = canvas.elements().map(|e| e.id.clone()).collect();
    step(&mut both[0], |canvas| {
        canvas.change(&all, |e| *e = moved(e, [1.0, 0.0]))
    });
    for at in 0..50 {
        color(&mut both[1], &format!("e{}", at + 100), Hue::Red);
    }
    let messages = [both[0].outgoing().unwrap(), both[1].outgoing().unwrap()];
    for window in &mut both {
        for message in &messages {
            window.receive(message.clone());
        }
    }
    agree(&both);
    change = CanvasChange::between(&canvas, both[0].data()).unwrap();
    assert_eq!(change.elements().count(), ELEMENTS);
}

/// `CNV-301`: a long past of large steps never makes a state that nobody can open.
#[test]
fn cnv301_a_state_with_a_long_past_can_be_opened_and_goes_on() {
    let mut canvas = Canvas::new();
    let all = (0..2_000).map(|n| {
        let area = [n as f32 * 10.0, 0.0, 8.0, 8.0];
        Element::new(Id::new(format!("e{n}")), Form::Rectangle, area)
    });
    canvas.add_all(all).unwrap();
    let ids: Vec<Id> = canvas.elements().map(|e| e.id.clone()).collect();
    let mut ann = window("ann", &canvas);
    let late = {
        let mut ben = window("ben", &canvas);
        let mut new = ben.data().clone();
        new.change(&ids[..1], |e| e.angle = 1.0);
        ben.change(CanvasChange::between(ben.data(), &new).unwrap(), false);
        ben.outgoing().unwrap()
    };
    for step in 0..60 {
        let mut new = ann.data().clone();
        new.change(&ids, |e| e.area[1] = step as f32 + 1.0);
        ann.change(CanvasChange::between(ann.data(), &new).unwrap(), false);
        let message = ann.outgoing().unwrap();
        ann.receive(message);
    }
    let start = read_snapshot(&write_snapshot(&ann.snapshot())).unwrap();
    assert!(!start.recent.is_empty() && start.recent.len() < 60);
    let mut cem = Window::join(Id::new("cem"), start);
    assert_eq!(cem.data(), ann.data());
    // What is older than the past that came along is no reason to go another way than the others.
    assert_eq!(cem.receive(late), Received::Gap);
    let mut new = cem.data().clone();
    new.change(&ids[..1], |e| e.angle = 2.0);
    cem.change(CanvasChange::between(cem.data(), &new).unwrap(), false);
    let message = cem.outgoing().unwrap();
    cem.receive(message.clone());
    ann.receive(message);
    assert_eq!(cem.data(), ann.data());
}

/// `CNV-301`: what was made for long without a network goes in several messages, each of which can be read.
#[test]
fn cnv301_much_at_once_goes_in_several_messages() {
    let mut canvas = Canvas::new();
    let points: Vec<[f32; 2]> = (0..5_000).map(|n| [n as f32, (n % 7) as f32]).collect();
    let line = Element::line(Id::new("line"), &points, [Head::None; 2]);
    canvas.add(line).unwrap();
    let (mut ann, mut ben) = (window("ann", &canvas), window("ben", &canvas));
    for step in 0..30 {
        let mut new = ann.data().clone();
        new.change(&[Id::new("line")], |e| e.area[0] = step as f32 + 1.0);
        ann.change(CanvasChange::between(ann.data(), &new).unwrap(), false);
    }
    let mut count = 0;
    while let Some(message) = ann.outgoing() {
        count += 1;
        let message = read_message(&write_message(&message)).unwrap();
        ben.receive(message.clone());
        ann.receive(message);
    }
    assert!(count > 1 && ann.is_settled());
    assert_eq!(ann.data(), ben.data());
}
