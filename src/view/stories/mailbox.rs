//! The stories of the mailbox and of the message that the user writes (`mailbox@v1`).

use rune::{El, col};
use rune_kit::Kit;

use super::Story;
use crate::view::mailbox::{story_mail_composer, story_mailbox};
use crate::view::tokens::measures;

fn page(kit: &Kit, view: El) -> El {
    col()
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .child(view)
}

pub(super) fn stories() -> Vec<Story> {
    vec![
        Story {
            id: "mailbox.mailbox.open",
            component: "MailboxView",
            variant: "open",
            states: &["unread", "flagged", "message open"],
            feature: "mailbox",
            fixture: "fixed texts",
            seed: 0,
            controls: &["Up", "Down", "Enter", "Space", "Shift+Down", "Escape"],
            expected: &[("list-box", "Messages")],
            build: |kit| page(kit, story_mailbox(kit)),
        },
        Story {
            id: "mailbox.composer.saved",
            component: "MailComposer",
            variant: "saved",
            states: &["draft saved", "file ready"],
            feature: "mailbox",
            fixture: "fixed texts",
            seed: 0,
            controls: &["Tab", "Enter", "Backspace"],
            expected: &[("status", "Draft saved at 9:55")],
            build: |kit| page(kit, story_mail_composer(kit)),
        },
    ]
}
