//! The cards of planning poker.

use std::collections::HashSet;

use crate::model::base::ModelError;

/// The most cards of a deck, without the two that are in each.
const CARDS: usize = 30;
/// The most bytes on a card.
const LETTERS: usize = 32;

/// A card.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum PokerCard {
    /// An estimate, such as `5` or `XL`.
    Value(String),
    /// The person cannot tell.
    Unsure,
    /// The person needs a pause.
    Pause,
}

impl PokerCard {
    /// The number on the card, if it has one. A half may be written as ½, and the places of a number
    /// after a point or a comma.
    pub fn number(&self) -> Option<f64> {
        let PokerCard::Value(text) = self else {
            return None;
        };
        if text == "½" {
            return Some(0.5);
        }
        // Words such as `inf` and `nan` are numbers for Rust, but not for people.
        let digits = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '-');
        let plain = text.chars().all(digits).then(|| text.replace(',', "."));
        plain?
            .parse()
            .ok()
            .filter(|number: &f64| number.is_finite())
    }
}

/// The usual decks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PokerSet {
    /// Each number is the sum of the two before: 0, 1, 2, 3, 5 up to 89.
    #[default]
    Fibonacci,
    /// The same with ½, and round numbers for large things: 0, ½, 1, 2, 3, 5, 8, 13, 20, 40, 100.
    Rounded,
    /// XS, S, M, L, XL and XXL.
    Shirts,
    /// 0, 1, 2, 4 up to 64.
    Doubled,
}

impl PokerSet {
    /// All of them.
    pub const ALL: [PokerSet; 4] = [
        PokerSet::Fibonacci,
        PokerSet::Rounded,
        PokerSet::Shirts,
        PokerSet::Doubled,
    ];

    /// The deck.
    pub fn deck(self) -> PokerDeck {
        let names: &[&str] = match self {
            PokerSet::Fibonacci => &["0", "1", "2", "3", "5", "8", "13", "21", "34", "55", "89"],
            PokerSet::Rounded => &["0", "½", "1", "2", "3", "5", "8", "13", "20", "40", "100"],
            PokerSet::Shirts => &["XS", "S", "M", "L", "XL", "XXL"],
            PokerSet::Doubled => &["0", "1", "2", "4", "8", "16", "32", "64"],
        };
        PokerDeck::of(names.iter().map(|name| (*name).to_owned()))
    }
}

/// The cards to choose from: estimates in their order, then "I cannot tell" and "I need a pause".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PokerDeck {
    cards: Vec<PokerCard>,
}

impl PokerDeck {
    /// A deck with these estimates.
    ///
    /// # Errors
    ///
    /// Fewer than two or more than 30 cards, one without a text or with more than 32 bytes, and two that
    /// are the same.
    pub fn new<T: Into<String>>(
        estimates: impl IntoIterator<Item = T>,
    ) -> Result<PokerDeck, ModelError> {
        let most = estimates.into_iter().take(CARDS + 1);
        let names: Vec<String> = most.map(Into::into).collect();
        if names.len() > CARDS || names.iter().any(|name| name.len() > LETTERS) {
            return Err(super::full());
        }
        let different: HashSet<&String> = names.iter().collect();
        let empty = names.iter().any(|name| name.trim().is_empty());
        if names.len() < 2 || different.len() < names.len() || empty {
            return Err(ModelError::InvalidDomain);
        }
        Ok(PokerDeck::of(names))
    }

    /// Reads a deck as somebody types it: `1, 2, 4` or `S M L`. What stands there twice counts once.
    ///
    /// # Errors
    ///
    /// As for [`PokerDeck::new`].
    pub fn read(text: &str) -> Result<PokerDeck, ModelError> {
        let text = text.trim();
        // With spaces between the cards, a comma can be that of a number.
        let spaced = text.contains(char::is_whitespace);
        let ends = |c: char| matches!(c, ',' | ';');
        let mut known = HashSet::new();
        let parts = text.split(|c: char| if spaced { c.is_whitespace() } else { ends(c) });
        let parts = parts.map(|part| part.trim_matches(ends));
        let names = parts.filter(|part| !part.is_empty() && known.insert(*part));
        PokerDeck::new(names)
    }

    fn of(names: impl IntoIterator<Item = String>) -> PokerDeck {
        let values = names.into_iter().map(PokerCard::Value);
        PokerDeck {
            cards: values
                .chain([PokerCard::Unsure, PokerCard::Pause])
                .collect(),
        }
    }

    /// All cards.
    pub fn cards(&self) -> &[PokerCard] {
        &self.cards
    }

    /// The cards with an estimate.
    pub fn estimates(&self) -> &[PokerCard] {
        &self.cards[..self.cards.len().saturating_sub(2)]
    }

    /// The card with this estimate.
    pub fn card(&self, name: &str) -> Option<&PokerCard> {
        let is = |card: &&PokerCard| matches!(card, PokerCard::Value(text) if text == name);
        self.estimates().iter().find(is)
    }

    /// Whether this card is in the deck.
    pub fn has(&self, card: &PokerCard) -> bool {
        self.cards.contains(card)
    }

    /// Whether each estimate is a number.
    pub fn is_numeric(&self) -> bool {
        self.estimates().iter().all(|card| card.number().is_some())
    }
}
