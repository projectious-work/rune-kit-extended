//! What the shown cards of a round say.

use super::{PokerCard, PokerRound};
use crate::model::base::Id;

/// The shown cards of a round, counted.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PokerSummary {
    /// Each card that somebody showed, with who did, the smallest estimate first.
    pub counts: Vec<(PokerCard, Vec<Id>)>,
    /// The middle of the estimates, if all cards of the deck have numbers.
    pub median: Option<f64>,
    /// The card for the middle: the nearest one, and the larger one of two.
    pub middle: Option<PokerCard>,
    /// The smallest and the largest estimate, if they differ.
    pub ends: Option<[PokerCard; 2]>,
    /// Whether at least two people estimated, all of them the same, and nobody could not tell.
    pub agreed: bool,
}

impl PokerSummary {
    pub(super) fn of(round: &PokerRound) -> PokerSummary {
        let deck = round.deck();
        let mut order: Vec<&PokerCard> = deck.estimates().iter().collect();
        let numeric = deck.is_numeric();
        let number = |card: &PokerCard| card.number().unwrap_or_default();
        if numeric {
            order.sort_by(|a, b| number(a).total_cmp(&number(b)));
        }
        let all = order.iter().copied();
        let all = all.chain([&PokerCard::Unsure, &PokerCard::Pause]);
        let counts = all.filter_map(|card| {
            let who = round.cards().filter(|(_, own)| *own == card);
            let who: Vec<Id> = who.map(|(id, _)| id.clone()).collect();
            (!who.is_empty()).then(|| (card.clone(), who))
        });
        let counts: Vec<_> = counts.collect();
        // Each estimate as often as it was chosen, in order.
        let single: Vec<&PokerCard> = counts
            .iter()
            .filter(|(card, _)| matches!(card, PokerCard::Value(_)))
            .flat_map(|(card, who)| who.iter().map(move |_| card))
            .collect();
        let half = single.len() / 2;
        let upper = single.get(half).copied();
        let lower = single.get(single.len().saturating_sub(1) / 2).copied();
        let median = lower
            .zip(upper)
            .filter(|_| numeric)
            .map(|(low, high)| f64::midpoint(number(low), number(high)));
        let middle = match median {
            Some(median) => order.iter().copied().reduce(|best, card| {
                let far = |card| (number(card) - median).abs();
                if far(card) <= far(best) { card } else { best }
            }),
            None => upper,
        };
        let ends = single.first().zip(single.last());
        let ends = ends.filter(|(low, high)| low != high);
        let unsure = counts.iter().any(|(card, _)| *card == PokerCard::Unsure);
        PokerSummary {
            median,
            middle: middle.cloned(),
            agreed: single.len() > 1 && ends.is_none() && !unsure,
            ends: ends.map(|(low, high)| [low, high].map(|card| (*card).clone())),
            counts,
        }
    }
}
