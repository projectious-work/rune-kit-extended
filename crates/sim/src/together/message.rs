//! What the computers tell each other. The host turns it into bytes, for example with `serde`, in a form
//! that keeps every number to the bit. `serde_json` does so only with its feature `float_roundtrip`.

use crate::Streams;

use super::{HISTORY, Turn};
use crate::SimError;

/// A command with the step for which its player meant it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Said<C> {
    /// The number of the step. The server takes it in this step, or in the next one if it came late.
    pub tick: u64,
    /// The command.
    pub command: C,
}

/// From a player to the server. Each message repeats all that the server has not confirmed, so a lost
/// one does no harm.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ToServer<C> {
    /// The [`Welcome`] that the client works with.
    pub welcome: u64,
    /// The number of this message.
    pub number: u32,
    /// The last step that the client has from the server.
    pub confirmed: u64,
    /// The step that the client shows.
    pub tick: u64,
    /// The number of the first command below; numbers start at 1.
    pub first: u32,
    /// Commands in the order in which they were given.
    pub commands: Vec<Said<C>>,
    /// Whether the client found a difference and needs the whole state.
    pub lost: bool,
}

/// From the server to one player.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ToClient<M, C> {
    /// The whole state.
    Welcome(Box<Welcome<M>>),
    /// What happened since the last step that the client confirmed.
    Ticks(Ticks<C>),
}

/// The whole state, for someone who comes or has lost the thread. It holds the model itself; where that
/// cannot be stored, a host sends something else and puts it together again with [`Welcome::try_map`].
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Welcome<M> {
    pub(super) number: u64,
    /// The number of the first whole state since the player joined.
    pub(super) stay: u64,
    pub(super) tick: u64,
    pub(super) step_nanos: u64,
    pub(super) streams: Streams,
    pub(super) digest: u64,
    /// How many commands of this player the server heard, and how many took part in a step.
    pub(super) heard: u32,
    pub(super) done: u32,
    /// The model after the step.
    pub model: M,
}

impl<M> Welcome<M> {
    /// The step after which the state was taken.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Puts something else in the place of the model. The digest of the model at the other end has to
    /// be the same, or the client refuses it.
    pub fn try_map<N, E>(self, with: impl FnOnce(M) -> Result<N, E>) -> Result<Welcome<N>, E> {
        Ok(Welcome {
            number: self.number,
            stay: self.stay,
            tick: self.tick,
            step_nanos: self.step_nanos,
            streams: self.streams,
            digest: self.digest,
            heard: self.heard,
            done: self.done,
            model: with(self.model)?,
        })
    }
}

/// What happened in some steps, and how the player's messages arrive.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Ticks<C> {
    /// The last step before these.
    pub after: u64,
    /// The last of these steps.
    pub until: u64,
    /// What happened, with the number of its step, in order. Most steps have nothing.
    pub turns: Vec<(u64, Turn<C>)>,
    /// The digest of the state after the last step.
    pub digest: u64,
    /// How many commands of this player the server heard.
    pub heard: u32,
    /// How many of them took part in these steps or before.
    pub done: u32,
    /// The number of the last message that arrived.
    pub message: u32,
    /// How many steps before its time the latest of the last messages came. Below zero is too late.
    pub margin: i32,
}

impl<C> Ticks<C> {
    pub(super) fn check(&self) -> Result<(), SimError> {
        let bad = |reason| Err(SimError::InvalidMessage { reason });
        let Some(count) = self.until.checked_sub(self.after) else {
            return bad("the steps are not in order");
        };
        if count > HISTORY as u64 {
            return bad("too many steps");
        }
        if !self.turns.is_sorted_by_key(|(tick, _)| *tick) {
            return bad("the turns are not in order");
        }
        let inside = |(tick, _): &(u64, _)| *tick > self.after && *tick <= self.until;
        if !self.turns.iter().all(inside) || self.done > self.heard {
            return bad("a turn lies outside the steps");
        }
        Ok(())
    }
}
