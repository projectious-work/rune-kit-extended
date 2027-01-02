//! The box that asks for the address of a link.

use crate::view::tokens::Readable;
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
pub(super) const WIDTH: f32 = 320.0;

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

/// The address that is typed, and whether it was refused.
pub(super) type Address = (TextEdit, bool);

/// Says for a closure that what it finds lives as long as the host.
pub(super) fn finder<S, F>(find: F) -> F
where
    F: for<'s> Fn(&'s mut S) -> Option<&'s mut Address> + Copy + 'static,
{
    find
}

/// The content of a box that asks for an address.
pub(super) struct AddressBox<'a, F, I, L> {
    pub(super) key: String,
    pub(super) address: &'a TextEdit,
    pub(super) refused: bool,
    /// Finds the address in the host.
    pub(super) of: F,
    pub(super) insert: I,
    /// Escape.
    pub(super) leave: L,
    /// Further buttons before the one that inserts.
    pub(super) more: Vec<El>,
}

impl<F, I, L> AddressBox<'_, F, I, L> {
    pub(super) fn build<S: 'static>(self, kit: &Kit) -> El
    where
        F: for<'s> Fn(&'s mut S) -> Option<&'s mut Address> + Copy + 'static,
        I: Fn(&mut S, &mut Tx) + Clone + 'static,
        L: Fn(&mut S, &mut Tx) + 'static,
    {
        let messages = kit.ext::<EditorMessages>();
        let space = measures(kit).space;
        let AddressBox { key, of, leave, .. } = self;
        let input = TextInput::new(self.address)
            .label(messages.link_address.clone())
            .placeholder("https://")
            .width(None)
            .invalid(self.refused)
            .on_edit_opt(move |s: &mut S| of(s).map(|(edit, _)| edit))
            .on_change(move |s: &mut S, _| {
                if let Some((_, refused)) = of(s) {
                    *refused = false;
                }
            })
            .on_key(move |s: &mut S, event, tx| {
                let leaves = event.key == Key::Escape;
                if leaves {
                    leave(s, tx);
                }
                leaves
            })
            .on_submit(self.insert.clone());
        let button = Button::new(messages.link_insert.clone())
            .variant(ButtonVariant::Contrast)
            .press_on_return(true)
            .disabled(self.address.text.trim().is_empty())
            .on_press(self.insert);
        let mut field = col()
            .self_stretch()
            .gap(space.control)
            .child(
                text(messages.link_address.clone())
                    .readable(kit)
                    .font(kit.ty.body)
                    .color(kit.c.text_base),
            )
            .child(input.build(kit).key(format!("{key}/address")));
        if self.refused {
            field = field.child(
                text(messages.link_refused.clone())
                    .readable(kit)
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
            .gap(space.related)
            .children(self.more)
            .child(button.build(kit).key(format!("{key}/insert")));
        col()
            .self_stretch()
            .gap(space.group)
            .child(field)
            .child(foot)
    }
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
