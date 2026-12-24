//! What the board remembers between frames: the selected card, the card that is held, the open
//! proposals and the scrolled parts. The host keeps it.

use std::collections::HashMap;

use super::model::{Board, CardMove, Place};
use crate::model::base::{Applied, Id};

/// A move that the user asks for. The host accepts it with [`BoardState::accept`] or rejects it
/// with [`BoardState::reject`]; the view draws the host's board all along.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardProposal {
    /// Names this proposal in the answer.
    pub number: u64,
    /// The move, with the old and the new place.
    pub change: CardMove,
}

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoardEvent {
    /// Another card is selected.
    CurrentChanged(Id),
    /// A card should move.
    Proposed(BoardProposal),
}

/// A message that stays until dismissed or until the next move.
#[derive(Clone, Debug)]
pub(super) enum Notice {
    Rejected { card: Id, reason: String },
    Locked(Id),
    Waiting(Id),
    Changed,
}

/// The card that the user holds and where it would go.
#[derive(Clone, Debug)]
pub(super) struct Held {
    pub(super) card: Id,
    /// The column that the card was in when it was picked up.
    pub(super) from: Id,
    pub(super) to: Place,
}

/// A press on a card that may become a drag.
#[derive(Clone, Debug)]
pub(super) struct Grab {
    pub(super) card: Id,
    pub(super) press: [f32; 2],
    pub(super) moved: bool,
}

/// What the board remembers between frames.
#[derive(Debug, Default)]
pub struct BoardState {
    pub(super) key: String,
    pub(super) board: Board,
    /// Changes with every board, so that the lists read their keys anew only then.
    pub(super) revision: u64,
    pub(super) selected: Option<Id>,
    pub(super) held: Option<Held>,
    pub(super) grab: Option<Grab>,
    pub(super) proposals: Vec<BoardProposal>,
    numbers: u64,
    pub(super) notice: Option<Notice>,
    /// The sideways offset and the width of the shown part.
    pub(super) across: [f32; 2],
    /// The offset and the height of the list of each column.
    pub(super) down: HashMap<Id, [f32; 2]>,
}

impl BoardState {
    /// An empty board. `key` starts the keys of its elements.
    pub fn new(key: impl Into<String>) -> BoardState {
        BoardState {
            key: key.into(),
            ..BoardState::default()
        }
    }

    /// The board that the view draws.
    pub fn board(&self) -> &Board {
        &self.board
    }

    /// Takes the host's board. A held card or a proposal that the board no longer fits is
    /// dropped (`KAN-032`).
    pub fn set_board(&mut self, board: Board) {
        self.board = board;
        self.revision += 1;
        let gone = |id: &Id| self.board.position(id).is_none();
        if self.selected.as_ref().is_some_and(gone) {
            self.selected = None;
        }
        self.proposals.retain(|p| !gone(&p.change.card));
        let stale = self.held.as_ref().is_some_and(|held| {
            let column = self.board.column_of(&held.card).map(|c| &c.id);
            column != Some(&held.from) || self.board.order_of(&held.to, &held.card).is_none()
        });
        if stale || self.grab.as_ref().is_some_and(|grab| gone(&grab.card)) {
            // A press that has not moved yet has started nothing to tell about.
            if self.held.take().is_some() {
                self.notice = Some(Notice::Changed);
            }
            self.grab = None;
        }
    }

    /// The selected card.
    pub fn selected(&self) -> Option<&Id> {
        self.selected.as_ref()
    }

    /// Selects a card of the board; `false` for another identity.
    pub fn select(&mut self, card: &Id) -> bool {
        let found = self.board.position(card).is_some();
        if found {
            self.selected = Some(card.clone());
        }
        found
    }

    /// The move that the user is making, while a card is held.
    pub fn holding(&self) -> Option<CardMove> {
        let held = self.held.as_ref()?;
        Some(CardMove {
            card: held.card.clone(),
            from: self.board.place_of(&held.card)?,
            to: held.to.clone(),
        })
    }

    /// The proposals that the host has not answered, the oldest first.
    pub fn proposals(&self) -> &[BoardProposal] {
        &self.proposals
    }

    /// Ends the pending state of a proposal that the host took over. The host sets the new board
    /// with [`BoardState::set_board`].
    pub fn accept(&mut self, number: u64) -> Applied {
        match self.take_proposal(number) {
            Some(_) => Applied::Accepted,
            None => Applied::Stale,
        }
    }

    /// Ends the pending state of a proposal that the host refused, and shows `reason`.
    pub fn reject(&mut self, number: u64, reason: impl Into<String>) -> Applied {
        let Some(proposal) = self.take_proposal(number) else {
            return Applied::Stale;
        };
        self.notice = Some(Notice::Rejected {
            card: proposal.change.card,
            reason: reason.into(),
        });
        Applied::Accepted
    }

    fn take_proposal(&mut self, number: u64) -> Option<BoardProposal> {
        let at = self.proposals.iter().position(|p| p.number == number)?;
        Some(self.proposals.remove(at))
    }

    /// The open proposal about a card.
    pub(super) fn proposal_of(&self, card: &Id) -> Option<&BoardProposal> {
        self.proposals.iter().find(|p| p.change.card == *card)
    }

    /// Turns the held card into a proposal; `None` if it would not move.
    pub(super) fn commit(&mut self) -> Option<BoardProposal> {
        let change = self.holding();
        self.held = None;
        let change = change.filter(|c| c.from != c.to)?;
        self.numbers += 1;
        let proposal = BoardProposal {
            number: self.numbers,
            change,
        };
        self.proposals.push(proposal.clone());
        Some(proposal)
    }
}
