//! Module `view.commands`: how far scripts and agents may use the application, and what they did
//! (`host-commands`).
//!
//! The host keeps a [`CommandDesk`](crate::model::command::CommandDesk) and decides what follows from the
//! events of the views. What a command asks of a person, the host shows with
//! [`ActionApproval`](crate::view::patterns::ActionApproval).

mod panel;
mod sign;
#[cfg(feature = "stories")]
mod story;

pub use panel::{CommandEvent, CommandPanel};
pub use sign::CommandSign;
#[cfg(feature = "stories")]
pub(super) use story::{story_open, story_shut, story_sign};
