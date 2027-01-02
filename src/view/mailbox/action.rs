//! What the host offers to do with messages, and what the user wants.

use rune::Icon;

use crate::model::base::Id;
use crate::model::base::target::LinkTarget;

/// The side of a row that a finger uncovers. On a screen read from right to left the sides change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MailSwipe {
    /// A swipe away from the start of the line.
    Start,
    /// A swipe towards it.
    End,
}

/// Something that the host can do with messages, such as putting them into an archive.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct MailAction {
    /// Names it in [`MailEvent::Action`].
    pub id: Id,
    /// Its name.
    pub label: String,
    /// Its sign.
    pub icon: Option<&'static Icon>,
    /// Whether it does harm, such as deleting.
    pub danger: bool,
    /// Whether it works for one message only, such as an answer. It shows with an open message.
    pub single: bool,
    /// The side of a row where a finger finds it.
    pub swipe: Option<MailSwipe>,
    /// The keys in the list, such as `e` or `mod+shift+a`.
    pub keys: Option<String>,
}

impl MailAction {
    /// An action for any number of messages.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> MailAction {
        MailAction {
            id: Id::new(id),
            label: label.into(),
            icon: None,
            danger: false,
            single: false,
            swipe: None,
            keys: None,
        }
    }

    /// Its sign.
    #[must_use]
    pub fn icon(mut self, icon: &'static Icon) -> MailAction {
        self.icon = Some(icon);
        self
    }

    /// Marks it as one that does harm.
    #[must_use]
    pub fn danger(mut self) -> MailAction {
        self.danger = true;
        self
    }

    /// Offers it for one message only.
    #[must_use]
    pub fn single(mut self) -> MailAction {
        self.single = true;
        self
    }

    /// Offers it to a finger that swipes a row. The first one of a side is done by a long swipe.
    #[must_use]
    pub fn swipe(mut self, side: MailSwipe) -> MailAction {
        self.swipe = Some(side);
        self
    }

    /// The keys that do it in the list, as Rune reads them. They win over those of the list.
    #[must_use]
    pub fn keys(mut self, keys: impl Into<String>) -> MailAction {
        self.keys = Some(keys.into());
        self
    }
}

/// What the user did or wants in a mailbox. Nothing but what is open and selected changes by itself:
/// the host decides, and passes on what came of it.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MailEvent {
    /// Opened a message. The host answers with
    /// [`MailboxState::show`](super::MailboxState::show) or
    /// [`MailboxState::failed`](super::MailboxState::failed). It comes again when the user tries again.
    Opened(Id),
    /// Went back from a message to the list.
    Closed,
    /// Selected other messages; [`MailboxState::selected`](super::MailboxState::selected) has them.
    Selected,
    /// Wants an action of the host done.
    Action {
        /// The [`MailAction`].
        action: Id,
        /// The messages, the newest first.
        mails: Vec<Id>,
    },
    /// Wants a flag on these messages, or none.
    Flagged {
        /// The messages, the newest first.
        mails: Vec<Id>,
        /// Whether they get the flag.
        on: bool,
    },
    /// Wants these messages read, or not read.
    Read {
        /// The messages, the newest first.
        mails: Vec<Id>,
        /// Whether they count as read.
        on: bool,
    },
    /// Allowed the pictures from outside in the open message. The view asks the host for them now.
    PicturesAllowed {
        /// The message.
        mail: Id,
        /// Whether the host should allow them in every message of this sender.
        always: bool,
    },
    /// Wants to open the address of a link. Nothing opens by itself.
    Link {
        /// The message.
        mail: Id,
        /// Where it leads.
        target: LinkTarget,
    },
    /// Wants to see a file of the open message.
    FileOpened {
        /// The message.
        mail: Id,
        /// The file.
        file: Id,
    },
    /// Wants a file of the open message saved.
    FileSaved {
        /// The message.
        mail: Id,
        /// The file.
        file: Id,
    },
}

impl std::fmt::Debug for MailEvent {
    /// Without the address of a link, which may be confidential.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut many = |name, mails: &[Id], on| write!(f, "{name}({} mails, {on})", mails.len());
        match self {
            MailEvent::Opened(mail) => write!(f, "Opened({mail:?})"),
            MailEvent::Closed => f.write_str("Closed"),
            MailEvent::Selected => f.write_str("Selected"),
            MailEvent::Action { action, mails } => {
                write!(f, "Action({action:?}, {} mails)", mails.len())
            }
            MailEvent::Flagged { mails, on } => many("Flagged", mails, *on),
            MailEvent::Read { mails, on } => many("Read", mails, *on),
            MailEvent::PicturesAllowed { mail, always } => {
                write!(f, "PicturesAllowed({mail:?}, always: {always})")
            }
            MailEvent::Link { mail, .. } => write!(f, "Link({mail:?})"),
            MailEvent::FileOpened { mail, file } => write!(f, "FileOpened({mail:?}, {file:?})"),
            MailEvent::FileSaved { mail, file } => write!(f, "FileSaved({mail:?}, {file:?})"),
        }
    }
}
