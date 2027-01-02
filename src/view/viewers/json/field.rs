//! The field for a name or a value: in its row, or in a dialog for a text of several lines.

use crate::view::tokens::Readable;
use rune::{El, Key, KeyEvent, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit, TextArea, TextInput};

use super::act::BYTES;
use super::state::{Field, Part};
use super::{Link, words};
use crate::view::messages::{JsonEditMessages, ViewerMessages, fill};
use crate::view::tokens::{Design, caption, measures};

/// The width of the dialog, in points; a narrow window makes it narrower.
const WIDTH: f32 = 560.0;
/// The lines that its field shows at least and at most.
const LINES: (usize, usize) = (6, 14);

fn title(own: &JsonEditMessages, field: &Field, name: &str) -> String {
    match field.part {
        Part::Name => own.name_field.clone(),
        Part::Value => fill(&own.value_field, &[("name", name)]),
    }
}

/// The field in the place of what it changes.
pub(super) fn in_row<S: 'static>(
    link: &Link<S>,
    own: &JsonEditMessages,
    kit: &Kit,
    field: &Field,
    name: &str,
) -> El {
    let (edits, keys, away, get_mut) = (link.get_mut, link.clone(), link.clone(), link.get_mut);
    let (layout, id) = (measures(kit), field.id);
    let edge = if field.wrong {
        kit.c.danger.icon
    } else {
        kit.c.border_focus
    };
    // The field and its frame stay within the row.
    let high = layout.size.row - 2.0 * layout.shape.line_strong;
    let input = TextInput::new(&field.edit)
        .plain()
        .width(None)
        .height(high)
        .invalid(field.wrong)
        .label(title(own, field, name))
        .max_len(BYTES)
        .on_edit_opt(move |s: &mut S| edits(s).field_mut(id).map(|field| &mut field.edit))
        .on_change(move |s: &mut S, _: &mut Tx| get_mut(s).typed(id))
        .on_key_preview(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
            match event.key {
                Key::Enter | Key::Tab => keys.commit(s, tx),
                Key::Escape => keys.cancel(s, tx),
                _ => return false,
            }
            true
        })
        .on_focus_change(move |s: &mut S, focused, tx: &mut Tx| {
            if !focused {
                away.leave(s, id, tx);
            }
        })
        .build(kit)
        .key(format!("{}/field", link.key))
        .w_full();
    row()
        .grow(1.0)
        .min_w(0.0)
        .fill(kit.c.bg_base)
        .radius(layout.shape.control)
        .border(layout.shape.line_strong, edge)
        .child(input)
}

/// Adds the dialog to `layer` while it is open.
pub(super) fn dialog<S: 'static>(
    link: &Link<S>,
    s: &S,
    kit: &Kit,
    messages: &ViewerMessages,
    layer: &mut Vec<El>,
) {
    let state = (link.get)(s);
    let (Some(hands), Some(field)) = (&link.hands, state.open_field().filter(|f| f.long)) else {
        return;
    };
    let (own, layout) = (&hands.words, measures(kit));
    let tree = &state.tree;
    let row_of = tree.row(tree.cursor());
    let name = row_of.map(|row| words(messages, tree.document(), row).0);
    let label = title(own, field, &name.unwrap_or_default());
    let key = format!("{}/long", link.key);
    let (edits, get_mut, id) = (link.get_mut, link.get_mut, field.id);
    let area = TextArea::new(&field.edit)
        .label(label.clone())
        .width(None)
        .auto_grow(LINES.0, LINES.1)
        .return_inserts_newline(true)
        .invalid(field.wrong)
        .max_len(BYTES)
        .on_edit_opt(move |s: &mut S| edits(s).field_mut(id).map(|field| &mut field.edit))
        .on_change(move |s: &mut S, _: &mut Tx| get_mut(s).typed(id))
        .build(kit)
        .key(key.clone())
        .self_stretch();
    let fault = state.note.map(|note| {
        text(note.words(own).clone())
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.danger.fg)
            .wrap()
            .self_stretch()
    });
    let body = col()
        .self_stretch()
        .gap(layout.space.control)
        .child(area)
        .children(fault);
    let (saves, leaves) = (link.clone(), link.clone());
    let leave = move |s: &mut S, tx: &mut Tx| leaves.cancel(s, tx);
    let cancel = Button::new(own.cancel.clone())
        .press_on_return(true)
        .on_press(leave.clone())
        .build(kit)
        .key(format!("{key}/cancel"));
    let save = Button::new(own.save.clone())
        .variant(ButtonVariant::Contrast)
        .press_on_return(true)
        .on_press(move |s: &mut S, tx: &mut Tx| saves.commit(s, tx))
        .build(kit)
        .key(format!("{key}/save"));
    let footer = row()
        .w_full()
        .justify_end()
        .gap(layout.space.related)
        .children([cancel, save]);
    let mut cover = kit.clone();
    cover.c.scrim = kit.ext::<Design>().scrim.dialog;
    Dialog::alert(format!("{}/ask", link.key), label)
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
