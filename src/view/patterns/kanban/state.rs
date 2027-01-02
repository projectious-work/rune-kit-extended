//! What the board remembers between frames: the selected card, the card that is held, the open
//! proposals and the scrolled parts. The host keeps it.

use std::collections::{BTreeSet, HashMap};

use super::lines::Lines;
use super::model::{Board, CardMove, Place};
use crate::model::base::{Applied, Id, Presence, Spot};
use crate::view::patterns::people::with_presence;

/// A move that the user asks for. The host accepts it with [`BoardState::accept`] or rejects it
/// with [`BoardState::reject`]; the view draws the host's board all along.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BoardProposal {
    /// Names this proposal in the answer.
    pub number: u64,
    /// The move, with the old and the new place.
    pub change: CardMove,
}

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BoardEvent {
    /// Another card is selected.
    CurrentChanged(Id),
    /// A card should move.
    Proposed(BoardProposal),
    /// A lane was folded or unfolded.
    LaneFolded {
        /// The lane.
        lane: Id,
        /// Whether its cards are hidden now.
        folded: bool,
    },
}

/// A message that stays until dismissed or until the next move.
#[derive(Clone, Debug)]
pub(super) enum Notice {
    Rejected {
        card: Id,
        reason: String,
    },
    Locked(Id),
    Waiting(Id),
    /// The card stays, because this column takes none.
    Closed {
        card: Id,
        column: Id,
    },
    Changed,
}

/// The card that the user holds and where it would go.
#[derive(Clone, Debug)]
pub(super) struct Held {
    pub(super) card: Id,
    /// The column that the card was in when it was picked up.
    pub(super) from: Id,
    /// The lane that it was in then.
    pub(super) lane: Option<Id>,
    pub(super) to: Place,
    /// The closed column that the pointer is over. A drop there leaves the card where it is, which
    /// `to` says meanwhile.
    pub(super) barred: Option<Id>,
}

/// A press on a card that may become a drag.
#[derive(Clone, Debug)]
pub(super) struct Grab {
    pub(super) card: Id,
    pub(super) press: [f32; 2],
    /// Where the pointer is now, and where it took the card, from the corner of the card.
    pub(super) at: [f32; 2],
    pub(super) grip: [f32; 2],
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
    /// The lanes whose cards are hidden, and the lines of a board with lanes.
    folded: BTreeSet<Id>,
    pub(super) lines: Lines,
    /// The offset and the height of the list of all lanes.
    pub(super) tall: [f32; 2],
    pub(super) presence: Presence,
}

with_presence!(BoardState);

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
        let lanes = self.board.lanes();
        self.folded.retain(|id| lanes.iter().any(|l| l.id == *id));
        self.relist();
        let gone = |id: &Id| self.board.position(id).is_none();
        if self.selected.as_ref().is_some_and(gone) {
            self.selected = None;
        }
        self.proposals.retain(|p| !gone(&p.change.card));
        let stale = self.held.as_ref().is_some_and(|held| {
            let column = self.board.column_of(&held.card).map(|c| &c.id);
            let lane = self.board.lane_of(&held.card).map(|l| &l.id);
            column != Some(&held.from)
                || lane != held.lane.as_ref()
                || self.board.order_of(&held.to, &held.card).is_none()
        });
        if stale || self.grab.as_ref().is_some_and(|grab| gone(&grab.card)) {
            // A press that has not moved yet has started nothing to tell about.
            if self.held.take().is_some() {
                self.notice = Some(Notice::Changed);
            }
            self.grab = None;
        }
    }

    /// Reads the lines of the lanes again.
    fn relist(&mut self) {
        self.lines = Lines::new(&self.board, &self.folded);
        self.revision += 1;
    }

    /// Whether the cards of a lane are hidden.
    pub fn is_lane_folded(&self, lane: &Id) -> bool {
        self.folded.contains(lane)
    }

    /// Hides or shows the cards of a lane. Returns `false`, and changes nothing, for an unknown
    /// lane, for one that is so already and while the user holds a card.
    pub fn set_lane_folded(&mut self, lane: &Id, folded: bool) -> bool {
        let known = self.board.lanes().iter().any(|l| l.id == *lane);
        if !known || folded == self.is_lane_folded(lane) || self.held.is_some() {
            return false;
        }
        if folded {
            self.folded.insert(lane.clone());
        } else {
            self.folded.remove(lane);
        }
        self.relist();
        true
    }

    /// Whether a card is in a lane whose cards are hidden.
    pub(super) fn is_hidden(&self, card: &Id) -> bool {
        let lane = self.board.lane_of(card);
        lane.is_some_and(|lane| self.folded.contains(&lane.id))
    }

    /// The selected card.
    pub fn selected(&self) -> Option<&Id> {
        self.selected.as_ref()
    }

    /// Selects a card of the board and unfolds its lane; `false` for another identity.
    pub fn select(&mut self, card: &Id) -> bool {
        let found = self.board.position(card).is_some();
        if found {
            if let Some(lane) = self.board.lane_of(card).map(|l| l.id.clone()) {
                self.set_lane_folded(&lane, false);
            }
            self.selected = Some(card.clone());
        }
        found
    }

    /// Where the user is, for the others: at the card that they hold or have selected.
    pub fn spot(&self) -> Option<Spot> {
        match &self.held {
            Some(held) => Some(Spot::at(held.card.clone()).writing(true)),
            None => self.selected.clone().map(Spot::at),
        }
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

    /// The column and the row in front of which there is room for the card that the pointer holds.
    /// None over a closed column, where the card is already and on a board with lanes, whose rows
    /// go through all columns.
    pub(super) fn room(&self) -> Option<(usize, usize)> {
        let held = self.held.as_ref()?;
        let dragged = self.grab.as_ref().is_some_and(|grab| grab.moved);
        let stays = self.board.place_of(&held.card).as_ref() == Some(&held.to);
        if !dragged || stays || !self.board.lanes().is_empty() {
            return None;
        }
        Some((self.board.cell_of(&held.to)?, self.board.row_of(&held.to)?))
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
