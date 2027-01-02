//! What a list of attachments shows (`talks`).

use crate::model::base::Id;

/// How an attachment stands.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum AttachmentState {
    /// It is there.
    #[default]
    Ready,
    /// The host brings it or takes it away. The share that is done is from 0 to 1, if the host
    /// knows it.
    Running(Option<f32>),
    /// The host could not do it. The reason is in words for the user.
    Failed(String),
}

/// A file that goes with a message. The host holds what is in it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Attachment {
    /// Unique among the attachments of one message.
    pub id: Id,
    /// Its name.
    pub name: String,
    /// Its size or kind; empty if that says nothing.
    pub detail: String,
    /// How it stands.
    pub state: AttachmentState,
}

impl Attachment {
    /// A file that is there.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Attachment {
        Attachment {
            id: Id::new(id),
            name: name.into(),
            detail: String::new(),
            state: AttachmentState::Ready,
        }
    }

    /// Its size or kind.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Attachment {
        self.detail = detail.into();
        self
    }

    /// How it stands.
    #[must_use]
    pub fn state(mut self, state: AttachmentState) -> Attachment {
        self.state = state;
        self
    }

    /// Whether it is there, so that a message can go with it.
    pub fn is_ready(&self) -> bool {
        self.state == AttachmentState::Ready
    }
}
