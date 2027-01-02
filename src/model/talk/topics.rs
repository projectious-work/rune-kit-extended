//! The list of channels and talks.

use crate::model::base::{Id, Person};
use crate::model::time::Instant;

/// What a talk is.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TalkKind {
    /// A channel that everyone of a group can read.
    Channel,
    /// A channel that only some people can read.
    Private,
    /// A talk with one person.
    Direct(Person),
    /// A talk of several people.
    Group,
}

/// One channel or talk in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Talk {
    /// Unique in the list.
    pub id: Id,
    /// Its name.
    pub name: String,
    /// What it is.
    pub kind: TalkKind,
    /// The last words in it, or what it is about; empty if that is not shown.
    pub detail: String,
    /// When something was written last.
    pub last: Option<Instant>,
    /// How many messages the user has not read.
    pub unread: usize,
    /// How many of them name the user.
    pub mentions: usize,
    /// Whether the user wants to hear nothing of it. Its number of unread messages is quiet then.
    pub muted: bool,
    /// Whether the person of a direct talk is there now; `None` if the host does not know.
    pub online: Option<bool>,
}

impl Talk {
    /// A talk in which everything is read.
    pub fn new(id: impl Into<String>, name: impl Into<String>, kind: TalkKind) -> Talk {
        Talk {
            id: Id::new(id),
            name: name.into(),
            kind,
            detail: String::new(),
            last: None,
            unread: 0,
            mentions: 0,
            muted: false,
            online: None,
        }
    }

    /// The last words in it, or what it is about.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Talk {
        self.detail = detail.into();
        self
    }

    /// When something was written last.
    #[must_use]
    pub fn last(mut self, last: Instant) -> Talk {
        self.last = Some(last);
        self
    }

    /// How many messages the user has not read, and how many of them name the user.
    #[must_use]
    pub fn unread(mut self, unread: usize, mentions: usize) -> Talk {
        (self.unread, self.mentions) = (unread, mentions);
        self
    }

    /// Whether the user wants to hear nothing of it.
    #[must_use]
    pub fn muted(mut self, muted: bool) -> Talk {
        self.muted = muted;
        self
    }

    /// Whether the person of a direct talk is there now.
    #[must_use]
    pub fn online(mut self, online: bool) -> Talk {
        self.online = Some(online);
        self
    }
}

/// A part of the list with a title, such as the channels of one project.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TalkSection {
    /// Unique among the sections.
    pub id: Id,
    /// Its title.
    pub name: String,
    /// What stands in it, in the order of the host.
    pub talks: Vec<Talk>,
}

impl TalkSection {
    /// A section with these talks.
    pub fn new(id: impl Into<String>, name: impl Into<String>, talks: Vec<Talk>) -> TalkSection {
        TalkSection {
            id: Id::new(id),
            name: name.into(),
            talks,
        }
    }
}
