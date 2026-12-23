//! `DocumentOutline` and `DocumentSearch`: the ways through a document.

use std::rc::Rc;

use rune::{Current, El, Key, KeyEvent, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Kit, TextInput};

use super::state::DocumentState;
use crate::view::messages::{Messages, fill};
use crate::view::tokens::DocumentTokens;
use crate::view::tokens::measures;

type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut DocumentState>;

/// The headings of a document; a press goes to one.
#[must_use = "build gives the element"]
pub struct DocumentOutline<S> {
    get_mut: GetMut<S>,
}

impl<S: 'static> DocumentOutline<S> {
    /// The outline of the document whose state `get_mut` finds.
    pub fn new(get_mut: impl Fn(&mut S) -> &mut DocumentState + 'static) -> DocumentOutline<S> {
        DocumentOutline {
            get_mut: Rc::new(get_mut),
        }
    }

    /// The element.
    pub fn build(self, state: &DocumentState, kit: &Kit) -> El {
        let tokens = kit.ext::<DocumentTokens>();
        let top = state.outline().iter().map(|h| h.level).min().unwrap_or(1);
        let layout = measures(kit);
        let entries = state.outline().iter().enumerate().map(|(at, heading)| {
            let here = state.heading == Some(at);
            let color = if here {
                tokens.outline_current
            } else {
                tokens.outline_text
            };
            let get_mut = Rc::clone(&self.get_mut);
            let marker = if here {
                tokens.outline_marker
            } else {
                tokens.outline_marker.alpha(0.0)
            };
            let entry = row()
                .key(format!("{}/outline/{at}", state.key))
                .role("link")
                .label(heading.text.clone())
                .gap(layout.space.related)
                .items_center()
                .min_h(layout.target)
                .pl(f32::from(heading.level - top) * layout.space.group)
                .focusable(true)
                .on_press(move |s: &mut S, tx: &mut Tx| get_mut(s).go_to(at, tx))
                .press_on_return()
                .child(
                    col()
                        .w(layout.shape.line_strong)
                        .h(layout.icon.regular)
                        .fill(marker),
                )
                .child(
                    text(heading.text.clone())
                        .font(kit.ty.ui)
                        .color(color)
                        .single_line(),
                );
            if here {
                entry.current(Current::Location)
            } else {
                entry
            }
        });
        col()
            .key(format!("{}/outline", state.key))
            .role("navigation")
            .label(kit.ext::<Messages>().document_outline.clone())
            .gap(layout.space.control)
            .children(entries.collect::<Vec<_>>())
    }
}

/// The search of a document, and the button that copies its source.
#[must_use = "build gives the element"]
pub struct DocumentSearch<S> {
    get_mut: GetMut<S>,
}

impl<S: 'static> DocumentSearch<S> {
    /// The search of the document whose state `get_mut` finds.
    pub fn new(get_mut: impl Fn(&mut S) -> &mut DocumentState + 'static) -> DocumentSearch<S> {
        DocumentSearch {
            get_mut: Rc::new(get_mut),
        }
    }

    /// The element. Enter in the field goes to the next match, Shift and Enter to the previous one.
    pub fn build(self, state: &DocumentState, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let (edit, typed, keys) = (
            Rc::clone(&self.get_mut),
            Rc::clone(&self.get_mut),
            Rc::clone(&self.get_mut),
        );
        let field = TextInput::new(&state.query)
            .label(messages.document_search.clone())
            .placeholder(messages.document_search.clone())
            .on_edit(move |s: &mut S| &mut edit(s).query)
            .on_change(move |s: &mut S, tx: &mut Tx| typed(s).typed(tx))
            .build(kit)
            .key(format!("{}/query", state.key))
            .on_key_preview(move |s: &mut S, event: &KeyEvent, tx| {
                let enter = event.key == Key::Enter;
                if enter && event.mods.shift {
                    keys(s).previous(tx);
                } else if enter {
                    keys(s).next(tx);
                }
                enter
            });
        let none = state.matches() == 0;
        let step = |sign: &str, name: &str, part: &str, go: fn(&mut DocumentState, &mut Tx)| {
            let get_mut = Rc::clone(&self.get_mut);
            Button::new(sign)
                .variant(ButtonVariant::Ghost)
                .press_on_return(true)
                .disabled(none)
                .on_press(move |s: &mut S, tx: &mut Tx| go(get_mut(s), tx))
                .build(kit)
                .key(format!("{}/{part}", state.key))
                .label(name.to_owned())
        };
        let place = state.current().map_or(0, |at| at + 1).to_string();
        let count = state.matches().to_string();
        let status = if state.query.text.is_empty() {
            String::new()
        } else {
            fill(
                &messages.document_matches,
                &[("place", &place), ("count", &count)],
            )
        };
        let copies = Rc::clone(&self.get_mut);
        let copy = Button::new(messages.document_copy.clone())
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| tx.copy(copies(s).source().to_owned()))
            .build(kit)
            .key(format!("{}/copy", state.key));
        row()
            .key(format!("{}/search", state.key))
            .role("search")
            // The frame and the focus ring of the field are drawn outside its box.
            .padding(measures(kit).space.control.max(measures(kit).ring()))
            .gap(measures(kit).space.related)
            .items_center()
            .children([
                field,
                step(
                    "↑",
                    &messages.document_previous,
                    "previous",
                    DocumentState::previous,
                ),
                step("↓", &messages.document_next, "next", DocumentState::next),
                text(status)
                    .role("status")
                    .key(format!("{}/count", state.key))
                    .font(kit.ty.small)
                    .color(kit.c.text_muted),
                copy,
            ])
    }
}
