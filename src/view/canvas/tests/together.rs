//! Two people change the same drawing at the same time, and what is hidden stays so in copies.

use super::*;
use crate::model::canvas::{
    Card, FieldKind, Mind, RecordValue, Records, Session, SessionChange, Table, TableAxis, Topic,
    Words, read_message, read_snapshot, write_message, write_snapshot,
};
use crate::view::canvas::object::Carry;

fn exchange(all: &mut [&mut CanvasState]) {
    loop {
        let messages: Vec<_> = all.iter_mut().filter_map(|s| s.outgoing()).collect();
        if messages.is_empty() {
            return;
        }
        for message in messages {
            let text = write_message(&message);
            for state in all.iter_mut() {
                state.receive(read_message(&text).unwrap());
            }
        }
    }
}

/// The names of the entries of the list, and of the notes and cards beside it.
fn told(state: &CanvasState) -> [Vec<String>; 2] {
    let [mut entries, mut beside] = [Vec::new(), Vec::new()];
    for element in state.canvas().elements() {
        let Form::Object(object) = &element.form else {
            continue;
        };
        match &**object {
            Object::Note(note) => beside.push(note.text.clone()),
            Object::Card(card) => beside.push(card.title.clone()),
            Object::Records(list) => {
                let names = list.records().iter().map(|r| list.name_of(r).to_owned());
                entries.extend(names);
            }
            _ => {}
        }
    }
    entries.sort();
    beside.sort();
    [entries, beside]
}

fn list_of(state: &CanvasState) -> Records {
    let element = state.canvas().get(&Id::new("list")).unwrap();
    match &element.form {
        Form::Object(object) => match &**object {
            Object::Records(list) => list.clone(),
            _ => panic!("no list"),
        },
        _ => panic!("no list"),
    }
}

fn in_list(state: &mut CanvasState, f: impl Fn(&mut Records)) {
    state.edit(|canvas| {
        canvas.change(&[Id::new("list")], |element| {
            if let Form::Object(object) = &mut element.form
                && let Object::Records(list) = &mut **object
            {
                f(list);
            }
        });
    });
}

fn two_beside_a_list() -> [CanvasState; 2] {
    let mut ann = beside_a_list();
    let form = Form::Object(Box::new(Object::Note(Note::new("Second"))));
    let second = Element::new(Id::new("m"), form, [600.0, 150.0, 100.0, 100.0]);
    ann.edit(|canvas| canvas.add(second).unwrap());
    ann.share(Id::new("one"));
    let mut ben = CanvasState::new(Canvas::new());
    ben.join(Id::new("two"), ann.snapshot().unwrap());
    ben.view.set([1_000.0, 600.0]);
    ben.theme.set(ann.theme.get());
    [ann, ben]
}

fn lands(state: &mut CanvasState, note: &str) {
    state.choose([Id::new(note)]);
    assert!(state.run(CanvasCommand::Land));
    state.stop();
}

#[test]
fn cnv301_two_land_in_one_list_at_the_same_time() {
    let [mut ann, mut ben] = two_beside_a_list();
    let before = told(&ann);
    lands(&mut ann, "n");
    lands(&mut ben, "m");
    in_list(&mut ann, |list| drop(list.add("from Ann", None).unwrap()));
    in_list(&mut ben, |list| drop(list.add("from Ben", None).unwrap()));
    exchange(&mut [&mut ann, &mut ben]);
    assert_eq!(told(&ann), told(&ben));
    let [entries, beside] = told(&ann);
    assert_eq!(entries.len(), before[0].len() + 4, "{entries:?}");
    assert!(beside.is_empty());
    // Each takes back what they did, and only that.
    assert!(ann.undo() && ann.undo());
    exchange(&mut [&mut ann, &mut ben]);
    assert_eq!(told(&ann), told(&ben));
    let [entries, beside] = told(&ann);
    assert_eq!((entries.len(), beside.len()), (before[0].len() + 2, 1));
}

#[test]
fn cnv301_a_note_goes_into_a_list_once_only() {
    let [mut ann, mut ben] = two_beside_a_list();
    let before = told(&ann)[0].len();
    lands(&mut ann, "n");
    lands(&mut ben, "n");
    exchange(&mut [&mut ann, &mut ben]);
    assert_eq!(told(&ann), told(&ben));
    assert_eq!(told(&ann)[0].len(), before + 1);
    assert!(ben.others.missed || ann.others.missed);
    // Where the list is gone, the note stays.
    let [mut ann, mut ben] = two_beside_a_list();
    ben.edit(|canvas| canvas.remove(&[Id::new("list")]));
    lands(&mut ann, "n");
    exchange(&mut [&mut ben, &mut ann]);
    assert_eq!(told(&ann), told(&ben));
    assert_eq!(told(&ann)[1].len(), 2);
    assert!(ann.others.missed);
}

#[test]
fn cnv305_an_entry_comes_back_with_its_step() {
    for touched in [false, true] {
        let [mut ann, mut ben] = two_beside_a_list();
        lands(&mut ann, "n");
        exchange(&mut [&mut ann, &mut ben]);
        let whole = told(&ann);
        let record = list_of(&ann).records().last().unwrap().id.clone();
        ann.live = Some(Id::new("list"));
        assert!(ann.carry(&Carry::Aside(record)));
        exchange(&mut [&mut ann, &mut ben]);
        let out = told(&ann);
        assert_eq!(out[1].len(), 2);
        if touched {
            // Then the step stays as a whole: the entry is a card now that someone else has changed.
            let card = |e: &&Element| told_card(e).is_some();
            let card = ben.canvas().elements().find(card).unwrap().id.clone();
            ben.edit(|canvas| canvas.change(&[card], |card| card.area[0] += 10.0));
        } else {
            in_list(&mut ben, |list| drop(list.add("Theirs", None).unwrap()));
        }
        exchange(&mut [&mut ann, &mut ben]);
        ann.undo();
        exchange(&mut [&mut ann, &mut ben]);
        assert_eq!(told(&ann), told(&ben));
        if touched {
            assert_eq!(told(&ann), out);
        } else {
            assert_eq!(told(&ann)[1], whole[1]);
            assert_eq!(told(&ann)[0].len(), whole[0].len() + 1);
        }
    }
}

fn told_card(element: &Element) -> Option<&Card> {
    match &element.form {
        Form::Object(object) => match &**object {
            Object::Card(card) => Some(card),
            _ => None,
        },
        _ => None,
    }
}

#[test]
fn cnv301_fields_of_one_entry_count_each_for_itself() {
    let [mut ann, mut ben] = two_beside_a_list();
    in_list(&mut ann, |list| drop(list.add("Entry", None).unwrap()));
    exchange(&mut [&mut ann, &mut ben]);
    let list = list_of(&ann);
    let record = list.records().last().unwrap().id.clone();
    let name = list.fields()[0].id.clone();
    in_list(&mut ann, |list| {
        let new = RecordValue::Text("Better".into());
        list.set(&record, &name, Some(new)).unwrap();
        list.add_field("Ann's", FieldKind::Number).unwrap();
    });
    in_list(&mut ben, |list| {
        let field = list.add_field("Ben's", FieldKind::Check).unwrap();
        list.set(&record, &field, Some(RecordValue::Check(true)))
            .unwrap();
    });
    exchange(&mut [&mut ann, &mut ben]);
    assert_eq!(ann.canvas(), ben.canvas());
    let now = list_of(&ann);
    assert_eq!(now.fields().len(), list.fields().len() + 2);
    let record = now.record(&record).unwrap();
    assert_eq!(now.name_of(record), "Better");
    assert_eq!(
        record.values.len(),
        list.records().last().unwrap().values.len() + 1
    );
}

#[test]
fn cnv301_a_table_and_a_mind_map_come_together() {
    let table = Table::of_texts([["a", "b"], ["c", "d"]]).unwrap();
    let mut root = Topic::new("middle");
    root.topics = vec![Topic::new("one"), Topic::new("two")];
    let mut ann = CanvasState::new(Canvas::new());
    ann.share(Id::new("one"));
    let mut ben = CanvasState::new(Canvas::new());
    ben.share(Id::new("two"));
    ann.edit(|canvas| {
        for (name, object) in [
            ("t", Object::Table(table)),
            ("m", Object::Mind(Mind::new(root))),
        ] {
            let form = Form::Object(Box::new(object));
            canvas
                .add(Element::new(Id::new(name), form, [0.0, 0.0, 200.0, 100.0]))
                .unwrap();
        }
    });
    exchange(&mut [&mut ann, &mut ben]);
    let work = |state: &mut CanvasState, f: &dyn Fn(&mut Table), g: &dyn Fn(&mut Mind)| {
        state.edit(|canvas| {
            canvas.change(&[Id::new("t"), Id::new("m")], |element| {
                if let Form::Object(object) = &mut element.form {
                    match &mut **object {
                        Object::Table(table) => f(table),
                        Object::Mind(mind) => g(mind),
                        _ => {}
                    }
                }
            });
        });
    };
    work(
        &mut ann,
        &|table| {
            table.insert(TableAxis::Rows, 1, 1);
            table.write([1, 0], "new");
        },
        &|mind| mind.root.topics.push(Topic::new("Ann's")),
    );
    work(
        &mut ben,
        &|table| {
            table.write([1, 1], "D");
            table.insert(TableAxis::Columns, 2, 1);
        },
        &|mind| mind.root.topics[0].topics.push(Topic::new("Ben's")),
    );
    exchange(&mut [&mut ann, &mut ben]);
    assert_eq!(ann.canvas(), ben.canvas());
    let object = |name: &str| match &ann.canvas().get(&Id::new(name)).unwrap().form {
        Form::Object(object) => (**object).clone(),
        _ => panic!("no object"),
    };
    let Object::Table(table) = object("t") else {
        panic!("no table")
    };
    let texts: Vec<&str> = table
        .all()
        .cells()
        .map(|at| &*table.cell(at).unwrap().text)
        .collect();
    assert_eq!(texts, ["a", "b", "", "new", "", "", "c", "D", ""]);
    let Object::Mind(mind) = object("m") else {
        panic!("no mind map")
    };
    assert_eq!(mind.root.count(), 5);
    assert_eq!(mind.get(&[0, 0]).unwrap().text, "Ben's");
    assert_eq!(mind.get(&[2]).unwrap().text, "Ann's");
}

#[test]
fn cnv354_a_copy_does_not_show_a_hidden_note() {
    let mut state = beside_a_list();
    let ann = Id::new("ann");
    let drawn = Session::default().veil.draw(&ann, []).unwrap();
    assert!(state.apply_session(&SessionChange::Veil(drawn), &ann));
    let count = state.canvas().elements().count();
    let alt = |x, y| Pointer {
        alt: true,
        ..at(x, y)
    };
    state.press(alt(650.0, 50.0), [0.0; 2]);
    state.drag(alt(650.0, 200.0), [0.0; 2], &FONTS);
    state.release(alt(650.0, 350.0));
    assert_eq!(state.canvas().elements().count(), count);
    // Nor does one of a frame that holds it.
    let frame = Id::new("frame");
    let form = Form::Frame("All".into());
    let element = Element::new(frame.clone(), form, [500.0, -50.0, 400.0, 400.0]);
    state.edit(|canvas| {
        canvas.add(element).unwrap();
        canvas.change(&[Id::new("n")], |note| note.frame = Some(Id::new("frame")));
    });
    state.choose([frame]);
    assert_eq!(state.copied().unwrap().elements().count(), 1);
    assert!(state.run(CanvasCommand::Duplicate));
    assert_eq!(state.canvas().elements().count(), count + 2);
}

#[test]
fn cnv300_a_text_has_no_label_of_its_own() {
    let mut ann = CanvasState::new(Canvas::new());
    ann.share(Id::new("one"));
    let mut ben = CanvasState::new(Canvas::new());
    ben.share(Id::new("two"));
    let shape = Id::new("r");
    let element = Element::new(shape.clone(), Form::Rectangle, [0.0, 0.0, 100.0, 100.0]);
    ann.edit(|canvas| canvas.add(element).unwrap());
    exchange(&mut [&mut ann, &mut ben]);
    let ids = [shape];
    ann.edit(|c| c.change(&ids, |e| e.form = Form::Text(Words::new("text"))));
    ben.edit(|c| c.change(&ids, |e| e.label = Some(Words::new("label"))));
    exchange(&mut [&mut ann, &mut ben]);
    assert_eq!(ann.canvas(), ben.canvas());
    let start = ann.snapshot().unwrap();
    let read = read_snapshot(&write_snapshot(&start)).unwrap();
    assert_eq!(read.data, start.data);
}

struct Dice(u64);

impl Dice {
    fn below(&mut self, count: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % count.max(1) as u64) as usize
    }
}

/// One of the things that move notes and entries about.
fn plays(dice: &mut Dice, state: &mut CanvasState) {
    state.stop();
    let list = Id::new("list");
    let movable = |e: &&Element| e.id != list;
    let notes = state.canvas().elements().filter(movable);
    let notes: Vec<Id> = notes.map(|e| e.id.clone()).collect();
    let records = list_of(state).records().to_vec();
    let any = |dice: &mut Dice| records[dice.below(records.len())].id.clone();
    match dice.below(7) {
        0 | 1 if !notes.is_empty() => {
            state.choose([notes[dice.below(notes.len())].clone()]);
            state.run(CanvasCommand::Land);
            state.stop();
            state.live = None;
        }
        2 if !records.is_empty() => {
            state.live = Some(list);
            state.carry(&Carry::Aside(any(dice)));
            state.live = None;
        }
        3 if !records.is_empty() => {
            let (record, before) = (any(dice), any(dice));
            in_list(state, |list| {
                list.move_to(&record, &[], Some(&before)).unwrap();
            });
        }
        4 if !notes.is_empty() => {
            let ids = [notes[dice.below(notes.len())].clone()];
            state.edit(|canvas| canvas.change(&ids, |e| e.area[0] += 10.0));
        }
        5 => drop(state.undo()),
        _ => drop(state.redo()),
    }
}

/// Three people move the same five things about: each stays there, and once only.
#[test]
fn cnv305_nothing_is_lost_or_twice_whatever_three_people_do() {
    for seed in 1..=300_u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut ann = beside_a_list();
        for at in 0..4_u8 {
            let form = Form::Object(Box::new(Object::Note(Note::new(format!("T{at}")))));
            let area = [600.0, 150.0 * f32::from(at), 100.0, 100.0];
            let note = Element::new(Id::new(format!("t{at}")), form, area);
            ann.edit(|canvas| canvas.add(note).unwrap());
        }
        let count = |state: &CanvasState| {
            let mut all = told(state).concat();
            all.sort();
            all
        };
        let whole = count(&ann);
        ann.share(Id::new("one"));
        let start = ann.snapshot().unwrap();
        let theme = ann.theme.get();
        let mut all = vec![ann];
        for site in ["two", "three"] {
            let mut state = CanvasState::new(Canvas::new());
            state.join(Id::new(site), start.clone());
            state.view.set([1_000.0, 600.0]);
            state.theme.set(theme);
            all.push(state);
        }
        for _ in 0..4 {
            for state in &mut all {
                for _ in 0..dice.below(3) {
                    plays(&mut dice, state);
                }
            }
            exchange(&mut all.iter_mut().collect::<Vec<_>>());
            assert_eq!(all[0].canvas(), all[1].canvas(), "seed {seed}");
            assert_eq!(all[0].canvas(), all[2].canvas(), "seed {seed}");
            assert_eq!(count(&all[0]), whole, "seed {seed}");
        }
    }
}

#[test]
fn cnv304_a_note_that_someone_else_puts_into_a_list_does_not_come_back() {
    let [mut ann, mut ben] = two_beside_a_list();
    let before = told(&ann);
    ann.press(at(650.0, 50.0), [0.0; 2]);
    ann.drag(at(660.0, 60.0), [0.0; 2], &FONTS);
    ann.drag(at(700.0, 80.0), [0.0; 2], &FONTS);
    lands(&mut ben, "n");
    let message = ben.outgoing().unwrap();
    ann.receive(message.clone());
    ben.receive(message);
    ann.release(at(700.0, 80.0));
    exchange(&mut [&mut ann, &mut ben]);
    assert_eq!(told(&ann), told(&ben));
    let [entries, beside] = told(&ann);
    assert_eq!((entries.len(), beside.len()), (before[0].len() + 1, 1));
}

#[test]
fn cnv305_a_note_that_someone_else_writes_on_keeps_its_text() {
    let [mut ann, mut ben] = two_beside_a_list();
    lands(&mut ann, "n");
    ben.edit(|canvas| {
        canvas.change(&[Id::new("n")], |element| {
            element.form = Form::Object(Box::new(Object::Note(Note::new("More of it"))));
        });
    });
    exchange(&mut [&mut ben, &mut ann]);
    assert_eq!(told(&ann), told(&ben));
    assert!(told(&ann)[1].contains(&"More of it".to_owned()));
    assert!(ann.others.missed && !ben.others.missed);
}

#[test]
fn cnv303_a_window_that_is_opened_again_gives_other_names() {
    let [mut ann, mut ben] = two_beside_a_list();
    let start = ann.snapshot().unwrap();
    let last = |state: &CanvasState| list_of(state).records().last().unwrap().id.clone();
    let mut log = Vec::new();
    let mut tell = |ann: &mut CanvasState, ben: &mut CanvasState| {
        let message = ben.outgoing().unwrap();
        ann.receive(message.clone());
        ben.receive(message.clone());
        log.push(message);
    };
    lands(&mut ben, "n");
    let first = last(&ben);
    tell(&mut ann, &mut ben);
    ben.live = Some(Id::new("list"));
    assert!(ben.carry(&Carry::Aside(first.clone())));
    tell(&mut ann, &mut ben);
    // With an old state and what came after it, or with the newest one.
    for (start, log) in [(start, log), (ann.snapshot().unwrap(), Vec::new())] {
        let mut again = CanvasState::new(Canvas::new());
        again.join(Id::new("two"), start);
        again.view.set([1_000.0, 600.0]);
        again.theme.set(ann.theme.get());
        for message in log {
            again.receive(message);
        }
        assert_eq!(again.canvas(), ann.canvas());
        let note = again.canvas().elements().find(|e| told_card(e).is_some());
        let note = note.unwrap().id.clone();
        lands(&mut again, note.as_str());
        assert_ne!(last(&again), first);
    }
}
