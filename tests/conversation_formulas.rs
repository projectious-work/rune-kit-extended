//! `ai-conversation`: formulas in the answers of an AI service, without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "assistant", feature = "math"))]

use rune_kit_extended::rune::{Cx, El, Env, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::assistant::{
    AnswerEnd, Conversation, ConversationLimits, ConversationState,
};

#[path = "support/editor_window.rs"]
mod window;

use window::{nodes, save, says, settle};

struct App {
    chat: ConversationState,
    dark: bool,
}

const SIZE: (f32, f32) = (800.0, 620.0);

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let chat = Conversation::new(|a: &App| &a.chat, |a: &mut App| &mut a.chat);
    col()
        .size(SIZE.0, SIZE.1)
        .padding(16.0)
        .fill(kit.c.bg_base)
        .child(chat.on_event(|_, _, _| {}).build(app, &kit))
}

fn run(dark: bool) -> Runtime<App> {
    let mut chat = ConversationState::new("c", ConversationLimits::default());
    chat.ask("q", "How do I solve a quadratic equation?", Vec::new())
        .unwrap();
    chat.begin("a").unwrap();
    let mut rt = Runtime::new(App { chat, dark }, view, SIZE, Env::new(dark, 1.0));
    settle(&mut rt);
    rt
}

fn set(rt: &mut Runtime<App>) -> usize {
    let all = nodes(rt).into_iter();
    all.filter(|n| n["role"] == "image" && n["name"].is_string())
        .count()
}

const ANSWER: [&str; 4] = [
    "An equation $a x^2 + b x + c = 0$ with $a \\ne 0$ has the ro",
    "ots\n\n$$\nx_{1,2} = \\frac{-b \\pm \\sq",
    "rt{b^2 - 4 a c}}{2 a}\n$$\n\nThe part \\(D = b^2 - 4 a c\\) says how many there",
    " are:\n\n- $D > 0$: two\n- $D = 0$: one\n- $D < 0$: none that is real\n",
];

#[test]
fn aic080_formulas_are_set_as_soon_as_they_are_whole() {
    let mut rt = run(false);
    let mut found = Vec::new();
    for part in ANSWER {
        rt.state.chat.append(part).unwrap();
        settle(&mut rt);
        found.push(set(&mut rt));
    }
    rt.state.chat.finish(AnswerEnd::Done);
    settle(&mut rt);
    assert_eq!(found, [2, 2, 4, 7]);
    assert_eq!(set(&mut rt), 7);
    assert!(!says(&mut rt, "pm"));
    save(&mut rt, "formulas", "conversation-light.png", SIZE);
    let mut rt = run(true);
    rt.state.chat.append(&ANSWER.concat()).unwrap();
    rt.state.chat.finish(AnswerEnd::Done);
    settle(&mut rt);
    save(&mut rt, "formulas", "conversation-dark.png", SIZE);
}
