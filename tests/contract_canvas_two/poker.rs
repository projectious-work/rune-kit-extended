//! Planning poker as values, `CNV-360` to `CNV-367`.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Canvas, Card, FieldKind, Form, Object, Poker, PokerCard, PokerChange, PokerDeck, PokerSet,
    PokerSubject, RecordValue, estimate_fields, read_poker, set_estimate, set_estimate_field,
    write_poker,
};
use rune_kit_extended::view::messages::CanvasPokerMessages;

use crate::rig::{drawing, id, note, object, object_of};

pub fn value(name: &str) -> PokerCard {
    PokerCard::Value(name.into())
}

/// `CNV-360`: four decks, each with a card for "I cannot tell" and one for a pause.
#[test]
fn cnv360_there_are_four_decks() {
    let numbers = |set: PokerSet| {
        let deck = set.deck();
        assert!(deck.is_numeric());
        let all = deck.estimates().iter().map(|c| c.number().unwrap());
        all.collect::<Vec<_>>()
    };
    for set in PokerSet::ALL {
        let deck = set.deck();
        assert!(deck.has(&PokerCard::Unsure) && deck.has(&PokerCard::Pause));
        assert!(deck.estimates().len() >= 2);
    }
    let fibonacci = [
        0.0, 1.0, 2.0, 3.0, 5.0, 8.0, 13.0, 21.0, 34.0, 55.0, 89.0, 144.0,
    ];
    let own = numbers(PokerSet::Fibonacci);
    assert!(own.iter().all(|n| fibonacci.contains(n)), "{own:?}");
    let own = numbers(PokerSet::Rounded);
    assert!(own.contains(&0.5), "{own:?}");
    assert!(
        own.iter().any(|n| *n >= 10.0 && n % 10.0 == 0.0),
        "a round number in {own:?}"
    );
    let powers = [0.0, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0, 256.0];
    let own = numbers(PokerSet::Doubled);
    assert!(own.iter().all(|n| powers.contains(n)), "{own:?}");
    let shirts = PokerSet::Shirts.deck();
    assert!(!shirts.is_numeric());
    for size in ["S", "M", "L"] {
        assert!(shirts.card(size).is_some(), "{size}");
    }
}

/// `CNV-360`: an own deck has 2 to 30 different cards of up to 32 bytes.
#[test]
fn cnv360_an_own_deck_has_limits() {
    let deck = |n: usize| PokerDeck::new((0..n).map(|n| format!("c{n}")));
    assert!(deck(1).is_err());
    assert!(deck(31).is_err());
    let own = deck(30).unwrap();
    assert_eq!(own.estimates().len(), 30);
    assert!(own.has(&PokerCard::Unsure) && own.has(&PokerCard::Pause));
    assert!(deck(2).is_ok());
    assert!(PokerDeck::new(["x".repeat(32), "y".into()]).is_ok());
    assert!(PokerDeck::new(["x".repeat(33), "y".into()]).is_err());
    // The same card twice is one card, or refused; never two.
    let twice = PokerDeck::new(["a", "b", "a"]);
    assert!(twice.is_err() || twice.unwrap().estimates().len() == 2);
}

struct Table {
    all: Vec<(Id, Poker)>,
    sent: Vec<(Id, PokerChange)>,
}

impl Table {
    fn new(people: &[&str]) -> Self {
        Self {
            all: people.iter().map(|p| (id(p), Poker::new())).collect(),
            sent: Vec::new(),
        }
    }

    fn of(&mut self, who: &str) -> &mut Poker {
        let found = self.all.iter_mut().find(|(own, _)| *own == id(who));
        &mut found.unwrap().1
    }

    /// Gives a change to all others, and their answers to everyone.
    fn send(&mut self, from: &str, change: PokerChange) {
        let mut open = vec![(id(from), change)];
        while let Some((from, change)) = open.pop() {
            for (own, poker) in &mut self.all {
                if *own != from {
                    let answer = poker.apply(&change, &from, own).unwrap();
                    open.extend(answer.map(|a| (own.clone(), a)));
                }
            }
            self.sent.push((from, change));
        }
    }

    fn begin(&mut self, who: &str, title: &str, deck: PokerDeck) {
        let change = self.of(who).begin(&id(who), PokerSubject::new(title), deck);
        self.send(who, change.unwrap());
    }

    fn choose(&mut self, who: &str, card: &str) {
        let change = self.of(who).choose(&id(who), Some(value(card))).unwrap();
        self.send(who, change);
    }

    fn reveal(&mut self, who: &str) {
        for change in self.of(who).reveal(&id(who)) {
            self.send(who, change);
        }
    }
}

fn three(cards: [&str; 3], deck: PokerDeck) -> Table {
    let mut table = Table::new(&["ada", "ben", "cleo"]);
    table.begin("ada", "Login", deck);
    for (who, card) in ["ada", "ben", "cleo"].into_iter().zip(cards) {
        table.choose(who, card);
    }
    table
}

/// `CNV-361`: a hidden card is in no change, only that somebody chose one.
#[test]
fn cnv361_no_change_tells_a_hidden_card() {
    let deck = PokerDeck::new(["zebra", "ostrich", "lynx"]).unwrap();
    let mut table = Table::new(&["ada", "ben"]);
    table.begin("ada", "Login", deck);
    table.sent.clear();
    table.choose("ben", "ostrich");
    for (_, change) in &table.sent {
        let text = format!("{change:?} {}", write_poker(change));
        assert!(!text.contains("ostrich"), "{text}");
    }
    let whole = table.of("ben").whole();
    // The deck names each of its cards as often as any other, so one more would be the hidden one.
    let text = write_poker(&whole);
    let count = ["zebra", "ostrich", "lynx"].map(|card| text.matches(card).count());
    assert!(
        count[1] == count[0] && count[1] == count[2],
        "{count:?} in {text}"
    );
    let ada = table.of("ada");
    let round = ada.round().unwrap();
    assert!(round.has_chosen(&id("ben")) && !round.has_chosen(&id("ada")));
    assert_eq!(round.cards().count(), 0);
    // What somebody gets who comes later: the cards of the deck are in it, but not who chose what.
    let mut late = Poker::new();
    late.catch_up(&whole, &id("cleo")).unwrap();
    assert_eq!(late.round().unwrap().cards().count(), 0);
    assert!(late.hand().is_none());
}

/// `CNV-361`: when the cards show, each gives its own as an answer, and no other can be chosen.
#[test]
fn cnv361_shown_cards_stay_as_they_are() {
    let mut table = three(["3", "5", "8"], PokerSet::Fibonacci.deck());
    table.reveal("ben");
    for who in ["ada", "ben", "cleo"] {
        let poker = table.of(who);
        let round = poker.round().unwrap();
        assert!(round.is_revealed());
        let mut cards: Vec<_> = round.cards().map(|(p, c)| (p.clone(), c.clone())).collect();
        cards.sort_by(|a, b| a.0.cmp(&b.0));
        let wanted = [("ada", "3"), ("ben", "5"), ("cleo", "8")].map(|(p, c)| (id(p), value(c)));
        assert_eq!(cards, wanted, "{who}");
        assert!(poker.choose(&id(who), Some(value("13"))).is_none());
        assert!(poker.choose(&id(who), None).is_none());
    }
    let shown = |who: &str| {
        let own = |(from, c): &(Id, PokerChange)| {
            *from == id(who) && matches!(c, PokerChange::Showed { .. })
        };
        table.sent.iter().filter(|s| own(s)).count()
    };
    assert_eq!((shown("ada"), shown("cleo")), (1, 1));
}

/// `CNV-362`: a change that comes twice or too late does nothing.
#[test]
fn cnv362_a_second_change_does_nothing() {
    let mut table = three(["3", "5", "8"], PokerSet::Fibonacci.deck());
    table.reveal("ada");
    let sent = table.sent.clone();
    let before = table.of("ada").clone();
    for (from, change) in sent.iter().filter(|(from, _)| *from != id("ada")) {
        // It may be refused or be taken without an effect.
        let answer = table.of("ada").apply(change, from, &id("ada"));
        assert!(!matches!(answer, Ok(Some(_))), "{change:?}");
        assert!(*table.of("ada") == before, "{change:?}");
    }
    table.begin("ada", "Logout", PokerSet::Fibonacci.deck());
    let before = table.of("cleo").clone();
    for (from, change) in &sent {
        if *from != id("cleo") {
            let _ = table.of("cleo").apply(change, from, &id("cleo"));
        }
    }
    assert!(*table.of("cleo") == before);
}

/// `CNV-362`: of two rounds that begin at the same time, everyone goes on with the same one.
#[test]
fn cnv362_two_rounds_at_once_become_one() {
    let mut table = Table::new(&["ada", "ben", "cleo"]);
    let deck = || PokerSet::Fibonacci.deck();
    let ada = table
        .of("ada")
        .begin(&id("ada"), PokerSubject::new("A"), deck())
        .unwrap();
    let ben = table
        .of("ben")
        .begin(&id("ben"), PokerSubject::new("B"), deck())
        .unwrap();
    table
        .of("cleo")
        .apply(&ben, &id("ben"), &id("cleo"))
        .unwrap();
    table
        .of("cleo")
        .apply(&ada, &id("ada"), &id("cleo"))
        .unwrap();
    table.of("ada").apply(&ben, &id("ben"), &id("ada")).unwrap();
    table.of("ben").apply(&ada, &id("ada"), &id("ben")).unwrap();
    let titles = ["ada", "ben", "cleo"].map(|who| {
        let round = table.of(who).round().unwrap();
        round.subject().title.clone()
    });
    assert!(
        titles[0] == titles[1] && titles[1] == titles[2],
        "{titles:?}"
    );
}

/// `CNV-363`: counts, median, the nearest card, the ends and whether all agree.
#[test]
fn cnv363_the_summary_of_a_round() {
    let mut table = Table::new(&["ada", "ben", "cleo", "dan"]);
    table.begin("ada", "Login", PokerSet::Fibonacci.deck());
    for (who, card) in [("ada", "3"), ("ben", "5"), ("cleo", "8"), ("dan", "8")] {
        table.choose(who, card);
    }
    table.reveal("ada");
    let summary = table.of("ben").round().unwrap().summary();
    // The median of 3, 5, 8, 8 is (5 + 8) / 2 = 6.5; 5 and 8 are 1.5 away, so the larger counts.
    assert_eq!(summary.median, Some(6.5));
    assert_eq!(summary.middle, Some(value("8")));
    assert_eq!(summary.ends, Some([value("3"), value("8")]));
    assert!(!summary.agreed);
    let eight = summary
        .counts
        .iter()
        .find(|(card, _)| *card == value("8"))
        .unwrap();
    let mut who = eight.1.clone();
    who.sort();
    assert_eq!(who, [id("cleo"), id("dan")]);

    let mut table = three(["5", "5", "5"], PokerSet::Fibonacci.deck());
    table.reveal("ada");
    let summary = table.of("ada").round().unwrap().summary();
    assert!(summary.agreed);
    assert_eq!(
        (summary.median, summary.middle),
        (Some(5.0), Some(value("5")))
    );
}

/// `CNV-363`: without numbers the middle follows the order of the cards.
#[test]
fn cnv363_the_middle_of_shirts() {
    // In the order of the cards S, M, L; by their letters it would be L, M, S with the same middle, so
    // two of them are the same: S, L, L has the middle L, S, S, L the middle S.
    for (cards, middle) in [
        (["S", "M", "L"], "M"),
        (["L", "S", "L"], "L"),
        (["S", "L", "S"], "S"),
    ] {
        let mut table = three(cards, PokerSet::Shirts.deck());
        table.reveal("ada");
        let summary = table.of("ada").round().unwrap().summary();
        assert_eq!(summary.middle, Some(value(middle)), "{cards:?}");
        assert_eq!(summary.median, None);
        assert!(!summary.agreed);
    }
}

fn tags(canvas: &Canvas, name: &str) -> Vec<String> {
    let tags = match object_of(canvas, name) {
        Object::Note(note) => &note.tags,
        Object::Card(card) => &card.tags,
        other => panic!("{other:?}"),
    };
    tags.iter().map(|t| t.name.clone()).collect()
}

/// `CNV-364`: the estimate is a tag, in the place of the one before.
#[test]
fn cnv364_the_estimate_becomes_a_tag() {
    let pattern = CanvasPokerMessages::default().tag;
    let card = object(
        "c",
        Object::Card(Card::default()),
        [400.0, 0.0, 200.0, 200.0],
    );
    let mut canvas = drawing([note("n", "Login", [0.0, 0.0]), card]);
    for name in ["n", "c"] {
        assert!(set_estimate(&mut canvas, &id(name), &value("5"), &pattern).unwrap());
        let first = tags(&canvas, name);
        assert!(first.len() == 1 && first[0].contains('5'), "{first:?}");
        assert!(set_estimate(&mut canvas, &id(name), &value("8"), &pattern).unwrap());
        let second = tags(&canvas, name);
        assert!(second.len() == 1 && second[0].contains('8'), "{second:?}");
    }
    canvas.change(&[id("n")], |e| e.locked = true);
    let before = canvas.clone();
    assert!(!matches!(
        set_estimate(&mut canvas, &id("n"), &value("13"), &pattern),
        Ok(true)
    ));
    assert_eq!(canvas, before);
}

/// `CNV-364`: for an entry of a list the estimate goes into a field that can hold it, or into a new one.
#[test]
fn cnv364_the_estimate_of_an_entry_goes_into_a_field() {
    let mut records = crate::lists::list();
    crate::lists::fill(&mut records, &[("Entry", "todo")]);
    let record = records.records()[0].id.clone();
    records.estimate = None;
    let board = object("l", Object::Records(records), [0.0, 0.0, 600.0, 400.0]);
    let mut canvas = drawing([board]);
    let subject = PokerSubject::new("Entry").at(id("l"), Some(record.clone()));
    let fields: Vec<_> = estimate_fields(&canvas, &subject, &value("5"))
        .iter()
        .map(|f| (f.id.clone(), f.kind.clone()))
        .collect();
    assert!(
        fields
            .iter()
            .all(|(_, kind)| !matches!(kind, FieldKind::Date | FieldKind::Check))
    );
    assert!(
        fields.iter().any(|(own, _)| *own == id("size")),
        "a number fits into the field for numbers: {fields:?}"
    );
    let old = list_of(&canvas).fields().len();
    assert!(set_estimate_field(&mut canvas, &subject, &value("5"), None, "Points").unwrap());
    let list = list_of(&canvas);
    assert_eq!(list.fields().len(), old + 1);
    let new = list
        .fields()
        .iter()
        .find(|f| f.name == "Points")
        .unwrap()
        .id
        .clone();
    let stored = list.record(&record).unwrap().values.get(&new).cloned();
    assert!(
        matches!(stored, Some(RecordValue::Number(n)) if n == 5.0),
        "{stored:?}"
    );
    assert!(set_estimate_field(&mut canvas, &subject, &value("8"), Some(&new), "Points").unwrap());
    let list = list_of(&canvas);
    assert_eq!(list.fields().len(), old + 1);
    let stored = list.record(&record).unwrap().values.get(&new).cloned();
    assert!(
        matches!(stored, Some(RecordValue::Number(n)) if n == 8.0),
        "{stored:?}"
    );
}

fn list_of(canvas: &Canvas) -> &rune_kit_extended::model::canvas::Records {
    match &canvas.get(&id("l")).unwrap().form {
        Form::Object(object) => match &**object {
            Object::Records(records) => records,
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

/// `CNV-365`: the last 200 rounds stay, with the estimate that was agreed on last.
#[test]
fn cnv365_the_last_200_rounds_stay() {
    let me = id("ada");
    let mut own = Poker::new();
    for n in 0..202 {
        let deck = PokerSet::Fibonacci.deck();
        own.begin(&me, PokerSubject::new(&format!("Task {n}")), deck)
            .unwrap();
        own.choose(&me, Some(value("5"))).unwrap();
        own.reveal(&me);
        own.settle(&me, value("3")).unwrap();
        own.settle(&me, value("8")).unwrap();
    }
    own.close(&me).unwrap();
    // Rounds 0 and 1 went away.
    assert_eq!(own.past().len(), 200);
    assert!(own.past().iter().all(|r| r.estimate() == Some(&value("8"))));
    let has = |title: &str| own.past().iter().any(|r| r.subject().title == title);
    assert!(has("Task 2") && has("Task 201") && !has("Task 1"));
}

/// `CNV-365`: a round whose cards were never shown is not remembered.
#[test]
fn cnv365_a_round_without_shown_cards_is_forgotten() {
    let me = id("ada");
    let mut own = Poker::new();
    own.begin(&me, PokerSubject::new("Task"), PokerSet::Shirts.deck())
        .unwrap();
    own.choose(&me, Some(value("M"))).unwrap();
    own.close(&me).unwrap();
    assert!(own.past().is_empty() && own.round().is_none());
}

/// `CNV-366`: who was away while the cards were shown still shows their own.
#[test]
fn cnv366_who_was_away_shows_the_own_card_later() {
    let mut table = three(["3", "5", "8"], PokerSet::Fibonacci.deck());
    // Cleo does not get what follows.
    let (_, mut cleo) = table.all.pop().unwrap();
    table.reveal("ada");
    let whole = table.of("ada").whole();
    let answer = cleo
        .catch_up(&whole, &id("cleo"))
        .unwrap()
        .expect("the own card");
    assert!(matches!(&answer, PokerChange::Showed { card, .. } if *card == value("8")));
    table
        .of("ada")
        .apply(&answer, &id("cleo"), &id("ada"))
        .unwrap();
    assert_eq!(table.of("ada").round().unwrap().cards().count(), 3);
    assert_eq!(cleo.round().unwrap().cards().count(), 3);
}

/// `CNV-367`: what nobody can have done is refused and changes nothing.
#[test]
fn cnv367_false_changes_are_refused() {
    let mut table = three(["3", "5", "8"], PokerSet::Fibonacci.deck());
    let round = table.of("ada").round().unwrap().id().clone();
    let before = table.of("ada").clone();
    let mut refused = |change: &PokerChange| {
        let own = table.of("ada");
        let answer = own.apply(change, &id("ben"), &id("ada"));
        assert!(answer.is_err(), "{change:?}");
        assert!(*own == before, "{change:?}");
    };
    // A card while all are hidden.
    refused(&PokerChange::Showed {
        round: round.clone(),
        card: value("5"),
    });
    // A round in the name of somebody else.
    let mut other = Poker::new();
    let began = other.begin(&id("cleo"), PokerSubject::new("x"), PokerSet::Shirts.deck());
    refused(&began.unwrap());
    table.reveal("ada");
    let before = table.of("ada").clone();
    let own = table.of("ada");
    // An estimate that the deck does not have.
    let settled = PokerChange::Settled {
        round,
        card: value("4711"),
        step: 1,
    };
    assert!(own.apply(&settled, &id("ben"), &id("ada")).is_err());
    assert!(*own == before);
}

/// `CNV-367`: titles of 500 bytes and 500 people.
#[test]
fn cnv367_a_round_has_limits() {
    let me = id("p0");
    let mut own = Poker::new();
    let long = PokerSubject::new(&"x".repeat(500));
    assert_eq!(long.title.len(), 500);
    let mut longer = long.clone();
    longer.title.push('x');
    assert!(
        own.begin(&me, longer.clone(), PokerSet::Shirts.deck())
            .is_err()
    );
    let began = own.begin(&me, long, PokerSet::Shirts.deck()).unwrap();
    let PokerChange::Began { round, deck, .. } = began else {
        panic!("a round begins");
    };
    let mut other = Poker::new();
    let change = PokerChange::Began {
        round: round.clone(),
        deck,
        subject: longer,
    };
    assert!(other.apply(&change, &me, &id("me")).is_err());
    assert!(other.round().is_none());
    let chose = |step| PokerChange::Chose {
        round: round.clone(),
        ready: true,
        step,
    };
    // Who began is one of the 500, whether the others count that person or not.
    own.choose(&me, Some(value("M"))).unwrap();
    for n in 1..500 {
        own.apply(&chose(1), &id(&format!("p{n}")), &me).unwrap();
    }
    assert_eq!(own.round().unwrap().chosen().count(), 500);
    assert!(own.apply(&chose(1), &id("more"), &me).is_err());
    assert_eq!(own.round().unwrap().chosen().count(), 500);
}

/// `CNV-367`: each change is the same after its way as text, and broken or too long texts are refused.
#[test]
fn cnv367_changes_are_the_same_after_their_way_as_text() {
    let mut table = three(["3", "5", "8"], PokerSet::Fibonacci.deck());
    table.reveal("ada");
    let settled = table.of("ada").settle(&id("ada"), value("5")).unwrap();
    table.send("ada", settled);
    let whole = table.of("ada").whole();
    let closed = table.of("ada").close(&id("ada")).unwrap();
    let all = table.sent.iter().map(|(_, c)| c).chain([&whole, &closed]);
    for change in all {
        assert_eq!(read_poker(&write_poker(change)).unwrap(), *change);
    }
    assert!(read_poker("no such thing").is_err());
    let padded = format!("{}{}", write_poker(&closed), " ".repeat(16_000_001));
    assert!(read_poker(&padded).is_err());
}

/// `CNV-364`: a locked list stays as it is.
#[test]
fn cnv364_a_locked_list_gets_no_estimate() {
    let mut records = crate::lists::list();
    crate::lists::fill(&mut records, &[("Entry", "todo")]);
    let record = records.records()[0].id.clone();
    let mut board = object("l", Object::Records(records), [0.0, 0.0, 600.0, 400.0]);
    board.locked = true;
    let mut canvas = drawing([board]);
    let before = canvas.clone();
    let subject = PokerSubject::new("Entry").at(id("l"), Some(record));
    for field in [None, Some(&id("size"))] {
        let done = set_estimate_field(&mut canvas, &subject, &value("5"), field, "Points");
        assert!(!matches!(done, Ok(true)));
        assert_eq!(canvas, before);
    }
}
