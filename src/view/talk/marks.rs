//! What stands below the words of a message: signs, who gave them, and who has read it.

use rune::{El, col, row};
use rune_kit::{ButtonVariant, Kit};

use super::act::Link;
use super::message::{Look, Tools};
use super::parts::{joined_names, portrait, quiet, sign_button, word_button};
use super::signs::{REACT, TalkSign};
use super::state::{Open, Shown, TalkState};
use super::view::TalkEvent;
use crate::model::base::Id;
use crate::model::talk::{Reaction, TalkMessage};
use crate::view::messages::{TalkMessages, Written, fill};
use crate::view::tokens::{Readable, caption, measures};

/// The most signs at one message, and the most pictures of those who have read it.
const SIGNS: usize = 20;
const READERS: usize = 6;

/// The sign with this identity, as the host or the library names it.
pub(super) fn sign_of(signs: &[TalkSign], id: &Id) -> TalkSign {
    let known = signs.iter().find(|sign| sign.id == *id);
    known.cloned().unwrap_or_else(|| TalkSign::unknown(id))
}

/// A sign, how often and by whom.
fn told(
    sign: &TalkSign,
    reaction: &Reaction,
    own: bool,
    (kit, messages): (&Kit, &TalkMessages),
) -> String {
    let count = Written::of(kit).number(&reaction.count.to_string());
    let names = reaction.who.iter().map(crate::model::base::Person::name);
    let names = joined_names(names, reaction.count, messages);
    let words = if own {
        &messages.reaction_own
    } else {
        &messages.reaction
    };
    let values = [("sign", &*sign.name), ("count", &count), ("names", &names)];
    fill(words, &values)
}

/// The signs of a message. A press gives the same sign or takes it back.
pub(super) fn reactions<S: 'static>(
    link: &Link<S>,
    state: &TalkState,
    message: &TalkMessage,
    tools: &Tools<'_>,
) -> Option<El> {
    if message.reactions.is_empty() {
        return None;
    }
    let (kit, messages) = (tools.kit, tools.messages);
    let layout = measures(kit);
    let key = state.message_key(&message.id);
    let one = |reaction: &Reaction| {
        let sign = sign_of(&link.signs, &reaction.sign);
        let own = reaction.is_from(&state.me);
        let name = told(&sign, reaction, own, (kit, messages));
        let (ink, line, ground) = if own {
            (kit.c.text_accent, kit.c.border_focus, kit.c.info.bg)
        } else {
            (kit.c.text_muted, kit.c.border_base, kit.c.bg_base)
        };
        let count = Written::of(kit).number(&reaction.count.to_string());
        let number = rune::text(count)
            .readable(kit)
            .font(caption(kit))
            .color(ink)
            .single_line();
        let chip = row()
            .key(format!("{key}/sign/{}", reaction.sign.key_part()))
            .items_center()
            .gap(layout.space.control)
            .justify_center()
            .min_h(layout.target)
            .min_w(layout.target)
            .px(layout.space.related)
            .radius(layout.shape.full)
            .border(layout.shape.line, line)
            .fill(ground)
            .child(sign.draw(kit, ink))
            .child(number)
            .label(name.clone())
            .help(name);
        if !link.listens() {
            return chip.role("img");
        }
        let event = TalkEvent::React {
            message: message.id.clone(),
            sign: reaction.sign.clone(),
            on: !own,
        };
        chip.role("button")
            .focusable(true)
            .press_on_return()
            .hover_fill(kit.c.hover)
            .on_press(link.tells(event))
    };
    let all = message.reactions.iter().filter(|one| one.count > 0);
    let all: Vec<El> = all.take(SIGNS).map(one).collect();
    let more = (link.listens() && !link.signs.is_empty()).then(|| {
        let id = message.id.clone();
        let press = link.does(move |link, s, _| {
            (link.get_mut)(s).menu = Some((id.clone(), Open::Signs));
        });
        let label = (&REACT, messages.react.clone());
        sign_button(kit, format!("{key}/react"), label, Some(press))
    });
    Some(
        row()
            .key(format!("{key}/signs"))
            .role("group")
            .label(messages.reactions.clone())
            .flex_wrap()
            .items_center()
            .gap(layout.space.related)
            .children(all)
            .children(more),
    )
}

/// The pictures of those who have read up to this message and no further.
pub(super) fn readers<S: 'static>(
    link: &Link<S>,
    state: &TalkState,
    message: &TalkMessage,
    tools: &Tools<'_>,
) -> Option<El> {
    let (kit, messages) = (tools.kit, tools.messages);
    let here = state.reads.iter().filter(|read| read.message == message.id);
    let here: Vec<_> = here.map(|read| &read.person).collect();
    if here.is_empty() {
        return None;
    }
    let layout = measures(kit);
    let names = joined_names(here.iter().map(|p| p.name()), here.len(), messages);
    let label = fill(&messages.read_by, &[("names", &names)]);
    let pictures = here.iter().take(READERS);
    let pictures =
        pictures.map(|who| portrait(kit, who, layout.icon.regular, link.picture.as_ref()));
    let pictures: Vec<El> = pictures.collect();
    let more = here.len().saturating_sub(READERS);
    let more = (more > 0).then(|| {
        let more = Written::of(kit).number(&more.to_string());
        quiet(kit, format!("+{more}"))
    });
    let line = row()
        .key(format!("{}/readers", state.message_key(&message.id)))
        .role("img")
        .label(label.clone())
        .help(label)
        .self_stretch()
        .justify_end()
        .items_center()
        .gap(layout.space.hairline);
    Some(line.children(pictures).children(more))
}

/// Who gave which sign and who has read the message, as words.
pub(super) fn details<S: 'static>(
    link: &Link<S>,
    state: &TalkState,
    (message, look): (&TalkMessage, &Look),
    tools: &Tools<'_>,
) -> Option<El> {
    if state.shown != Some(Shown::Details(message.id.clone())) {
        return None;
    }
    let (kit, messages) = (tools.kit, tools.messages);
    let layout = measures(kit);
    let shown = message.reactions.iter().filter(|one| one.count > 0);
    let mut lines: Vec<String> = shown
        .take(SIGNS)
        .map(|reaction| {
            let sign = sign_of(&link.signs, &reaction.sign);
            told(
                &sign,
                reaction,
                reaction.is_from(&state.me),
                (kit, messages),
            )
        })
        .collect();
    let read = state.reads.iter();
    let read = read.filter(|read| state.at(&read.message).is_some_and(|at| at >= look.at));
    let read: Vec<&str> = read.map(|read| read.person.name()).collect();
    if !read.is_empty() {
        let names = joined_names(read.iter().copied(), read.len(), messages);
        lines.push(fill(&messages.read_by, &[("names", &names)]));
    }
    let close = word_button(
        kit,
        format!("{}/details-close", state.message_key(&message.id)),
        messages.details_close.clone(),
        ButtonVariant::Ghost,
        link.does(|link, s, _| (link.get_mut)(s).shown = None),
    );
    Some(
        col()
            .key(format!("{}/details", state.message_key(&message.id)))
            .self_stretch()
            .items_start()
            .gap(layout.space.control)
            .children(lines.into_iter().map(|line| quiet(kit, line).wrap()))
            .child(close),
    )
}

/// Whether there is something to tell about a message: signs, or who has read it.
pub(super) fn has_details(state: &TalkState, message: &TalkMessage, at: usize) -> bool {
    let read = |read: &super::state::TalkRead| state.at(&read.message).is_some_and(|r| r >= at);
    message.reactions.iter().any(|one| one.count > 0) || state.reads.iter().any(read)
}
