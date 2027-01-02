//! The stories of conversations between people (`talks@v1`).

use rune::{El, col};
use rune_kit::Kit;

use super::Story;
use crate::view::talk::{story_channels, story_question, story_talk};
use crate::view::tokens::measures;

fn page(kit: &Kit, story: El) -> El {
    col()
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .child(story)
}

const fn story(
    id: &'static str,
    component: &'static str,
    variant: &'static str,
    build: fn(&Kit) -> El,
) -> Story {
    Story {
        id,
        component,
        variant,
        states: &[],
        feature: "talks",
        fixture: "fixed texts",
        seed: 0,
        controls: &[],
        expected: &[],
        build,
    }
}

pub(super) fn stories() -> Vec<Story> {
    vec![
        Story {
            states: &["a reaction of the user", "a thread", "someone is typing"],
            controls: &["Tab", "Enter", "Shift+Enter", "Escape", "Up"],
            expected: &[("feed", "Messages"), ("button", "Answers: 2")],
            ..story("talks.talk.read", "TalkView", "read", |kit| {
                page(kit, story_talk(kit))
            })
        },
        Story {
            states: &["unread", "muted", "chosen"],
            controls: &["Tab", "Up", "Down", "Enter"],
            expected: &[
                ("tree", "Conversations"),
                ("tree-item", "Sales, 3 unread, 1 for you"),
            ],
            ..story("talks.channels.unread", "ChannelList", "unread", |kit| {
                page(kit, story_channels(kit))
            })
        },
        Story {
            states: &["the best answer", "voted"],
            controls: &["Tab", "Enter", "Shift+Enter"],
            expected: &[("heading", "How do I print on A5?"), ("group", "Votes: 7")],
            ..story(
                "talks.question.answered",
                "QuestionPage",
                "answered",
                |kit| page(kit, story_question(kit)),
            )
        },
    ]
}
