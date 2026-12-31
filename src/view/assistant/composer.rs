//! The field for the next question.

use rune::{El, Tx, col, row};
use rune_kit::glyphs;
use rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, TextArea};

use super::conversation::{ConversationEvent, Link};
use super::message::{AnswerEnd, AttachedFile, Author};
use super::parts::{file, quiet, shown, word_button};
use super::state::ConversationState;
use crate::view::messages::{AssistantMessages, fill};
use crate::view::tokens::measures;

/// The lines of the field, at least and at most.
const LINES: (usize, usize) = (2, 8);

fn send<S: 'static>(link: &Link<S>, s: &mut S, tx: &mut Tx) {
    // Without a host that listens the question would be lost.
    if !link.listens() {
        return;
    }
    let state = (link.get_mut)(s);
    if let Some((text, files)) = state.take_draft() {
        // Who asks wants to see the answer.
        state.following = true;
        tx.scroll_to_bottom(super::conversation::scroll_key(&state.key));
        focus(&state.key, tx);
        link.tell(s, ConversationEvent::Send { text, files }, tx);
    }
}

/// Back to the field: a button that sent or stopped gives way to the other one, and Return leaves
/// the field.
fn focus(key: &str, tx: &mut Tx) {
    tx.focus(format!("{key}/question"), false);
}

/// How the running answer stands, or the newest one. A screen reader says it when it changes, and not each word of the
/// answer as it arrives.
fn status(state: &ConversationState, messages: &AssistantMessages) -> String {
    if state.refused {
        return messages.refused.clone();
    }
    if state.over() > 0 {
        let count = state.over().to_string();
        return fill(&messages.too_long, &[("count", &count)]);
    }
    // An answer that is written again may stand above others.
    let newest = state.messages().last();
    let newest = newest.filter(|message| message.author == Author::Assistant);
    let Some(answer) = state.answering().or(newest) else {
        return String::new();
    };
    match &answer.end {
        None => messages.answering.clone(),
        Some(AnswerEnd::Done) => messages.done.clone(),
        Some(AnswerEnd::Stopped) => messages.stopped.clone(),
        Some(AnswerEnd::Failed(reason)) => fill(&messages.failed, &[("reason", &shown(reason))]),
    }
}

/// The files that go with the question, each with a button that takes it away.
fn files<S: 'static>(
    link: &Link<S>,
    state: &ConversationState,
    kit: &Kit,
    messages: &AssistantMessages,
) -> Option<El> {
    if state.files.is_empty() {
        return None;
    }
    let layout = measures(kit);
    let one = |f: &AttachedFile| {
        let name = shown(&f.name);
        let (link, id) = (link.clone(), f.id.clone());
        let remove = IconButton::new(&glyphs::CLOSE)
            .variant(IconButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .on_press(move |s: &mut S, _: &mut Tx| (link.get_mut)(s).detach(&id))
            .build(kit)
            .min_h(layout.target)
            .min_w(layout.target)
            .label(fill(&messages.remove_file, &[("name", &name)]))
            .key(format!("{}/file/{}/remove", state.key, f.id.key_part()));
        file(kit, &f.name, &f.detail)
            .role("listitem")
            .label(name)
            .key(format!("{}/file/{}", state.key, f.id.key_part()))
            .child(remove)
    };
    Some(
        row()
            .key(format!("{}/files", state.key))
            .role("list")
            .label(messages.files.clone())
            .self_stretch()
            .flex_wrap()
            .gap(layout.space.related)
            .children(state.files.iter().map(one).collect::<Vec<_>>()),
    )
}

pub(super) fn composer<S: 'static>(
    link: &Link<S>,
    state: &ConversationState,
    attaches: bool,
    kit: &Kit,
    messages: &AssistantMessages,
) -> El {
    let layout = measures(kit);
    let key = |part: &str| format!("{}/{part}", state.key);
    let (edit, typed, submits) = (link.get_mut, link.get_mut, link.clone());
    let field = TextArea::new(&state.draft)
        .label(messages.question.clone())
        .placeholder(messages.question.clone())
        .auto_grow(LINES.0, LINES.1)
        .width(None)
        .invalid(state.over() > 0 || state.refused)
        .on_edit(move |s: &mut S| &mut edit(s).draft)
        .on_change(move |s: &mut S, _| typed(s).typed())
        .on_submit(move |s: &mut S, tx| send(&submits, s, tx))
        .build(kit)
        .key(key("question"));
    let attach = attaches.then(|| {
        let link = link.clone();
        word_button(
            kit,
            key("attach"),
            messages.attach.clone(),
            ButtonVariant::Neutral,
            move |s: &mut S, tx: &mut Tx| link.tell(s, ConversationEvent::Attach, tx),
        )
    });
    let button = if state.answering().is_some() {
        let link = link.clone();
        Button::new(messages.stop.clone())
            .variant(ButtonVariant::Neutral)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                focus(&(link.get)(s).key, tx);
                link.tell(s, ConversationEvent::Stop, tx);
            })
            .build(kit)
            .key(key("stop"))
    } else {
        let link = link.clone();
        Button::new(messages.send.clone())
            .variant(ButtonVariant::Contrast)
            .press_on_return(true)
            .disabled(!state.can_send() || !link.listens())
            .on_press(move |s: &mut S, tx: &mut Tx| send(&link, s, tx))
            .build(kit)
            .key(key("send"))
    };
    let said = quiet(kit, status(state, messages))
        .key(key("status"))
        .role("status")
        .single_line()
        .min_w(0.0)
        .shrink();
    let line = row()
        .key(key("actions"))
        .self_stretch()
        .items_center()
        .justify_between()
        .gap(layout.space.group)
        .child(
            row()
                .grow(1.0)
                .min_w(0.0)
                .items_center()
                .gap(layout.space.group)
                .children(attach)
                .child(said),
        )
        .child(button.min_h(layout.target));
    col()
        .key(key("composer"))
        .self_stretch()
        // The focus ring of the field needs the room.
        .padding(layout.ring())
        .gap(layout.space.related)
        .children(files(link, state, kit, messages))
        .child(field)
        .child(line)
}
