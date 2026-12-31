//! Planning poker beside a canvas, without a window. Pictures go to `target/gallery/canvas-poker/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "canvas")]

#[path = "support/window.rs"]
mod window;

use rune_kit_extended::model::base::{Id, People, Person};
use rune_kit_extended::model::canvas::{
    Canvas, Card, Element, FieldKind, Form, Note, Object, Poker, PokerCard, PokerChange,
    PokerSubject, RecordField, RecordValue, Records, Tag,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{CanvasEvent, CanvasPanel, CanvasState, CanvasView};
use rune_kit_extended::view::messages::german;
use window::{click, focused, has, names, node, press, rect, save, settle, type_text};

struct App {
    kit: Kit,
    canvas: CanvasState,
    sent: Vec<PokerChange>,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let view = CanvasView::new(
        "canvas",
        "Plan",
        |app: &App| &app.canvas,
        |app: &mut App| &mut app.canvas,
    )
    .on_event(|app, event, _| {
        if let CanvasEvent::Poker(change) = event {
            app.sent.push(change);
        }
    });
    let view = view.build(app, &app.kit);
    col().w_full().h_full().fill(app.kit.c.page).child(view)
}

fn value(name: &str) -> PokerCard {
    PokerCard::Value(name.into())
}

fn board() -> Canvas {
    let object =
        |id: &str, object, area| Element::new(Id::new(id), Form::Object(Box::new(object)), area);
    let card = |title: &str, text: &str, tag: &str| {
        Object::Card(Card {
            title: title.into(),
            text: text.into(),
            tags: vec![Tag::named(tag)],
            ..Card::default()
        })
    };
    let fields = vec![
        RecordField::new("name", "Name", FieldKind::Text),
        RecordField::new("price", "Price", FieldKind::Number),
    ];
    let mut list = Records::new("Backlog", fields).unwrap();
    list.add("Export as PDF", None).unwrap();
    list.add("Dark theme", None).unwrap();
    let mut canvas = Canvas::new();
    canvas
        .add_all([
            object(
                "search",
                card(
                    "Search for guests",
                    "By name and by room, also with typing mistakes",
                    "Web",
                ),
                [0.0, 0.0, 280.0, 180.0],
            ),
            object(
                "login",
                card("Log in with a key", "Without a password", "Security"),
                [320.0, 0.0, 280.0, 180.0],
            ),
            object(
                "note",
                Object::Note(Note::new("Who tests on a phone?")),
                [0.0, 220.0, 180.0, 180.0],
            ),
            object("list", Object::Records(list), [220.0, 220.0, 420.0, 260.0]),
        ])
        .unwrap();
    canvas
}

/// The user is Ann; the others play at their own places.
struct Table {
    rt: Runtime<App>,
    others: Vec<(Id, Poker)>,
    read: usize,
}

const SIZE: (f32, f32) = (1040.0, 760.0);

impl Table {
    fn of(kit: Kit, size: (f32, f32), others: &[&str]) -> Table {
        let mut canvas = CanvasState::new(board());
        let all = [&["Ann"], others].concat();
        let all = all.iter().map(|name| Person::new(Id::new(*name), *name));
        canvas.set_people(People::new(Id::new("Ann"), all.collect()).unwrap());
        let dark = kit.dark;
        let app = App {
            kit,
            canvas,
            sent: Vec::new(),
        };
        let mut rt = Runtime::new(app, view, size, Env::new(dark, 2.0));
        rt.set_srgb_blend(true);
        settle(&mut rt);
        rt.invalidate();
        settle(&mut rt);
        Table {
            rt,
            others: others
                .iter()
                .map(|name| (Id::new(*name), Poker::new()))
                .collect(),
            read: 0,
        }
    }

    fn state(&mut self, f: impl FnOnce(&mut CanvasState)) {
        self.rt.update(|app, _| f(&mut app.canvas));
        settle(&mut self.rt);
    }

    /// Carries what was sent to everyone, until nobody answers any more.
    fn carry(&mut self, from: Option<(Id, Vec<PokerChange>)>) {
        let mut open: Vec<(Id, PokerChange)> = Vec::new();
        if let Some((id, changes)) = from {
            open.extend(changes.into_iter().map(|change| (id.clone(), change)));
        }
        loop {
            let own = self.rt.state.sent[self.read..].to_vec();
            self.read += own.len();
            open.extend(own.into_iter().map(|change| (Id::new("Ann"), change)));
            if open.is_empty() {
                break;
            }
            let (from, change) = open.remove(0);
            for (id, poker) in &mut self.others {
                if *id != from {
                    let answer = poker.apply(&change, &from, id).unwrap();
                    open.extend(answer.map(|answer| (id.clone(), answer)));
                }
            }
            if from != Id::new("Ann") {
                self.rt.update(|app, _| {
                    let answer = app.canvas.apply_poker(&change, &from).unwrap();
                    app.sent.extend(answer);
                });
            }
        }
        settle(&mut self.rt);
    }

    fn other(&mut self, at: usize, f: impl FnOnce(&mut Poker, &Id) -> Vec<PokerChange>) {
        let (id, poker) = &mut self.others[at];
        let id = id.clone();
        let changes = f(poker, &id);
        self.carry(Some((id, changes)));
    }

    fn choose(&mut self, at: usize, card: PokerCard) {
        self.other(at, |poker, me| {
            poker.choose(me, Some(card)).into_iter().collect()
        });
    }

    fn click(&mut self, part: &str) {
        self.scroll(part);
        click(&mut self.rt, &format!("canvas/poker/{part}"));
        self.carry(None);
    }

    /// Brings a part of the panel into view.
    fn scroll(&mut self, part: &str) {
        let key = format!("canvas/poker/{part}");
        self.rt.update(move |_, tx| {
            for part in ["begin", "choose", "shown"] {
                tx.scroll_into_view_in(format!("canvas/poker/scroll/{part}"), key.clone());
            }
        });
        settle(&mut self.rt);
    }

    fn tags(&self, id: &str) -> Vec<String> {
        let Form::Object(object) = &self
            .rt
            .state
            .canvas
            .canvas()
            .get(&Id::new(id))
            .unwrap()
            .form
        else {
            unreachable!()
        };
        let tags = match &**object {
            Object::Card(card) => &card.tags,
            Object::Note(note) => &note.tags,
            _ => unreachable!(),
        };
        tags.iter().map(|tag| tag.name.clone()).collect()
    }
}

const GROUP: [&str; 4] = ["Ben", "Cleo", "Dan", "Eve"];

/// A round for the first card, in which all but one have chosen.
fn chosen(kit: Kit, size: (f32, f32)) -> Table {
    let mut table = Table::of(kit, size, &GROUP);
    table.state(|canvas| {
        canvas.choose([Id::new("search")]);
        canvas.set_panel(CanvasPanel::Poker, true);
    });
    table.click("start");
    table.click("hand/4");
    table.choose(0, value("3"));
    table.choose(1, value("5"));
    table.choose(2, value("13"));
    table
}

#[test]
fn cnv368_a_round_from_a_card_and_back_to_it() {
    let mut table = chosen(Kit::neutral(false), SIZE);
    assert!(has(&mut table.rt, "4 of 5 have chosen"));
    assert!(has(&mut table.rt, "Eve, Still choosing"));
    assert!(has(&mut table.rt, "Ben, Has chosen"));
    // Nothing tells the card of somebody else.
    let sent = format!("{:?}", table.others[3].1);
    assert!(!sent.contains("\"13\"), card"), "{sent}");
    table.choose(3, PokerCard::Unsure);
    assert!(has(&mut table.rt, "Everyone has chosen"));
    table.click("reveal");
    assert!(has(&mut table.rt, "Median 5"));
    assert!(has(&mut table.rt, "Card 3, chosen by 1: Ben · lowest"));
    assert!(has(&mut table.rt, "Card 13, chosen by 1: Dan · highest"));
    assert!(
        has(&mut table.rt, "Card 5, chosen by 2: Ann (you), Cleo") || {
            has(&mut table.rt, "Card 5, chosen by 2: Cleo, Ann (you)")
        }
    );
    assert_eq!(table.tags("search"), ["Web"]);
    table.click("take");
    assert_eq!(table.tags("search"), ["Web", "Estimate: 5"]);
    assert!(has(&mut table.rt, "Agreed: 5"));
    for (_, poker) in &table.others {
        assert_eq!(poker, table.rt.state.canvas.poker());
    }
    // One step to undo.
    table.state(|canvas| assert!(canvas.undo()));
    assert_eq!(table.tags("search"), ["Web"]);
    table.click("next");
    assert_eq!(table.others[0].1.round(), None);
    assert!(has(&mut table.rt, "Earlier rounds (1)"));
}

#[test]
fn cnv368_a_round_goes_by_keys_alone() {
    let mut table = Table::of(Kit::neutral(false), SIZE, &["Ben"]);
    table.state(|canvas| canvas.set_panel(CanvasPanel::Poker, true));
    click(&mut table.rt, "canvas/poker/title");
    type_text(&mut table.rt, "Pay by card");
    press(&mut table.rt, Key::Enter);
    table.carry(None);
    assert_eq!(
        table.others[0].1.round().unwrap().subject(),
        &PokerSubject::new("Pay by card")
    );
    assert!(
        focused(&table.rt).starts_with("canvas/poker/hand"),
        "{}",
        focused(&table.rt)
    );
    for _ in 0..3 {
        press(&mut table.rt, Key::Right);
    }
    table.carry(None);
    let hand = table.rt.state.canvas.poker().hand().cloned();
    assert!(hand.is_some());
    // The way over other cards is told to nobody.
    let ready = |change: &&PokerChange| matches!(change, PokerChange::Chose { .. });
    assert_eq!(table.rt.state.sent.iter().filter(ready).count(), 1);
    node(&mut table.rt, "radio-group", "Your card");
    window::tab_to(&mut table.rt, "canvas/poker/reveal");
    press(&mut table.rt, Key::Enter);
    table.carry(None);
    assert!(table.others[0].1.round().unwrap().is_revealed());
    assert!(has(&mut table.rt, "No card: Ben"));
    window::tab_to(&mut table.rt, "canvas/poker/take");
    press(&mut table.rt, Key::Enter);
    table.carry(None);
    assert_eq!(table.others[0].1.round().unwrap().estimate(), hand.as_ref());
    assert!(focused(&table.rt).ends_with("/next"));
}

#[test]
fn cnv368_an_entry_of_a_list_gets_its_estimate_in_a_field() {
    let mut table = Table::of(Kit::neutral(false), SIZE, &["Ben"]);
    let at = table.rt.find("canvas/element/list").unwrap();
    table.rt.pointer_move(at.0, at.1);
    for _ in 0..2 {
        table.rt.pointer_down(at.0, at.1);
        table.rt.pointer_up(at.0, at.1);
    }
    settle(&mut table.rt);
    press(&mut table.rt, Key::Down);
    press(&mut table.rt, Key::Up);
    table.state(|canvas| canvas.set_panel(CanvasPanel::Poker, true));
    assert!(names(&mut table.rt, "heading").contains(&"Export as PDF".to_owned()));
    table.click("start");
    table.click("hand/5");
    table.click("reveal");
    // The price is no estimate, so a new field is proposed.
    assert!(has(&mut table.rt, "New field: Estimate"));
    table.click("take");
    let list = |table: &Table| {
        let canvas = table.rt.state.canvas.canvas();
        let Form::Object(object) = &canvas.get(&Id::new("list")).unwrap().form else {
            unreachable!()
        };
        let Object::Records(list) = &**object else {
            unreachable!()
        };
        list.clone()
    };
    let now = list(&table);
    let field = now.fields().last().unwrap();
    assert_eq!(field.name, "Estimate");
    assert_eq!(now.records()[0].values[&field.id], RecordValue::Number(8.0));
    // The next entry goes into the same field.
    table.click("again");
    table.click("hand/2");
    table.click("reveal");
    table.click("take");
    assert_eq!(list(&table).fields().len(), 3);
    assert_eq!(
        list(&table).records()[0].values[&field.id],
        RecordValue::Number(2.0)
    );
}

#[test]
fn cnv369_a_round_of_others_asks_the_user_once() {
    let mut table = Table::of(Kit::neutral(false), SIZE, &["Ben", "Cleo"]);
    let deck = rune_kit_extended::model::canvas::PokerSet::Shirts.deck();
    let begins = |poker: &mut Poker, me: &Id| {
        let subject = PokerSubject::new("Search for guests").at(Id::new("search"), None);
        vec![poker.begin(me, subject, deck.clone()).unwrap()]
    };
    table.other(0, begins);
    assert!(has(
        &mut table.rt,
        "Ben asks for estimates: Search for guests"
    ));
    save(&mut table.rt, SIZE, "canvas-poker", "invitation");
    table.click("decline");
    assert!(table.rt.find("canvas/poker/invitation").is_none());
    table.other(1, begins);
    table.click("join");
    assert!(table.rt.state.canvas.panel_is_open(CanvasPanel::Poker));
    table.click("hand/2");
    assert!(has(&mut table.rt, "1 of 3 have chosen"));
    table.click("take-back");
    assert!(has(&mut table.rt, "0 of 3 have chosen"));
    // Somebody who left in between still counts with the card that they chose.
    table.choose(0, value("L"));
    table.state(|canvas| {
        let all = vec![Person::new(Id::new("Ann"), "Ann")];
        canvas.set_people(People::new(Id::new("Ann"), all).unwrap());
    });
    assert!(has(&mut table.rt, "Someone who left, Has chosen"));
}

#[test]
fn cnv369_cards_that_cannot_be_read_are_said_so() {
    let mut table = Table::of(Kit::neutral(false), SIZE, &[]);
    table.state(|canvas| canvas.set_panel(CanvasPanel::Poker, true));
    table.click("sets/own");
    click(&mut table.rt, "canvas/poker/own");
    type_text(&mut table.rt, "small");
    table.click("start");
    assert!(has(
        &mut table.rt,
        "Write 2 to 30 short cards with spaces between them."
    ));
    assert!(table.rt.state.canvas.poker().round().is_none());
    type_text(&mut table.rt, " medium large");
    press(&mut table.rt, Key::Enter);
    let round = table.rt.state.canvas.poker().round().unwrap();
    assert_eq!(round.deck().estimates().len(), 3);
}

#[test]
fn cnv369_targets_are_large_enough_for_fingers() {
    let touch = Kit::neutral(false).with_touch_controls(true);
    let mut table = chosen(touch, (360.0, 760.0));
    table.click("reveal");
    // The outcome is seen first, however far the user had gone down before.
    let [_, y, ..] = rect(&table.rt, "canvas/poker/outcome");
    let [_, top, _, high] = rect(&table.rt, "canvas/poker/scroll/shown");
    assert!(y > top && y < top + high, "{y} {top} {high}");
    for part in ["take", "again", "next", "past"] {
        if table.rt.find(&format!("canvas/poker/{part}")).is_some() {
            table.scroll(part);
            let [.., w, h] = rect(&table.rt, &format!("canvas/poker/{part}"));
            assert!(w >= 44.0 && h >= 44.0, "{part} {w} {h}");
        }
    }
    for part in 0..11 {
        let [.., w, h] = rect(&table.rt, &format!("canvas/poker/estimate/{part}"));
        assert!(w >= 44.0 && h >= 44.0, "{part} {w} {h}");
    }
}

fn pictures(name: &str, kit: Kit, size: (f32, f32)) {
    let mut table = Table::of(kit.clone(), size, &GROUP);
    table.state(|canvas| canvas.set_panel(CanvasPanel::Poker, true));
    save(
        &mut table.rt,
        size,
        "canvas-poker",
        &format!("{name}-start"),
    );
    let mut table = chosen(kit, size);
    save(
        &mut table.rt,
        size,
        "canvas-poker",
        &format!("{name}-choose"),
    );
    table.choose(3, PokerCard::Pause);
    table.click("reveal");
    save(
        &mut table.rt,
        size,
        "canvas-poker",
        &format!("{name}-shown"),
    );
    table.scroll("take");
    save(
        &mut table.rt,
        size,
        "canvas-poker",
        &format!("{name}-agree"),
    );
    table.click("take");
    table.click("next");
    table.click("past");
    table.scroll("rounds");
    save(
        &mut table.rt,
        size,
        "canvas-poker",
        &format!("{name}-after"),
    );
}

#[test]
fn cnv369_pictures() {
    pictures("light", Kit::neutral(false), SIZE);
    pictures("dark", german(Kit::neutral(true)), SIZE);
    let touch = german(Kit::neutral(false)).with_touch_controls(true);
    pictures("narrow", touch, (360.0, 760.0));
}
