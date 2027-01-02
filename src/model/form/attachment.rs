//! What a list of attachments shows (`talks`).

use std::fmt;

use crate::model::base::Id;

/// How an attachment stands. Its debug output does not contain the reason.
#[derive(Clone, Default, PartialEq)]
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

impl fmt::Debug for AttachmentState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AttachmentState::Ready => f.write_str("Ready"),
            AttachmentState::Running(share) => f.debug_tuple("Running").field(share).finish(),
            AttachmentState::Failed(_) => f.write_str("Failed"),
        }
    }
}

/// A file that goes with a message. The host holds what is in it. Its debug output contains neither its
/// name nor its detail.
#[derive(Clone, PartialEq)]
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

impl fmt::Debug for Attachment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Attachment")
            .field("id", &self.id)
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tlk083_the_debug_output_holds_no_words() {
        let failed = AttachmentState::Failed("secret".into());
        let file = Attachment::new("7", "secret.pdf").detail("secret");
        let shown = format!("{:?}", file.state(failed));
        assert!(shown.contains('7') && shown.contains("Failed"), "{shown}");
        assert!(!shown.contains("secret"), "{shown}");
    }
}
