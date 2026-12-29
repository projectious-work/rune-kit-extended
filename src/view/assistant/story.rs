//! The picture of this module for the catalogue of stories. It takes no input: a handler of a view
//! expects the state in the host, which a story has not.

use rune::{El, col};
use rune_kit::Kit;

use super::{
    AnswerEnd, Conversation, ConversationLimits, ConversationState, Source, Step, StepState,
};
use crate::view::tokens::measures;

/// Room for a view that fills its place, in rows.
const HEIGHT: f32 = 16.0;

pub(in crate::view) fn story_conversation(kit: &Kit) -> El {
    let mut state = ConversationState::new("story-chat", ConversationLimits::default());
    // A few short messages are within every limit.
    let _ = state.ask("1", "Which orders are late?", Vec::new());
    let _ = state.begin("2");
    let _ = state.step(Step::new("s", "Read the order list").state(StepState::Done));
    let _ = state.source(Source::new("o", "Order list").place("orders.csv"));
    let _ = state.append("**Two** orders are late [1](#source-1).");
    state.finish(AnswerEnd::Done);
    let view = Conversation::new(|s: &ConversationState| s, |s: &mut ConversationState| s).still();
    col()
        .w_full()
        .h(measures(kit).size.row * HEIGHT)
        .child(view.build(&state, kit))
        .inert()
}
