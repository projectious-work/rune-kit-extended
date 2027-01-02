//! The box that asks for the address of a link.

use rune::{El, TextEdit, Tx};
use rune_kit::{Kit, Popover};

use super::address::{AddressBox, WIDTH, finder};
use super::source;
use super::state::MarkdownEditorState;
use super::view::Link;
use crate::model::editor::insert_link;
use crate::view::document::LinkTarget;
use crate::view::messages::EditorMessages;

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
        let (enters, leaves_mut) = (link.clone(), link.state_mut);
        let content = AddressBox {
            key,
            address,
            refused: *refused,
            of: finder(move |s: &mut S| state_mut(s).link.as_mut()),
            insert: move |s: &mut S, tx: &mut Tx| insert(&enters, s, tx),
            leave: move |s: &mut S, tx: &mut Tx| {
                let state = leaves_mut(s);
                state.link = None;
                tx.focus(source::key(state), tx.by_keys());
            },
            more: Vec::new(),
        };
        frame = frame.child(content.build(kit));
    }
    frame.build(kit, layer)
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
