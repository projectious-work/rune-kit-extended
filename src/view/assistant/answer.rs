//! One message as it is drawn.

use crate::view::tokens::Readable;
use rune::{El, LiveRegion, Tx, col, icon, row, text};
use rune_kit::{ButtonVariant, Kit, glyphs};

use super::conversation::{ConversationEvent, Link};
use super::message::{AnswerEnd, Author, Message, StepState, Thin};
use super::parts::{file, named, quiet, shown, whole, word_button};
use super::sources::{card_key, cited, sources};
use super::steps::steps;
use crate::model::base::effort::Room;
use crate::view::document::{LinkTarget, passage};
use crate::view::messages::{AssistantMessages, fill};
use crate::view::tokens::measures;

/// The most of the width that a question takes.
const QUESTION: f32 = 0.85;

/// What the user wrote, as they wrote it.
fn question(message: &Message, kit: &Kit, room: &Room, messages: &AssistantMessages) -> El {
    let layout = measures(kit);
    let files = (!message.files.is_empty()).then(|| {
        let all = message.files.iter();
        let all = all.map(|f| {
            file(kit, &named(message, &f.name), &named(message, &f.detail))
                .role("listitem")
                .label(named(message, &f.name))
        });
        row()
            .role("list")
            .label(messages.files.clone())
            .flex_wrap()
            .justify_end()
            .max_w_full()
            .gap(layout.space.related)
            .children(all.collect::<Vec<_>>())
    });
    let words = match &message.thin {
        Some(Thin::Plain(words)) => words,
        Some(Thin::Document(_)) | None => &message.question,
    };
    let bubble = (!message.question.is_empty()).then(|| {
        col()
            .max_w_frac(QUESTION)
            .min_w(0.0)
            .padding(layout.space.group)
            .radius(layout.shape.overlay)
            .fill(kit.c.hover)
            .children(whole(kit, room, words))
    });
    col()
        .self_stretch()
        .items_end()
        .gap(layout.space.related)
        .children(files)
        .children(bubble)
}

/// Opens the source that a link cites, or passes the link on.
fn follow<S: 'static>(
    link: &Link<S>,
    s: &mut S,
    message: &crate::model::base::Id,
    target: LinkTarget,
    tx: &mut Tx,
) {
    if let LinkTarget::Anchor(anchor) = &target
        && let Some(message) = (link.get_mut)(s).find_mut(message)
        && let Some(id) = cited(message, anchor).map(|source| source.id.clone())
    {
        message.source_open = Some(id);
        let card = card_key(message);
        tx.scroll_into_view(card);
        return;
    }
    let event = ConversationEvent::Link {
        answer: message.clone(),
        target,
    };
    link.tell(s, event, tx);
}

/// What is below a text that has ended: why it ended early, and what the user can do with it.
fn foot<S: 'static>(
    link: &Link<S>,
    message: &Message,
    kit: &Kit,
    messages: &AssistantMessages,
) -> Vec<El> {
    let layout = measures(kit);
    let note = |words: String| {
        row()
            .self_stretch()
            .items_start()
            .gap(layout.space.related)
            .child(icon(&glyphs::WARNING, layout.icon.regular).color(kit.c.warning.icon))
            .child(
                text(words)
                    .readable(kit)
                    .font(kit.ty.ui)
                    .color(kit.c.text_base)
                    .wrap()
                    .min_w(0.0)
                    .shrink(),
            )
    };
    let mut out = Vec::new();
    if message.cut {
        out.push(note(messages.cut.clone()));
    }
    match &message.end {
        Some(AnswerEnd::Failed(reason)) => {
            out.push(note(fill(&messages.failed, &[("reason", &shown(reason))])));
        }
        Some(AnswerEnd::Stopped) => out.push(quiet(kit, messages.stopped.clone())),
        Some(AnswerEnd::Done) | None => {}
    }
    if message.end.is_none() {
        return out;
    }
    let key = |part: &str| format!("{}/{part}", message.text_key());
    let mut buttons = Vec::new();
    if !message.text().is_empty() {
        let (link, id, said) = (link.clone(), message.id.clone(), messages.copied.clone());
        buttons.push(word_button(
            kit,
            key("copy"),
            messages.copy.clone(),
            ButtonVariant::Ghost,
            move |s: &mut S, tx: &mut Tx| {
                if let Some(message) = (link.get)(s).find(&id) {
                    tx.copy(message.text().to_owned());
                    tx.announce(said.clone(), LiveRegion::Polite);
                }
            },
        ));
    }
    if message.end != Some(AnswerEnd::Done) {
        let (link, id) = (link.clone(), message.id.clone());
        buttons.push(word_button(
            kit,
            key("retry"),
            messages.retry.clone(),
            ButtonVariant::Neutral,
            move |s: &mut S, tx: &mut Tx| {
                link.tell(s, ConversationEvent::Retry(id.clone()), tx);
            },
        ));
    }
    if !buttons.is_empty() {
        out.push(
            row()
                .flex_wrap()
                .gap(layout.space.related)
                .children(buttons),
        );
    }
    out
}

fn answer<S: 'static>(
    link: &Link<S>,
    message: &Message,
    (kit, room): (&Kit, &Room),
    messages: &AssistantMessages,
) -> El {
    let layout = measures(kit);
    let runs = message.end.is_none();
    let words = (!message.text().trim().is_empty()).then(|| {
        let (link, id) = (link.clone(), message.id.clone());
        let document = match &message.thin {
            Some(Thin::Plain(words)) => {
                return col().self_stretch().children(whole(kit, room, words));
            }
            Some(Thin::Document(document)) => document,
            None => &message.text,
        };
        passage(document, kit, runs, move |s: &mut S, target, tx| {
            follow(&link, s, &id, target, tx);
        })
        .self_stretch()
        .min_w(0.0)
    });
    let busy = message.steps.iter().any(|s| s.state == StepState::Running);
    let waits = runs && words.is_none() && !busy;
    let waits = waits.then(|| quiet(kit, messages.waiting.clone()));
    col()
        .self_stretch()
        .gap(layout.space.group)
        .busy(runs)
        .children(steps(link, message, (kit, room), messages))
        .children(words)
        .children(waits)
        .children(sources(link, message, (kit, room), messages))
        .children(foot(link, message, kit, messages))
}

/// A message with its author. The place of a question already says who wrote it.
pub(super) fn message<S: 'static>(
    link: &Link<S>,
    message: &Message,
    (kit, room): (&Kit, &Room),
    messages: &AssistantMessages,
) -> El {
    let (author, content) = match message.author {
        Author::User => (&messages.you, question(message, kit, room, messages)),
        Author::Assistant => (
            &messages.assistant,
            answer(link, message, (kit, room), messages),
        ),
    };
    let layout = measures(kit);
    let mut all = col()
        .key(message.text_key())
        .role("article")
        .label(author.clone())
        .self_stretch()
        .min_w(0.0)
        .gap(layout.space.related);
    if message.author == Author::Assistant {
        let name = text(author.clone())
            .readable(kit)
            .font(kit.ty.ui_medium)
            .color(kit.c.text_base);
        all = all.child(
            row()
                .items_center()
                .gap(layout.space.related)
                .child(icon(&glyphs::SPARKLE, layout.icon.regular).color(kit.c.icon_accent))
                .child(name),
        );
    }
    all.child(content)
}
