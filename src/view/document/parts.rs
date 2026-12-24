//! `DocumentOutline` and `DocumentSearch`: the ways through a document.

use std::borrow::Cow;
use std::rc::Rc;

use rune::{Current, El, GrowthSpec, Key, KeyEvent, ScrollSpec, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Kit, TextInput};

use super::state::{DocumentState, Heading};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::DocumentTokens;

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

    /// The element. A long outline scrolls by itself and builds only the headings that are in
    /// view, so it needs a height from its parent.
    pub fn build(self, state: &DocumentState, kit: &Kit) -> El {
        let outline = state.shared_outline();
        let count = outline.len();
        let entries = Entries {
            get_mut: self.get_mut,
            outline,
            key: state.key.clone(),
            top: state.top,
            current: state.heading,
            kit: kit.clone(),
        };
        let whole = col()
            .key(format!("{}/outline", state.key))
            .role("navigation")
            .label(kit.ext::<Messages>().document_outline.clone());
        if count <= WINDOWED {
            return whole
                .gap(6.0)
                .children((0..count).map(|at| entries.entry(at)).collect::<Vec<_>>());
        }
        let key = state.key.clone();
        let rows = col()
            .key(format!("{key}/outline/rows"))
            .growth(GrowthSpec::default())
            .virtual_rows(
                count,
                ROW,
                move |_: &S, at| Cow::Owned(format!("{key}/outline/{at}")),
                move |_: &S, at| entries.entry(at).h(ROW),
            );
        whole
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .scroll(ScrollSpec::default())
            .child(rows)
    }
}

/// From this many headings on, the outline builds only those in view.
const WINDOWED: usize = 200;
/// The height of a heading in a windowed outline, with the room between two.
const ROW: f32 = 22.0;

/// What the entries of an outline are built from.
struct Entries<S> {
    get_mut: GetMut<S>,
    outline: Rc<[Heading]>,
    key: String,
    top: u8,
    current: Option<usize>,
    kit: Kit,
}

impl<S: 'static> Entries<S> {
    fn entry(&self, at: usize) -> El {
        let Some(heading) = self.outline.get(at) else {
            return row();
        };
        let tokens = self.kit.ext::<DocumentTokens>();
        let here = self.current == Some(at);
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
            .key(format!("{}/outline/{at}", self.key))
            .role("link")
            .label(heading.text.clone())
            .gap(8.0)
            .items_center()
            .pl(f32::from(heading.level - self.top) * 12.0)
            .focusable(true)
            .on_press(move |s: &mut S, tx: &mut Tx| get_mut(s).go_to(at, tx))
            .press_on_return()
            .child(col().w(2.0).h(16.0).fill(marker))
            .child(
                text(heading.text.clone())
                    .font(self.kit.ty.ui)
                    .color(color)
                    .single_line(),
            );
        if here {
            entry.current(Current::Location)
        } else {
            entry
        }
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
            .padding(4.0)
            .gap(8.0)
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
