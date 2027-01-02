//! Drawing together, `CNV-300` to `CNV-305`: changes of several windows, without a screen.

use rune_kit_extended::model::base::Joint;
use rune_kit_extended::model::base::{Id, Received, Sent};
use rune_kit_extended::model::canvas::{
    Attachment, Canvas, CanvasChange, CanvasImage, CanvasSpot, DeckChange, Element, Form, Hue,
    Mind, Object, Order, RecordValue, Topic, read_message, read_snapshot, read_spot, write_message,
    write_snapshot, write_spot,
};
use rune_kit_extended::view::canvas::CanvasState;

use crate::lists::{fill, list};
use crate::minds::sample;
use crate::rig::{arrow, drawing, frame, id, named, note, object, object_of, shape};
use crate::tables::{placed, text};

fn start() -> Canvas {
    drawing([
        shape("a", "A", [0.0, 0.0, 100.0, 60.0]),
        shape("b", "B", [300.0, 0.0, 100.0, 60.0]),
        frame("f", "First", [0.0, 200.0, 400.0, 300.0]),
        frame("g", "Second", [500.0, 200.0, 400.0, 300.0]),
    ])
}

/// Windows that share one drawing. Each message goes to all of them in the same order.
pub struct Room {
    pub windows: Vec<CanvasState>,
    sent: Vec<Sent<CanvasChange>>,
}

impl Room {
    pub fn new(canvas: Canvas, sites: &[&str]) -> Self {
        let mut first = CanvasState::new(canvas);
        first.share(id(sites[0]));
        let snapshot = first.snapshot().expect("it is shared");
        let mut windows = vec![first];
        for site in &sites[1..] {
            let mut next = CanvasState::new(Canvas::new());
            next.join(id(site), snapshot.clone());
            windows.push(next);
        }
        Self {
            windows,
            sent: Vec::new(),
        }
    }

    pub fn edit(&mut self, window: usize, f: impl FnOnce(&mut Canvas)) {
        self.windows[window].edit(f);
    }

    /// Takes what the windows have to say, in the order given, and gives each message to everyone.
    pub fn pass(&mut self, order: &[usize]) {
        for _ in 0..50 {
            let mut round = Vec::new();
            for window in order {
                round.extend(self.windows[*window].outgoing());
            }
            if round.is_empty() {
                return;
            }
            for message in round {
                let message = read_message(&write_message(&message)).unwrap();
                for window in &mut self.windows {
                    let got = window.receive(message.clone());
                    assert!(!matches!(got, Received::Gap | Received::Late), "{got:?}");
                }
                self.sent.push(message);
            }
        }
        panic!("the windows never come to rest");
    }

    pub fn same(&self) -> &Canvas {
        for window in &self.windows[1..] {
            assert!(window.is_settled());
            assert_eq!(window.canvas(), self.windows[0].canvas());
        }
        self.windows[0].canvas()
    }
}

fn one(canvas: &mut Canvas, name: &str, f: impl FnMut(&mut Element)) {
    canvas.change(&[id(name)], f);
}

/// `CNV-300`: one change holds elements that are new, changed or gone, the order, the ground, the slides and
/// the pictures.
#[test]
fn cnv300_a_change_holds_all_that_a_step_did() {
    let old = start();
    let mut new = old.clone();
    new.add(shape("c", "C", [0.0, 600.0, 50.0, 50.0])).unwrap();
    new.remove(&[id("b")]);
    one(&mut new, "a", |e| e.area[0] = 20.0);
    new.reorder(&[id("a")], Order::Front);
    new.ground = Some(named(Hue::Yellow));
    let image = CanvasImage {
        bytes: vec![1_u8, 2, 3].into(),
        mime: "image/png".into(),
    };
    new.add_image(id("p"), image).unwrap();
    let mut deck = new.deck.clone();
    deck.apply(&new, DeckChange::Moved(id("g"), 0)).unwrap();
    deck.apply(&new, DeckChange::Notes(id("f"), "Say hello".into()))
        .unwrap();
    new.deck = deck;
    let change = CanvasChange::between(&old, &new).expect("something changed");
    let mut other = old.clone();
    assert!(other.apply(&change));
    assert_eq!(other, new);
    assert_eq!(CanvasChange::between(&new, &new.clone()), None);
    // The way back gives the former drawing.
    let back = old.inverse(&change).expect("it can be taken back");
    assert!(other.apply(&back));
    assert_eq!(other.elements().len(), old.elements().len());
    assert_eq!(other.get(&id("a")), old.get(&id("a")));
    assert_eq!(other.get(&id("b")), old.get(&id("b")));
}

/// `CNV-300`: only the parts of an element that the step changed do so in another window.
#[test]
fn cnv300_only_changed_parts_change_elsewhere() {
    let old = start();
    let mut new = old.clone();
    one(&mut new, "a", |e| e.area = [50.0, 50.0, 100.0, 60.0]);
    let change = CanvasChange::between(&old, &new).unwrap();
    let names: Vec<&Id> = change.elements().collect();
    assert_eq!(names, [&id("a")]);
    let mut other = old.clone();
    one(&mut other, "a", |e| {
        e.look.ink = named(Hue::Red);
        e.label.as_mut().unwrap().text = "Other".into();
    });
    other.apply(&change);
    let a = other.get(&id("a")).unwrap();
    assert_eq!(a.area, [50.0, 50.0, 100.0, 60.0]);
    assert_eq!(a.look.ink, named(Hue::Red));
    assert_eq!(a.label.as_ref().unwrap().text, "Other");
}

/// `CNV-301`: changes, spots and the state come back from their text without loss.
#[test]
fn cnv301_texts_are_read_without_loss() {
    let mut all = start();
    all.add(note("n", "Ünï \"quoted\"\n\ttext", [0.0, 0.0]))
        .unwrap();
    all.add(object("m", Object::Mind(sample()), [0.0; 4]))
        .unwrap();
    all.add(object(
        "t",
        Object::Table(placed(2, 2)),
        [0.0, 0.0, 200.0, 90.0],
    ))
    .unwrap();
    let mut records = list();
    fill(&mut records, &[("One", "todo"), ("Two", "")]);
    all.add(object(
        "l",
        Object::Records(records),
        [0.0, 0.0, 400.0, 300.0],
    ))
    .unwrap();
    all.add(arrow("w", &[[0.0, 0.0], [10.5, 20.25], [30.0, 5.0]]))
        .unwrap();
    let mut state = CanvasState::new(Canvas::new());
    state.share(id("one"));
    state.edit(|canvas| *canvas = all.clone());
    let message = state.outgoing().expect("a change");
    let read = read_message(&write_message(&message)).unwrap();
    assert_eq!(read, message);
    state.receive(message);
    let snapshot = state.snapshot().unwrap();
    let read = read_snapshot(&write_snapshot(&snapshot)).unwrap();
    assert_eq!(read.data, all);
    assert_eq!(read.version, snapshot.version);
    assert_eq!(read.numbers, snapshot.numbers);
    let spot = CanvasSpot {
        calls: 3,
        chosen: vec![id("a"), id("n")],
        pointer: Some([12.5, -7.0]),
        shown: [0.0, -10.0, 800.0, 600.0],
        writing: true,
    };
    assert_eq!(read_spot(&write_spot(&spot)).unwrap(), spot);
}

/// `CNV-301`: a broken text is an error.
#[test]
fn cnv301_broken_texts_are_refused() {
    let mut state = CanvasState::new(start());
    state.share(id("one"));
    state.edit(|canvas| canvas.remove(&[id("a")]));
    let message = write_message(&state.outgoing().unwrap());
    let snapshot = write_snapshot(&state.snapshot().unwrap());
    let spot = write_spot(&state.spot());
    let broken = |text: &str| {
        let half = &text[..text.len() / 2];
        vec![
            String::new(),
            "no such thing".into(),
            "{}".into(),
            half.to_owned(),
        ]
    };
    assert!(broken(&message).iter().all(|t| read_message(t).is_err()));
    assert!(broken(&snapshot).iter().all(|t| read_snapshot(t).is_err()));
    assert!(broken(&spot).iter().all(|t| read_spot(t).is_err()));
    // A spot with a place that is not finite or far beyond the drawing is none.
    let mut far = state.spot();
    far.pointer = Some([f32::NAN, 0.0]);
    assert!(far.check().is_err());
    far.pointer = Some([2_000_000.0, 0.0]);
    assert!(far.check().is_err());
}

/// `CNV-302`: every window comes to the same drawing, whatever was changed at the same time.
#[test]
fn cnv302_all_windows_come_to_the_same_drawing() {
    for order in [[0, 1, 2], [2, 1, 0], [1, 2, 0]] {
        let mut room = Room::new(start(), &["one", "two", "three"]);
        room.edit(0, |c| one(c, "a", |e| e.area[0] = 40.0));
        room.edit(0, |c| c.remove(&[id("b")]));
        room.edit(1, |c| one(c, "b", |e| e.look.ink = named(Hue::Red)));
        room.edit(1, |c| c.reorder(&[id("a")], Order::Front));
        room.edit(2, |c| one(c, "a", |e| e.look.width = 4.0));
        room.edit(2, |c| c.add(note("n", "New", [0.0, 700.0])).unwrap());
        room.pass(&order);
        let now = room.same();
        let a = now.get(&id("a")).unwrap();
        assert_eq!((a.area[0], a.look.width), (40.0, 4.0), "{order:?}");
        assert!(now.get(&id("n")).is_some());
    }
}

/// `CNV-302`: where two people changed the same part, the later message counts.
#[test]
fn cnv302_the_later_message_counts() {
    for (order, x) in [([0, 1], 20.0), ([1, 0], 10.0)] {
        let mut room = Room::new(start(), &["one", "two"]);
        room.edit(0, |c| one(c, "a", |e| e.area[0] = 10.0));
        room.edit(1, |c| one(c, "a", |e| e.area[0] = 20.0));
        room.pass(&order);
        assert_eq!(room.same().get(&id("a")).unwrap().area[0], x);
    }
}

fn change_object(canvas: &mut Canvas, name: &str, mut f: impl FnMut(&mut Object)) {
    one(canvas, name, |e| {
        if let Form::Object(object) = &mut e.form {
            f(object);
        }
    });
}

/// `CNV-302`: fields of entries, cells and topics are parts of their own.
#[test]
fn cnv302_entries_cells_and_topics_are_parts() {
    let mut records = list();
    let ids = fill(&mut records, &[("One", "todo"), ("Two", "todo")]);
    let start = drawing([
        object("l", Object::Records(records), [0.0, 0.0, 400.0, 300.0]),
        object("t", Object::Table(placed(2, 2)), [0.0, 400.0, 400.0, 100.0]),
        object("m", Object::Mind(sample()), [0.0, 600.0, 400.0, 300.0]),
    ]);
    let mut room = Room::new(start, &["one", "two"]);
    for (window, field, new) in [
        (0, "size", RecordValue::Number(5.0)),
        (1, "who", RecordValue::Person("Ada".into())),
    ] {
        room.edit(window, |c| {
            change_object(c, "l", |o| {
                if let Object::Records(list) = o {
                    list.set(&ids[0], &id(field), Some(new.clone())).unwrap();
                }
            });
            change_object(c, "t", |o| {
                if let Object::Table(table) = o {
                    table.write([0, window], "new");
                }
            });
            change_object(c, "m", |o| {
                if let Object::Mind(mind) = o {
                    mind.write(&[window], "new").unwrap();
                }
            });
        });
    }
    room.pass(&[0, 1]);
    let now = room.same();
    let Object::Records(list) = object_of(now, "l") else {
        panic!("no list");
    };
    let values = &list.record(&ids[0]).unwrap().values;
    assert_eq!(values.get(&id("size")), Some(&RecordValue::Number(5.0)));
    assert_eq!(
        values.get(&id("who")),
        Some(&RecordValue::Person("Ada".into()))
    );
    let Object::Table(table) = object_of(now, "t") else {
        panic!("no table");
    };
    assert_eq!([text(table, [0, 0]), text(table, [0, 1])], ["new", "new"]);
    let Object::Mind(mind) = object_of(now, "m") else {
        panic!("no map");
    };
    assert_eq!(
        [0, 1].map(|n| mind.root.topics[n].text.clone()),
        ["new", "new"]
    );
}

/// `CNV-303`: elements that two windows add at the same time have different names.
#[test]
fn cnv303_new_elements_have_different_names() {
    let mut room = Room::new(start(), &["one", "two"]);
    for window in 0..2 {
        let note = Object::Note(rune_kit_extended::model::canvas::Note::new(format!(
            "w{window}"
        )));
        room.windows[window]
            .put_object(note, Some([0.0, 0.0]))
            .unwrap();
        room.windows[window].choose([id("a")]);
        assert!(
            room.windows[window].run(rune_kit_extended::view::canvas::CanvasCommand::Duplicate)
        );
    }
    room.pass(&[0, 1]);
    // Four at the start, and a note and a copy from each of the two.
    let now = room.same();
    assert_eq!(now.elements().len(), 8);
    let notes = crate::rig::note_list(now);
    assert_eq!(notes.len(), 2);
    assert_ne!(notes[0].1, notes[1].1);
}

/// `CNV-303`: an arrow lets go of an element that someone else has deleted.
#[test]
fn cnv303_an_arrow_lets_go_of_what_is_gone() {
    for order in [[0, 1], [1, 0]] {
        let mut room = Room::new(start(), &["one", "two"]);
        room.edit(0, |c| c.remove(&[id("b")]));
        room.edit(1, |c| {
            let mut line = arrow("w", &[[100.0, 30.0], [300.0, 30.0]]);
            if let Form::Line(line) = &mut line.form {
                line.ends = ["a", "b"].map(|to| {
                    Some(Attachment {
                        at: [0.5, 0.5],
                        gap: 0.0,
                        to: id(to),
                    })
                });
            }
            c.add(line).unwrap();
        });
        room.pass(&order);
        let now = room.same();
        assert!(now.get(&id("b")).is_none());
        let Form::Line(line) = &now.get(&id("w")).unwrap().form else {
            panic!("no line");
        };
        assert_eq!(line.ends[0].as_ref().map(|e| &e.to), Some(&id("a")));
        assert!(line.ends[1].is_none(), "{order:?}");
    }
}

/// `CNV-305`: a step back takes back only an own step and keeps what others did since.
#[test]
fn cnv305_a_step_back_keeps_what_others_did() {
    let mut room = Room::new(start(), &["one", "two"]);
    room.edit(0, |c| one(c, "a", |e| e.area[0] = 40.0));
    room.pass(&[0, 1]);
    room.edit(1, |c| one(c, "a", |e| e.look.width = 6.0));
    room.edit(1, |c| one(c, "b", |e| e.area[0] = 350.0));
    room.pass(&[1, 0]);
    assert!(room.windows[0].undo());
    assert!(!room.windows[0].can_undo());
    room.pass(&[0, 1]);
    let now = room.same();
    let a = now.get(&id("a")).unwrap();
    assert_eq!((a.area[0], a.look.width), (0.0, 6.0));
    assert_eq!(now.get(&id("b")).unwrap().area[0], 350.0);
    assert!(room.windows[0].redo());
    room.pass(&[0, 1]);
    assert_eq!(room.same().get(&id("a")).unwrap().area[0], 40.0);
}

/// `CNV-305`: a note that becomes an entry of a list is there once, also when somebody else deletes the list.
#[test]
fn cnv305_a_moved_thing_is_never_lost_or_there_twice() {
    for (order, list_stays) in [
        ([0, 1], true),
        ([1, 0], true),
        ([0, 1], false),
        ([1, 0], false),
    ] {
        let mut records = list();
        fill(&mut records, &[("One", "todo")]);
        let start = drawing([
            object("l", Object::Records(records), [0.0, 0.0, 500.0, 300.0]),
            note("n", "Moved", [50.0, 50.0]),
        ]);
        let mut room = Room::new(start, &["one", "two"]);
        room.windows[0].choose([id("n")]);
        let land = rune_kit_extended::view::canvas::CanvasCommand::Land;
        assert!(room.windows[0].run(land));
        room.edit(1, |c| {
            if list_stays {
                one(c, "n", |e| e.area[0] = 700.0);
            } else {
                c.remove(&[id("l")]);
            }
        });
        room.pass(&order);
        let now = room.same();
        let as_note = crate::rig::note_list(now).len();
        let as_entry = now.get(&id("l")).map_or(0, |_| match object_of(now, "l") {
            Object::Records(list) => {
                let all = list.records().iter();
                all.filter(|r| list.name_of(r) == "Moved").count()
            }
            _ => 0,
        });
        assert!(as_note + as_entry <= 1, "{order:?} {list_stays}");
        if list_stays {
            assert_eq!(as_note + as_entry, 1, "{order:?}");
        }
        // The list was gone before the step came: the step is left out and the note is still there.
        if !list_stays && order == [1, 0] {
            assert_eq!(as_note, 1);
        }
    }
}

/// `CNV-302`: topics that two people add to one map at the same time are both there.
#[test]
fn cnv302_two_new_topics_are_both_there() {
    let start = drawing([object(
        "m",
        Object::Mind(Mind::new(Topic::new("Root"))),
        [0.0; 4],
    )]);
    let mut room = Room::new(start, &["one", "two"]);
    for window in 0..2 {
        room.edit(window, |c| {
            change_object(c, "m", |o| {
                if let Object::Mind(mind) = o {
                    mind.add_below(&[], Topic::new(format!("w{window}")))
                        .unwrap();
                }
            });
        });
    }
    room.pass(&[0, 1]);
    let Object::Mind(mind) = object_of(room.same(), "m") else {
        panic!("no map");
    };
    let mut texts: Vec<&str> = mind.root.topics.iter().map(|t| t.text.as_str()).collect();
    texts.sort_unstable();
    assert_eq!(texts, ["w0", "w1"]);
}
