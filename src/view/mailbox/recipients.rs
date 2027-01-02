//! A field for recipients: those that are there, and what the user types.

use rune::{Align, El, Key, KeyEvent, ScrollSpec, Side, Tx, TxHandler, col, icon, row, text};
use rune_kit::{
    ControlSize, IconButton, IconButtonVariant, Kit, PopupItem, PopupList, TextInput, glyphs,
};

use super::composer::{MailDraftEvent, Wire, labelled};
use super::draft::{MailDraftState, MailField, RECIPIENTS, TYPED};
use super::parts::{address, quiet, who, with_end};
use crate::model::mailbox::MailAddress;
use crate::view::messages::{MailMessages, fill};
use crate::view::tokens::{Readable, measures};

/// The lines of recipients that show. A list of hundreds scrolls, and none of them is built twice.
const HEIGHT: f32 = 3.0;

/// The widest recipient, in points.
const WIDEST: f32 = 240.0;

/// The size of the suggestions, in points; they fit a phone.
const LIST: [f32; 2] = [280.0, 320.0];

pub(super) fn field<S: 'static>(
    wire: &Wire<S>,
    state: &MailDraftState,
    field: MailField,
    kit: &Kit,
    words: &MailMessages,
    layer: &mut Vec<El>,
) -> El {
    let layout = measures(kit);
    let own = state.field(field);
    let key = format!("{}/{}", state.key, field.part());
    let name = match field {
        MailField::To => &words.to,
        MailField::Cc => &words.cc,
        MailField::Bcc => &words.bcc,
    };
    let chips = (!own.all.is_empty()).then(|| {
        let all = own.all.iter().enumerate();
        col()
            .key(format!("{key}/chips"))
            .self_stretch()
            .max_h(layout.size.row.max(layout.target) * HEIGHT + 2.0 * layout.space.control)
            .scroll(ScrollSpec::default())
            .scroll_edge_fade(layout.space.group)
            .child(
                row()
                    .role("list")
                    .label(name.clone())
                    .w_full()
                    .flex_wrap()
                    .gap(layout.space.control)
                    .children(all.map(|(at, one)| chip(wire, &key, field, at, one, kit, words))),
            )
    });
    let wrong = own.all.iter().find(|one| !one.is_valid());
    let wrong = wrong.map(|one| fill(&words.invalid, &[("address", &address(one.address()))]));
    let full = own.full.then(|| {
        let max = RECIPIENTS.to_string();
        fill(&words.too_many, &[("max", &max)])
    });
    let errors = wrong.into_iter().chain(full).map(|said| {
        quiet(kit, said)
            .color(kit.c.danger.fg)
            .wrap_anywhere()
            .role("alert")
    });
    let content = col()
        .key(key.clone())
        .min_w(0.0)
        .gap(layout.space.control)
        .children(chips)
        .child(input(wire, state, field, &key, name, kit))
        .children(errors.collect::<Vec<_>>());
    suggestions(wire, state, field, &key, kit, words, layer);
    labelled(kit, name, content)
}

fn chip<S: 'static>(
    wire: &Wire<S>,
    key: &str,
    field: MailField,
    at: usize,
    one: &MailAddress,
    kit: &Kit,
    words: &MailMessages,
) -> El {
    let layout = measures(kit);
    let (name, address) = (who(words, one), address(one.address()));
    let valid = one.is_valid();
    // A name could say anything; what the message goes to is the address.
    let whole = if name == address {
        address
    } else {
        format!("{name} <{address}>")
    };
    let shown = if one.is_misleading() { &whole } else { &name };
    let wire = wire.clone();
    let remove = IconButton::new(&glyphs::CLOSE)
        .variant(IconButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            wire.remove(s, field, at, tx);
        }))
        .build(kit)
        .min_h(layout.target)
        .min_w(layout.target.min(layout.size.row))
        .label(fill(&words.remove_recipient, &[("name", &whole)]))
        .key(format!("{key}/remove/{at}"));
    let said = if valid {
        whole.clone()
    } else {
        fill(&words.invalid, &[("address", &whole)])
    };
    let warning = (!valid).then(|| {
        icon(&glyphs::WARNING, layout.icon.small)
            .color(kit.c.danger.icon)
            .a11y_hidden()
    });
    let edge = if valid {
        kit.c.border_base
    } else {
        kit.c.danger.icon
    };
    row()
        .key(format!("{key}/chip/{at}"))
        .role("listitem")
        .label(said)
        .max_w(WIDEST)
        .items_center()
        .gap(layout.space.hairline)
        .pl(layout.space.related)
        .radius(layout.shape.control)
        .border(layout.shape.line, edge)
        .children(warning)
        .child(with_end(shown, |words| {
            text(words)
                .readable(kit)
                .font(kit.ty.small)
                .color(kit.c.text_base)
        }))
        .child(remove)
}

fn input<S: 'static>(
    wire: &Wire<S>,
    state: &MailDraftState,
    field: MailField,
    key: &str,
    name: &str,
    kit: &Kit,
) -> El {
    let own = state.field(field);
    let (edits, types, keys, blurs) = (wire.get_mut, wire.clone(), wire.clone(), wire.clone());
    let wrong = own.all.iter().any(|one| !one.is_valid());
    TextInput::new(&own.edit)
        .label(name.to_owned())
        .width(None)
        .invalid(wrong || own.full)
        .on_edit(move |s: &mut S| &mut edits(s).field_mut(field).edit)
        .on_change(move |s: &mut S, tx: &mut Tx| types.typed(s, field, tx))
        .on_key_preview(move |s: &mut S, event, tx| keys.key(s, field, event, tx))
        .on_focus_change(move |s: &mut S, focused: bool, tx: &mut Tx| {
            // What the user wrote and left is a recipient too.
            if !focused {
                blurs.commit(s, field, tx);
            }
        })
        .build(kit)
        .key(format!("{key}/input"))
}

fn suggestions<S: 'static>(
    wire: &Wire<S>,
    state: &MailDraftState,
    field: MailField,
    key: &str,
    kit: &Kit,
    words: &MailMessages,
    layer: &mut Vec<El>,
) {
    let own = state.field(field);
    if own.offered.is_empty() || !own.edit.focused {
        return;
    }
    let layout = measures(kit);
    let items = own.offered.iter().enumerate().map(|(at, one)| {
        let (name, address) = (who(words, one), address(one.address()));
        let detail = if name == address {
            String::new()
        } else {
            address
        };
        let height = layout.target.max(layout.size.row);
        let height = if detail.is_empty() {
            height
        } else {
            height + layout.space.group
        };
        PopupItem::new(at.to_string(), name)
            .description(detail)
            .height(height)
    });
    let (chooses, closes) = (wire.clone(), wire.get_mut);
    PopupList::new(format!("{key}/suggestions"), format!("{key}/input"))
        .anchored(
            format!("{key}/input"),
            Side::Bottom,
            Align::Start,
            layout.space.control,
        )
        .items(items)
        .active(Some(own.active))
        .open(true)
        .width(LIST[0])
        .max_height(LIST[1])
        .label(words.suggestions.clone())
        .non_blocking_dismiss(true)
        .on_choose(move |s: &mut S, id: &str, tx: &mut Tx| {
            if let Ok(at) = id.parse() {
                chooses.choose(s, field, at, tx);
            }
        })
        .on_close(move |s: &mut S| closes(s).field_mut(field).hide())
        .build(kit, layer);
}

impl<S: 'static> Wire<S> {
    fn remove(&self, s: &mut S, field: MailField, at: usize, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let all = &mut state.field_mut(field).all;
        if at < all.len() {
            all.remove(at);
            state.field_mut(field).full = false;
            tx.focus(format!("{}/{}/input", state.key, field.part()), false);
            self.changed(s, tx);
        }
    }

    /// A comma, a semicolon or a line ends a recipient, and a pasted list makes many.
    fn typed(&self, s: &mut S, field: MailField, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let own = state.field_mut(field);
        let ends = own.edit.text.ends_with([',', ';', '\n']);
        let many = own.edit.text.matches(['@']).count() > 1;
        if (ends || many) && !own.edit.text.contains('"') || own.edit.text.len() > TYPED {
            self.commit(s, field, tx);
            return;
        }
        if let Some((request, query)) = state.ask(field) {
            self.tell(s, MailDraftEvent::SuggestionsWanted { request, query }, tx);
        }
        self.changed(s, tx);
    }

    fn commit(&self, s: &mut S, field: MailField, tx: &mut Tx) {
        if (self.get_mut)(s).field_mut(field).commit() {
            self.changed(s, tx);
        }
    }

    fn choose(&self, s: &mut S, field: MailField, at: usize, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.field_mut(field).choose(at) {
            tx.focus(format!("{}/{}/input", state.key, field.part()), false);
            self.changed(s, tx);
        }
    }

    fn key(&self, s: &mut S, field: MailField, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        let own = (self.get_mut)(s).field_mut(field);
        let offered = own.offered.len();
        match event.key {
            Key::Enter | Key::Tab if offered > 0 => {
                let at = own.active;
                self.choose(s, field, at, tx);
            }
            Key::Enter if !own.edit.text.trim().is_empty() => self.commit(s, field, tx),
            Key::Down if offered > 0 => own.active = (own.active + 1) % offered,
            Key::Up if offered > 0 => own.active = (own.active + offered - 1) % offered,
            Key::Escape if offered > 0 => own.hide(),
            Key::Backspace if own.edit.text.is_empty() && !own.all.is_empty() => {
                let last = own.all.len() - 1;
                self.remove(s, field, last, tx);
            }
            _ => return false,
        }
        true
    }
}
