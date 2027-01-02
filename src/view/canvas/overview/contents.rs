//! `ContentsList`: all that stands on a canvas as a list, in the order in which one reads it.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, GrowthSpec, Key, KeyEvent, ScrollSpec, Tx, col, el, row, text};
use rune_kit::Kit;

use crate::model::base::Id;
use crate::model::base::effort::Room;
use crate::model::canvas::{Stop, StopKind, Way};
use crate::view::messages::CanvasSlidesMessages;
use crate::view::patterns::StatePanel;
use crate::view::tokens::measures;

type Go<S> = Rc<dyn Fn(&mut S, &Stop, &mut Tx)>;

/// All that stands on a canvas, in the order in which one reads it: each frame with what it holds,
/// then the rest. It is the way through a drawing for those who do not see it, and for all others a quick way
/// to an element. It fills the room that its parent gives it.
#[must_use = "build gives the element"]
pub struct ContentsList<'a, S> {
    key: String,
    way: Rc<Way>,
    chosen: Option<&'a Id>,
    go: Go<S>,
}

impl<'a, S: 'static> ContentsList<'a, S> {
    /// The list of this way, which `OverviewState::way` gives, with the element that is chosen on the canvas.
    /// `go` chooses the elements of a stop there and brings them into view.
    pub fn new(
        key: impl Into<String>,
        way: Rc<Way>,
        chosen: Option<&'a Id>,
        go: impl Fn(&mut S, &Stop, &mut Tx) + 'static,
    ) -> ContentsList<'a, S> {
        ContentsList {
            key: key.into(),
            way,
            chosen,
            go: Rc::new(go),
        }
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<CanvasSlidesMessages>();
        let layout = measures(kit);
        let count = self.way.stops().len();
        if count == 0 {
            return StatePanel::empty(self.key)
                .title(messages.nothing.clone())
                .build(kit);
        }
        let chosen = self.chosen.and_then(|id| self.way.place(id));
        let height = layout.size.row;
        let rows = Rc::new(Rows {
            key: self.key.clone(),
            way: self.way,
            go: self.go,
            chosen,
            height,
            texts: Room::new(),
            messages: (*messages).clone(),
            kit: kit.clone(),
        });
        let (keys, builds, typed) = (Rc::clone(&rows), Rc::clone(&rows), Rc::clone(&rows));
        let active = chosen.map_or(String::new(), |at| rows.key(at));
        let lines = col().w_full().growth(GrowthSpec::default()).virtual_rows(
            count,
            height,
            move |_: &S, at| keys.key(at).into(),
            move |_: &S, at| builds.build(at),
        );
        col()
            .key(self.key.clone())
            .role("listbox")
            .label(messages.contents.clone())
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .focusable(true)
            .active_descendant(active)
            .on_key(move |s: &mut S, event: &KeyEvent, tx| typed.typed(s, event, tx))
            .child(lines)
    }
}

struct Rows<S> {
    key: String,
    way: Rc<Way>,
    go: Go<S>,
    chosen: Option<usize>,
    height: f32,
    texts: Room,
    messages: CanvasSlidesMessages,
    kit: Kit,
}

impl<S: 'static> Rows<S> {
    fn key(&self, at: usize) -> String {
        let first = self.way.stops().get(at).and_then(|stop| stop.ids.first());
        let id = first.map(Id::key_part).unwrap_or_default();
        format!("{}/stop/{id}", self.key)
    }

    fn build(self: &Rc<Self>, at: usize) -> El {
        let Some(stop) = self.way.stops().get(at) else {
            return el();
        };
        let (kit, layout) = (&self.kit, measures(&self.kit));
        let chosen = self.chosen == Some(at);
        let words = self.texts.text(super::say_stop(stop, &self.messages));
        let font = if stop.kind == StopKind::Frame {
            kit.ty.ui_medium
        } else {
            kit.ty.ui
        };
        let inset = if stop.inside.is_some() {
            layout.space.group
        } else {
            0.0
        };
        let rows = Rc::clone(self);
        let line = row()
            .key(self.key(at))
            .role("option")
            .label(words.clone())
            .focus_selected(chosen)
            .position_in_set(at + 1, self.way.stops().len())
            .w_full()
            .h(self.height)
            .items_center()
            .px(layout.space.related)
            .radius(layout.shape.control)
            .on_press(move |s: &mut S, tx: &mut Tx| rows.go(s, at, tx))
            .child(el().w(inset))
            .child(
                text(words)
                    .readable(kit)
                    .font(font)
                    .color(kit.c.text_base)
                    .truncate()
                    .min_w(0.0),
            );
        if chosen {
            line.fill(kit.c.layer_02)
        } else {
            line
        }
    }

    fn go(&self, s: &mut S, at: usize, tx: &mut Tx) {
        if let Some(stop) = self.way.stops().get(at) {
            tx.focus(self.key.clone(), false);
            tx.scroll_into_view_in(self.key.clone(), self.key(at));
            (self.go)(s, stop, tx);
        }
    }

    fn typed(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        let last = self.way.stops().len().saturating_sub(1);
        let to = match event.key {
            Key::Up => self.chosen.map_or(last, |at| at.saturating_sub(1)),
            Key::Down => self.chosen.map_or(0, |at| (at + 1).min(last)),
            Key::Home => 0,
            Key::End => last,
            // Again to an element that has gone out of view.
            Key::Enter => self.chosen.unwrap_or(0),
            _ => return false,
        };
        self.go(s, to, tx);
        true
    }
}
