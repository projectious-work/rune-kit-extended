//! `DocumentOutline` and `DocumentSearch`: the ways through a document.

use crate::view::tokens::Readable;
use std::borrow::Cow;
use std::rc::Rc;

use rune::{Current, El, GrowthSpec, Key, KeyEvent, ScrollSpec, Tx, col, row, text};
use rune_kit::{Kit, TextInput, glyphs};

use super::state::{DocumentState, Heading};
use crate::model::base::Id;
use crate::view::messages::{Messages, fill};
use crate::view::patterns::{FoldedLine, ToolItem};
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

    /// The element. A long outline scrolls by itself and builds only the headings that are in
    /// view, so it needs a height from its parent.
    pub fn build(self, state: &DocumentState, kit: &Kit) -> El {
        let layout = measures(kit);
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
                .gap(layout.space.control)
                .children((0..count).map(|at| entries.entry(at)).collect::<Vec<_>>());
        }
        let key = state.key.clone();
        // Every heading has the same height here, with the room between two.
        let height = layout
            .target
            .max(layout.icon.regular + layout.space.control);
        let rows = col()
            .key(format!("{key}/outline/rows"))
            .growth(GrowthSpec::default())
            .virtual_rows(
                count,
                height,
                move |_: &S, at| Cow::Owned(format!("{key}/outline/{at}")),
                move |_: &S, at| entries.entry(at).h(height),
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
        let layout = measures(&self.kit);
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
            .gap(layout.space.related)
            .items_center()
            .min_h(layout.target)
            .pl(f32::from(heading.level - self.top) * layout.space.group)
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
                    .readable(&self.kit)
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
    #[cfg(feature = "stories")]
    still: bool,
}

impl<S: 'static> DocumentSearch<S> {
    /// The search of the document whose state `get_mut` finds.
    pub fn new(get_mut: impl Fn(&mut S) -> &mut DocumentState + 'static) -> DocumentSearch<S> {
        DocumentSearch {
            get_mut: Rc::new(get_mut),
            #[cfg(feature = "stories")]
            still: false,
        }
    }

    /// A picture of the search, for a story, which has no host.
    #[cfg(feature = "stories")]
    pub(super) fn still(mut self) -> DocumentSearch<S> {
        self.still = true;
        self
    }

    /// The element. Enter in the field goes to the next match, Shift and Enter to the previous one.
    /// An open menu of its buttons is part of it, which a page that scrolls may cut off;
    /// [`Self::build_in`] puts it above all.
    pub fn build(self, state: &DocumentState, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let search = self.build_in(state, kit, &mut layer);
        search.children(layer)
    }

    /// Like [`Self::build`], with an open menu in `layer`, which the host draws last.
    pub fn build_in(self, state: &DocumentState, kit: &Kit, layer: &mut Vec<El>) -> El {
        let messages = kit.ext::<Messages>();
        let (edit, typed, keys) = (
            Rc::clone(&self.get_mut),
            Rc::clone(&self.get_mut),
            Rc::clone(&self.get_mut),
        );
        let field = TextInput::new(&state.query)
            .label(messages.document_search.clone())
            .placeholder(messages.document_search.clone())
            .width(None)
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
        let searches = !state.query.text.is_empty();
        let layout = measures(kit);
        let folds = Rc::clone(&self.get_mut);
        let mut line = FoldedLine::actions(&state.key, kit, move |s: &mut S| &mut folds(s).tools);
        let mut step = |item: ToolItem, go: fn(&mut DocumentState, &mut Tx)| {
            let get_mut = Rc::clone(&self.get_mut);
            let act = move |s: &mut S, tx: &mut Tx| go(get_mut(s), tx);
            line.add(item.disabled(none), Rc::new(act));
        };
        // While the user searches, the way through the matches stays longest.
        step(
            ToolItem::action(Id::new("previous"), messages.document_previous.clone())
                .icon_only(&glyphs::CHEVRON_UP)
                .finds(searches, 2),
            DocumentState::previous,
        );
        step(
            ToolItem::action(Id::new("next"), messages.document_next.clone())
                .icon_only(&glyphs::CHEVRON_DOWN)
                .finds(searches, 3),
            DocumentState::next,
        );
        if searches {
            let place = state.current().map_or(0, |at| at + 1).to_string();
            let count = state.matches().to_string();
            let found = fill(
                &messages.document_matches,
                &[("place", &place), ("count", &count)],
            );
            let note = ToolItem::note(Id::new("count"), found).keep(4);
            line.add(note, Rc::new(|_, _| {}));
        }
        let copies = Rc::clone(&self.get_mut);
        let line = line.tool(
            ToolItem::action(Id::new("copy"), messages.document_copy.clone()),
            Rc::new(move |s: &mut S, tx: &mut Tx| tx.copy(copies(s).source().to_owned())),
        );
        #[cfg(feature = "stories")]
        let line = if self.still { line.still() } else { line };
        row()
            .key(format!("{}/search", state.key))
            .role("search")
            .self_stretch()
            // The frame and the focus ring of the field are drawn outside its box.
            .padding(layout.space.control.max(layout.ring()))
            .gap(layout.space.related)
            .items_center()
            .child(
                col()
                    .w(0.0)
                    // The way through the matches needs its half of a phone.
                    .grow(if searches { 1.0 } else { 2.0 })
                    .max_w(layout.size.touch * 6.0)
                    .child(field),
            )
            .child(line.beside(&state.tools, kit, layer))
    }
}
