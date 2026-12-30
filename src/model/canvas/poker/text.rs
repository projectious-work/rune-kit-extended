//! Changes of planning poker as text, for the way to the others.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use super::{
    Pick, PokerCard, PokerChange, PokerDeck, PokerRound, PokerSubject, PokerTable, RoundId, Settled,
};
use crate::model::base::{Id, ModelError};
use crate::model::canvas::exchange::parse;

/// The most bytes of a change that is read. All rounds with all their people take less.
const BYTES: usize = 16_000_000;

/// Writes a change as text, in JSON. [`read_poker`] gives the same change again.
pub fn write_poker(change: &PokerChange) -> String {
    let mut value = match change {
        PokerChange::Began { subject, deck, .. } => json!({
            "do": "began", "subject": subject_out(subject), "deck": deck_out(deck),
        }),
        PokerChange::Chose { step, ready, .. } => {
            json!({ "do": "chose", "step": step, "ready": ready })
        }
        PokerChange::Revealed { .. } => json!({ "do": "revealed" }),
        PokerChange::Showed { card, .. } => json!({ "do": "showed", "card": card_out(card) }),
        PokerChange::Settled { step, card, .. } => {
            json!({ "do": "settled", "step": step, "card": card_out(card) })
        }
        PokerChange::Closed { .. } => json!({ "do": "closed" }),
        PokerChange::Whole(table) => json!({
            "do": "whole",
            "last": table.last.as_ref().map(id_out),
            "now": table.now.as_ref().map(round_out),
            "past": table.past.iter().map(round_out).collect::<Vec<_>>(),
        }),
    };
    if let Some(round) = round_of(change) {
        value["round"] = id_out(round);
    }
    value.to_string()
}

/// Reads a change that [`write_poker`] wrote. `Poker::apply` then checks what it says.
///
/// # Errors
///
/// A text that is no change, or longer than 16 million bytes.
pub fn read_poker(text: &str) -> Result<PokerChange, ModelError> {
    if text.len() > BYTES {
        return Err(super::full());
    }
    change_in(&parse(text)?).ok_or(ModelError::InvalidDomain)
}

fn round_of(change: &PokerChange) -> Option<&RoundId> {
    match change {
        PokerChange::Began { round, .. }
        | PokerChange::Chose { round, .. }
        | PokerChange::Revealed { round }
        | PokerChange::Showed { round, .. }
        | PokerChange::Settled { round, .. }
        | PokerChange::Closed { round } => Some(round),
        PokerChange::Whole(_) => None,
    }
}

fn change_in(value: &Value) -> Option<PokerChange> {
    let round = || id_in(&value["round"]);
    Some(match value["do"].as_str()? {
        "began" => PokerChange::Began {
            round: round()?,
            subject: subject_in(&value["subject"])?,
            deck: deck_in(&value["deck"])?,
        },
        "chose" => PokerChange::Chose {
            round: round()?,
            step: step_in(value)?,
            ready: value["ready"].as_bool()?,
        },
        "revealed" => PokerChange::Revealed { round: round()? },
        "showed" => PokerChange::Showed {
            round: round()?,
            card: card_in(&value["card"])?,
        },
        "settled" => PokerChange::Settled {
            round: round()?,
            step: step_in(value)?,
            card: card_in(&value["card"])?,
        },
        "closed" => PokerChange::Closed { round: round()? },
        "whole" => PokerChange::Whole(Box::new(PokerTable {
            last: some(&value["last"], id_in)?,
            now: some(&value["now"], round_in)?,
            past: value["past"]
                .as_array()?
                .iter()
                .map(round_in)
                .collect::<Option<_>>()?,
        })),
        _ => return None,
    })
}

/// What may be missing: `Some(None)` where it is, and `None` where it is wrong.
#[allow(clippy::option_option, reason = "missing and wrong are not the same")]
fn some<T>(value: &Value, read: impl Fn(&Value) -> Option<T>) -> Option<Option<T>> {
    if value.is_null() {
        Some(None)
    } else {
        read(value).map(Some)
    }
}

fn step_in(value: &Value) -> Option<u32> {
    u32::try_from(value["step"].as_u64()?).ok()
}

fn text_in(value: &Value) -> Option<Id> {
    value.as_str().map(Id::new)
}

fn id_out(id: &RoundId) -> Value {
    json!([id.number, id.by.as_str()])
}

fn id_in(value: &Value) -> Option<RoundId> {
    Some(RoundId {
        number: value[0].as_u64()?,
        by: text_in(&value[1])?,
    })
}

/// An estimate is a text, the two other cards are numbers.
fn card_out(card: &PokerCard) -> Value {
    match card {
        PokerCard::Value(text) => json!(text),
        PokerCard::Unsure => json!(0),
        PokerCard::Pause => json!(1),
    }
}

fn card_in(value: &Value) -> Option<PokerCard> {
    match (value.as_str(), value.as_u64()) {
        (Some(text), _) => Some(PokerCard::Value(text.to_owned())),
        (_, Some(0)) => Some(PokerCard::Unsure),
        (_, Some(1)) => Some(PokerCard::Pause),
        _ => None,
    }
}

fn deck_out(deck: &PokerDeck) -> Value {
    deck.estimates().iter().map(card_out).collect()
}

fn deck_in(value: &Value) -> Option<PokerDeck> {
    let names: Option<Vec<&str>> = value.as_array()?.iter().map(Value::as_str).collect();
    PokerDeck::new(names?).ok()
}

fn subject_out(subject: &PokerSubject) -> Value {
    json!({
        "title": subject.title,
        "element": subject.element.as_ref().map(Id::as_str),
        "record": subject.record.as_ref().map(Id::as_str),
    })
}

fn subject_in(value: &Value) -> Option<PokerSubject> {
    Some(PokerSubject {
        title: value["title"].as_str()?.to_owned(),
        element: some(&value["element"], text_in)?,
        record: some(&value["record"], text_in)?,
    })
}

fn round_out(round: &PokerRound) -> Value {
    let pick = |(id, pick): (&Id, &Pick)| {
        let card = pick.card.as_ref().map(card_out);
        let value = json!([pick.step, pick.ready, card]);
        (id.as_str().to_owned(), value)
    };
    let picks: Map<String, Value> = round.picks.iter().map(pick).collect();
    let settled = round.settled.as_ref();
    let settled = settled.map(|s| json!([s.step, s.by.as_str(), card_out(&s.card)]));
    json!({
        "id": id_out(&round.id),
        "subject": subject_out(&round.subject),
        "deck": deck_out(&round.deck),
        "picks": picks,
        "revealed": round.revealed,
        "settled": settled,
    })
}

fn round_in(value: &Value) -> Option<PokerRound> {
    let picks = value["picks"].as_object()?.iter().map(|(id, pick)| {
        let pick = Pick {
            step: u32::try_from(pick[0].as_u64()?).ok()?,
            ready: pick[1].as_bool()?,
            card: some(&pick[2], card_in)?,
        };
        Some((Id::new(id.as_str()), pick))
    });
    let settled = |value: &Value| {
        Some(Settled {
            step: u32::try_from(value[0].as_u64()?).ok()?,
            by: text_in(&value[1])?,
            card: card_in(&value[2])?,
        })
    };
    Some(PokerRound {
        id: id_in(&value["id"])?,
        subject: subject_in(&value["subject"])?,
        deck: deck_in(&value["deck"])?,
        picks: picks.collect::<Option<BTreeMap<_, _>>>()?,
        revealed: value["revealed"].as_bool()?,
        settled: some(&value["settled"], settled)?,
    })
}
