//! One message with everything that belongs to it.

use std::rc::Rc;

use rune::{El, Tx, col, icon, row, text};
use rune_kit::{ButtonVariant, Kit, glyphs};

use super::act::{Link, Press, Pressed};
use super::actions::trigger;
use super::marks::{details, reactions, readers};
use super::parts::{Clock, Words, named, portrait, quiet, signed, start, word_button};
use super::signs::{READ, SENDING, SENT, THREAD};
use super::state::{Shown, TalkState};
use super::view::TalkEvent;
use crate::model::base::Id;
use crate::model::base::effort::Room;
use crate::model::talk::{SendState, TalkMessage, TalkQuote, TalkReplies};
use crate::view::messages::{TalkMessages, Written, fill};
use crate::view::patterns::AttachmentStrip;
use crate::view::tokens::{Readable, caption, measures};

/// What every part of a message needs to be drawn.
pub(super) struct Tools<'a> {
    pub(super) kit: &'a Kit,
    pub(super) room: &'a Room,
    pub(super) messages: &'a TalkMessages,
}

/// How a message stands among the others.
pub(super) struct Look {
    pub(super) at: usize,
    /// Whether it follows one of the same person, so that the name does not come again.
    pub(super) joined: bool,
    /// Whether it is the last one of the user, which says how far it came.
    pub(super) last_own: bool,
}

/// The width of the column with the pictures.
pub(super) fn picture_size(kit: &Kit) -> f32 {
    let layout = measures(kit);
    layout.icon.large.max(layout.size.row)
}

/// The name of who wrote it, and when.
pub(super) fn head(message: &TalkMessage, thin: bool, clock: &Clock<'_>, kit: &Kit) -> El {
    let layout = measures(kit);
    let name = text(named(message.author.name(), thin))
        .readable(kit)
        .font(kit.ty.ui_medium)
        .color(kit.c.text_base)
        .single_line()
        .truncate()
        .min_w(0.0)
        .shrink();
    let edited = (message.edited && !message.deleted)
        .then(|| quiet(kit, clock.messages.edited.clone()).single_line());
    row()
        .self_stretch()
        .items_center()
        .gap(layout.space.related)
        .child(name)
        .child(quiet(kit, clock.time(message.sent)).single_line())
        .children(edited)
}

/// What a message quotes. A press goes there.
fn quote<S: 'static>(
    link: &Link<S>,
    (key, quote, thin): (&str, &TalkQuote, bool),
    tools: &Tools<'_>,
) -> El {
    let kit = tools.kit;
    let layout = measures(kit);
    let name = named(&quote.author, thin);
    let id = quote.id.clone();
    let words = |words: String| {
        text(words)
            .font(caption(kit))
            .color(kit.c.text_muted)
            .single_line()
            .truncate()
            .min_w(0.0)
    };
    let inner = col()
        .shrink()
        .min_w(0.0)
        .child(words(name.clone()).readable(kit).color(kit.c.text_base))
        .child(words(start(&quote.text, thin)).readable(kit));
    let bar = col()
        .w(layout.shape.line_strong.max(2.0))
        .self_stretch()
        .radius(layout.shape.small)
        .fill(kit.c.border_strong);
    row()
        .key(format!("{key}/quote"))
        .role("button")
        .label(fill(&tools.messages.quote, &[("name", &name)]))
        .max_w_full()
        .min_h(layout.target)
        .gap(layout.space.related)
        .radius(layout.shape.small)
        .focusable(true)
        .press_on_return()
        .hover_fill(kit.c.hover)
        .on_press(link.does(move |link, s, tx| {
            if !(link.get_mut)(s).show(&id, tx) {
                link.tell(s, TalkEvent::Show(id.clone()), tx);
            }
        }))
        .child(bar)
        .child(inner)
}

/// The way to the answers of a message.
fn replies<S: 'static>(
    link: &Link<S>,
    (key, message, replies): (&str, &TalkMessage, &TalkReplies),
    clock: &Clock<'_>,
    kit: &Kit,
) -> El {
    let layout = measures(kit);
    let messages = clock.messages;
    let number = |count: usize| clock.written.number(&count.to_string());
    let count = fill(&messages.replies, &[("count", &number(replies.count))]);
    let unread = (replies.unread > 0).then(|| {
        fill(
            &messages.replies_unread,
            &[("count", &number(replies.unread))],
        )
    });
    let last = replies
        .last
        .map(|last| fill(&messages.replies_last, &[("time", &clock.when(last))]));
    let all = [Some(count.clone()), unread.clone(), last.clone()];
    let label = all.into_iter().flatten().collect::<Vec<_>>().join(", ");
    let words = |words: String, color| {
        text(words)
            .readable(kit)
            .font(caption(kit))
            .color(color)
            .single_line()
    };
    row()
        .key(format!("{key}/replies"))
        .role("button")
        .label(label)
        .min_h(layout.target)
        .max_w_full()
        .items_center()
        .flex_wrap()
        .gap(layout.space.related)
        .px(layout.space.control)
        .radius(layout.shape.control)
        .focusable(true)
        .press_on_return()
        .hover_fill(kit.c.hover)
        .on_press(link.tells(TalkEvent::Thread(message.id.clone())))
        .child(icon(&THREAD, layout.icon.small).color(kit.c.icon_accent))
        .child(words(count, kit.c.text_accent))
        .children(unread.map(|unread| words(unread, kit.c.text_accent)))
        .children(last.map(|last| words(last, kit.c.text_muted)))
}

/// How far a message of the user came, and what to do with one that did not.
fn state_line<S: 'static>(
    link: &Link<S>,
    key: &str,
    (message, look, thin): (&TalkMessage, &Look, bool),
    tools: &Tools<'_>,
) -> Option<El> {
    let (kit, messages) = (tools.kit, tools.messages);
    let layout = measures(kit);
    let line = || {
        row()
            .key(format!("{key}/state"))
            .items_center()
            .flex_wrap()
            .gap(layout.space.related)
    };
    match &message.state {
        SendState::Sending => Some(line().child(signed(kit, &SENDING, &messages.sending))),
        SendState::Sent if look.last_own => Some(line().child(signed(kit, &SENT, &messages.sent))),
        SendState::Read if look.last_own => Some(line().child(signed(kit, &READ, &messages.read))),
        SendState::Sent | SendState::Read => None,
        SendState::Failed(reason) => {
            let reason = [("reason", &*named(reason, thin))];
            let words = text(fill(&messages.failed, &reason))
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.danger.fg)
                .wrap()
                .min_w(0.0)
                .shrink();
            let button = |part: &str, words: &String, event: TalkEvent| {
                let key = format!("{key}/{part}");
                let press = link.tells(event);
                word_button(kit, key, words.clone(), ButtonVariant::Neutral, press)
            };
            let id = || message.id.clone();
            let buttons = link.listens().then(|| {
                [
                    button("retry", &messages.retry, TalkEvent::Retry(id())),
                    button("discard", &messages.discard, TalkEvent::Discard(id())),
                ]
            });
            let sign = icon(&glyphs::WARNING, layout.icon.small).color(kit.c.danger.icon);
            let words = row()
                .max_w_full()
                .shrink()
                .items_center()
                .gap(layout.space.control)
                .child(sign)
                .child(words);
            Some(line().child(words).children(buttons.into_iter().flatten()))
        }
    }
}

/// Asks before the message goes.
fn delete_line<S: 'static>(
    link: &Link<S>,
    state: &TalkState,
    (key, id): (&str, &Id),
    tools: &Tools<'_>,
) -> Option<El> {
    if state.shown != Some(Shown::Delete(id.clone())) {
        return None;
    }
    let (kit, messages) = (tools.kit, tools.messages);
    let layout = measures(kit);
    let id = id.clone();
    let delete = word_button(
        kit,
        format!("{key}/delete"),
        messages.delete.clone(),
        ButtonVariant::Danger,
        link.does(move |link, s, tx| {
            (link.get_mut)(s).shown = None;
            link.tell(s, TalkEvent::Delete(id.clone()), tx);
        }),
    );
    let keep = word_button(
        kit,
        format!("{key}/keep"),
        messages.keep.clone(),
        ButtonVariant::Neutral,
        link.does(|link, s, _| (link.get_mut)(s).shown = None),
    );
    let ask = quiet(kit, messages.delete_ask.clone()).color(kit.c.text_base);
    Some(
        row()
            .key(format!("{key}/ask"))
            .role("group")
            .label(messages.delete_ask.clone())
            .items_center()
            .flex_wrap()
            .gap(layout.space.related)
            .child(ask)
            .child(delete)
            .child(keep),
    )
}

/// What happens when something in the words or files of a message is pressed.
fn press_of<S: 'static>(link: &Link<S>, message: &TalkMessage) -> Option<Press<S>> {
    if link.emit.is_none() || link.still {
        return None;
    }
    let (link, message) = (link.clone(), message.id.clone());
    Some(Rc::new(move |s: &mut S, pressed, tx: &mut Tx| {
        let message = message.clone();
        let event = match pressed {
            Pressed::Address(address) => TalkEvent::Link { message, address },
            Pressed::Mention(target) => TalkEvent::Mention { message, target },
            Pressed::File(event) => TalkEvent::File { message, event },
        };
        link.tell(s, event, tx);
    }))
}

/// The words and the files of a message, or that it was deleted.
pub(super) fn content<S: 'static>(
    (key, message): (&str, &TalkMessage),
    (thin, cut): (Option<&str>, bool),
    (me, press): (&Id, Option<Press<S>>),
    tools: &Tools<'_>,
) -> Vec<El> {
    let (kit, messages) = (tools.kit, tools.messages);
    if message.deleted {
        return vec![quiet(kit, messages.deleted.clone()).key(format!("{key}/gone"))];
    }
    let words = Words {
        kit,
        room: tools.room,
        me,
        press: press.clone(),
    };
    let mut all = Vec::new();
    if !message.text.text.is_empty() {
        all.push(
            col()
                .key(format!("{key}/words"))
                .self_stretch()
                .min_w(0.0)
                .children(words.draw(&message.text, thin)),
        );
    }
    if cut {
        all.push(quiet(kit, messages.cut.clone()).key(format!("{key}/cut")));
    }
    if !message.files.is_empty() {
        let mut strip = AttachmentStrip::new(key, &message.files);
        if let Some(press) = press {
            strip = strip
                .opens(true)
                .saves(true)
                .retries(true)
                .on_event(move |s: &mut S, event, tx| press(s, Pressed::File(event), tx));
        }
        all.push(strip.build_within(kit, tools.room));
    }
    all
}

/// The whole message.
pub(super) fn message<S: 'static>(
    link: &Link<S>,
    state: &TalkState,
    (message, look): (&TalkMessage, &Look),
    clock: &Clock<'_>,
    tools: &Tools<'_>,
) -> El {
    let (kit, messages) = (tools.kit, tools.messages);
    let layout = measures(kit);
    let key = state.message_key(&message.id);
    // Parts come and go; a key keeps what the user selected in the others.
    let part = |name: &str, part: El| part.key(format!("{key}/{name}"));
    let thin = state.weights.get(look.at).and_then(|w| w.thin.as_deref());
    let picture = picture_size(kit);
    let side = if look.joined {
        col().w(picture)
    } else {
        portrait(kit, &message.author, picture, link.picture.as_ref())
    };
    let there = !message.deleted;
    let quoted = message.quote.as_ref().filter(|_| there);
    let quoted = quoted.map(|of| quote(link, (&key, of, thin.is_some()), tools));
    let answers = message.replies.as_ref().filter(|replies| replies.count > 0);
    let answers = answers.map(|of| replies(link, (&key, message, of), clock, kit));
    let marks = if there {
        reactions(link, state, message, tools)
    } else {
        None
    };
    let edited = (look.joined && message.edited && there)
        .then(|| part("edited", quiet(kit, messages.edited.clone()).single_line()));
    let press = press_of(link, message);
    let cut = state.is_cut(&message.id);
    let status = state_line(link, &key, (message, look, thin.is_some()), tools);
    // What can be pressed stands apart from the rest and from each other.
    let controls: Vec<El> = [marks, answers, status].into_iter().flatten().collect();
    let controls = (!controls.is_empty()).then(|| {
        let apart = (layout.space.related - layout.space.control).max(0.0);
        let controls = col()
            .self_stretch()
            .items_start()
            .gap(layout.space.related)
            .pt(apart)
            .children(controls);
        part("controls", controls)
    });
    let body = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .items_start()
        .gap(layout.space.control)
        .children((!look.joined).then(|| part("head", head(message, thin.is_some(), clock, kit))))
        .children(quoted)
        .children(content(
            (&key, message),
            (thin, cut),
            (&state.me, press),
            tools,
        ))
        .children(edited)
        .children(controls)
        .children(details(link, state, (message, look), tools))
        .children(delete_line(link, state, (&key, &message.id), tools))
        .children(readers(link, state, message, tools));
    let open = state.menu.as_ref().is_some_and(|(id, _)| *id == message.id);
    let more = trigger(link, state, message, (kit, messages));
    // A finger hovers over nothing, so the button is always there then.
    let more = more.map(|more| {
        if open || link.still || kit.touch_controls() {
            more
        } else {
            row().child(more).group_opacity(0.0, 1.0)
        }
    });
    let (side, body) = (part("side", side), part("body", body));
    let more = more.map(|more| part("tools", row().child(more)));
    let label = [
        ("name", &*named(message.author.name(), false)),
        ("time", &clock.time(message.sent)),
    ];
    let marked = state.marked.as_ref() == Some(&message.id);
    let ground = if marked { kit.c.info.bg } else { kit.c.bg_base };
    row()
        .key(key.clone())
        .role("article")
        .label(fill(&messages.message, &label))
        .hover_group()
        .self_stretch()
        .min_w(0.0)
        .items_start()
        .gap(layout.space.group)
        .px(layout.space.related)
        .pt(if look.joined {
            layout.space.hairline
        } else {
            layout.space.related
        })
        .pb(layout.space.control)
        .radius(layout.shape.control)
        .fill(ground)
        .hover_fill(if marked { ground } else { kit.c.surface_weak })
        .child(side)
        .child(body)
        .children(more)
}

/// A number in a round field, such as that of unread messages.
pub(super) fn badge(kit: &Kit, count: usize, loud: bool) -> El {
    let layout = measures(kit);
    let (ground, ink) = if loud {
        (kit.c.bg_accent, kit.c.white)
    } else {
        (kit.c.surface_raised, kit.c.text_muted)
    };
    let count = if count > 999 {
        "999+".to_owned()
    } else {
        Written::of(kit).number(&count.to_string())
    };
    row()
        .center()
        .min_w(layout.icon.regular + layout.space.control)
        .px(layout.space.control)
        .radius(layout.shape.full)
        .fill(ground)
        .child(
            text(count)
                .readable(kit)
                .font(caption(kit))
                .color(ink)
                .single_line(),
        )
}
