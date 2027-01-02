//! The field for a message or an answer: words, mentions, files and the button that sends.

use std::rc::Rc;

use rune::{El, Key, KeyEvent, Tx, TxHandler, col, row};
use rune_kit::{Button, ButtonVariant, Kit, PopupItem, PopupList, TextArea};

use super::draft::{DraftEvent, TalkDraft};
use super::parts::{named, portrait, quiet, word_button};
use crate::model::base::effort::Room;
use crate::view::messages::{TalkMessages, Written, fill};
use crate::view::patterns::{AttachmentEvent, AttachmentStrip};
use crate::view::tokens::measures;

/// The lines of the field, at least and at most.
const LINES: (usize, usize) = (1, 8);
/// The size of the list of suggestions, in points; it fits a phone.
const LIST: [f32; 2] = [280.0, 280.0];

/// Does something and says whether there was something to do.
type Does<S> = Rc<dyn Fn(&mut S) -> bool>;

type Tells<S> = Rc<dyn Fn(&mut S, DraftEvent, &mut Tx)>;
type Sends<S> = Rc<dyn Fn(&mut S, &mut Tx)>;

/// What the field does in the state of the host.
pub(super) struct Pen<S> {
    /// The key of the view; those of the field begin with it.
    pub(super) key: String,
    pub(super) draft: Rc<dyn Fn(&mut S) -> &mut TalkDraft>,
    pub(super) tell: Tells<S>,
    pub(super) send: Sends<S>,
    /// Ends an answer or a change.
    pub(super) leave: Does<S>,
    /// The key Up in an empty field.
    pub(super) above: Does<S>,
    pub(super) names: Rc<[char]>,
    pub(super) attaches: bool,
    pub(super) listens: bool,
    pub(super) still: bool,
}

impl<S> Clone for Pen<S> {
    fn clone(&self) -> Self {
        Pen {
            key: self.key.clone(),
            draft: Rc::clone(&self.draft),
            tell: Rc::clone(&self.tell),
            send: Rc::clone(&self.send),
            leave: Rc::clone(&self.leave),
            above: Rc::clone(&self.above),
            names: Rc::clone(&self.names),
            attaches: self.attaches,
            listens: self.listens,
            still: self.still,
        }
    }
}

/// The words around the field.
pub(super) struct Labels {
    pub(super) field: String,
    pub(super) send: String,
    /// What stands above the field: what is answered or changed.
    pub(super) above: Option<El>,
}

/// The key of the field.
pub(super) fn field_key(key: &str) -> String {
    format!("{key}/write")
}

impl<S: 'static> Pen<S> {
    fn does(&self, f: impl Fn(&Pen<S>, &mut S, &mut Tx) + 'static) -> TxHandler {
        if self.still {
            return TxHandler::any(|_| {});
        }
        let pen = self.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| f(&pen, s, tx))
    }

    /// The button that ends an answer or a change.
    pub(super) fn cancel(&self, kit: &Kit, messages: &TalkMessages) -> El {
        let press = self.does(|pen, s, tx| {
            (pen.leave)(s);
            tx.focus(field_key(&pen.key), false);
        });
        let key = format!("{}/cancel", self.key);
        word_button(
            kit,
            key,
            messages.cancel.clone(),
            ButtonVariant::Ghost,
            press,
        )
    }

    fn typed(&self, s: &mut S, tx: &mut Tx) {
        let asks = (self.draft)(s).typed(&self.names);
        (self.tell)(s, DraftEvent::Typed, tx);
        if let Some(asks) = asks {
            (self.tell)(s, asks, tx);
        }
    }

    fn choose(&self, s: &mut S, at: usize, tx: &mut Tx) -> bool {
        let chosen = (self.draft)(s).choose(at);
        if chosen {
            (self.tell)(s, DraftEvent::Typed, tx);
            tx.focus(field_key(&self.key), false);
        }
        chosen
    }

    /// Keeps the keys in the field after its words were changed for others.
    fn focus(&self, tx: &mut Tx) -> bool {
        tx.focus(field_key(&self.key), false);
        true
    }

    /// Keys that mean something else than to write. Whether this was one.
    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.shift || mods.alt || mods.ctrl || mods.cmd {
            return false;
        }
        let draft = (self.draft)(s);
        let active = draft.choice.as_ref().map(|choice| choice.active);
        let count = draft.suggested().len();
        if let Some(active) = active.filter(|_| count > 0) {
            match event.key {
                Key::Down => return draft.step(1),
                Key::Up => return draft.step(-1),
                Key::Enter | Key::Tab => return self.choose(s, active.min(count - 1), tx),
                Key::Escape => {
                    draft.choice = None;
                    return true;
                }
                _ => return false,
            }
        }
        match event.key {
            Key::Escape => (self.leave)(s) && self.focus(tx),
            Key::Up if draft.is_empty() => (self.above)(s) && self.focus(tx),
            _ => false,
        }
    }

    fn field(&self, draft: &TalkDraft, label: &str, kit: &Kit) -> El {
        let field = TextArea::new(&draft.edit)
            .label(label.to_owned())
            .placeholder(label.to_owned())
            .auto_grow(LINES.0, LINES.1)
            .width(None)
            .invalid(draft.over() > 0 || draft.refused);
        if self.still {
            return field.build(kit).key(field_key(&self.key));
        }
        let (edit, typed, keys) = (Rc::clone(&self.draft), self.clone(), self.clone());
        let sends = self.clone();
        field
            .on_edit(move |s: &mut S| &mut edit(s).edit)
            .on_change(move |s: &mut S, tx| typed.typed(s, tx))
            .on_key_preview(move |s: &mut S, event, tx| keys.key(s, event, tx))
            .on_submit(move |s: &mut S, tx| (sends.send)(s, tx))
            .build(kit)
            .key(field_key(&self.key))
    }

    fn files(&self, draft: &TalkDraft, kit: &Kit, room: &Room) -> Option<El> {
        if draft.shown_files().is_empty() {
            return None;
        }
        let mut strip = AttachmentStrip::new(format!("{}/draft", self.key), draft.shown_files())
            .retries(true)
            .removes(true);
        if !self.still {
            let pen = self.clone();
            strip = strip.on_event(move |s: &mut S, event, tx| {
                if let AttachmentEvent::Removed(id) = &event {
                    (pen.draft)(s).detach(id);
                    tx.focus(field_key(&pen.key), false);
                }
                (pen.tell)(s, DraftEvent::File(event), tx);
            });
        }
        Some(strip.build_within(kit, room))
    }

    /// The people and things to choose from, in the layer above everything.
    fn suggestions(
        &self,
        draft: &TalkDraft,
        kit: &Kit,
        messages: &TalkMessages,
        layer: &mut Vec<El>,
    ) {
        let found = draft.suggested();
        let Some(choice) = draft
            .choice
            .as_ref()
            .filter(|_| !found.is_empty() && !self.still)
        else {
            return;
        };
        let layout = measures(kit);
        let height = layout.target.max(layout.size.row);
        let items = found.iter().enumerate().map(|(at, target)| {
            let detail = named(&target.detail, false);
            let more = if detail.is_empty() {
                0.0
            } else {
                layout.space.group
            };
            let item = PopupItem::new(at.to_string(), named(&target.label, false))
                .description(detail)
                .height(height + more);
            match &target.person {
                Some(person) => item.leading(portrait(kit, person, layout.icon.large, None)),
                None => item,
            }
        });
        let (chooses, closes) = (self.clone(), self.clone());
        PopupList::new(format!("{}/suggestions", self.key), field_key(&self.key))
            .items(items.collect::<Vec<_>>())
            .active(Some(choice.active.min(found.len() - 1)))
            .open(true)
            .width(LIST[0])
            .max_height(LIST[1])
            .label(messages.suggestions.clone())
            .non_blocking_dismiss(true)
            .on_choose(move |s: &mut S, id, tx| {
                if let Ok(at) = id.parse() {
                    chooses.choose(s, at, tx);
                }
            })
            .on_close(move |s: &mut S| (closes.draft)(s).choice = None)
            .build(kit, layer);
    }

    /// The whole field. The list of suggestions goes into `layer`.
    pub(super) fn build(
        &self,
        draft: &TalkDraft,
        labels: Labels,
        (kit, room, messages): (&Kit, &Room, &TalkMessages),
        layer: &mut Vec<El>,
    ) -> El {
        let layout = measures(kit);
        let key = |part: &str| format!("{}/{part}", self.key);
        self.suggestions(draft, kit, messages, layer);
        let attach = self.attaches.then(|| {
            let press = self.does(|pen, s, tx| (pen.tell)(s, DraftEvent::Attach, tx));
            let label = messages.attach.clone();
            word_button(kit, key("attach"), label, ButtonVariant::Neutral, press)
        });
        let said = quiet(kit, status(draft, kit, messages))
            .key(key("status"))
            .role("status")
            .min_w(0.0)
            .shrink();
        let send = Button::new(labels.send)
            .variant(ButtonVariant::Contrast)
            .press_on_return(true)
            .disabled(!draft.can_send() || !self.listens)
            .on_press(self.does(|pen, s, tx| (pen.send)(s, tx)))
            .build(kit)
            .min_h(layout.target)
            .key(key("send"));
        let line = row()
            .key(key("below"))
            .self_stretch()
            .items_center()
            .gap(layout.space.group)
            .children(attach)
            .child(row().grow(1.0).shrink().min_w(0.0).child(said))
            .child(send);
        col()
            .key(key("composer"))
            .self_stretch()
            // The focus ring of the field needs the room.
            .padding(layout.ring())
            .gap(layout.space.related)
            .children(labels.above)
            .children(self.files(draft, kit, room))
            .child(self.field(draft, &labels.field, kit))
            .child(line)
    }
}

/// Why the message cannot be sent, if there is something to say.
fn status(draft: &TalkDraft, kit: &Kit, messages: &TalkMessages) -> String {
    if draft.refused {
        messages.refused.clone()
    } else if draft.over() > 0 {
        let count = Written::of(kit).number(&draft.over().to_string());
        fill(&messages.too_long, &[("count", &count)])
    } else if draft.waits() {
        messages.waiting.clone()
    } else {
        String::new()
    }
}
