//! Messages of a mailbox (`mailbox`): who wrote them, how they stand in days and threads, and the
//! addresses that a user types.
//!
//! The host fetches, sends and stores the messages. Everything that a message holds counts as written
//! by a stranger.

mod address;
mod list;
mod mail;
#[cfg(test)]
mod tests;

pub use address::{MAX_ADDRESS, MailAddress, is_address, read_addresses};
pub use list::{MailList, MailPlace, MailRow, MailThread};
pub use mail::{MailColleague, MailLabel, MailLabelTone, MailSummary};
