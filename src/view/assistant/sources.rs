//! What an answer is based on.

use crate::view::tokens::Readable;
use rune::{El, Tx, col, row, text};
use rune_kit::{ButtonVariant, Kit};

use super::conversation::{ConversationEvent, Link};
use super::message::{Message, Source};
use super::parts::{named, part, quiet, word_button};
use crate::model::base::effort::Room;
use crate::view::messages::{AssistantMessages, fill};
use crate::view::tokens::measures;

/// The start of the place in an answer that cites a source: `#source-1` is the first one.
const CITES: &str = "source-";

/// The source that a link of the answer cites.
pub(super) fn cited<'a>(message: &'a Message, anchor: &str) -> Option<&'a Source> {
    let number: usize = anchor.strip_prefix(CITES)?.parse().ok()?;
    message.sources.get(number.checked_sub(1)?)
}

fn key(message: &Message, source: &Source) -> String {
    format!("{}/source/{}", message.text_key(), source.id.key_part())
}

/// The key of the card with the passage.
pub(super) fn card_key(message: &Message) -> String {
    format!("{}/source-open", message.text_key())
}

/// The passage of the open source and the way to all of it.
fn card<S: 'static>(
    link: &Link<S>,
    message: &Message,
    (number, source): (usize, &Source),
    (kit, room): (&Kit, &Room),
    messages: &AssistantMessages,
) -> El {
    let layout = measures(kit);
    let at = card_key(message);
    let title = named(message, &source.title);
    let name = fill(
        &messages.source,
        &[("number", &number.to_string()), ("title", &title)],
    );
    let place = (!source.place.is_empty()).then(|| {
        // The whole address: a reader decides by it whether to go there.
        quiet(kit, named(message, &source.place)).wrap_anywhere()
    });
    let passage = if source.passage.trim().is_empty() {
        vec![quiet(kit, messages.no_passage.clone()).wrap()]
    } else {
        part(kit, room, message, &source.passage)
    };
    let (opens, closes) = (link.clone(), link.clone());
    let (answer, id, of) = (message.id.clone(), source.id.clone(), message.id.clone());
    let open = word_button(
        kit,
        format!("{at}/open"),
        messages.open_source.clone(),
        ButtonVariant::Neutral,
        move |s: &mut S, tx: &mut Tx| {
            let event = ConversationEvent::Source {
                answer: answer.clone(),
                source: id.clone(),
            };
            opens.tell(s, event, tx);
        },
    );
    let close = word_button(
        kit,
        format!("{at}/close"),
        messages.close_source.clone(),
        ButtonVariant::Ghost,
        move |s: &mut S, _: &mut Tx| {
            if let Some(message) = (closes.get_mut)(s).find_mut(&of) {
                message.source_open = None;
            }
        },
    );
    col()
        .key(at.clone())
        .role("region")
        .label(name)
        .self_stretch()
        .gap(layout.space.related)
        .padding(layout.space.group)
        .radius(layout.shape.panel)
        .fill(kit.c.bg_base)
        .border(layout.shape.line, kit.c.border_base)
        .child(
            text(title)
                .readable(kit)
                .font(kit.ty.ui_medium)
                .color(kit.c.text_base)
                .wrap(),
        )
        .children(place)
        .child(col().self_stretch().children(passage))
        .child(
            row()
                .flex_wrap()
                .gap(layout.space.related)
                .child(open)
                .child(close),
        )
}

/// The sources as buttons with their number, and below them the passage of the open one.
pub(super) fn sources<S: 'static>(
    link: &Link<S>,
    message: &Message,
    (kit, room): (&Kit, &Room),
    messages: &AssistantMessages,
) -> Option<El> {
    if message.sources.is_empty() {
        return None;
    }
    let layout = measures(kit);
    let count = message.sources.len().to_string();
    let title = fill(&messages.sources, &[("count", &count)]);
    let numbered = || message.sources.iter().enumerate();
    let chips = numbered().map(|(at, source)| {
        let number = (at + 1).to_string();
        let name = named(message, &source.title);
        let said = fill(&messages.source, &[("number", &number), ("title", &name)]);
        let open = message.source_open.as_ref() == Some(&source.id);
        let (link, of, id) = (link.clone(), message.id.clone(), source.id.clone());
        let chip = word_button(
            kit,
            key(message, source),
            format!("{number} {name}"),
            ButtonVariant::Neutral,
            move |s: &mut S, _: &mut Tx| {
                if let Some(message) = (link.get_mut)(s).find_mut(&of) {
                    let same = message.source_open.as_ref() == Some(&id);
                    message.source_open = (!same).then(|| id.clone());
                }
            },
        );
        let chip = chip.max_w_full().label(said).expanded(open);
        if open {
            chip.border(layout.shape.line, kit.c.icon_accent)
        } else {
            chip
        }
    });
    let open = numbered().find(|(_, s)| message.source_open.as_ref() == Some(&s.id));
    let open =
        open.map(|(at, source)| card(link, message, (at + 1, source), (kit, room), messages));
    Some(
        col()
            .role("group")
            .label(title.clone())
            .self_stretch()
            .gap(layout.space.related)
            .child(quiet(kit, title))
            .child(
                row()
                    .self_stretch()
                    .flex_wrap()
                    .gap(layout.space.related)
                    .children(chips.collect::<Vec<_>>()),
            )
            .children(open),
    )
}
