//! The box that asks for the address of a link.

use rune::{El, Key, TextEdit, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Kit, Popover, TextInput};

use super::source;
use super::state::MarkdownEditorState;
use super::view::Link;
use crate::model::editor::insert_link;
use crate::view::document::LinkTarget;
use crate::view::messages::EditorMessages;
use crate::view::tokens::measures;

/// The width of the box, in points; it fits a phone.
const WIDTH: f32 = 320.0;

/// Asks for an address, for the words that are selected.
pub(super) fn open(state: &mut MarkdownEditorState, tx: &mut Tx) {
    state.menu = false;
    tx.focus(format!("{}/link-box/address", state.key), tx.by_keys());
    state.link = Some((TextEdit::new(""), false));
}

/// The element of the button `trigger` with its box, which goes to `layer` while it is open.
pub(super) fn popover<S: 'static>(
    link: &Link<S>,
    state: &MarkdownEditorState,
    kit: &Kit,
    trigger: El,
    layer: &mut Vec<El>,
) -> El {
    let messages = kit.ext::<EditorMessages>();
    let key = format!("{}/link-box", state.key);
    let state_mut = link.state_mut;
    if link.still {
        return trigger;
    }
    let mut frame = Popover::new(key.clone())
        .trigger(trigger)
        .label(messages.link.clone())
        .open(state.link.is_some())
        .width(WIDTH)
        .focus_return_key(source::key(state))
        .on_close(move |s: &mut S| state_mut(s).link = None);
    if let Some((address, refused)) = &state.link {
        frame = frame.child(content(link, kit, &key, address, *refused));
    }
    frame.build(kit, layer)
}

fn content<S: 'static>(
    link: &Link<S>,
    kit: &Kit,
    key: &str,
    address: &TextEdit,
    refused: bool,
) -> El {
    let messages = kit.ext::<EditorMessages>();
    let space = measures(kit).space;
    let (state_mut, typed, leaves_mut) = (link.state_mut, link.state_mut, link.state_mut);
    let (enters, presses) = (link.clone(), link.clone());
    let input = TextInput::new(address)
        .label(messages.link_address.clone())
        .placeholder("https://")
        .width(None)
        .invalid(refused)
        .on_edit_opt(move |s: &mut S| state_mut(s).link.as_mut().map(|(edit, _)| edit))
        .on_change(move |s: &mut S, _| {
            if let Some((_, refused)) = &mut typed(s).link {
                *refused = false;
            }
        })
        .on_key(move |s: &mut S, event, tx| {
            let leaves = event.key == Key::Escape;
            if leaves {
                let state = leaves_mut(s);
                state.link = None;
                tx.focus(source::key(state), tx.by_keys());
            }
            leaves
        })
        .on_submit(move |s: &mut S, tx| insert(&enters, s, tx));
    let button = Button::new(messages.link_insert.clone())
        .variant(ButtonVariant::Submit)
        .press_on_return(true)
        .disabled(address.text.trim().is_empty())
        .on_press(move |s: &mut S, tx: &mut Tx| insert(&presses, s, tx));
    let mut field = col()
        .self_stretch()
        .gap(space.control)
        .child(
            text(messages.link_address.clone())
                .font(kit.ty.body)
                .color(kit.c.text_base),
        )
        .child(input.build(kit).key(format!("{key}/address")));
    if refused {
        field = field.child(
            text(messages.link_refused.clone())
                .key(format!("{key}/refused"))
                .role("alert")
                .label(messages.link_refused.clone())
                .font(kit.ty.small)
                .color(kit.c.danger.fg)
                .wrap(),
        );
    }
    let foot = row()
        .self_stretch()
        .justify_end()
        .child(button.build(kit).key(format!("{key}/insert")));
    col()
        .self_stretch()
        .gap(space.group)
        .child(field)
        .child(foot)
}

/// Puts the link in the text, if a link may have this address.
fn insert<S: 'static>(link: &Link<S>, s: &mut S, tx: &mut Tx) {
    let state = (link.state_mut)(s);
    let Some((edit, refused)) = &mut state.link else {
        return;
    };
    let address = edit.text.trim().to_owned();
    if address.is_empty() {
        return;
    }
    if LinkTarget::read(&address, &link.schemes).is_none() {
        *refused = true;
        return;
    }
    state.link = None;
    let focus = source::key(state);
    link.act(s, tx, |state| {
        insert_link(state.text(), state.selection(), &address)
    });
    tx.focus(focus, false);
}
