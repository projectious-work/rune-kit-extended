//! Module `view.mailbox`: the messages of a mailbox, the open one, and the one that the user writes
//! (`mailbox`).
//!
//! The library fetches, sends and stores nothing. The host passes the messages on and does what the user
//! wants.

mod action;
mod letter;
mod list;
mod parts;
mod rows;
mod state;
mod view;

pub use action::{MailAction, MailEvent, MailSwipe};
pub use state::MailboxState;
pub use view::{MailLayout, MailboxView};
