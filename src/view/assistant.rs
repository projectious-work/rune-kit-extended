//! Module `view.assistant`: a conversation with an AI service (`ai-conversation`): answers as they
//! arrive, their sources, what an agent did, and actions that wait for approval.
//!
//! The host talks to the service. Everything that an answer holds counts as written by a stranger:
//! nothing in it opens, loads or runs anything by itself.

mod answer;
mod composer;
mod conversation;
mod message;
mod parts;
mod sources;
mod state;
mod steps;
#[cfg(feature = "stories")]
mod story;

pub use conversation::{Conversation, ConversationEvent};
pub use message::{AnswerEnd, AttachedFile, Author, Message, Source, Step, StepState};
pub use state::{ConversationLimits, ConversationState};
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_conversation;
