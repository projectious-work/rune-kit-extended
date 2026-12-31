//! The list that opens behind a `/` or `@`.

use rune::{Align, El, Side, icon};
use rune_kit::{Kit, PopupItem, PopupList};

use super::act::Link;
use super::state::BlockEditorState;
use crate::model::base::Loadable;
use crate::view::messages::EditorMessages;
use crate::view::tokens::measures;

/// The size of the list, in points; it fits a phone.
const WIDTH: f32 = 280.0;
const HEIGHT: f32 = 320.0;

/// Draws the open list, if there is one, into `layer`.
pub(super) fn list<S: 'static>(
    link: &Link<S>,
    state: &BlockEditorState,
    kit: &Kit,
    layer: &mut Vec<El>,
) {
    let Some(choice) = state.choice.filter(|_| !link.still) else {
        return;
    };
    let messages = kit.ext::<EditorMessages>().into_owned();
    let entries = state.entries(&messages, link.images, link.mentions);
    let layout = measures(kit);
    let items = entries.iter().map(|shown| {
        let mut item = PopupItem::new(shown.id.clone(), shown.name.clone())
            .description(shown.detail.clone())
            .height(if shown.detail.is_empty() {
                layout.target.max(layout.size.row)
            } else {
                layout.target.max(layout.size.row) + layout.space.group
            });
        if let Some(sign) = shown.icon {
            item = item.leading(icon(sign, layout.icon.regular).color(kit.c.icon_muted));
        }
        item
    });
    let (name, empty) = if choice.mentions {
        let empty = match &state.names {
            Loadable::Ready(_) => &messages.no_mention,
            Loadable::Failed(reason) => reason,
            _ => &messages.mentions_loading,
        };
        (&messages.mentions, empty)
    } else {
        (&messages.commands, &messages.no_command)
    };
    let (chooses, closes) = (link.clone(), link.state_mut);
    let words = messages.clone();
    let key = format!("{}/choice", state.key);
    let mut list = PopupList::new(key, choice.field.key(&state.key))
        .items(items)
        .active((!entries.is_empty()).then_some(choice.active))
        .open(true)
        .width(WIDTH)
        .max_height(HEIGHT)
        .label(name.clone())
        .empty_message(empty.clone())
        .non_blocking_dismiss(true)
        .on_choose(move |s: &mut S, id, tx| {
            let entries = (chooses.state)(s).entries(&words, chooses.images, chooses.mentions);
            if let Some(shown) = entries.into_iter().find(|shown| shown.id == id) {
                chooses.choose(s, shown.entry, tx);
            }
        })
        .on_close(move |s: &mut S| {
            closes(s).close_choice();
        });
    if let Some(spot) = choice.spot {
        // Below the line, so that the words above can still be read.
        list = list.anchored_rect(spot, Side::Bottom, Align::Start, layout.space.control);
    }
    list.build(kit, layer);
}
