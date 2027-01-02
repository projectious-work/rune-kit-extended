//! What a message is.

use rune::{Color, Icon, LiveRegion, Tx};
use rune_kit::{Kit, glyphs};

use crate::model::base::Id;
use crate::model::time::Instant;

/// The most messages that the center shows. It says when there are more.
pub const MAX_SHOWN: usize = 200;

/// How much a message matters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum NoticeLevel {
    /// Good to know.
    #[default]
    Info,
    /// Something is done.
    Success,
    /// Something may go wrong.
    Warning,
    /// Something went wrong.
    Error,
}

impl NoticeLevel {
    pub(super) fn sign(self, kit: &Kit) -> (&'static Icon, Color) {
        match self {
            NoticeLevel::Info => (&glyphs::INFO, kit.c.icon_accent),
            NoticeLevel::Success => (&glyphs::CIRCLE_CHECK, kit.c.success.icon),
            NoticeLevel::Warning => (&glyphs::WARNING, kit.c.warning.icon),
            NoticeLevel::Error => (&glyphs::CIRCLE_X, kit.c.danger.icon),
        }
    }
}

/// A message of the application, in the words of the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// Unique among the messages.
    pub id: Id,
    /// How much it matters.
    pub level: NoticeLevel,
    /// What happened, in one sentence.
    pub title: String,
    /// What the user should know about it.
    pub detail: Option<String>,
    /// The part of the application that it comes from.
    pub source: Option<String>,
    /// When it happened.
    pub at: Instant,
    /// Whether the user has seen it.
    pub read: bool,
    /// The label of the one action that it offers, such as "Open the report".
    pub action: Option<String>,
}

impl Notice {
    /// An unread message of the level [`NoticeLevel::Info`].
    pub fn new(id: impl Into<String>, title: impl Into<String>, at: Instant) -> Notice {
        Notice {
            id: Id::new(id),
            level: NoticeLevel::default(),
            title: title.into(),
            detail: None,
            source: None,
            at,
            read: false,
            action: None,
        }
    }

    /// How much it matters.
    #[must_use]
    pub fn level(mut self, level: NoticeLevel) -> Notice {
        self.level = level;
        self
    }

    /// What the user should know about it.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Notice {
        self.detail = Some(detail.into());
        self
    }

    /// The part of the application that it comes from.
    #[must_use]
    pub fn source(mut self, source: impl Into<String>) -> Notice {
        self.source = Some(source.into());
        self
    }

    /// The label of its action.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>) -> Notice {
        self.action = Some(label.into());
        self
    }

    /// Whether the user has seen it.
    #[must_use]
    pub fn read(mut self, read: bool) -> Notice {
        self.read = read;
        self
    }

    /// Tells a screen reader that this message has come. An error interrupts it, everything else
    /// waits. The host calls this once, when it adds the message.
    pub fn announce(&self, tx: &mut Tx) {
        let said = match &self.detail {
            Some(detail) => format!("{}. {detail}", self.title),
            None => self.title.clone(),
        };
        let region = if self.level == NoticeLevel::Error {
            LiveRegion::Assertive
        } else {
            LiveRegion::Polite
        };
        tx.announce(said, region);
    }
}
