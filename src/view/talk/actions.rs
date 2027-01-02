//! The menu of a message, and the signs to choose from.

use rune::{El, Tx};
use rune_kit::{Kit, Menu, MenuItem};

use super::act::Link;
use super::composer::field_key;
use super::marks::{has_details, sign_of};
use super::parts::{named, sign_button};
use super::state::{Open, Shown, TalkState};
use super::view::TalkEvent;
use crate::model::base::Id;
use crate::model::talk::{SendState, TalkMessage};
use crate::view::messages::{TalkMessages, fill};
use crate::view::patterns::signs::MORE;

fn menu_key(state: &TalkState, id: &Id) -> String {
    format!("{}/menu", state.message_key(id))
}

/// Whether something can be done with a message.
fn has_actions<S: 'static>(link: &Link<S>, message: &TalkMessage) -> bool {
    let there = matches!(message.state, SendState::Sent | SendState::Read);
    link.listens() && there && !message.deleted
}

/// The button that opens the menu of a message.
pub(super) fn trigger<S: 'static>(
    link: &Link<S>,
    state: &TalkState,
    message: &TalkMessage,
    (kit, messages): (&Kit, &TalkMessages),
) -> Option<El> {
    if !has_actions(link, message) {
        return None;
    }
    let name = named(message.author.name(), false);
    let label = fill(&messages.actions, &[("name", &name)]);
    let key = format!("{}/more", state.message_key(&message.id));
    if link.still {
        return Some(sign_button(kit, key, (&MORE, label), None));
    }
    let open = state.menu.as_ref().is_some_and(|(id, _)| *id == message.id);
    let (get_mut, id) = (link.get_mut, message.id.clone());
    let menu = Menu::new(menu_key(state, &message.id))
        .open(open)
        .trigger(sign_button(kit, key, (&MORE, label), None))
        .on_toggle(move |s: &mut S| {
            let menu = &mut get_mut(s).menu;
            *menu = match menu {
                Some((known, _)) if *known == id => None,
                _ => Some((id.clone(), Open::Actions)),
            };
        });
    Some(menu.build_trigger(kit))
}

/// Draws the open menu into the layer above everything.
pub(super) fn overlay<S: 'static>(
    link: &Link<S>,
    state: &TalkState,
    (kit, messages): (&Kit, &TalkMessages),
    layer: &mut Vec<El>,
) {
    let Some((id, open)) = state.menu.as_ref().filter(|_| !link.still) else {
        return;
    };
    let Some(at) = state.at(id) else {
        return;
    };
    let message = &state.messages()[at];
    if !has_actions(link, message) {
        return;
    }
    let get_mut = link.get_mut;
    let menu = Menu::new(menu_key(state, id))
        .open(true)
        .on_close(move |s: &mut S| get_mut(s).menu = None);
    let menu = match open {
        Open::Actions => actions(link, state, (message, at), messages, menu),
        Open::Signs => signs(link, state, message, kit, menu),
    };
    menu.build_overlay(kit, layer);
}

fn signs<S: 'static>(
    link: &Link<S>,
    state: &TalkState,
    message: &TalkMessage,
    kit: &Kit,
    mut menu: Menu,
) -> Menu {
    let key = menu_key(state, &message.id);
    for sign in link.signs.iter() {
        let given = message.reactions.iter().find(|one| one.sign == sign.id);
        let own = given.is_some_and(|one| one.is_from(&state.me));
        let (link, event) = (
            link.clone(),
            TalkEvent::React {
                message: message.id.clone(),
                sign: sign.id.clone(),
                on: !own,
            },
        );
        let drawn = sign_of(&link.signs, &sign.id).draw(kit, kit.c.icon_base);
        let item = MenuItem::new(named(&sign.name, false))
            .key(format!("{key}/sign/{}", sign.id.key_part()))
            .lead(drawn)
            .checked(own)
            .on_select_tx(move |s: &mut S, tx: &mut Tx| {
                (link.get_mut)(s).menu = None;
                link.tell(s, event.clone(), tx);
            });
        menu = menu.item(item);
    }
    menu
}

/// Makes the entries of the menu.
struct Entries<'a, S> {
    link: &'a Link<S>,
    key: String,
}

impl<S: 'static> Entries<'_, S> {
    /// An entry that closes the menu and does something.
    fn entry(
        &self,
        part: &str,
        name: &str,
        f: impl Fn(&Link<S>, &mut S, &mut Tx) + 'static,
    ) -> MenuItem {
        let link = self.link.clone();
        MenuItem::new(name.to_owned())
            .key(format!("{}/{part}", self.key))
            .on_select_tx(move |s: &mut S, tx: &mut Tx| {
                (link.get_mut)(s).menu = None;
                f(&link, s, tx);
            })
    }
}

fn actions<S: 'static>(
    link: &Link<S>,
    state: &TalkState,
    (message, at): (&TalkMessage, usize),
    messages: &TalkMessages,
    mut menu: Menu,
) -> Menu {
    let entries = Entries {
        link,
        key: menu_key(state, &message.id),
    };
    let id = || message.id.clone();
    let to = id();
    menu = menu.item(entries.entry("reply", &messages.reply, move |link, s, tx| {
        let state = (link.get_mut)(s);
        state.reply_to(&to);
        tx.focus(field_key(&state.key), false);
    }));
    if link.threads {
        let to = id();
        menu = menu.item(
            entries.entry("thread", &messages.thread, move |link, s, tx| {
                link.tell(s, TalkEvent::Thread(to.clone()), tx);
            }),
        );
    }
    if !link.signs.is_empty() {
        let to = id();
        menu = menu.item(entries.entry("react", &messages.react, move |link, s, _| {
            (link.get_mut)(s).menu = Some((to.clone(), Open::Signs));
        }));
    }
    if has_details(state, message, at) {
        let to = id();
        menu = menu.item(
            entries.entry("details", &messages.details, move |link, s, _| {
                (link.get_mut)(s).shown = Some(Shown::Details(to.clone()));
            }),
        );
    }
    let (words, said) = (message.text.text.clone(), messages.copied.clone());
    menu = menu.item(entries.entry("copy", &messages.copy, move |_, _, tx| {
        tx.copy(words.clone());
        tx.announce(said.clone(), rune::LiveRegion::Polite);
    }));
    let editable = state.can_edit(message);
    if editable || message.deletable {
        menu = menu.separator();
    }
    if editable {
        let to = id();
        menu = menu.item(entries.entry("edit", &messages.edit, move |link, s, tx| {
            let state = (link.get_mut)(s);
            state.edit(&to);
            tx.focus(field_key(&state.key), false);
        }));
    }
    if message.deletable {
        let to = id();
        let keep = format!("{}/keep", state.message_key(&message.id));
        let entry = entries.entry("delete", &messages.delete, move |link, s, tx| {
            (link.get_mut)(s).shown = Some(Shown::Delete(to.clone()));
            tx.focus(keep.clone(), false);
        });
        menu = menu.item(entry.danger(true));
    }
    menu
}
