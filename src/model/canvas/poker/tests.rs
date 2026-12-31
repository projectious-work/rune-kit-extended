//! Tests of planning poker without a view.
#![allow(clippy::unwrap_used)]

use super::*;
use crate::model::canvas::{
    Canvas, Card, Element, FieldKind, Form, Note, Object, RecordField, RecordValue, Records, Tag,
};

fn value(name: &str) -> PokerCard {
    PokerCard::Value(name.into())
}

/// People who send each other what they do.
struct Group(Vec<(Id, Poker)>);

impl Group {
    fn of(names: &[&str]) -> Group {
        Group(
            names
                .iter()
                .map(|name| (Id::new(*name), Poker::new()))
                .collect(),
        )
    }

    /// Somebody does something, and all others get it, with the answers.
    fn does<C: IntoIterator<Item = PokerChange>>(
        &mut self,
        at: usize,
        f: impl FnOnce(&mut Poker, &Id) -> C,
    ) {
        let me = self.0[at].0.clone();
        let changes = f(&mut self.0[at].1, &me);
        let mut open: Vec<(Id, PokerChange)> =
            changes.into_iter().map(|c| (me.clone(), c)).collect();
        while !open.is_empty() {
            let (from, change) = open.remove(0);
            for (own, poker) in &mut self.0 {
                if *own != from {
                    let answer = poker.apply(&change, &from, own).unwrap();
                    open.extend(answer.map(|answer| (own.clone(), answer)));
                }
            }
        }
        assert!(self.0.windows(2).all(|two| two[0].1 == two[1].1));
    }

    fn begin(&mut self, title: &str) {
        let deck = PokerSet::Fibonacci.deck();
        self.does(0, |poker, me| {
            poker.begin(me, PokerSubject::new(title), deck)
        });
    }

    fn choose(&mut self, cards: &[&str]) {
        for (at, card) in cards.iter().enumerate() {
            self.does(at, |poker, me| poker.choose(me, Some(value(card))));
        }
    }

    fn round(&self) -> &PokerRound {
        self.0[0].1.round().unwrap()
    }
}

#[test]
fn cnv360_decks_hold_their_cards_with_two_for_no_estimate() {
    for set in PokerSet::ALL {
        let deck = set.deck();
        assert_eq!(deck, PokerDeck::new(names(&deck)).unwrap());
        assert_eq!(
            deck.cards()[deck.estimates().len()..],
            [PokerCard::Unsure, PokerCard::Pause]
        );
        assert_eq!(deck.is_numeric(), set != PokerSet::Shirts);
    }
    assert_eq!(
        names(&PokerDeck::read("1, 2, 2, 4").unwrap()),
        ["1", "2", "4"]
    );
    assert_eq!(
        names(&PokerDeck::read("0,5 1 2").unwrap()),
        ["0,5", "1", "2"]
    );
    assert_eq!(
        names(&PokerDeck::read(" S;M;very large ").unwrap()),
        ["S;M;very", "large"]
    );
    assert_eq!(value("0,5").number(), Some(0.5));
    assert_eq!(value("½").number(), Some(0.5));
    assert_eq!(value("inf").number(), None);
    assert!(PokerDeck::read("1").is_err());
    assert!(PokerDeck::new(["1", "1"]).is_err());
    assert!(PokerDeck::new(["1", " "]).is_err());
    assert!(PokerDeck::new((0..31).map(|n| n.to_string())).is_err());
    assert!(PokerDeck::new(["1".to_owned(), "a".repeat(33)]).is_err());
}

fn names(deck: &PokerDeck) -> Vec<&str> {
    let text = deck.estimates().iter().filter_map(|card| match card {
        PokerCard::Value(text) => Some(text.as_str()),
        _ => None,
    });
    text.collect()
}

#[test]
fn cnv361_nothing_that_is_sent_tells_a_card_before_all_are_shown() {
    let (ann, ben) = (Id::new("ann"), Id::new("ben"));
    let mut poker = Poker::new();
    let deck = PokerDeck::new(["secret", "other"]).unwrap();
    poker.begin(&ann, PokerSubject::new("A"), deck).unwrap();
    let chose = poker.choose(&ann, Some(value("secret"))).unwrap();
    assert!(!write_poker(&chose).contains("secret"));
    // Another card is nobody's business.
    assert_eq!(poker.choose(&ann, Some(value("other"))), None);
    assert_eq!(poker.choose(&ann, Some(value("none of them"))), None);
    assert_eq!(poker.hand(), Some(&value("other")));
    let PokerChange::Whole(table) = poker.whole() else {
        unreachable!()
    };
    assert_eq!(table.now.as_ref().unwrap().cards().count(), 0);
    assert!(table.now.unwrap().has_chosen(&ann));
    // Taken back, there is nothing to show.
    assert!(poker.choose(&ann, None).is_some());
    assert!(poker.reveal(&ann).is_empty());
    poker.choose(&ann, Some(value("secret")));
    let id = poker.round().unwrap().id().clone();
    let answer = poker.apply(&PokerChange::Revealed { round: id.clone() }, &ben, &ann);
    let card = value("secret");
    assert_eq!(answer, Ok(Some(PokerChange::Showed { round: id, card })));
    // Whoever saw the cards of others does not choose any more.
    assert_eq!(poker.choose(&ann, Some(value("other"))), None);
}

#[test]
fn cnv362_what_comes_twice_or_too_late_does_nothing() {
    let (ann, ben) = (Id::new("ann"), Id::new("ben"));
    let deck = PokerSet::Fibonacci.deck();
    let mut hers = Poker::new();
    let mut sent = vec![
        hers.begin(&ann, PokerSubject::new("A"), deck.clone())
            .unwrap(),
    ];
    sent.extend(hers.choose(&ann, Some(value("5"))));
    sent.extend(hers.choose(&ann, None));
    sent.extend(hers.choose(&ann, Some(value("8"))));
    sent.extend(hers.reveal(&ann));
    sent.extend(hers.settle(&ann, value("8")));
    let mut his = Poker::new();
    for change in sent.iter().flat_map(|change| [change, change]).chain(&sent) {
        assert_eq!(his.apply(change, &ann, &ben), Ok(None));
    }
    assert_eq!(hers, his);
    // Two begin at the same time: both go on with the same round.
    let one = hers
        .begin(&ann, PokerSubject::new("Hers"), deck.clone())
        .unwrap();
    let two = his.begin(&ben, PokerSubject::new("His"), deck).unwrap();
    hers.apply(&two, &ben, &ann).unwrap();
    his.apply(&one, &ann, &ben).unwrap();
    assert_eq!(hers, his);
    assert_eq!(hers.round().unwrap().subject().title, "His");
    // An end that arrives first stays the end.
    let begun = hers
        .begin(&ann, PokerSubject::new("Short"), PokerSet::Shirts.deck())
        .unwrap();
    let closed = hers.close(&ann).unwrap();
    his.apply(&closed, &ann, &ben).unwrap();
    his.apply(&begun, &ann, &ben).unwrap();
    assert_eq!(his.round(), None);
    assert_eq!(hers, his);
}

#[test]
fn cnv363_shown_cards_are_counted_with_their_middle_and_their_ends() {
    let mut group = Group::of(&["ann", "ben", "cleo", "dan", "eve"]);
    group.begin("Search");
    group.choose(&["3", "5", "13", "5"]);
    group.does(4, |poker, me| poker.choose(me, Some(PokerCard::Unsure)));
    group.does(2, Poker::reveal);
    let summary = group.round().summary();
    let counts: Vec<_> = summary
        .counts
        .iter()
        .map(|(card, who)| (card.clone(), who.len()))
        .collect();
    let expected = [("3", 1), ("5", 2), ("13", 1)].map(|(name, count)| (value(name), count));
    assert_eq!(counts[..3], expected);
    assert_eq!(counts[3], (PokerCard::Unsure, 1));
    assert_eq!(
        (summary.median, summary.middle),
        (Some(5.0), Some(value("5")))
    );
    assert_eq!(summary.ends, Some([value("3"), value("13")]));
    assert!(!summary.agreed);
    // Between two cards the larger one of equal distance.
    group.does(0, Poker::again);
    assert_eq!(group.round().subject().title, "Search");
    assert_eq!(group.round().chosen().count(), 0);
    group.choose(&["1", "3"]);
    group.does(0, Poker::reveal);
    let summary = group.round().summary();
    assert_eq!(
        (summary.median, summary.middle),
        (Some(2.0), Some(value("2")))
    );
    group.does(0, Poker::again);
    group.choose(&["8", "8"]);
    group.does(0, Poker::reveal);
    assert!(group.round().summary().agreed);
    // Sizes have a middle by their order, but no number.
    group.does(0, |poker, me| {
        poker.begin(me, PokerSubject::new("T"), PokerSet::Shirts.deck())
    });
    group.choose(&["S", "XL", "M"]);
    group.does(0, Poker::reveal);
    let summary = group.round().summary();
    assert_eq!((summary.median, summary.middle), (None, Some(value("M"))));
}

fn holding(object: Object) -> (Canvas, PokerSubject) {
    let mut canvas = Canvas::new();
    let id = Id::new("a");
    let form = Form::Object(Box::new(object));
    canvas
        .add(Element::new(id.clone(), form, [0.0, 0.0, 200.0, 200.0]))
        .unwrap();
    (canvas, PokerSubject::new("A").at(id, None))
}

#[test]
fn cnv364_an_estimate_becomes_the_only_tag_of_its_kind_or_a_field() {
    let mut note = Note::new("A");
    note.tags = vec![Tag::named("web")];
    let card = Card {
        tags: note.tags.clone(),
        ..Card::default()
    };
    for object in [Object::Note(note), Object::Card(card)] {
        let (mut canvas, subject) = holding(object);
        let id = subject.element.unwrap();
        let mut put =
            |name: &str| set_estimate(&mut canvas, &id, &value(name), "Estimate: {value}");
        assert_eq!(put("5"), Ok(true));
        assert_eq!(put("5"), Ok(false));
        assert_eq!(put("8"), Ok(true));
        let tags = match &canvas.get(&id).unwrap().form {
            Form::Object(object) => match &**object {
                Object::Note(note) => note.tags.clone(),
                Object::Card(card) => card.tags.clone(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let names: Vec<_> = tags.iter().map(|tag| tag.name.as_str()).collect();
        assert_eq!(names, ["web", "Estimate: 8"]);
        assert!(set_estimate(&mut canvas, &id, &PokerCard::Pause, "{value}").is_err());
        canvas.change(std::slice::from_ref(&id), |element| element.locked = true);
        assert!(set_estimate(&mut canvas, &id, &value("5"), "Estimate: {value}").is_err());
    }
}

#[test]
fn cnv364_an_estimate_goes_into_a_field_of_a_list() {
    let fields = vec![
        RecordField::new("name", "Name", FieldKind::Text),
        RecordField::new("points", "Points", FieldKind::Number),
        RecordField::new("note", "Note", FieldKind::Text),
    ];
    let mut list = Records::new("L", fields).unwrap();
    let record = list.add("Search", None).unwrap();
    let (mut canvas, mut subject) = holding(Object::Records(list));
    subject.record = Some(record.clone());
    let of = |canvas: &Canvas, card: &str| -> Vec<String> {
        let fields = estimate_fields(canvas, &subject, &value(card));
        fields.iter().map(|field| field.name.clone()).collect()
    };
    assert_eq!(of(&canvas, "5"), ["Points"]);
    assert_eq!(of(&canvas, "XL"), ["Note"]);
    let points = Id::new("points");
    let mut put = |field: Option<&Id>, card: &str| {
        set_estimate_field(&mut canvas, &subject, &value(card), field, "Estimate")
    };
    assert_eq!(put(Some(&points), "½"), Ok(true));
    assert_eq!(put(Some(&points), "½"), Ok(false));
    assert!(put(Some(&points), "XL").is_err());
    assert!(put(Some(&Id::new("no")), "5").is_err());
    assert_eq!(put(None, "8"), Ok(true));
    let Form::Object(object) = &canvas.get(&Id::new("a")).unwrap().form else {
        unreachable!()
    };
    let Object::Records(list) = &**object else {
        unreachable!()
    };
    let values = &list.record(&record).unwrap().values;
    assert_eq!(values[&points], RecordValue::Number(0.5));
    let new = list.fields().last().unwrap();
    assert_eq!(
        (new.name.as_str(), &values[&new.id]),
        ("Estimate", &RecordValue::Number(8.0))
    );
    // The list sums the new field up, and offers it first from now on.
    assert_eq!(list.estimate.as_ref(), Some(&new.id));
    assert_eq!(of(&canvas, "5"), ["Estimate", "Points"]);
}

#[test]
fn cnv365_rounds_with_cards_are_remembered_up_to_a_limit() {
    let mut group = Group::of(&["ann", "ben"]);
    group.begin("Nobody chose");
    for number in 0..PAST + 5 {
        group.begin(&number.to_string());
        group.choose(&["3"]);
        group.does(1, Poker::reveal);
    }
    group.does(0, |poker, me| poker.settle(me, value("3")));
    assert_eq!(group.round().estimate(), Some(&value("3")));
    // A later word counts, also of somebody else.
    group.does(1, |poker, me| poker.settle(me, value("5")));
    group.does(0, Poker::close);
    let past = group.0[1].1.past();
    assert_eq!(past.len(), PAST);
    assert_eq!(past[0].subject().title, "5");
    assert_eq!(past.last().unwrap().estimate(), Some(&value("5")));
}

#[test]
fn cnv366_who_comes_later_learns_all_but_the_hidden_cards() {
    let mut group = Group::of(&["ann", "ben"]);
    group.begin("A");
    group.choose(&["3", "5"]);
    group.does(0, Poker::reveal);
    group.begin("B");
    group.choose(&["8"]);
    let cleo = Id::new("cleo");
    let mut late = Poker::new();
    let whole = read_poker(&write_poker(&group.0[0].1.whole())).unwrap();
    late.catch_up(&whole, &cleo).unwrap();
    assert_eq!(late, group.0[0].1);
    late.choose(&cleo, Some(value("13")));
    // Who was away while the cards were shown still shows their own.
    group.does(0, Poker::reveal);
    let whole = group.0[0].1.whole();
    let answer = late.catch_up(&whole, &cleo).unwrap().unwrap();
    for (own, poker) in &mut group.0 {
        poker.apply(&answer, &cleo, own).unwrap();
    }
    assert_eq!(late.round().unwrap().cards().count(), 2);
    assert_eq!(late.round().unwrap().summary(), group.round().summary());
    group.does(0, Poker::close);
    late.catch_up(&group.0[0].1.whole(), &cleo).unwrap();
    assert_eq!(late.round(), None);
    assert_eq!(late.past().len(), 2);
}

#[test]
fn cnv367_what_nobody_can_have_done_is_refused_and_changes_nothing() {
    let (ann, ben) = (Id::new("ann"), Id::new("ben"));
    let mut poker = Poker::new();
    let deck = PokerSet::Fibonacci.deck();
    poker
        .begin(&ann, PokerSubject::new("A"), deck.clone())
        .unwrap();
    let round = poker.round().unwrap().id().clone();
    let later = |number, by: &Id| RoundId {
        number,
        by: by.clone(),
    };
    let subject = PokerSubject::new("B");
    let began = |round, subject: &PokerSubject| PokerChange::Began {
        round,
        subject: subject.clone(),
        deck: deck.clone(),
    };
    let long = PokerSubject {
        title: "a".repeat(501),
        ..subject.clone()
    };
    let foreign = value("no such card");
    let before = poker.clone();
    for change in [
        began(later(2, &ann), &subject),
        began(later(0, &ben), &subject),
        began(later(u64::MAX, &ben), &subject),
        began(later(2, &ben), &long),
        PokerChange::Showed {
            round: round.clone(),
            card: foreign.clone(),
        },
        PokerChange::Settled {
            round: round.clone(),
            step: 1,
            card: foreign,
        },
    ] {
        assert!(poker.apply(&change, &ben, &ann).is_err(), "{change:?}");
        assert_eq!(poker, before);
    }
    // More people than there can be.
    for at in 0..PEOPLE {
        let change = PokerChange::Chose {
            round: round.clone(),
            step: 1,
            ready: true,
        };
        poker
            .apply(&change, &Id::new(at.to_string()), &ann)
            .unwrap();
    }
    let change = PokerChange::Chose {
        round: round.clone(),
        step: 1,
        ready: true,
    };
    assert!(poker.apply(&change, &ben, &ann).is_err());
    // A state that tells a hidden card.
    let mut table = PokerTable {
        last: Some(round.clone()),
        now: poker.table.now.clone(),
        past: vec![],
    };
    table
        .now
        .as_mut()
        .unwrap()
        .picks
        .values_mut()
        .for_each(|pick| pick.card = Some(value("5")));
    assert!(
        poker
            .catch_up(&PokerChange::Whole(Box::new(table)), &ann)
            .is_err()
    );
    for text in [
        "",
        "{}",
        "[1]",
        r#"{"do":"revealed"}"#,
        r#"{"do":"chose","round":[1,"a"],"step":-1}"#,
    ] {
        assert!(read_poker(text).is_err(), "{text}");
    }
}

#[test]
fn cnv367_each_change_is_the_same_after_its_way_as_text() {
    let ann = Id::new("ann");
    let mut poker = Poker::new();
    let subject =
        PokerSubject::new("  \n A \"b\" \n second line").at(Id::new("e"), Some(Id::new("r")));
    assert_eq!(subject.title, "A \"b\"");
    let mut all = vec![
        poker
            .begin(&ann, subject, PokerSet::Rounded.deck())
            .unwrap(),
    ];
    all.extend(poker.choose(&ann, Some(PokerCard::Pause)));
    all.extend(poker.reveal(&ann));
    all.extend(poker.settle(&ann, PokerCard::Unsure));
    all.push(poker.whole());
    all.extend(poker.close(&ann));
    all.push(poker.whole());
    assert_eq!(all.len(), 8);
    for change in all {
        assert_eq!(read_poker(&write_poker(&change)).as_ref(), Ok(&change));
    }
}

#[test]
fn cnv367_one_change_cannot_use_up_the_numbers_for_all() {
    let (ann, ben) = (Id::new("ann"), Id::new("ben"));
    let mut poker = Poker::new();
    let far = RoundId {
        number: LAST,
        by: ben.clone(),
    };
    let closed = PokerChange::Closed { round: far };
    assert!(poker.apply(&closed, &ben, &ann).is_err());
    let deck = PokerSet::Fibonacci.deck();
    let began = poker.begin(&ann, PokerSubject::new("A"), deck);
    assert!(began.is_ok());
    let round = poker.round().unwrap().id().clone();
    let chose = PokerChange::Chose {
        round: round.clone(),
        step: u32::MAX,
        ready: true,
    };
    assert!(poker.apply(&chose, &ben, &ann).is_err());
    // All that somebody knows does not come as something that they did.
    let whole = poker.whole();
    assert!(poker.apply(&whole, &ben, &ann).is_err());
    assert!(poker.catch_up(&whole, &ann).is_ok());
    assert!(
        poker
            .catch_up(&PokerChange::Closed { round }, &ann)
            .is_err()
    );
}

#[test]
fn cnv367_an_estimate_that_jumped_can_be_replaced() {
    let (ann, zed) = (Id::new("ann"), Id::new("zed"));
    let mut poker = Poker::new();
    let deck = PokerSet::Fibonacci.deck();
    let [low, high] = [0, 5].map(|at| deck.cards()[at].clone());
    poker.begin(&ann, PokerSubject::new("A"), deck).unwrap();
    let round = poker.round().unwrap().id().clone();
    let shown = PokerChange::Revealed {
        round: round.clone(),
    };
    poker.apply(&shown, &ann, &ann).unwrap();
    let jump = PokerChange::Settled {
        round,
        step: STEPS,
        card: high.clone(),
    };
    poker.apply(&jump, &zed, &ann).unwrap();
    assert_eq!(poker.round().unwrap().estimate(), Some(&high));
    assert!(poker.settle(&ann, low.clone()).is_some());
    assert_eq!(poker.round().unwrap().estimate(), Some(&low));
}
