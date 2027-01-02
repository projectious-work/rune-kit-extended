//! Conversations between people (`talks`): their messages, the days and the unread ones between
//! them, the list of talks, and questions with answers and votes.
//!
//! The host holds the truth and the network. Everything in a message counts as written by a
//! stranger.

mod forum;
mod message;
mod rows;
mod text;
mod topics;

pub use forum::{Answer, AnswerOrder, Question};
pub use message::{Reaction, SendState, TalkMessage, TalkQuote, TalkReplies};
pub use text::{TalkMention, TalkText};
pub use topics::{Talk, TalkKind, TalkSection};

pub(crate) use forum::in_order;
pub(crate) use rows::{Row, day, rows};
pub(crate) use text::{PIECES, Piece, clip, meets};
