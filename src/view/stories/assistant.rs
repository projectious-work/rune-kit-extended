//! The story of the conversation with an AI service (`ai-conversation@v1`).

use rune::{El, col};
use rune_kit::Kit;

use super::Story;
use crate::view::assistant::story_conversation;
use crate::view::tokens::measures;

fn conversation(kit: &Kit) -> El {
    col()
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .child(story_conversation(kit))
}

pub(super) fn stories() -> Vec<Story> {
    vec![Story {
        id: "assistant.conversation.answered",
        component: "Conversation",
        variant: "answered",
        states: &["answer complete", "steps closed"],
        feature: "assistant",
        fixture: "fixed texts",
        seed: 0,
        controls: &["Tab", "Enter", "Shift+Enter"],
        expected: &[("button", "Steps: 1"), ("button", "Source 1: Order list")],
        build: conversation,
    }]
}
