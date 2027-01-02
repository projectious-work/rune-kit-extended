//! Module `view.mailbox`: the messages of a mailbox, the open one, and the one that the user writes
//! (`mailbox`).
//!
//! The library fetches, sends and stores nothing. The host passes the messages on and does what the user
//! wants.

mod action;
mod composer;
mod draft;
mod letter;
mod list;
mod markdown;
mod parts;
mod recipients;
mod rows;
mod state;
#[cfg(feature = "stories")]
mod story;
mod view;

pub use action::{MailAction, MailEvent, MailSwipe};
pub use composer::{MailComposer, MailDraftEvent};
pub use draft::{MailDraft, MailDraftState, MailDraftStatus, MailField};
pub use state::MailboxState;
#[cfg(feature = "stories")]
pub(in crate::view) use story::{story_mail_composer, story_mailbox};
pub use view::{MailLayout, MailboxView};
