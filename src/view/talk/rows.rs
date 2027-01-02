//! The rows of a conversation: messages, days, the line before the unread ones and the way to older
//! ones.

use rune::{El, GrowthSpec, ScrollPos, ScrollSpec, Tx, col, row};
use rune_kit::{ButtonVariant, Kit, Spinner};

use super::act::Link;
use super::message::{Look, Tools, message};
use super::parts::{Clock, named, quiet, word_button};
use super::state::{Older, TalkState};
use super::view::TalkEvent;
use crate::model::base::effort::Room;
use crate::model::talk::Row;
use crate::view::messages::{TalkMessages, Written, fill};
use crate::view::tokens::measures;

/// Rows from the end at which the view still counts as being there.
const NEAR: f32 = 1.0;
/// The height of a row before it was drawn once, in rows of a table.
const HEIGHT: f32 = 2.5;

pub(super) fn scroll_key(key: &str) -> String {
    format!("{key}/messages")
}

fn row_key(state: &TalkState, at: usize) -> String {
    let key = &state.key;
    match state.rows.get(at) {
        // After a page of older messages the row is another one, so that it asks again.
        Some(Row::Older) => {
            let first = state.messages().first();
            let first = first.map_or_else(String::new, |m| m.id.key_part().into_owned());
            format!("{key}/older/{first}")
        }
        Some(Row::Day(day)) => format!("{key}/day/{day}"),
        Some(Row::Unread) => format!("{key}/unread"),
        Some(Row::Message { at, .. }) => state.message_key(&state.messages()[*at].id),
        None => format!("{key}/gone/{at}"),
    }
}

/// A line with words in its middle.
fn separator(kit: &Kit, words: String, loud: bool) -> El {
    let layout = measures(kit);
    let (line, ink) = if loud {
        (kit.c.border_focus, kit.c.text_accent)
    } else {
        (kit.c.border_muted, kit.c.text_muted)
    };
    let rule = || col().grow(1.0).h(layout.shape.line).fill(line);
    row()
        .role("separator")
        .label(words.clone())
        .self_stretch()
        .items_center()
        .gap(layout.space.group)
        .px(layout.space.related)
        .py(layout.space.related)
        .child(rule())
        .child(quiet(kit, words).color(ink).single_line())
        .child(rule())
}

fn older<S: 'static>(link: &Link<S>, state: &TalkState, kit: &Kit, messages: &TalkMessages) -> El {
    let layout = measures(kit);
    let asks = |link: &Link<S>, s: &mut S, tx: &mut Tx| {
        if (link.get_mut)(s).ask_older() {
            link.tell(s, TalkEvent::Older, tx);
        }
    };
    let line = row()
        .self_stretch()
        .items_center()
        .justify_center()
        .flex_wrap()
        .gap(layout.space.related)
        // As high with the button as without, so that nothing moves when loading begins or fails.
        .min_h(layout.target.max(layout.size.row) + 2.0 * layout.space.related)
        .py(layout.space.related);
    let button = |words: &String| {
        let key = format!("{}/older-load", state.key);
        let press = link.does(asks);
        word_button(kit, key, words.clone(), ButtonVariant::Neutral, press)
    };
    match &state.older {
        Older::None => line,
        Older::More => {
            let line = line.child(button(&messages.older));
            if link.emit.is_none() || link.still {
                return line;
            }
            let link = link.clone();
            line.on_visible(move |s: &mut S, there, tx| {
                // A failure waits for the user; only a page that was never asked for comes by itself.
                if there && (link.get)(s).older == Older::More {
                    asks(&link, s, tx);
                }
            })
        }
        Older::Loading => line
            .child(Spinner::new().build(kit))
            .child(quiet(kit, messages.older_loading.clone()).role("status")),
        Older::Failed(reason) => {
            let reason = [("reason", &*named(reason, false))];
            let words = fill(&messages.older_failed, &reason);
            line.child(
                quiet(kit, words)
                    .color(kit.c.danger.fg)
                    .role("status")
                    .wrap(),
            )
            .child(button(&messages.retry))
        }
    }
}

/// Tells the host once that a message is in view.
fn sentinel<S: 'static>(link: &Link<S>, state: &TalkState, at: usize) -> Option<El> {
    let message = state.messages().get(at)?;
    if link.emit.is_none() || link.still || !state.is_new(at) {
        return None;
    }
    let (link, id) = (link.clone(), message.id.clone());
    let sign = col().w(1.0).h(1.0).on_visible(move |s: &mut S, there, tx| {
        if there && (link.get_mut)(s).saw(&id) {
            link.tell(s, TalkEvent::Seen(id.clone()), tx);
        }
    });
    Some(sign.key(format!("{}/end", state.message_key(&message.id))))
}

/// The list of the messages, of which only those in view are built.
pub(super) fn list<S: 'static>(link: &Link<S>, s: &S, kit: &Kit, messages: &TalkMessages) -> El {
    let layout = measures(kit);
    let state = (link.get)(s);
    let count = state.rows.len();
    let total = state.messages().len();
    let near = layout.size.row * NEAR;
    let (keys, builds, scrolls) = (link.clone(), link.clone(), link.clone());
    let (texts, kit_of_rows) = (messages.clone(), kit.clone());
    let room = Room::new();
    let one = move |s: &S, at: usize| {
        let state = (builds.get)(s);
        let (kit, messages) = (&kit_of_rows, &texts);
        let clock = Clock {
            zone: &state.zone,
            now: state.now,
            messages,
            written: Written::of(kit),
        };
        let drawn = match state.rows.get(at) {
            None => col(),
            Some(Row::Older) => older(&builds, state, kit, messages),
            Some(Row::Day(day)) => separator(kit, clock.day(*day), false),
            Some(Row::Unread) => separator(kit, messages.unread.clone(), true),
            Some(&Row::Message { at, joined }) => {
                let Some(of) = state.messages().get(at) else {
                    return col();
                };
                let look = Look {
                    at,
                    joined,
                    last_own: state.last_own_at() == Some(at),
                };
                let tools = Tools {
                    kit,
                    room: &room,
                    messages,
                };
                let drawn = message(&builds, state, (of, &look), &clock, &tools)
                    .position_in_set(at + 1, total);
                return col()
                    .key(format!("{}/row", state.message_key(&of.id)))
                    .self_stretch()
                    .child(drawn)
                    .children(sentinel(&builds, state, at));
            }
        };
        // Older messages move the line of a day up with them; what the user reads are messages.
        drawn.key(row_key(state, at)).no_scroll_anchor()
    };
    let rows = col().w_full();
    let rows = if link.still {
        rows.children((0..count).map(|at| one(s, at)))
    } else {
        rows.growth(GrowthSpec::default()).virtual_rows(
            count,
            layout.size.row * HEIGHT,
            move |s: &S, at| {
                let state = (keys.get)(s);
                match state.rows.get(at) {
                    Some(Row::Message { .. }) => format!("{}/row", row_key(state, at)).into(),
                    _ => row_key(state, at).into(),
                }
            },
            one,
        )
    };
    let list = col()
        .key(scroll_key(&state.key))
        .role("feed")
        .label(messages.conversation.clone())
        .focusable(true)
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .scroll(ScrollSpec::stick_bottom())
        .child(rows);
    if link.still {
        return list;
    }
    let list = list.on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx| {
        if !(scrolls.get_mut)(s).scrolled(at, near) {
            tx.live_only();
        }
    });
    // Other messages are another list, which begins at its end wherever the user read before.
    col()
        .key(format!("{}/page/{}", state.key, state.page))
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .child(list)
}
