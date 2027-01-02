//! One message of a conversation between people.

use std::collections::HashSet;

use super::text::TalkText;
use crate::model::base::{Id, Person};
use crate::model::form::Attachment;
use crate::model::time::Instant;

/// How far a message of the user came.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SendState {
    /// It is on its way.
    Sending,
    /// It is with the service. Messages of others are always so.
    #[default]
    Sent,
    /// Someone read it, without the host saying who did.
    Read,
    /// It could not be sent. The reason is in words for the user.
    Failed(String),
}

/// What an answer quotes of the message to which it belongs.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TalkQuote {
    /// The message.
    pub id: Id,
    /// Who wrote it.
    pub author: String,
    /// Its words, or the first of them.
    pub text: String,
}

impl TalkQuote {
    /// A quote of the message `id`.
    pub fn new(id: Id, author: impl Into<String>, text: impl Into<String>) -> TalkQuote {
        TalkQuote {
            id,
            author: author.into(),
            text: text.into(),
        }
    }
}

/// How often a sign was given to a message, and by whom.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reaction {
    /// The sign, one of those that the view knows from the host.
    pub sign: Id,
    /// Who gave it, as far as the host knows.
    pub who: Vec<Person>,
    /// How many gave it. It can be more than `who` names.
    pub count: usize,
}

impl Reaction {
    /// A sign that these people gave.
    pub fn new(sign: impl Into<String>, who: Vec<Person>) -> Reaction {
        Reaction {
            sign: Id::new(sign),
            count: who.len(),
            who,
        }
    }

    /// The same, given by this many people, of whom some are not named.
    #[must_use]
    pub fn count(mut self, count: usize) -> Reaction {
        self.count = count.max(self.who.len());
        self
    }

    /// Whether this person gave it.
    pub fn is_from(&self, person: &Id) -> bool {
        self.who.iter().any(|who| who.id() == person)
    }
}

/// The answers in the thread of a message.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TalkReplies {
    /// How many there are.
    pub count: usize,
    /// How many of them the user has not read.
    pub unread: usize,
    /// When the last one was written.
    pub last: Option<Instant>,
}

impl TalkReplies {
    /// This many answers, all of them read.
    pub fn new(count: usize) -> TalkReplies {
        TalkReplies {
            count,
            unread: 0,
            last: None,
        }
    }

    /// With this many that the user has not read.
    #[must_use]
    pub fn unread(mut self, unread: usize) -> TalkReplies {
        self.unread = unread;
        self
    }

    /// The last one was written then.
    #[must_use]
    pub fn last(mut self, last: Instant) -> TalkReplies {
        self.last = Some(last);
        self
    }
}

/// A message. The host makes it from what its service says.
///
/// ```
/// # use rune_kit_extended::model::base::{Id, Person};
/// # use rune_kit_extended::model::talk::{TalkMessage, TalkText};
/// # use rune_kit_extended::model::time::Instant;
/// let ann = Person::new(Id::new("ann"), "Ann Lee");
/// let at = Instant::parse("2027-01-02T09:30:00Z").unwrap();
/// let words = TalkText::new("@Bob, is the offer out?").mention("@Bob", "bob");
/// let message = TalkMessage::new("17", ann, at, words).edited(true);
/// # assert_eq!(message.text.mentions.len(), 1);
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TalkMessage {
    /// Unique in its conversation.
    pub id: Id,
    /// Who wrote it.
    pub author: Person,
    /// When it was sent.
    pub sent: Instant,
    /// Its words.
    pub text: TalkText,
    /// How far it came.
    pub state: SendState,
    /// Whether the words were changed after it was sent.
    pub edited: bool,
    /// Whether it was deleted. Its words, files and signs are not shown then.
    pub deleted: bool,
    /// The message that it answers.
    pub quote: Option<TalkQuote>,
    /// The signs that people gave it. Of two with one identity the first counts.
    pub reactions: Vec<Reaction>,
    /// The files that came with it. Of two with one identity the first counts.
    pub files: Vec<Attachment>,
    /// The thread that began with it.
    pub replies: Option<TalkReplies>,
    /// Whether the user may change its words.
    pub editable: bool,
    /// Whether the user may delete it.
    pub deletable: bool,
}

impl TalkMessage {
    /// A message that was sent.
    pub fn new(
        id: impl Into<String>,
        author: Person,
        sent: Instant,
        text: impl Into<TalkText>,
    ) -> TalkMessage {
        TalkMessage {
            id: Id::new(id),
            author,
            sent,
            text: text.into(),
            state: SendState::Sent,
            edited: false,
            deleted: false,
            quote: None,
            reactions: Vec::new(),
            files: Vec::new(),
            replies: None,
            editable: false,
            deletable: false,
        }
    }

    /// Takes away what has an identity that stands in it already.
    pub(crate) fn tidy(&mut self) {
        let mut known = HashSet::new();
        self.reactions.retain(|one| known.insert(one.sign.clone()));
        known.clear();
        self.files.retain(|file| known.insert(file.id.clone()));
    }

    /// How far it came.
    #[must_use]
    pub fn state(mut self, state: SendState) -> TalkMessage {
        self.state = state;
        self
    }

    /// Whether the words were changed after it was sent.
    #[must_use]
    pub fn edited(mut self, edited: bool) -> TalkMessage {
        self.edited = edited;
        self
    }

    /// Whether it was deleted.
    #[must_use]
    pub fn deleted(mut self, deleted: bool) -> TalkMessage {
        self.deleted = deleted;
        self
    }

    /// The message that it answers.
    #[must_use]
    pub fn quote(mut self, quote: TalkQuote) -> TalkMessage {
        self.quote = Some(quote);
        self
    }

    /// The signs that people gave it.
    #[must_use]
    pub fn reactions(mut self, reactions: Vec<Reaction>) -> TalkMessage {
        self.reactions = reactions;
        self
    }

    /// The files that came with it.
    #[must_use]
    pub fn files(mut self, files: Vec<Attachment>) -> TalkMessage {
        self.files = files;
        self
    }

    /// The thread that began with it.
    #[must_use]
    pub fn replies(mut self, replies: TalkReplies) -> TalkMessage {
        self.replies = Some(replies);
        self
    }

    /// Whether the user may change its words.
    #[must_use]
    pub fn editable(mut self, editable: bool) -> TalkMessage {
        self.editable = editable;
        self
    }

    /// Whether the user may delete it.
    #[must_use]
    pub fn deletable(mut self, deletable: bool) -> TalkMessage {
        self.deletable = deletable;
        self
    }
}
