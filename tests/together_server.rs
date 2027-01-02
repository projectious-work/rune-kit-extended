//! Working together over a real network (`co-editing`): the server of `examples/together` and several of its
//! windows, each with a connection of its own over TCP, without a screen.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "canvas", feature = "editors"))]

#[path = "../examples/together/lines.rs"]
mod lines;
#[path = "../examples/together/link.rs"]
mod link;
#[path = "support/window.rs"]
mod screen;
#[allow(dead_code, reason = "the program uses more of it")]
#[path = "../examples/together/server.rs"]
mod server;
#[allow(dead_code, reason = "the program uses more of it")]
#[path = "../examples/together/window.rs"]
mod window;
#[path = "../examples/together/wire.rs"]
mod wire;

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

use rune_kit_extended::model::base::{Edit, Id, Shared};
use rune_kit_extended::model::canvas::{CanvasImage, Element, Form};
use rune_kit_extended::model::editor::{
    BlockKind, BlockTable, RichText, StyledRange, TextChange, TextStyle,
};
use rune_kit_extended::rune::{Env, Key, KeyEvent, Mods, Runtime};
use serde_json::{Value, json};
use server::Server;
use window::Desk;
use wire::{Room, Thing};

const SIZE: (f32, f32) = (900.0, 680.0);

fn serve() -> Server {
    Server::start(TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap()).unwrap()
}

fn desk(name: &str, server: SocketAddr) -> Desk {
    Desk::new(name, server, false, Arc::new(|| {}))
}

/// The seconds since the first call, as the clock of a window.
fn now() -> f64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// Lets the windows work until `done`.
fn until(desks: &mut [&mut Desk], what: &str, mut done: impl FnMut(&[&mut Desk]) -> bool) {
    let end = now() + 30.0;
    loop {
        for desk in desks.iter_mut() {
            desk.turn(now());
        }
        if done(desks) {
            return;
        }
        let said: Vec<_> = desks.iter().map(|desk| desk.said()).collect();
        assert!(now() < end, "never {what}: {said:?}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Whether two windows have the same, with all that is not drawn.
fn same(a: &Desk, b: &Desk) -> bool {
    a.document.shared().map(Shared::data) == b.document.shared().map(Shared::data)
        && a.document.document() == b.document.document()
        && a.notes.shared().map(Shared::data) == b.notes.shared().map(Shared::data)
        && a.notes.text() == b.notes.text()
        && a.cards.data() == b.cards.data()
        && a.canvas.canvas() == b.canvas.canvas()
}

/// Lets the windows work until everyone has everything.
fn agree(desks: &mut [&mut Desk]) {
    until(desks, "the same", |desks| {
        desks
            .iter()
            .all(|desk| desk.is_online() && desk.is_settled())
            && desks.windows(2).all(|pair| same(pair[0], pair[1]))
    });
}

fn write_notes(desk: &mut Desk, at: usize, words: &str) {
    let end = at + words.len();
    assert!(desk.notes.apply(&TextChange {
        range: at..at,
        insert: words.into(),
        select: end..end,
    }));
}

fn add_box(desk: &mut Desk, left: f32) {
    desk.canvas.edit(|canvas| {
        let id = canvas.free_id("box");
        canvas
            .add(Element::new(id, Form::Ellipse, [left, 0.0, 90.0, 60.0]))
            .unwrap();
    });
}

/// Numbers that look random and are the same on each run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, most: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap() % most.max(1)
    }

    fn place(&mut self, text: &str) -> usize {
        text.floor_char_boundary(self.below(text.len() + 1))
    }

    /// Something that a user does in one of the things.
    fn act(&mut self, desk: &mut Desk, word: &str) {
        match self.below(4) {
            0 => self.act_in_document(desk, word),
            1 => {
                let text = desk.notes.text().to_owned();
                let (a, b) = (self.place(&text), self.place(&text));
                let long = a.max(b) - a.min(b) > 20;
                desk.notes.apply(&TextChange {
                    range: a.min(b)..if long { a.min(b) } else { a.max(b) },
                    insert: word.into(),
                    select: 0..0,
                });
            }
            2 => desk.add_card(),
            _ => {
                let all: Vec<Id> = desk
                    .canvas
                    .canvas()
                    .elements()
                    .map(|e| e.id.clone())
                    .collect();
                if all.len() > 5 && self.below(2) == 0 {
                    let gone = all[self.below(all.len())].clone();
                    desk.canvas.edit(|canvas| canvas.remove(&[gone]));
                } else {
                    add_box(desk, 10.0 * self.below(50) as f32);
                }
            }
        }
        if self.below(6) == 0 {
            match self.below(3) {
                0 => desk.document.undo(),
                1 => desk.notes.undo(),
                _ => drop(desk.canvas.undo()),
            }
        }
    }

    fn act_in_document(&mut self, desk: &mut Desk, word: &str) {
        let blocks = desk.document.document().blocks();
        let block = Arc::clone(&blocks[self.below(blocks.len())]);
        let (id, caret) = (block.id, self.place(block.text.text()));
        let what = self.below(12);
        let kinds = [
            BlockKind::Heading(2),
            BlockKind::Bullet,
            BlockKind::Task(true),
            BlockKind::Code {
                language: "sql".into(),
            },
            BlockKind::Table(BlockTable::empty(2, 2)),
            BlockKind::Divider,
        ];
        let kind = kinds[self.below(6)].clone();
        desk.document.change(|document| match what {
            0 => document.split(id, caret, caret),
            1 => document.join_next(id),
            2 => document.shift(id, true),
            3 => document.indent(id, false),
            4 | 5 => document.remove(id),
            6 => document.set_kind(id, kind),
            7 => {
                let style = [TextStyle::Bold, TextStyle::Link(word.into())][caret % 2].clone();
                let range = caret..block.text.text().len();
                let mut styles = block.text.styles().to_vec();
                styles.push(StyledRange { range, style });
                document.set_text(id, RichText::with_styles(block.text.text(), styles));
                document.neighbour(id, true)
            }
            8 => {
                document.edit_table(id, |table| {
                    table.set_cell(1, 1, &word.into());
                    table.insert_row(1);
                    table.insert_column(1);
                });
                document.neighbour(id, true)
            }
            _ => {
                let change = TextChange {
                    range: caret..caret,
                    insert: word.into(),
                    select: 0..0,
                };
                document.set_text(id, block.text.changed(&change));
                document.neighbour(id, true)
            }
        });
    }
}

#[test]
fn two_windows_change_all_four_things_over_the_network() {
    let server = serve();
    let (mut ann, mut ben) = (desk("Ann", server.address()), desk("Ben", server.address()));
    agree(&mut [&mut ann, &mut ben]);
    // Both at once, before either hears of the other.
    write_notes(&mut ann, 0, "From Ann. ");
    write_notes(&mut ben, 0, "From Ben 🦀. ");
    ann.add_card();
    ben.add_card();
    add_box(&mut ann, 0.0);
    add_box(&mut ben, 200.0);
    for (desk, word) in [(&mut ann, "Hello "), (&mut ben, "Käfig ")] {
        let id = desk.document.document().blocks()[1].id;
        let text = desk.document.document().blocks()[1].text.clone();
        let change = TextChange {
            range: 0..0,
            insert: word.into(),
            select: 0..0,
        };
        assert!(desk.document.change(|document| {
            document.set_text(id, text.changed(&change));
            document.neighbour(id, true)
        }));
    }
    agree(&mut [&mut ann, &mut ben]);
    let text = ann.notes.text();
    assert!(
        text.contains("From Ann.") && text.contains("From Ben 🦀."),
        "{text}"
    );
    let text = ann.document.document().blocks()[1].text.text();
    assert!(text.contains("Hello ") && text.contains("Käfig "), "{text}");
    assert_eq!(ann.cards.data().len(), 6);
    assert_eq!(ann.canvas.canvas().elements().len(), 2);
    // Someone who comes later gets all of it.
    let mut eva = desk("Eva", server.address());
    agree(&mut [&mut ann, &mut ben, &mut eva]);
    assert_eq!(eva.people().all().len(), 3);
    drop(ben);
    until(&mut [&mut ann, &mut eva], "two people", |desks| {
        desks.iter().all(|desk| desk.people().all().len() == 2)
    });
}

#[test]
fn work_without_a_network_arrives_when_it_is_back() {
    let server = serve();
    let (mut ann, mut ben) = (desk("Ann", server.address()), desk("Ben", server.address()));
    agree(&mut [&mut ann, &mut ben]);
    ben.set_off(true);
    until(&mut [&mut ann, &mut ben], "offline", |desks| {
        !desks[1].is_online() && desks[0].people().all().len() == 1
    });
    for step in 0..250 {
        write_notes(&mut ann, 0, "a");
        write_notes(&mut ben, 0, "b");
        ann.turn(now());
        ben.turn(now());
        if step % 50 == 0 {
            ann.add_card();
            ben.add_card();
        }
    }
    assert!(!ben.is_settled());
    ben.set_off(false);
    agree(&mut [&mut ann, &mut ben]);
    let count = |sign| ann.notes.text().matches(sign).count();
    assert!(count('a') >= 250 && count('b') >= 250);
    assert_eq!(ann.cards.data().len(), 14);
    assert_eq!((ann.said(), ben.said()), (None, None));
}

#[test]
fn a_server_that_begins_anew_is_noticed_and_said() {
    let server = serve();
    let address = server.address();
    let mut ann = desk("Ann", address);
    agree(&mut [&mut ann]);
    write_notes(&mut ann, 0, "Kept nowhere. ");
    agree(&mut [&mut ann]);
    drop(server);
    until(&mut [&mut ann], "offline", |desks| !desks[0].is_online());
    write_notes(&mut ann, 0, "Never sent. ");
    let listener = (0..200).find_map(|_| {
        std::thread::sleep(Duration::from_millis(20));
        TcpListener::bind(address).ok()
    });
    let _server = Server::start(listener.expect("the port is free again")).unwrap();
    agree(&mut [&mut ann]);
    assert!(ann.notes.text().starts_with("# Notes"));
    assert!(ann.said().is_some_and(|said| said.contains("began anew")));
}

#[test]
fn random_work_with_broken_connections_ends_the_same_for_all() {
    for seed in 1..=4 {
        let server = serve();
        let mut dice = Dice(seed);
        let mut desks = ["Ann", "Ben", "Eva", "Tom"].map(|name| desk(name, server.address()));
        let [a, b, c, d] = &mut desks;
        agree(&mut [a, b, c, d]);
        for step in 0..400 {
            let at = dice.below(4);
            dice.act(&mut desks[at], &format!("{at}ü{step} "));
            match dice.below(40) {
                0 => desks[dice.below(4)].link().cut(),
                1 => std::thread::sleep(Duration::from_millis(3)),
                _ => {}
            }
            // Some windows hear of it later than others.
            let at = dice.below(4);
            desks[at].turn(now());
        }
        let [a, b, c, d] = &mut desks;
        agree(&mut [a, b, c, d]);
        let mut late = desk("Late", server.address());
        agree(&mut [a, &mut late]);
        // They go on together, also with the one who came last.
        for step in 0..40 {
            dice.act(a, &format!("x{step} "));
            dice.act(&mut late, &format!("y{step} "));
        }
        agree(&mut [a, b, c, d, &mut late]);
        for desk in [a, b, c, d, &mut late] {
            assert_eq!(desk.said(), None, "seed {seed}");
        }
    }
}

/// A connection that says what it likes.
struct Raw(BufReader<TcpStream>);

impl Raw {
    fn open(server: SocketAddr) -> Raw {
        Raw(BufReader::new(TcpStream::connect(server).unwrap()))
    }

    fn say(&mut self, line: &str) {
        let _ = self.0.get_mut().write_all(format!("{line}\n").as_bytes());
    }

    /// The next line of this type. `None` once the server has closed the connection.
    fn hear(&mut self, kind: &str) -> Option<Value> {
        loop {
            let mut line = String::new();
            if self.0.read_line(&mut line).unwrap_or(0) == 0 {
                return None;
            }
            let line: Value = serde_json::from_str(&line).unwrap_or_default();
            if line["type"] == kind {
                return Some(line);
            }
        }
    }

    fn hello(&mut self) -> Value {
        self.say(&json!({ "type": "hello", "version": 1, "name": "Mallory" }).to_string());
        self.hear("welcome").unwrap()
    }
}

#[test]
fn wrong_lines_end_only_the_connection_that_sent_them() {
    let server = serve();
    let mut ann = desk("Ann", server.address());
    agree(&mut [&mut ann]);
    let change = |site: &str, base: u64, changes: Value| {
        let message = json!({ "site": site, "number": 1, "base": base, "changes": changes });
        json!({ "type": "change", "of": "notes", "message": message }).to_string()
    };
    let good = json!([[5]]);
    for line in [
        "nonsense".to_owned(),
        json!({ "type": "hello", "version": 1, "name": "again" }).to_string(),
        json!({ "type": "at", "of": "nowhere" }).to_string(),
        change("w1", 0, good.clone()),
        change("WINDOW", 99, good.clone()),
        change("WINDOW", 0, json!([[true]])),
        change("WINDOW", 0, json!(vec![good; 201])),
    ] {
        let mut raw = Raw::open(server.address());
        let window = raw.hello()["window"].as_str().unwrap().to_owned();
        raw.say(&line.replace("WINDOW", &window));
        assert!(raw.hear("refused").is_some(), "{line}");
        assert!(raw.hear("refused").is_none(), "{line}");
    }
    // Nobody takes the place of a window without its key.
    let mut raw = Raw::open(server.address());
    let run = raw.hello()["run"].clone();
    let mut raw = Raw::open(server.address());
    let again = json!({ "window": "w1", "key": "guessed", "run": run, "read": 0 });
    let hello = json!({ "type": "hello", "version": 1, "name": "Ann", "again": again });
    raw.say(&hello.to_string());
    assert_ne!(raw.hear("welcome").unwrap()["window"], "w1");
    // A change that does not fit the text changes nothing for anyone.
    let mut raw = Raw::open(server.address());
    let window = raw.hello()["window"].as_str().unwrap().to_owned();
    raw.say(&change(&window, 0, json!([[999, "x"]])));
    write_notes(&mut ann, 0, "Still here. ");
    agree(&mut [&mut ann]);
    assert!(ann.notes.text().starts_with("Still here. # Notes"));
    assert_eq!(ann.said(), None);
}

#[test]
fn too_long_lines_and_too_many_connections_are_closed() {
    let server = serve();
    let mut long = Raw::open(server.address());
    long.hello();
    let part = vec![b'a'; 1024 * 1024];
    // The server closes while this still writes.
    let _ =
        (0..=lines::TO_SERVER / 1024 / 1024).try_for_each(|_| long.0.get_mut().write_all(&part));
    assert!(long.hear("refused").is_none());
    let mut all: Vec<Raw> = (0..50)
        .map(|_| {
            let mut raw = Raw::open(server.address());
            raw.hello();
            raw
        })
        .collect();
    let mut more = Raw::open(server.address());
    more.say(&json!({ "type": "hello", "version": 1, "name": "One more" }).to_string());
    assert!(more.hear("welcome").is_none());
    // The others stay.
    all[0].say("nonsense");
    assert!(all[0].hear("refused").is_some());
}

#[test]
fn a_table_with_one_long_row_and_many_short_ones_is_refused() {
    let read = |rows: Vec<Value>, longest: usize| {
        let mut rows = rows;
        rows[0] = json!(vec![""; longest]);
        let kind = json!({ "table": rows, "align": [] });
        let change = json!({ "do": "kind", "block": "1", "with": { "kind": kind } });
        let message = json!({ "site": "a", "number": 1, "base": 0, "changes": [change] });
        wire::Message::read(&json!({ "of": "document", "message": message })).is_ok()
    };
    assert!(read(vec![json!([]); 10], 100));
    assert!(!read(vec![json!([]); 11], 100));
    assert!(!read(vec![json!([]); 5_000], 5_000));
    assert!(!read(vec![json!([]); 1_001], 0));
}

#[test]
fn the_kept_messages_have_a_limit_in_bytes() {
    let mut order = server::Order::default();
    let large: Arc<str> = "a".repeat(server::KEPT_BYTES / 4).into();
    (0..6).for_each(|_| order.push(Arc::clone(&large)));
    assert_eq!((order.lines.len(), order.gone), (4, 2));
    (0..5_001).for_each(|_| order.push("b".into()));
    assert_eq!((order.lines.len(), order.gone), (5_000, 7));
}

#[test]
fn a_change_that_is_too_large_is_said_and_does_not_come_again() {
    let server = serve();
    let mut ann = desk("Ann", server.address());
    agree(&mut [&mut ann]);
    ann.canvas.edit(|canvas| {
        let image = CanvasImage {
            mime: "image/png".into(),
            bytes: vec![7; 13_000_000].into(),
        };
        canvas.add_image(Id::new("large"), image).unwrap();
        let form = Form::Image(Id::new("large"));
        canvas
            .add(Element::new(
                Id::new("picture"),
                form,
                [0.0, 0.0, 90.0, 60.0],
            ))
            .unwrap();
    });
    until(&mut [&mut ann], "said", |desks| desks[0].said().is_some());
    agree(&mut [&mut ann]);
    assert!(ann.said().is_some_and(|said| said.contains("too large")));
    assert_eq!(ann.canvas.canvas().elements().len(), 0);
    // And it goes on.
    add_box(&mut ann, 0.0);
    agree(&mut [&mut ann]);
    assert_eq!(ann.canvas.canvas().elements().len(), 1);
}

#[test]
fn a_change_of_the_board_that_no_longer_fits_is_said() {
    let server = serve();
    let (mut ann, mut ben) = (desk("Ann", server.address()), desk("Ben", server.address()));
    agree(&mut [&mut ann, &mut ben]);
    ben.set_off(true);
    until(&mut [&mut ben], "offline", |desks| !desks[0].is_online());
    assert!(ann.cards.change(Edit::Take(Id::new("boxes")), false));
    agree(&mut [&mut ann]);
    assert!(ben.cards.change(Edit::Take(Id::new("boxes")), false));
    ben.set_off(false);
    agree(&mut [&mut ann, &mut ben]);
    assert!(
        ben.said()
            .is_some_and(|said| said.contains("no longer fits"))
    );
}

#[test]
fn a_server_for_other_computers_does_not_start() {
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).unwrap();
    assert!(Server::start(listener).is_err());
}

#[test]
fn a_document_reads_back_as_everyone_has_it() {
    // Both take one of two blocks away at the same time, so that none is left; an item loses the one above it.
    let site = Id::new("a");
    let mut room = server::start(&site);
    let ids: Vec<_> = room
        .document
        .data()
        .document()
        .blocks()
        .iter()
        .map(|b| b.id)
        .collect();
    let back = |room: &Room| Room::read(&site, &room.write()).unwrap();
    assert_eq!(back(&room).document.data(), room.document.data());
    use rune_kit_extended::model::editor::BlockChange;
    let depth = BlockChange::Depth {
        block: ids[3],
        depth: 1,
    };
    assert!(room.document.change(depth, false));
    for id in &ids {
        // What everyone has is asked, so each change goes through the order.
        let message = room.document.outgoing().unwrap();
        room.document.receive(message);
        let read = back(&room);
        assert_eq!(read.document.data(), room.document.data());
        assert_eq!(read.canvas.data(), room.canvas.data());
        room.document.change(
            BlockChange::Remove {
                block: *id,
                after: None,
            },
            false,
        );
    }
    let message = room.document.outgoing().unwrap();
    room.document.receive(message);
    assert_eq!(back(&room).document.data(), room.document.data());
}

fn draw(name: &str, server: SocketAddr) -> Runtime<Desk> {
    let env = Env::new(false, 2.0);
    let mut rt = Runtime::new(desk(name, server), window::view, SIZE, env);
    rt.set_srgb_blend(true);
    rune_kit_extended::rune::render::cpu_boot::attach_text(&mut rt.text.atlas);
    rt
}

/// On a real network, the place of someone often comes before or after the text that it is for.
#[test]
fn places_that_do_not_fit_the_text_harm_nobody() {
    let server = serve();
    let (mut ann, mut ben) = (draw("Ann", server.address()), draw("Ben", server.address()));
    agree(&mut [&mut ann.state, &mut ben.state]);
    let mut wild = Raw::open(server.address());
    wild.hello();
    let mut dice = Dice(7);
    for (shown, field) in [
        (Thing::Document, "document/text/2"),
        (Thing::Notes, "notes/source"),
    ] {
        for rt in [&mut ann, &mut ben] {
            rt.state.shown = shown;
            screen::settle(rt);
            screen::click(rt, field);
        }
        for _ in 0..150 {
            let rt = if dice.below(2) == 0 {
                &mut ann
            } else {
                &mut ben
            };
            let keys = [
                Key::Text("🦀".into()),
                Key::Text("ü".into()),
                Key::Text("a".into()),
                Key::Backspace,
                Key::Left,
                Key::Enter,
            ];
            let key = keys[dice.below(6)].clone();
            rt.key(KeyEvent {
                key,
                mods: Mods::default(),
            });
            let items = ["1", "2", "99", "text", "x"];
            let (item, ends) = (items[dice.below(5)], [dice.below(90), dice.below(90)]);
            let part = (dice.below(4) == 0).then_some("7/9");
            let spot = json!({ "item": item, "part": part, "text": ends, "writing": true });
            wild.say(&json!({ "type": "at", "of": shown.name(), "spot": spot }).to_string());
            // One of them hears of it, and the other one later.
            let rt = if dice.below(2) == 0 {
                &mut ann
            } else {
                &mut ben
            };
            rt.state.turn(now());
            rt.invalidate();
            rt.frame(1.0 / 60.0);
        }
        agree(&mut [&mut ann.state, &mut ben.state]);
    }
}

/// Two real windows, drawn without a screen: what one writes shows in the other one, with the name.
#[test]
fn people_see_each_other_in_every_thing() {
    let server = serve();
    let run = |name: &str| draw(name, server.address());
    let (mut ann, mut ben) = (run("Ann Baker"), run("Ben Ode"));
    let meet = |ann: &mut Runtime<Desk>, ben: &mut Runtime<Desk>| {
        agree(&mut [&mut ann.state, &mut ben.state]);
        // And where they are, which comes a little later.
        let end = now() + 0.3;
        until(&mut [&mut ann.state, &mut ben.state], "later", |_| {
            now() > end
        });
        screen::settle(ann);
        screen::settle(ben);
    };
    meet(&mut ann, &mut ben);
    let block = ben.state.document.document().blocks()[1].id.0;
    screen::click(&mut ann, &format!("document/text/{block}"));
    screen::press(&mut ann, Key::End);
    screen::type_text(&mut ann, " Lunch is at noon.");
    meet(&mut ann, &mut ben);
    let says =
        |rt: &mut Runtime<Desk>, words: &str| rt.accessibility_json().to_string().contains(words);
    assert!(says(&mut ben, "Lunch is at noon."));
    assert!(says(&mut ben, "Ann Baker is editing"));
    screen::save(&mut ben, SIZE, "together", "document");
    for (shown, name) in [
        (Thing::Notes, "notes"),
        (Thing::Board, "board"),
        (Thing::Canvas, "canvas"),
    ] {
        ann.state.shown = shown;
        ben.state.shown = shown;
        meet(&mut ann, &mut ben);
        match shown {
            Thing::Notes => {
                screen::click(&mut ann, "notes/source");
                screen::type_text(&mut ann, "Ann was here. ");
            }
            Thing::Board => screen::click(&mut ann, "add-card"),
            _ => add_box(&mut ann.state, 50.0),
        }
        meet(&mut ann, &mut ben);
        screen::save(&mut ben, SIZE, "together", name);
    }
    assert!(ben.state.notes.text().contains("Ann was here. "));
    ben.state.set_off(true);
    until(&mut [&mut ann.state, &mut ben.state], "offline", |desks| {
        !desks[1].is_online()
    });
    screen::settle(&mut ben);
    assert!(says(&mut ben, "Your changes reach the others"));
    screen::save(&mut ben, SIZE, "together", "offline");
}
