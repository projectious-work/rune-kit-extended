//! The question before a version is restored, and what the host says about it.

use crate::view::tokens::Readable;
use rune::{El, Tx, col, icon, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit, glyphs};

use super::state::{Restoring, VersionHistoryState};
use super::view::Link;
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{Design, measures};

/// The width of the question, in points.
const WIDTH: f32 = 420.0;

/// Adds the question to `layer` while it is open.
pub(super) fn ask<S: 'static>(link: &Link<S>, s: &S, kit: &Kit, layer: &mut Vec<El>) {
    let state = (link.state)(s);
    let Some(version) = link.chosen(s).filter(|v| !v.present) else {
        return;
    };
    if state.restoring != Restoring::Asking {
        return;
    }
    let messages = kit.ext::<Messages>();
    let key = format!("{}/ask", state.key);
    let state_mut = link.state_mut;
    let leave = move |s: &mut S| state_mut(s).restoring = Restoring::No;
    let cancel = Button::new(messages.history_cancel.clone())
        .press_on_return(true)
        .on_press(move |s: &mut S, _: &mut Tx| leave(s))
        .build(kit)
        .key(format!("{key}/cancel"));
    let confirms = link.clone();
    let confirm = Button::new(messages.history_confirm.clone())
        .variant(ButtonVariant::Contrast)
        .press_on_return(true)
        .on_press(move |s: &mut S, tx: &mut Tx| confirms.restore(s, tx))
        .build(kit)
        .key(format!("{key}/confirm"));
    let footer = row()
        .w_full()
        .justify_end()
        .gap(measures(kit).space.related)
        .children([cancel, confirm]);
    let mut cover = kit.clone();
    cover.c.scrim = kit.ext::<Design>().scrim.dialog;
    let title = fill(&messages.history_ask, &[("time", &version.time)]);
    Dialog::alert(key, title)
        .open(true)
        .width(WIDTH)
        .fit()
        .close_button(false)
        .body_padded(true)
        .child(
            text(messages.history_ask_detail.clone())
                .readable(kit)
                .font(kit.ty.body)
                .color(kit.c.text_base)
                .wrap()
                .self_stretch(),
        )
        .footer(footer)
        .on_close_tx(move |s: &mut S, _: &mut Tx| leave(s))
        .build(&cover, layer);
}

/// How restoring stands, once the user confirmed it.
pub(super) fn notice(state: &VersionHistoryState, kit: &Kit, messages: &Messages) -> Option<El> {
    let (role, sign, color, words) = match &state.restoring {
        Restoring::No | Restoring::Asking => return None,
        Restoring::Waiting(time) => (
            "status",
            &glyphs::INFO,
            kit.c.icon_muted,
            fill(&messages.history_restoring, &[("time", time)]),
        ),
        Restoring::Done(time) => (
            "status",
            &glyphs::CIRCLE_CHECK,
            kit.c.success.icon,
            fill(&messages.history_restored, &[("time", time)]),
        ),
        Restoring::Failed(time, reason) => (
            "alert",
            &glyphs::WARNING,
            kit.c.danger.icon,
            fill(
                &messages.history_failed,
                &[("time", time), ("reason", reason)],
            ),
        ),
    };
    let layout = measures(kit);
    let line = row()
        .key(format!("{}/notice", state.key))
        .role(role)
        .label(words.clone())
        .self_stretch()
        .gap(layout.space.related)
        .items_center()
        .child(icon(sign, layout.icon.regular).color(color))
        .child(
            col().grow(1.0).w(0.0).min_w(0.0).child(
                text(words)
                    .font(kit.ty.body)
                    .color(kit.c.text_base)
                    .selectable(true)
                    .selection_color(kit.selection())
                    .wrap()
                    .self_stretch(),
            ),
        );
    Some(line)
}
