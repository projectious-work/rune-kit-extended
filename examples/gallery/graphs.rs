//! The pages of the feature `node-editor`: large networks (`network-layouts@v2`), a hierarchy
//! (`tree-diagram@v2`), systems (`topology-view@v2`) and the node editor (`node-editor@v1`). Each one is
//! made when it is opened first. The host keeps the history of what the user changes, accepts what the
//! model allows, and can begin again.

#[path = "graphs/editor.rs"]
mod editor;
#[path = "graphs/networks.rs"]
mod networks;
#[path = "graphs/topology.rs"]
mod topology;
#[path = "graphs/tree.rs"]
mod tree;

use rune::{El, col, row};
use rune_kit_extended::model::graph::{EditHistory, Editable};
use rune_kit_extended::rune_kit::{Button, ButtonVariant, Kit, SegmentedControl};
use rune_kit_extended::view::graph::GraphEdit;

use super::{Gallery, Page, layout, phone};

/// The states of the pages that were open.
#[derive(Default)]
pub struct Graphs {
    networks: Option<networks::Networks>,
    tree: Option<tree::Organization>,
    topology: Option<topology::Systems>,
    editor: Option<editor::Report>,
}

impl Graphs {
    /// Makes the state of a page if it is one of these.
    pub fn open(&mut self, page: Page) {
        match page {
            Page::Networks if self.networks.is_none() => self.networks = networks::Networks::new(),
            Page::Hierarchy if self.tree.is_none() => self.tree = tree::Organization::new(),
            Page::Topology if self.topology.is_none() => self.topology = topology::Systems::new(),
            Page::NodeEditor if self.editor.is_none() => self.editor = editor::Report::new(),
            _ => {}
        }
    }
}

/// One of these pages.
pub fn page(state: &Gallery, k: &Kit, page: Page) -> El {
    let shown = match page {
        Page::Networks => networks::page(state, k),
        Page::Hierarchy => tree::page(state, k),
        Page::Topology => topology::page(state, k),
        _ => editor::page(state, k),
    };
    // Fixed data without a fault is never refused.
    shown.unwrap_or_else(col)
}

/// Does what the user wants with a history, and says what happened; `None` where nothing did.
pub(super) fn edit<G: Editable>(
    history: &mut EditHistory<G>,
    edit: &GraphEdit<G::Change>,
    said: impl Fn(&G::Change) -> String,
) -> Option<String> {
    match edit {
        GraphEdit::Proposed(change) => Some(match history.apply(change) {
            Ok(()) => said(change),
            Err(error) => format!("Refused: {error}"),
        }),
        GraphEdit::Undo => history.undo().then(|| "Undone".into()),
        GraphEdit::Redo => history.redo().then(|| "Done again".into()),
        // Also what a later version adds.
        _ => None,
    }
}

/// So many of something.
pub(super) fn some(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// The button that brings the example back as it was, once something was changed.
fn reset<G: Editable>(
    k: &Kit,
    key: &str,
    history: &EditHistory<G>,
    f: impl Fn(&mut Gallery) + 'static,
) -> El {
    reset_when(k, key, history.can_undo() || history.can_redo(), f)
}

/// Like [`reset`], for an example that tells in another way whether it changed.
pub(super) fn reset_when(
    k: &Kit,
    key: &str,
    changed: bool,
    f: impl Fn(&mut Gallery) + 'static,
) -> El {
    let button = Button::new("Reset")
        .variant(ButtonVariant::Neutral)
        .disabled(!changed)
        .on_press(f)
        .build(k)
        .key(key.to_owned());
    row().child(button)
}

/// A page with its controls, the button to begin again and what happened last. On a phone these two
/// stand below the drawing, so that it begins higher.
fn changed(k: &Kit, controls: impl IntoIterator<Item = El>, reset: El, said: El, view: El) -> El {
    let view = layout::panel(k, view);
    if phone::compact(k).on {
        let end = layout::controls(k, [reset, said]);
        return layout::told(k, Some(layout::controls(k, controls)), end, view, None);
    }
    let controls = controls.into_iter().chain([reset]);
    layout::told(k, Some(layout::controls(k, controls)), said, view, None)
}

/// A choice between a few named things, with the width of each.
fn choice(
    k: &Kit,
    key: &str,
    (label, each): (&str, f32),
    names: &[&str],
    chosen: usize,
    pick: impl Fn(&mut Gallery, usize) + Clone + 'static,
) -> El {
    let control = SegmentedControl::new(names, Some(chosen))
        .label(label)
        .key(key.to_owned());
    let mut control = if phone::compact(k).on {
        control.fit()
    } else {
        control.width(Some(each * names.len() as f32))
    };
    for at in 0..names.len() {
        control = control.segment_key(at, format!("{key}/{at}"));
    }
    let control = control
        .on_pick(move |g: &mut Gallery, at, _| pick(g, at))
        .build(k);
    row().max_w_full().child(control)
}
