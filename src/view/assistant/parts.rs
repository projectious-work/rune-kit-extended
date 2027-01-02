//! Controls that the parts of a conversation share.

use crate::view::tokens::Readable;
use rune::{El, Icon, Tx, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, glyphs};

use super::message::Message;
use crate::model::base::effort::{Room, brief, thinned, thinned_name};
use crate::model::form::revealed;
use crate::view::tokens::{caption, measures};

/// Small quiet text.
pub(super) fn quiet(kit: &Kit, words: impl Into<String>) -> El {
    text(words.into())
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_muted)
}

/// One line of a stranger, with a sign for each character that a reader could miss.
pub(super) fn shown(words: &str) -> String {
    brief(revealed(words.trim()).into_owned())
}

/// The same for a name in a message, with codes for its marks where the message is too much with the others.
pub(super) fn named(message: &Message, words: &str) -> String {
    let words = shown(words);
    if message.thin.is_some() {
        thinned_name(&words)
    } else {
        words
    }
}

/// All of a stranger's text. One long paragraph could stop the window, so it comes in pieces.
pub(super) fn whole(kit: &Kit, room: &Room, words: &str) -> Vec<El> {
    let words = revealed(words.trim());
    let pieces = room.whole(&words).into_iter();
    pieces
        .map(|piece| {
            text(piece.to_owned())
                .font(kit.ty.ui)
                .color(kit.c.text_base)
                .wrap_anywhere()
                .selectable(true)
                .selection_color(kit.selection())
                .self_stretch()
                .min_w(0.0)
        })
        .collect()
}

/// The same for a part of a message, with codes for the marks of one that is too much with the others.
pub(super) fn part(kit: &Kit, room: &Room, message: &Message, words: &str) -> Vec<El> {
    if message.thin.is_some() {
        whole(kit, room, &thinned(words))
    } else {
        whole(kit, room, words)
    }
}

/// A small button with words.
pub(super) fn word_button<S: 'static>(
    kit: &Kit,
    key: String,
    label: impl Into<String>,
    variant: ButtonVariant,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    Button::new(label)
        .variant(variant)
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .on_press(press)
        .build(kit)
        .min_h(measures(kit).target)
        .key(key)
}

/// A file: its sign, its name and what the host says about it.
pub(super) fn file(kit: &Kit, name: &str, detail: &str) -> El {
    let layout = measures(kit);
    let sign: &'static Icon = &glyphs::FILE;
    let detail = (!detail.is_empty()).then(|| quiet(kit, shown(detail)).single_line());
    row()
        .items_center()
        .min_w(0.0)
        .max_w_full()
        .min_h(layout.size.row)
        .gap(layout.space.related)
        .px(layout.space.related)
        .radius(layout.shape.control)
        .border(layout.shape.line, kit.c.border_base)
        .fill(kit.c.bg_base)
        .child(icon(sign, layout.icon.small).color(kit.c.icon_muted))
        .child(
            text(shown(name))
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_base)
                .single_line()
                .min_w(0.0)
                .shrink(),
        )
        .children(detail)
}
