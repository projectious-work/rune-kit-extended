//! The question before a change that costs answers.

use rune::{Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Dialog};

use super::link::{Link, handle};
use super::{Draw, words};
use crate::view::messages::fill;
use crate::view::tokens::{Design, Readable, measures};

/// The width of the question, in points; a narrow window makes it narrower.
const WIDTH: f32 = 440.0;
/// How many fields the question names.
const NAMED: usize = 4;

/// Adds the open question to the layer.
pub(super) fn ask<S: 'static>(link: &Link<S>, draw: &Draw<'_>) {
    let pending = draw.state.pending.as_ref();
    let Some(pending) = pending.filter(|pending| draw.design.is_unchanged(&pending.of)) else {
        return;
    };
    let step = &pending.step;
    let (kit, texts) = (&draw.kit, &draw.texts);
    let key = draw.key("ask");
    let lost = || step.affected.iter().filter(|f| f.harm.loses_answers());
    let mut lines: Vec<String> = lost().take(NAMED).map(|f| words::harm(texts, f)).collect();
    let more = lost().count().saturating_sub(NAMED);
    if more > 0 {
        lines.push(fill(&texts.harm_more, &[("count", &more.to_string())]));
    }
    let lines = lines.into_iter().map(|line| {
        text(draw.room.text(line))
            .readable(kit)
            .font(kit.ty.body)
            .color(kit.c.text_base)
            .wrap()
            .self_stretch()
    });
    let body = col()
        .w_full()
        .gap(measures(kit).space.related)
        .children(lines);
    let (keeps, goes) = (link.clone(), link.clone());
    let keep = move |s: &mut S, tx: &mut Tx| {
        let state = (keeps.get_mut)(s);
        // The settings show again what the design holds.
        (state.pending, state.settings) = (None, None);
        if let Some(chosen) = &state.chosen {
            let key = handle(&state.key, chosen);
            tx.focus_when_shown(key, tx.by_keys());
        }
    };
    let go_on = move |s: &mut S, tx: &mut Tx| {
        let state = (goes.get_mut)(s);
        state.settings = None;
        let Some(pending) = state.pending.take() else {
            return;
        };
        // The host may have changed the design since this was drawn.
        if !(goes.design)(s).is_unchanged(&pending.of) {
            return;
        }
        let state = (goes.get)(s);
        let mut step = pending.step;
        if step.after.focus.is_none() {
            let chosen = state.chosen.as_ref();
            step.after.focus = chosen.map(|id| handle(&state.key, id));
        }
        goes.carry_out(s, step, false, tx);
    };
    let cancel = Button::new(texts.harm_keep.clone())
        .press_on_return(true)
        .on_press(keep.clone())
        .build(kit)
        .key(format!("{key}/keep"));
    let confirm = Button::new(texts.harm_go_on.clone())
        .variant(ButtonVariant::Danger)
        .press_on_return(true)
        .on_press(go_on)
        .build(kit)
        .key(format!("{key}/go-on"));
    let footer = row()
        .w_full()
        .flex_wrap()
        .justify_end()
        .gap(measures(kit).space.related)
        .children([cancel, confirm]);
    let mut cover = (**kit).clone();
    cover.c.scrim = kit.ext::<Design>().scrim.dialog;
    Dialog::alert(key, texts.harm_title.clone())
        .open(true)
        .width(WIDTH)
        .fit()
        .close_button(false)
        .body_padded(true)
        .child(body)
        .footer(footer)
        .on_close_tx(keep)
        .build(&cover, &mut draw.layer.borrow_mut());
}
