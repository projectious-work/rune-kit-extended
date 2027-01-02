//! What a list knows of a message.

use std::fmt;

use super::address::MailAddress;
use crate::model::base::Id;
use crate::model::time::Instant;

/// How a label looks. Its name says what it means, so the color is only a help for the eye.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MailLabelTone {
    /// Quiet.
    #[default]
    Neutral,
    /// The color of information.
    Info,
    /// The color of success.
    Success,
    /// The color of a warning.
    Warning,
    /// The color of danger.
    Danger,
}

/// A label of a message, such as a project or a state.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MailLabel {
    /// Its name.
    pub name: String,
    /// How it looks.
    pub tone: MailLabelTone,
}

impl fmt::Debug for MailLabel {
    /// Without the name, which may be confidential.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MailLabel({:?})", self.tone)
    }
}

impl MailLabel {
    /// A quiet label.
    pub fn new(name: impl Into<String>) -> MailLabel {
        MailLabel {
            name: name.into(),
            tone: MailLabelTone::Neutral,
        }
    }

    /// Another look.
    #[must_use]
    pub fn tone(mut self, tone: MailLabelTone) -> MailLabel {
        self.tone = tone;
        self
    }
}

/// Someone else of the team who has the same message open.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MailColleague {
    /// The name.
    pub name: String,
    /// Whether they write an answer. Otherwise they read.
    pub answers: bool,
}

impl fmt::Debug for MailColleague {
    /// Without the name, which may be confidential.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MailColleague(answers: {})", self.answers)
    }
}

impl MailColleague {
    /// Someone who reads the message.
    pub fn reading(name: impl Into<String>) -> MailColleague {
        MailColleague {
            name: name.into(),
            answers: false,
        }
    }

    /// Someone who writes an answer.
    pub fn answering(name: impl Into<String>) -> MailColleague {
        MailColleague {
            name: name.into(),
            answers: true,
        }
    }
}

/// A message as it stands in a list. The host asks its server for no more until the user opens it.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MailSummary {
    /// Unique among the messages.
    pub id: Id,
    /// The thread it belongs to; messages with the same one stand together.
    pub thread: Option<Id>,
    /// Who wrote it, or in a folder of sent messages who got it.
    pub who: MailAddress,
    /// What it is about; may be empty.
    pub subject: String,
    /// How its text begins; may be empty.
    pub preview: String,
    /// When it arrived.
    pub at: Instant,
    /// Whether the user has not read it.
    pub unread: bool,
    /// Whether the user wants to come back to it.
    pub flagged: bool,
    /// Whether files go with it.
    pub attachments: bool,
    /// Its labels.
    pub labels: Vec<MailLabel>,
}

impl fmt::Debug for MailSummary {
    /// Without people and texts, which may be confidential.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailSummary")
            .field("id", &self.id)
            .field("thread", &self.thread)
            .field("at", &self.at)
            .field("unread", &self.unread)
            .field("flagged", &self.flagged)
            .finish_non_exhaustive()
    }
}

impl MailSummary {
    /// A message that was read and belongs to no thread.
    pub fn new(
        id: impl Into<String>,
        who: MailAddress,
        subject: impl Into<String>,
        at: Instant,
    ) -> MailSummary {
        MailSummary {
            id: Id::new(id),
            thread: None,
            who,
            subject: subject.into(),
            preview: String::new(),
            at,
            unread: false,
            flagged: false,
            attachments: false,
            labels: Vec::new(),
        }
    }

    /// The thread it belongs to.
    #[must_use]
    pub fn thread(mut self, thread: impl Into<String>) -> MailSummary {
        self.thread = Some(Id::new(thread));
        self
    }

    /// How its text begins.
    #[must_use]
    pub fn preview(mut self, preview: impl Into<String>) -> MailSummary {
        self.preview = preview.into();
        self
    }

    /// Whether the user has not read it.
    #[must_use]
    pub fn unread(mut self, unread: bool) -> MailSummary {
        self.unread = unread;
        self
    }

    /// Whether the user wants to come back to it.
    #[must_use]
    pub fn flagged(mut self, flagged: bool) -> MailSummary {
        self.flagged = flagged;
        self
    }

    /// Whether files go with it.
    #[must_use]
    pub fn attachments(mut self, attachments: bool) -> MailSummary {
        self.attachments = attachments;
        self
    }

    /// One more label.
    #[must_use]
    pub fn label(mut self, label: MailLabel) -> MailSummary {
        self.labels.push(label);
        self
    }
}
