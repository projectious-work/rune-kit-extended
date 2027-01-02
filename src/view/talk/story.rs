//! The pictures of this module for the catalogue of stories. They take no input: a handler of a view
//! expects the state in the host, which a story has not.

use rune::{El, col};
use rune_kit::Kit;

use super::{
    ChannelList, ChannelsState, QuestionPage, QuestionState, TalkLimits, TalkState, TalkView,
};
use crate::model::base::{Id, Person};
use crate::model::form::Attachment;
use crate::model::talk::{
    Answer, Question, Reaction, Talk, TalkKind, TalkMessage, TalkReplies, TalkSection, TalkText,
};
use crate::model::time::{Instant, Zone};
use crate::view::tokens::measures;

/// Room for a view that fills its place, in rows.
const HEIGHT: f32 = 16.0;
const MINUTE: i64 = 60_000;

fn person(id: &str, name: &str) -> Person {
    Person::new(Id::new(id), name)
}

fn at(minute: i64) -> Instant {
    Instant::from_millis(minute * MINUTE).unwrap_or(Instant::EPOCH)
}

fn frame(view: El, kit: &Kit) -> El {
    col()
        .w_full()
        .h(measures(kit).size.row * HEIGHT)
        .child(view)
        .inert()
}

pub(in crate::view) fn story_talk(kit: &Kit) -> El {
    let (me, ann) = (person("me", "Mira Vale"), person("ann", "Ann Lee"));
    let limits = TalkLimits::default();
    let mut state = TalkState::new("story-talk", Id::new("me"), Zone::utc(), limits);
    state.set_now(at(600));
    let words = TalkText::new("@Mira, is the offer out?").mention("@Mira", "me");
    let first = TalkMessage::new("1", ann.clone(), at(550), words)
        .reactions(vec![Reaction::new("like", vec![me.clone()])])
        .replies(TalkReplies::new(2));
    let second = TalkMessage::new("2", me, at(560), "Yes, here it is.")
        .files(vec![Attachment::new("f", "offer.pdf").detail("240 KB")]);
    // Two short messages are within every limit.
    let _ = state.set_messages(vec![first, second], false);
    state.set_typing(vec![ann]);
    let view = TalkView::new(|s: &TalkState| s, |s: &mut TalkState| s);
    let view = view.title("Kassel", "").still();
    frame(view.build(&state, kit, &mut Vec::new()), kit)
}

pub(in crate::view) fn story_channels(kit: &Kit) -> El {
    let mut state = ChannelsState::new("story-list", Zone::utc());
    let ann = TalkKind::Direct(person("ann", "Ann Lee"));
    let sections = vec![
        TalkSection::new(
            "c",
            "Channels",
            vec![
                Talk::new("sales", "Sales", TalkKind::Channel).unread(3, 1),
                Talk::new("board", "Board", TalkKind::Private).muted(true),
            ],
        ),
        TalkSection::new(
            "d",
            "Direct",
            vec![
                Talk::new("ann", "Ann Lee", ann)
                    .detail("Thank you!")
                    .online(true),
            ],
        ),
    ];
    // Three talks are within every limit.
    let _ = state.set_sections(sections);
    state.choose(Some(Id::new("sales")));
    let view = ChannelList::new(|s: &ChannelsState| s, |s: &mut ChannelsState| s).still();
    frame(view.build(&state, kit), kit)
}

pub(in crate::view) fn story_question(kit: &Kit) -> El {
    let ann = person("ann", "Ann Lee");
    let asked = TalkMessage::new("q", ann.clone(), at(500), "The label is cut off.");
    let question = Question::new("How do I print on A5?", asked).votes(4, None);
    let (me, limits) = (Id::new("me"), TalkLimits::default());
    let mut state = QuestionState::new("story-page", me, Zone::utc(), question, limits);
    state.set_now(at(600));
    let answer = TalkMessage::new("a", ann, at(520), "Choose the tray first.");
    // One short answer is within every limit.
    let _ = state.set_answers(vec![Answer::new(answer).votes(7, Some(true)).best(true)]);
    let view = QuestionPage::new(|s: &QuestionState| s, |s: &mut QuestionState| s).still();
    frame(view.build(&state, kit, &mut Vec::new()), kit)
}
