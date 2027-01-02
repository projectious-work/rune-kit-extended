//! The parts of the panel.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{Align, Color, El, Icon, KeyEvent, ScrollSpec, Tx, TxHandler, col, row, text};
use rune_kit::{Button, ButtonVariant, IconButton, Kit, TextInput, glyphs};

use super::state::{LibraryState, Note, called};
use super::{LibraryEvent, Link, picture};
use crate::view::messages::fill;
use crate::view::patterns::StatePanel;
use crate::view::tokens::{caption, measures};

/// The height of a picture, in points.
const PICTURE: f32 = 56.0;

/// A floppy disk.
static SAVE: Icon = Icon {
    name: "canvas-library-save",
    view: 16.0,
    body: r#"<path d="M3 2.7H10.6L13.3 5.4V13.3H2.7V3ZM5.3 13V9.3H10.7V13M5.3 3V5.7H9.3V3" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
/// A pencil.
static EDIT: Icon = Icon {
    name: "canvas-library-edit",
    view: 16.0,
    body: r#"<path d="M2.7 13.3L3.5 10.2L10.9 2.8L13.2 5.1L5.8 12.5ZM9.3 4.4L11.6 6.7" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// What draws the parts.
pub(super) struct Draw<'a, S> {
    pub(super) link: &'a Link<S>,
    pub(super) state: &'a LibraryState,
    pub(super) kit: &'a Kit,
}

impl<S: 'static> Draw<'_, S> {
    pub(super) fn search(&self) -> El {
        let [edits, changes, keys] = std::array::from_fn(|_| self.link.clone());
        let label = &self.link.messages.search;
        TextInput::new(&self.state.query)
            .label(label.clone())
            .placeholder(label.clone())
            .on_edit(move |s: &mut S| &mut (edits.get_mut)(s).query)
            .on_change(move |s: &mut S, _: &mut Tx| (changes.get_mut)(s).searched())
            .on_key_preview(move |s: &mut S, event: &KeyEvent, tx| keys.search_key(s, event, tx))
            .build(self.kit)
            .min_h(measures(self.kit).target)
            .w_full()
            .key(self.state.part("query"))
    }

    /// A button with words. One that is off keeps the focus and says why.
    fn button(
        &self,
        part: &str,
        words: String,
        off: Option<&String>,
        press: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> El {
        let mut button = Button::new(words)
            .variant(ButtonVariant::Outline)
            .press_on_return(true)
            .aria_disabled(off.is_some());
        if let Some(why) = off {
            button = button.help(why.clone());
        }
        button
            .on_press(press)
            .build(self.kit)
            .min_h(measures(self.kit).target)
            .key(self.state.part(part))
    }

    /// A button with a sign, whose name shows as a tip.
    fn sign(
        &self,
        part: &str,
        (sign, name): (&'static Icon, &String),
        off: Option<&String>,
        on: Option<bool>,
        press: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> El {
        let layout = measures(self.kit);
        let mut button = IconButton::new(sign)
            .help(off.unwrap_or(name).clone())
            .press_on_return(true)
            .aria_disabled(off.is_some());
        if let Some(on) = on {
            button = button.pressed(on);
        }
        let button = button
            .on_press(press)
            .build(self.kit)
            .min_w(layout.target)
            .min_h(layout.target)
            .key(self.state.part(part))
            .label(name.clone());
        if on == Some(true) {
            // The kit alone hardly shows that a switch is on.
            button.border(layout.shape.line_strong, self.kit.c.border_focus)
        } else {
            button
        }
    }

    pub(super) fn buttons(&self, adds: bool, files: bool) -> El {
        let messages = &self.link.messages;
        let empty = self.state.library().items.is_empty();
        let own = self.link.clone();
        let add = self.button(
            "add",
            messages.add.clone(),
            (!adds).then_some(&messages.add_needs),
            move |s: &mut S, tx| own.add(s, tx),
        );
        let send = |event: LibraryEvent| {
            let own = self.link.clone();
            move |s: &mut S, tx: &mut Tx| own.send(s, event.clone(), tx)
        };
        let files = files.then(|| {
            [
                self.sign(
                    "open",
                    (&glyphs::FOLDER_OPEN, &messages.open),
                    None,
                    None,
                    send(LibraryEvent::Open),
                ),
                self.sign(
                    "save",
                    (&SAVE, &messages.save),
                    empty.then_some(&messages.save_needs),
                    None,
                    send(LibraryEvent::Save),
                ),
            ]
        });
        let get_mut = Rc::clone(&self.link.get_mut);
        let edits = self.state.edits();
        let edit = self.sign(
            "edit",
            (&EDIT, &messages.edit),
            (empty && !edits).then_some(&messages.save_needs),
            Some(edits),
            move |s: &mut S, _| get_mut(s).set_edits(!edits),
        );
        let space = measures(self.kit).space;
        row()
            .w_full()
            .items_center()
            .gap(space.related)
            .child(add)
            .child(row().grow(1.0))
            .children(files.into_iter().flatten())
            .child(edit)
    }

    /// What happened last, or how many drawings a search finds.
    pub(super) fn note(&self, found: usize) -> Option<El> {
        let messages = &self.link.messages;
        let (words, wrong) = match &self.state.note {
            Some(Note::Deleted(at, item)) => {
                let name = called(&item.name, *at, messages);
                (fill(&messages.deleted, &[("name", &name)]), false)
            }
            Some(Note::Read(count)) => {
                let count = count.to_string();
                (fill(&messages.read, &[("count", &count)]), false)
            }
            Some(Note::Foreign) => (messages.foreign.clone(), true),
            Some(Note::Full) => (messages.full.clone(), true),
            Some(Note::Pictures) => (messages.pictures.clone(), true),
            None if self.state.searches() => {
                let count = found.to_string();
                (fill(&messages.found, &[("count", &count)]), false)
            }
            None => return None,
        };
        let kit = self.kit;
        let undo = matches!(self.state.note, Some(Note::Deleted(..))).then(|| {
            let own = self.link.clone();
            self.button("undo", messages.undo.clone(), None, move |s: &mut S, tx| {
                own.undo(s, tx);
            })
        });
        let line = text(words)
            .readable(kit)
            .font(caption(kit))
            .color(if wrong {
                kit.c.danger.fg
            } else {
                kit.c.text_muted
            })
            .role(if wrong { "alert" } else { "status" })
            .key(self.state.part("note"))
            .wrap()
            .grow(1.0)
            .min_w(0.0);
        let layout = measures(kit);
        Some(
            row()
                .w_full()
                .items_center()
                .gap(layout.space.related)
                .child(line)
                .children(undo),
        )
    }

    /// The tiles, or what to do where there are none.
    pub(super) fn main(&self, shown: &[usize]) -> El {
        let messages = &self.link.messages;
        let own = self.link.clone();
        if self.state.library().items.is_empty() {
            return StatePanel::empty(self.state.part("state"))
                .title(messages.empty.clone())
                .detail(messages.empty_detail.clone())
                .action(messages.starter.clone(), move |s: &mut S, tx| {
                    own.starter(s, tx);
                })
                .build(self.kit);
        }
        if shown.is_empty() {
            return StatePanel::no_results(self.state.part("state"))
                .title(messages.nothing.clone())
                .action(messages.reset.clone(), move |s: &mut S, tx| {
                    let state = (own.get_mut)(s);
                    state.set_query("");
                    tx.focus(state.part("query"), true);
                })
                .build(self.kit);
        }
        let space = measures(self.kit).space;
        let now = &shown[..shown.len().min(self.state.count)];
        let tiles = now.iter().enumerate().map(|(place, at)| {
            let tile = self.tile(*at);
            tile.position_in_set(place + 1, shown.len())
        });
        let keys = self.link.clone();
        let mut list = row()
            .key(self.state.part("list"))
            .role("listbox")
            .label(messages.title.clone())
            .focusable(true)
            .w(self.width())
            .flex_wrap()
            .gap(space.related)
            .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx))
            .children(tiles);
        if let Some(at) = self.state.current.filter(|at| now.contains(at)) {
            list = list.active_descendant(self.state.tile(at));
        }
        let rest = shown.len() - now.len();
        let more = (rest > 0).then(|| {
            let get_mut = Rc::clone(&self.link.get_mut);
            let words = fill(&messages.more, &[("count", &rest.to_string())]);
            self.button("more", words, None, move |s: &mut S, _| get_mut(s).more())
        });
        col()
            .key(self.state.part("scroll"))
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .gap(space.group)
            .scroll(ScrollSpec::default())
            .child(list)
            .children(more)
    }

    fn width(&self) -> f32 {
        let tiles = self.link.tiles;
        // Counted in points, of which a panel has few.
        let gap = measures(self.kit).space.related;
        (0..tiles.count).map(|_| tiles.width + gap).sum::<f32>() - gap + 0.5
    }

    fn tile(&self, at: usize) -> El {
        let (kit, layout) = (self.kit, measures(self.kit));
        let style = caption(kit);
        let pad = layout.space.control;
        let width = self.link.tiles.width;
        let name = self.state.called(at, &self.link.messages);
        let chosen = self.state.current == Some(at);
        let size = [width - 2.0 * pad, PICTURE];
        let own = self.link.clone();
        let elements = self.state.library().items.get(at);
        let elements = elements.map_or(&[][..], |item| &item.elements);
        let version = self.state.places;
        let mut tile = col()
            .key(self.state.tile(at))
            .w(width)
            .min_h(PICTURE + 2.0 * style.line_height + 3.0 * pad)
            .padding(pad)
            .gap(pad)
            .items_center()
            .radius(layout.shape.control)
            .border(layout.shape.line, Color::TRANSPARENT)
            .hover(kit.c.hover)
            .child(picture::picture(
                format!("{}/picture", self.state.tile(at)),
                elements,
                version,
                size,
                kit,
            ))
            .child(
                text(name.clone())
                    .readable(kit)
                    .font(style)
                    .color(kit.c.text_base)
                    .align(Align::Center)
                    .wrap()
                    .max_lines(2)
                    .w(size[0]),
            );
        if chosen {
            tile = tile
                .fill(kit.c.hover)
                .border(layout.shape.line, kit.c.icon_accent);
        }
        tile.role("option")
            .label(name)
            .focus_selected(chosen)
            .focusable(false)
            .preserve_focus_on_press(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                own.take(s, at, tx);
            }))
    }

    /// The name of the chosen drawing and what deletes it, while drawings are edited.
    pub(super) fn footer(&self) -> Option<El> {
        if !self.state.edits() || self.state.library().items.is_empty() {
            return None;
        }
        let (kit, messages) = (self.kit, &self.link.messages);
        let space = measures(kit).space;
        let Some(at) = self.state.current else {
            let words = text(messages.choose.clone())
                .readable(kit)
                .font(caption(kit));
            return Some(words.color(kit.c.text_muted).wrap().w_full());
        };
        let [edits, own] = std::array::from_fn(|_| self.link.clone());
        let label = text(messages.name.clone())
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_muted);
        let input = TextInput::new(&self.state.name)
            .label(messages.name.clone())
            .placeholder(called("", at, messages))
            .on_edit(move |s: &mut S| &mut (edits.get_mut)(s).name)
            .on_change(move |s: &mut S, tx: &mut Tx| {
                if (own.get_mut)(s).named() {
                    own.send(s, LibraryEvent::Changed, tx);
                }
            })
            .build(kit)
            .min_h(measures(kit).target)
            .grow(1.0)
            .min_w(0.0)
            .key(self.state.part("name"));
        let own = self.link.clone();
        let delete = self.button(
            "delete",
            messages.delete.clone(),
            None,
            move |s: &mut S, tx| own.remove(s, tx),
        );
        Some(
            col().w_full().gap(space.control).child(label).child(
                row()
                    .w_full()
                    .items_center()
                    .gap(space.related)
                    .child(input)
                    .child(delete),
            ),
        )
    }
}
