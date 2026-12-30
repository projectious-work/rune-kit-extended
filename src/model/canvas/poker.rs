//! Planning poker: a group estimates something with hidden cards, and shows them together.
//!
//! What one does is a [`PokerChange`], which the host sends to the others and gives to their
//! [`Poker::apply`]. Which card somebody chose stays with them until the cards are shown: until then the
//! others learn only that they chose.

use std::collections::BTreeMap;

use crate::model::base::{Id, ModelError, PEOPLE};

mod deck;
mod estimate;
mod summary;
#[cfg(test)]
mod tests;
mod text;

pub use deck::{PokerCard, PokerDeck, PokerSet};
pub use estimate::{estimate_fields, set_estimate, set_estimate_field};
pub use summary::PokerSummary;
pub use text::{read_poker, write_poker};

/// The most rounds that are remembered.
const PAST: usize = 200;
/// The most bytes of the title of what is estimated.
const TITLE: usize = 500;
/// The most bytes of an identity that comes from others.
const NAME: usize = 200;
/// How far a round may be ahead of the last one that is known, so that one change cannot use up all
/// numbers.
const AHEAD: u64 = 1 << 32;
/// How far the count of what was done in a round may be ahead of what is known.
const STEPS: u32 = 1 << 16;
/// The greatest count of what was done in a round.
const MOST: u32 = 1 << 30;
/// The greatest number of a round. Each program that reads it as text can still count so far.
const LAST: u64 = 1 << 52;

/// Refuses a count that is far ahead of the known one.
fn near(step: u32, known: u32) -> Result<(), ModelError> {
    let near = step <= known.saturating_add(STEPS).min(MOST);
    near.then_some(()).ok_or_else(full)
}

fn full() -> ModelError {
    ModelError::LimitExceeded {
        limit: "canvas_poker",
    }
}

/// What is estimated.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PokerSubject {
    /// Its title.
    pub title: String,
    /// The element of the canvas that it is, if it is one.
    pub element: Option<Id>,
    /// The entry, if the element is a list of them.
    pub record: Option<Id>,
}

impl PokerSubject {
    /// Something that stands nowhere on the canvas. Only the first line of the title stays, and of it so
    /// much as a title may have.
    pub fn new(title: &str) -> PokerSubject {
        let line = title.lines().find(|line| !line.trim().is_empty());
        PokerSubject {
            title: super::note::shortened(line.unwrap_or_default().trim(), TITLE).to_owned(),
            ..PokerSubject::default()
        }
    }

    /// Something that stands in this element.
    #[must_use]
    pub fn at(mut self, element: Id, record: Option<Id>) -> PokerSubject {
        self.element = Some(element);
        self.record = record;
        self
    }
}

/// The identity of a round: its number, and who began it. Of two rounds that begin at the same time,
/// everybody goes on with the same one, the later in this order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RoundId {
    /// Counted from 1.
    pub number: u64,
    /// Who began it.
    pub by: Id,
}

/// What is known of the choice of one person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Pick {
    /// How often they chose or took their choice back.
    step: u32,
    ready: bool,
    /// Their card, once it is shown.
    card: Option<PokerCard>,
}

/// What a round agreed on.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Settled {
    step: u32,
    by: Id,
    card: PokerCard,
}

/// One round: everybody chooses a card for the same thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PokerRound {
    id: RoundId,
    subject: PokerSubject,
    deck: PokerDeck,
    picks: BTreeMap<Id, Pick>,
    revealed: bool,
    settled: Option<Settled>,
}

impl PokerRound {
    /// Its identity.
    pub fn id(&self) -> &RoundId {
        &self.id
    }

    /// What is estimated.
    pub fn subject(&self) -> &PokerSubject {
        &self.subject
    }

    /// The cards to choose from.
    pub fn deck(&self) -> &PokerDeck {
        &self.deck
    }

    /// Whether the cards are shown.
    pub fn is_revealed(&self) -> bool {
        self.revealed
    }

    /// Whether this person has chosen a card.
    pub fn has_chosen(&self, person: &Id) -> bool {
        let pick = self.picks.get(person);
        pick.is_some_and(|pick| pick.ready || pick.card.is_some())
    }

    /// Who has chosen a card, in the order of their identities.
    pub fn chosen(&self) -> impl Iterator<Item = &Id> {
        let ready = self.picks.iter();
        ready
            .filter(|(_, pick)| pick.ready || pick.card.is_some())
            .map(|(id, _)| id)
    }

    /// The shown cards and whose they are, in the order of the identities. Empty until they are shown.
    pub fn cards(&self) -> impl Iterator<Item = (&Id, &PokerCard)> {
        let picks = self.picks.iter();
        picks.filter_map(|(id, pick)| Some((id, pick.card.as_ref()?)))
    }

    /// What the group agreed on.
    pub fn estimate(&self) -> Option<&PokerCard> {
        self.settled.as_ref().map(|settled| &settled.card)
    }

    /// The shown cards, counted.
    pub fn summary(&self) -> PokerSummary {
        PokerSummary::of(self)
    }

    fn new(id: RoundId, subject: PokerSubject, deck: PokerDeck) -> PokerRound {
        PokerRound {
            id,
            subject,
            deck,
            picks: BTreeMap::new(),
            revealed: false,
            settled: None,
        }
    }

    /// The pick of a person, which begins here if there is room for one more.
    fn pick_of(&mut self, person: &Id) -> Result<&mut Pick, ModelError> {
        if !self.picks.contains_key(person)
            && (self.picks.len() >= PEOPLE || person.as_str().len() > NAME)
        {
            return Err(full());
        }
        Ok(self.picks.entry(person.clone()).or_default())
    }

    fn settle(&mut self, settled: Settled) {
        if self.revealed && self.settled.as_ref() < Some(&settled) {
            self.settled = Some(settled);
        }
    }

    /// Refuses what no round can be, as it comes from others.
    fn check(&self) -> Result<(), ModelError> {
        self.id.check()?;
        self.subject.check()?;
        let names = self.picks.keys().all(|id| id.as_str().len() <= NAME);
        if self.picks.len() > PEOPLE || !names {
            return Err(full());
        }
        let steps = self.picks.values().map(|pick| pick.step);
        if steps
            .chain(self.settled.as_ref().map(|s| s.step))
            .any(|step| step > MOST)
        {
            return Err(full());
        }
        let known = |card: &PokerCard| self.deck.has(card);
        let cards = self.cards().all(|(_, card)| known(card));
        let settled = self.settled.as_ref();
        let settled = settled.is_none_or(|s| known(&s.card) && s.by.as_str().len() <= NAME);
        // A card that is there while the others still choose was not to be known.
        let open = self.revealed || (self.cards().next().is_none() && self.settled.is_none());
        (cards && settled && open)
            .then_some(())
            .ok_or(ModelError::InvalidDomain)
    }

    /// Takes over what another one knows of the same round.
    fn join(&mut self, other: &PokerRound) {
        self.revealed |= other.revealed;
        for (person, theirs) in &other.picks {
            // Refused only where there is no room for one more.
            let Ok(own) = self.pick_of(person) else {
                continue;
            };
            if theirs.step > own.step {
                (own.step, own.ready) = (theirs.step, theirs.ready);
            }
            if own.card.is_none() {
                own.card.clone_from(&theirs.card);
            }
        }
        if let Some(settled) = &other.settled {
            self.settle(settled.clone());
        }
    }

    fn has_cards(&self) -> bool {
        self.cards().next().is_some()
    }
}

impl RoundId {
    fn check(&self) -> Result<(), ModelError> {
        let fits = (1..=LAST).contains(&self.number) && self.by.as_str().len() <= NAME;
        fits.then_some(()).ok_or_else(full)
    }
}

impl PokerSubject {
    fn check(&self) -> Result<(), ModelError> {
        let ids = [&self.element, &self.record];
        let short = ids
            .into_iter()
            .flatten()
            .all(|id| id.as_str().len() <= NAME);
        (short && self.title.len() <= TITLE)
            .then_some(())
            .ok_or_else(full)
    }
}

/// What somebody did, for the others. It does nothing where it comes twice or too late.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PokerChange {
    /// They began a round.
    Began {
        /// Its identity.
        round: RoundId,
        /// What is estimated.
        subject: PokerSubject,
        /// The cards to choose from.
        deck: PokerDeck,
    },
    /// They chose a card, or took their choice back. Which card stays with them.
    Chose {
        /// The round.
        round: RoundId,
        /// How often they did so in this round.
        step: u32,
        /// Whether they have a card now.
        ready: bool,
    },
    /// They asked everybody to show the cards.
    Revealed {
        /// The round.
        round: RoundId,
    },
    /// They show their card, which answers [`PokerChange::Revealed`].
    Showed {
        /// The round.
        round: RoundId,
        /// Their card.
        card: PokerCard,
    },
    /// They wrote down what the group agreed on.
    Settled {
        /// The round.
        round: RoundId,
        /// How often this was done in the round.
        step: u32,
        /// The estimate.
        card: PokerCard,
    },
    /// They ended the round.
    Closed {
        /// The round.
        round: RoundId,
    },
    /// All that they know, for somebody who comes later. It tells of others too, so only
    /// [`Poker::catch_up`] takes it.
    Whole(Box<PokerTable>),
}

/// What all know of the rounds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PokerTable {
    /// The last round that began, also if it was ended.
    last: Option<RoundId>,
    now: Option<PokerRound>,
    past: Vec<PokerRound>,
}

impl PokerTable {
    fn check(&self) -> Result<(), ModelError> {
        if self.past.len() > PAST {
            return Err(full());
        }
        if let Some(last) = &self.last {
            last.check()?;
        }
        let mut rounds = self.now.iter().chain(&self.past);
        rounds.try_for_each(PokerRound::check)?;
        let shown = self.past.iter().all(|round| round.revealed);
        let order = self.past.windows(2).all(|two| two[0].id < two[1].id);
        let now = self.now.as_ref().is_none_or(|now| {
            let before = self.past.last().is_none_or(|past| past.id < now.id);
            before && self.last.as_ref() == Some(&now.id)
        });
        (shown && order && now)
            .then_some(())
            .ok_or(ModelError::InvalidDomain)
    }

    /// Refuses a round that cannot be the next one.
    fn follows(&self, round: &RoundId) -> Result<(), ModelError> {
        round.check()?;
        let last = self.last.as_ref().map_or(0, |last| last.number);
        let near = round.number <= last.saturating_add(AHEAD);
        near.then_some(()).ok_or_else(full)
    }

    fn round_mut(&mut self, id: &RoundId) -> Option<&mut PokerRound> {
        let rounds = self.now.iter_mut().chain(&mut self.past);
        rounds.into_iter().find(|round| round.id == *id)
    }

    /// Puts a round to those that are over. One without cards leaves nothing behind.
    fn shelve(&mut self, round: PokerRound) {
        if !round.has_cards() {
            return;
        }
        let at = self.past.partition_point(|past| past.id < round.id);
        self.past.insert(at, round);
        let over = self.past.len().saturating_sub(PAST);
        self.past.drain(..over);
    }

    /// Goes on to a later round, or to none.
    fn go_on(&mut self, id: RoundId, round: Option<PokerRound>) {
        if let Some(before) = std::mem::replace(&mut self.now, round) {
            self.shelve(before);
        }
        self.last = Some(id);
    }
}

/// Planning poker as one person sees it: the round that goes on, the ones before, and their own card.
///
/// ```
/// use rune_kit_extended::model::base::Id;
/// use rune_kit_extended::model::canvas::{Poker, PokerSet, PokerSubject};
///
/// let (ann, ben) = (Id::new("ann"), Id::new("ben"));
/// let (mut hers, mut his) = (Poker::new(), Poker::new());
/// let deck = PokerSet::Fibonacci.deck();
/// let [five, eight] = ["5", "8"].map(|name| deck.card(name).unwrap().clone());
/// // The host sends each change to the others.
/// let began = hers.begin(&ann, PokerSubject::new("Search for guests"), deck)?;
/// his.apply(&began, &ann, &ben)?;
/// if let Some(chose) = hers.choose(&ann, Some(five)) {
///     his.apply(&chose, &ann, &ben)?;
/// }
/// if let Some(chose) = his.choose(&ben, Some(eight)) {
///     hers.apply(&chose, &ben, &ann)?;
/// }
/// assert_eq!(his.round().unwrap().cards().count(), 0);
/// // Who is asked for their card shows it, and the host sends this answer too.
/// for change in hers.reveal(&ann) {
///     if let Some(answer) = his.apply(&change, &ann, &ben)? {
///         hers.apply(&answer, &ben, &ann)?;
///     }
/// }
/// assert_eq!(hers.round().unwrap().summary().median, Some(6.5));
/// assert_eq!(hers, his);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug, Default)]
pub struct Poker {
    table: PokerTable,
    /// The own card of the round that goes on.
    hand: Option<PokerCard>,
}

/// Two are the same if they know the same of the rounds. The hidden card of each does not count.
impl PartialEq for Poker {
    fn eq(&self, other: &Poker) -> bool {
        self.table == other.table
    }
}

impl Poker {
    /// No round yet.
    pub fn new() -> Poker {
        Poker::default()
    }

    /// The round that goes on.
    pub fn round(&self) -> Option<&PokerRound> {
        self.table.now.as_ref()
    }

    /// The rounds that are over, the last one at the end: those of which cards were shown, and 200 at
    /// most.
    pub fn past(&self) -> &[PokerRound] {
        &self.table.past
    }

    /// The own card, which the others do not know before the cards are shown.
    pub fn hand(&self) -> Option<&PokerCard> {
        self.hand.as_ref()
    }

    /// Begins a round. One that goes on ends.
    ///
    /// # Errors
    ///
    /// A title or an identity that is too long.
    pub fn begin(
        &mut self,
        me: &Id,
        subject: PokerSubject,
        deck: PokerDeck,
    ) -> Result<PokerChange, ModelError> {
        let last = self.table.last.as_ref().map_or(0, |last| last.number);
        let round = RoundId {
            number: last + 1,
            by: me.clone(),
        };
        let change = PokerChange::Began {
            round,
            subject,
            deck,
        };
        self.apply(&change, me, me)?;
        Ok(change)
    }

    /// Begins a round for the same thing with the same cards.
    pub fn again(&mut self, me: &Id) -> Option<PokerChange> {
        let round = self.round()?;
        let (subject, deck) = (round.subject.clone(), round.deck.clone());
        self.begin(me, subject, deck).ok()
    }

    /// Chooses a card, or none. Gives what the others are to know: nothing if one card takes the place of
    /// another, and nothing where it cannot be chosen, because it is not in the deck or the cards are
    /// shown already.
    pub fn choose(&mut self, me: &Id, card: Option<PokerCard>) -> Option<PokerChange> {
        let round = self.table.now.as_mut()?;
        if round.revealed || card.as_ref().is_some_and(|card| !round.deck.has(card)) {
            return None;
        }
        let pick = round.pick_of(me).ok()?;
        let ready = card.is_some();
        self.hand = card;
        if pick.ready == ready {
            return None;
        }
        pick.ready = ready;
        pick.step = (pick.step + 1).min(MOST);
        Some(PokerChange::Chose {
            step: pick.step,
            round: round.id.clone(),
            ready,
        })
    }

    /// Shows the cards, if somebody has chosen one. Gives what the others are to know, with the own card.
    pub fn reveal(&mut self, me: &Id) -> Vec<PokerChange> {
        let open = |round: &&PokerRound| !round.revealed && round.chosen().next().is_some();
        let Some(round) = self.round().filter(open) else {
            return Vec::new();
        };
        let change = PokerChange::Revealed {
            round: round.id.clone(),
        };
        // It cannot be refused, because the round is known.
        let own = self.apply(&change, me, me).ok().flatten();
        [Some(change), own].into_iter().flatten().collect()
    }

    /// Writes down what the group agreed on, once the cards are shown.
    pub fn settle(&mut self, me: &Id, card: PokerCard) -> Option<PokerChange> {
        let round = self.round().filter(|round| round.revealed)?;
        if !round.deck.has(&card) || round.estimate() == Some(&card) {
            return None;
        }
        let step = round.settled.as_ref().map_or(0, |settled| settled.step);
        let change = PokerChange::Settled {
            round: round.id.clone(),
            step: (step + 1).min(MOST),
            card,
        };
        self.apply(&change, me, me).ok()?;
        Some(change)
    }

    /// Ends the round.
    pub fn close(&mut self, me: &Id) -> Option<PokerChange> {
        let round = self.round()?.id.clone();
        let change = PokerChange::Closed { round };
        self.apply(&change, me, me).ok()?;
        Some(change)
    }

    /// All that is known, for somebody who comes later. The own card is not in it before it is shown.
    pub fn whole(&self) -> PokerChange {
        PokerChange::Whole(Box::new(self.table.clone()))
    }

    /// Takes in what somebody did. `from` is who sent it, as the host knows them, and `me` the user.
    /// Gives the answer that the host sends to the others: the own card, when somebody asks for the
    /// cards.
    ///
    /// The host keeps the order in which each one sent their changes. A change for a round that is not
    /// known here does nothing; [`Poker::catch_up`] helps who missed something.
    ///
    /// # Errors
    ///
    /// More than the limits allow, and what no one can have done. Nothing changes then.
    pub fn apply(
        &mut self,
        change: &PokerChange,
        from: &Id,
        me: &Id,
    ) -> Result<Option<PokerChange>, ModelError> {
        match change {
            PokerChange::Began {
                round,
                subject,
                deck,
            } => {
                self.table.follows(round)?;
                subject.check()?;
                if round.by != *from {
                    return Err(ModelError::InvalidDomain);
                }
                if self.table.last.as_ref() < Some(round) {
                    let new = PokerRound::new(round.clone(), subject.clone(), deck.clone());
                    self.table.go_on(round.clone(), Some(new));
                    self.hand = None;
                }
            }
            PokerChange::Chose { round, step, ready } => {
                if let Some(round) = self.table.round_mut(round) {
                    let pick = round.pick_of(from)?;
                    near(*step, pick.step)?;
                    if *step > pick.step {
                        (pick.step, pick.ready) = (*step, *ready);
                    }
                }
            }
            PokerChange::Revealed { round } => {
                if let Some(round) = self.table.round_mut(round) {
                    round.revealed = true;
                }
            }
            PokerChange::Showed { round, card } => {
                if let Some(round) = self.table.round_mut(round) {
                    if !round.deck.has(card) {
                        return Err(ModelError::InvalidDomain);
                    }
                    round.pick_of(from)?.card.get_or_insert(card.clone());
                    // They were asked by somebody whose word has not arrived here yet.
                    round.revealed = true;
                }
            }
            PokerChange::Settled { round, step, card } => {
                if let Some(round) = self.table.round_mut(round) {
                    if !round.deck.has(card) {
                        return Err(ModelError::InvalidDomain);
                    }
                    near(*step, round.settled.as_ref().map_or(0, |s| s.step))?;
                    round.settle(Settled {
                        step: *step,
                        by: from.clone(),
                        card: card.clone(),
                    });
                }
            }
            PokerChange::Closed { round } => {
                self.table.follows(round)?;
                if self.table.last.as_ref() <= Some(round) {
                    self.table.go_on(round.clone(), None);
                    self.hand = None;
                }
            }
            PokerChange::Whole(_) => return Err(ModelError::InvalidDomain),
        }
        Ok(self.answer(me))
    }

    /// Takes in all that somebody else knows, a [`PokerChange::Whole`], for a user who comes later or missed
    /// something. It tells what others did, so the host calls this only with what comes from whom it trusts,
    /// such as its own server. Gives an answer as [`Poker::apply`] does.
    ///
    /// # Errors
    ///
    /// Another change, more than the limits allow, and what no one can know. Nothing changes then.
    pub fn catch_up(
        &mut self,
        whole: &PokerChange,
        me: &Id,
    ) -> Result<Option<PokerChange>, ModelError> {
        let PokerChange::Whole(table) = whole else {
            return Err(ModelError::InvalidDomain);
        };
        table.check()?;
        self.join(table);
        Ok(self.answer(me))
    }

    /// The own card, if the cards are shown and it is not yet.
    fn answer(&mut self, me: &Id) -> Option<PokerChange> {
        let round = self.table.now.as_mut().filter(|round| round.revealed)?;
        let card = self.hand.take()?;
        let pick = round.pick_of(me).ok()?;
        if pick.card.is_some() {
            return None;
        }
        pick.card = Some(card.clone());
        Some(PokerChange::Showed {
            round: round.id.clone(),
            card,
        })
    }

    /// Takes over what another one knows.
    fn join(&mut self, other: &PokerTable) {
        for theirs in &other.past {
            if let Some(own) = self.table.round_mut(&theirs.id) {
                own.join(theirs);
            } else if self
                .table
                .now
                .as_ref()
                .is_none_or(|now| theirs.id != now.id)
            {
                self.table.shelve(theirs.clone());
            }
        }
        let Some(last) = &other.last else {
            return;
        };
        if self.table.last.as_ref() < Some(last) {
            self.table.go_on(last.clone(), other.now.clone());
            self.hand = None;
        } else if self.table.last.as_ref() == Some(last) {
            match (&mut self.table.now, &other.now) {
                (Some(own), Some(theirs)) => own.join(theirs),
                // They know that it was ended.
                (Some(_), None) => {
                    self.table.go_on(last.clone(), None);
                    self.hand = None;
                }
                _ => {}
            }
        }
    }
}
