//! Several players in one simulation, each on a computer of their own (feature `together`).
//!
//! One [`Server`] runs the simulation and decides. Each player has a [`Client`] with a copy of it: the
//! server sends only what the players did in each step, and the copy makes the same steps. A client runs
//! a little ahead, so that what its player does shows at once; if the server decides differently, it goes
//! back and makes the steps again. So a run has to repeat to the bit, as for a
//! [`Recording`](crate::Recording).
//!
//! For worlds too large for every player to compute, a [`Feed`] sends each player only what is near,
//! and a [`Mirror`] holds it.
//!
//! The library opens no connection. The host carries the messages, over whatever it has: they may be
//! late, be lost, come twice or in another order. Who a player is, the host checks before it calls
//! [`Server::join`].
//!
//! ```
//! use std::time::Duration;
//! use rune_kit_extended_sim::together::{Client, PlayerId, Server, Turn};
//! use rune_kit_extended_sim::{Digest, Model, Step};
//!
//! /// Everybody pushes one cart.
//! #[derive(Clone)]
//! struct Cart { at: i64 }
//!
//! impl Model for Cart {
//!     type Command = Turn<i64>;
//!     type State = i64;
//!     fn step(&mut self, step: &mut Step<'_, Turn<i64>>) {
//!         for turn in step.commands {
//!             if let Turn::Does(_, push) = turn { self.at += push; }
//!         }
//!     }
//!     fn state(&self) -> i64 { self.at }
//!     fn digest(&self, digest: &mut Digest) { digest.bytes(&self.at.to_le_bytes()); }
//! }
//!
//! let frame = Duration::from_millis(20);
//! let mut server = Server::new(Cart { at: 0 }, frame, 7)?;
//! let anna = PlayerId(1);
//! server.join(anna)?;
//! let mut client = Client::new(anna);
//! for turn in 0..50 {
//!     // Here stands the network.
//!     if let Some(message) = server.outgoing(anna) { client.receive(message)?; }
//!     if turn == 10 { client.send(5)?; }
//!     if let Some(message) = client.outgoing() { server.receive(anna, message)?; }
//!     client.advance(frame);
//!     server.advance(frame);
//! }
//! assert_eq!(server.latest().state, 5);
//! assert_eq!(client.latest().map(|s| s.state), Some(5));
//! # Ok::<(), rune_kit_extended_sim::SimError>(())
//! ```

mod client;
mod feed;
mod message;
mod run;
mod server;

pub use client::{Client, Correction, Status};
pub use feed::{Around, Changes, Feed, MAX_SHOWN, Mirror};
pub use message::{Said, Ticks, ToClient, ToServer, Welcome};
pub use server::{MAX_PLAYERS, Server};

/// A player, by a number that the host gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlayerId(pub u32);

/// What happens in a step: the command of a model that several people play.
///
/// The model decides whether a player may do what they ask for, and ignores what they may not. This is
/// the only place where that can be checked, because every computer has to decide the same.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Turn<C> {
    /// A player came.
    Joined(PlayerId),
    /// A player went, or was lost.
    Left(PlayerId),
    /// A player does something.
    Does(PlayerId, C),
}

/// How many past steps the server keeps. Who falls further behind gets the whole state again.
pub const HISTORY: usize = 600;
/// The most commands of one player in one message, and in one step 16.
pub const MAX_COMMANDS: usize = 64;
/// The most commands of all players in one message to a player. Who missed more gets the whole state.
/// With 256 players who each do something in every step, that is after 32 steps.
pub const MAX_TURNS: usize = 8_192;
/// The most commands of one player that wait.
pub const MAX_WAITING: usize = 256;
/// How many steps a client may run ahead of what the server confirmed.
pub const MAX_LEAD: u64 = 60;

/// The most commands of one player in one step. The others wait for the next.
const PER_STEP: usize = 16;
