//! Messages of a mailbox (`mailbox`): who wrote them, how they stand in days and threads, and the
//! addresses that a user types.
//!
//! The host fetches, sends and stores the messages. Everything that a message holds counts as written
//! by a stranger.

mod address;
mod letter;
mod list;
mod mail;
#[cfg(test)]
mod tests;

pub(crate) use address::same;
pub use address::{MAX_ADDRESS, MailAddress, is_address, read_addresses};
pub(crate) use letter::plain_as_markdown;
pub use letter::{MailBody, MailLetter};
pub use list::{MailList, MailPlace, MailRow, MailThread};
pub use mail::{MailColleague, MailLabel, MailLabelTone, MailSummary};
