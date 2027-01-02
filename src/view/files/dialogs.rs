//! The questions of the file manager: a name, and whether to delete.

use crate::view::tokens::Readable;
use rune::{El, TextEdit, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit, TextInput};

use super::state::{Asking, FileManagerState};
use super::view::Link;
use crate::model::viewers::FileNameFault;
use crate::view::messages::{FileManagerMessages, fill};
use crate::view::tokens::{Design, caption, measures};

/// The width of a question, in points; a narrow window makes it narrower.
const WIDTH: f32 = 400.0;

/// Adds the open question to `layer`.
pub(super) fn ask<S: 'static>(link: &Link<S>, s: &S, kit: &Kit, layer: &mut Vec<El>) {
    let messages = kit.ext::<FileManagerMessages>();
    let state = (link.get)(s);
    match &state.asking {
        Asking::Nothing => {}
        Asking::Name { entry, text, fault } => {
            let (title, done) = match entry {
                Some(_) => (&messages.rename_title, &messages.save),
                None => (&messages.new_folder, &messages.create),
            };
            let body = name(link, kit, &messages, (title, text), *fault);
            let confirms = link.clone();
            let confirm = Button::new(done.clone())
                .variant(ButtonVariant::Contrast)
                .press_on_return(true)
                .on_press(move |s: &mut S, tx: &mut Tx| confirms.take_name(s, tx));
            dialog(link, kit, &messages, title.clone(), body, confirm, layer);
        }
        Asking::Delete(entries, one) => {
            let title = match one {
                Some(name) => fill(&messages.delete_one, &[("name", name)]),
                None => fill(
                    &messages.delete_many,
                    &[("count", &entries.len().to_string())],
                ),
            };
            let body = text(messages.delete_detail.clone())
                .readable(kit)
                .font(kit.ty.body)
                .color(kit.c.text_base)
                .wrap()
                .self_stretch();
            let confirms = link.clone();
            let confirm = Button::new(messages.delete.clone())
                .variant(ButtonVariant::Danger)
                .press_on_return(true)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    confirms.act(s, tx, FileManagerState::delete);
                    confirms.back(tx);
                });
            dialog(link, kit, &messages, title, body, confirm, layer);
        }
    }
}

/// The field for a name, with what is wrong with it.
fn name<S: 'static>(
    link: &Link<S>,
    kit: &Kit,
    messages: &FileManagerMessages,
    (title, text_of): (&str, &TextEdit),
    fault: Option<FileNameFault>,
) -> El {
    let (edits, enters) = (link.get_mut, link.clone());
    let input = TextInput::new(text_of)
        .width(None)
        .label(title)
        .invalid(fault.is_some())
        .on_edit(move |s: &mut S| edits(s).name_edit())
        .on_change(move |s: &mut S, _: &mut Tx| {
            if let Asking::Name { fault, .. } = &mut edits(s).asking {
                *fault = None;
            }
        })
        .on_submit(move |s: &mut S, tx: &mut Tx| enters.take_name(s, tx))
        .build(kit)
        .key(format!("{}/ask/name", link.key));
    let words = fault.map(|fault| match fault {
        FileNameFault::Empty => &messages.fault_empty,
        FileNameFault::Sign => &messages.fault_sign,
        FileNameFault::TooLong => &messages.fault_long,
        FileNameFault::Taken => &messages.fault_taken,
    });
    col()
        .w_full()
        .gap(measures(kit).space.control)
        .child(input)
        .children(words.map(|words| {
            text(words.clone())
                .readable(kit)
                .key(format!("{}/ask/fault", link.key))
                .role("alert")
                .font(caption(kit))
                .color(kit.c.danger.fg)
                .wrap()
                .self_stretch()
        }))
}

fn dialog<S: 'static>(
    link: &Link<S>,
    kit: &Kit,
    messages: &FileManagerMessages,
    title: String,
    body: El,
    confirm: Button,
    layer: &mut Vec<El>,
) {
    let key = format!("{}/ask", link.key);
    let leaves = link.clone();
    let leave = move |s: &mut S, tx: &mut Tx| {
        (leaves.get_mut)(s).asking = Asking::Nothing;
        leaves.back(tx);
    };
    let cancel = Button::new(messages.cancel.clone())
        .press_on_return(true)
        .on_press(leave.clone())
        .build(kit)
        .key(format!("{key}/cancel"));
    let footer = row()
        .w_full()
        .justify_end()
        .gap(measures(kit).space.related)
        .children([cancel, confirm.build(kit).key(format!("{key}/confirm"))]);
    let mut cover = kit.clone();
    cover.c.scrim = kit.ext::<Design>().scrim.dialog;
    Dialog::alert(key, title)
        .open(true)
        .width(WIDTH)
        .fit()
        .close_button(false)
        .body_padded(true)
        .child(body)
        .footer(footer)
        .on_close_tx(leave)
        .build(&cover, layer);
}
