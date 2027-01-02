//! Module `view.talk`: conversations between people (`talks`): the messages with their threads,
//! signs and files, the field for the next one, the list of channels and talks, and questions with
//! answers and votes.
//!
//! The host holds the messages and the network; the views show them and report what the user wants.
//! Everything that someone wrote counts as written by a stranger: nothing in it opens, loads or
//! runs anything by itself.

mod act;
mod actions;
mod channels;
mod composer;
mod draft;
mod marks;
mod message;
mod parts;
mod question;
mod question_state;
mod rows;
mod signs;
mod state;
#[cfg(feature = "stories")]
mod story;
mod view;
mod weights;

pub use channels::{ChannelEvent, ChannelList, ChannelsState};
pub use draft::{DraftEvent, TalkDraft, TalkTarget};
pub use question::{QuestionEvent, QuestionPage};
pub use question_state::QuestionState;
pub use signs::TalkSign;
pub use state::{TalkLimits, TalkRead, TalkState};
#[cfg(feature = "stories")]
pub(in crate::view) use story::{story_channels, story_question, story_talk};
pub use view::{TalkEvent, TalkView};
