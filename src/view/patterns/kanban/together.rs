//! A [`Board`] that several people change at the same time (`co-editing`).

use super::{Board, BoardCard, CardMove};
use crate::model::base::{Edit, Id, Joint};

/// The work of building one card of a board anew, as [`Joint::cost`] counts it.
const COST: usize = 50;

/// A card that is put again gets other contents and stays where it is, because only a move changes
/// its place. A move to a card that has gone elsewhere ends at the end of the column.
impl Joint for Board {
    type Change = Edit<CardMove, BoardCard>;

    fn apply(&mut self, change: &Self::Change) -> bool {
        let next = match change {
            Edit::Change(change) => {
                let mut change = change.clone();
                if self.order_of(&change.to, &change.card).is_none() {
                    change.to.before = None;
                }
                self.applied(&change)
            }
            Edit::Put { record, before } => {
                let mut cards = self.cards().to_vec();
                let at = |id: &Id| cards.iter().position(|card| card.id == *id);
                if let Some(at) = at(&record.id) {
                    let mut record = record.clone();
                    record.column.clone_from(&cards[at].column);
                    record.lane.clone_from(&cards[at].lane);
                    cards[at] = record;
                } else {
                    let at = before.as_ref().and_then(at).unwrap_or(cards.len());
                    cards.insert(at, record.clone());
                }
                self.with_cards(cards)
            }
            Edit::Take(id) => {
                if self.card(id).is_none() {
                    return false;
                }
                let cards = self.cards().iter().filter(|card| card.id != *id);
                self.with_cards(cards.cloned().collect())
            }
        };
        match next {
            Ok(next) => {
                *self = next;
                true
            }
            Err(_) => false,
        }
    }

    /// Each change builds the board anew.
    fn cost(&self, changes: &[Self::Change]) -> usize {
        let all = self.cards().len() + changes.len();
        all.saturating_mul(COST).saturating_mul(changes.len())
    }

    fn inverse(&self, change: &Self::Change) -> Option<Self::Change> {
        let id = match change {
            Edit::Change(change) => {
                // Where it is now, which need not be where the user took it.
                let mut back = change.inverse();
                back.to = self.place_of(&change.card)?;
                return Some(Edit::Change(back));
            }
            Edit::Put { record, .. } => &record.id,
            Edit::Take(id) => id,
        };
        let Some(card) = self.card(id) else {
            return matches!(change, Edit::Put { .. }).then(|| Edit::Take(id.clone()));
        };
        Some(Edit::Put {
            record: card.clone(),
            before: self.place_of(id)?.before,
        })
    }

    fn same(change: &Self::Change, other: &Self::Change) -> bool {
        match (change, other) {
            (Edit::Change(own), Edit::Change(theirs)) => own.card == theirs.card,
            (Edit::Put { record, .. }, Edit::Put { record: theirs, .. }) => record.id == theirs.id,
            (Edit::Take(own), Edit::Change(theirs)) => *own == theirs.card,
            (Edit::Take(own), Edit::Put { record, .. }) => *own == record.id,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::base::Shared;
    use crate::view::patterns::{BoardColumn, Place};

    fn id(text: &str) -> Id {
        Id::new(text)
    }

    fn board() -> Board {
        let columns = ["todo", "done"].map(|name| BoardColumn::new(name, name));
        let cards = ["a", "b", "c"].map(|name| BoardCard::new(name, "todo", name));
        Board::new(columns.to_vec(), cards.to_vec()).unwrap()
    }

    fn to(board: &Board, card: &str, column: &str, before: Option<&str>) -> CardMove {
        CardMove {
            card: id(card),
            from: board.place_of(&id(card)).unwrap(),
            to: Place {
                column: id(column),
                lane: None,
                before: before.map(id),
            },
        }
    }

    fn names(board: &Board, column: &str) -> String {
        let cards = board.cards_in(&id(column));
        cards.map(|card| card.id.as_str()).collect()
    }

    #[test]
    fn coe019_two_windows_agree_on_a_board() {
        let mut ann = Shared::new(id("ann"), board());
        let mut ben = Shared::new(id("ben"), board());
        // Ann takes c away, in front of which Ben puts a; Ben also writes a card anew.
        ann.change(Edit::Take(id("c")), false);
        ben.change(Edit::Change(to(&board(), "a", "todo", Some("c"))), false);
        let titled = BoardCard::new("b", "done", "Better title");
        ben.change(
            Edit::Put {
                record: titled,
                before: None,
            },
            true,
        );
        for message in [ann.outgoing().unwrap(), ben.outgoing().unwrap()] {
            ann.receive(message.clone());
            ben.receive(message);
        }
        assert_eq!(ann.data(), ben.data());
        assert_eq!(names(ann.data(), "todo"), "ba");
        assert_eq!(ann.data().card(&id("b")).unwrap().title, "Better title");
        ann.undo();
        assert_eq!(names(ann.data(), "todo"), "bac");
    }

    #[test]
    fn coe019_every_change_of_a_board_has_a_way_back() {
        let board = board();
        let card = |name: &str| BoardCard::new(name, "todo", "new");
        for change in [
            Edit::Change(to(&board, "a", "done", None)),
            Edit::Change(to(&board, "a", "todo", Some("c"))),
            Edit::Put {
                record: card("d"),
                before: Some(id("b")),
            },
            Edit::Put {
                record: card("b"),
                before: None,
            },
            Edit::Take(id("b")),
        ] {
            let mut now = board.clone();
            let back = board.inverse(&change).unwrap();
            assert!(now.apply(&change));
            assert_ne!(now, board);
            assert!(now.apply(&back));
            assert_eq!(names(&now, "todo"), "abc", "{change:?}");
            assert_eq!(now.card(&id("b")), board.card(&id("b")));
        }
    }
}
