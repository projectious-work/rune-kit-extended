//! What people do together on a canvas beside drawing: they vote, watch a timer, and write notes that the
//! others see only later.
//!
//! Each act is a [`SessionChange`], which the host sends to the others and gives to [`Session::apply`]
//! there. The changes of one person must arrive in their order; those of different people may come in any.
//! The later change counts, and of two at the same time that of the person whose identity is greater.

use crate::model::base::{Id, ModelError};

mod text;
mod timer;
mod veil;
mod votes;

#[cfg(test)]
mod tests;

pub use timer::{TIMER, Timer, TimerChange, TimerRun};
pub use veil::{Veil, VeilChange};
pub use votes::{Ballot, Choice, VOTED, VOTES, VoteChange, Votes, Voting};

/// How far a change may be ahead of what is known, so that nobody can take all numbers.
const LEAP: u64 = 1 << 32;

/// The time of a change without a clock: its number and who made it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stamp {
    /// One more than what the person knew.
    pub number: u64,
    /// Who made the change.
    pub by: Id,
}

impl Stamp {
    /// The one after another.
    fn after(now: Option<&Stamp>, by: &Id) -> Stamp {
        Stamp {
            number: now.map_or(1, |now| now.number.saturating_add(1)),
            by: by.clone(),
        }
    }

    /// Whether this one is later, and not too far ahead.
    fn follows(&self, now: Option<&Stamp>) -> bool {
        let number = now.map_or(0, |now| now.number);
        now.is_none_or(|now| self > now) && self.number.saturating_sub(number) <= LEAP
    }
}

/// One act of a person in a session, as a value to send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionChange {
    /// About the timer.
    Timer(TimerChange),
    /// About a voting.
    Vote(VoteChange),
    /// About notes that are hidden.
    Veil(VeilChange),
}

impl SessionChange {
    /// The change as a text to send.
    pub fn to_text(&self) -> String {
        text::write(self)
    }

    /// Reads what [`Self::to_text`] wrote.
    ///
    /// # Errors
    ///
    /// A text that is broken or beyond the limits. The error does not repeat it.
    pub fn from_text(text: &str) -> Result<SessionChange, ModelError> {
        text::read(text)
    }
}

/// The timer, the voting and the hidden notes, as this person knows them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Session {
    /// The timer.
    pub timer: Timer,
    /// The voting.
    pub votes: Votes,
    /// The hidden notes.
    pub veil: Veil,
}

impl Session {
    /// Takes a change that `who` made. Gives whether it had an effect; one that came twice, too late, from
    /// someone else or beyond the limits has none.
    pub fn apply(&mut self, change: &SessionChange, who: &Id) -> bool {
        match change {
            SessionChange::Timer(change) => self.timer.apply(change, who),
            SessionChange::Vote(change) => self.votes.apply(change, who),
            SessionChange::Veil(change) => self.veil.apply(change, who),
        }
    }

    /// The changes, with those who made them, that bring someone who joins to the state of now, in this
    /// order.
    pub fn recap(&self) -> Vec<(Id, SessionChange)> {
        let timer = self.timer.recap().into_iter();
        let timer = timer.map(|(who, change)| (who, SessionChange::Timer(change)));
        let votes = self.votes.recap().into_iter();
        let votes = votes.map(|(who, change)| (who, SessionChange::Vote(change)));
        let veil = self.veil.recap().into_iter();
        let veil = veil.map(|(who, change)| (who, SessionChange::Veil(change)));
        timer.chain(votes).chain(veil).collect()
    }
}
