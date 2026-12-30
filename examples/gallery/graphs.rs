//! The pages of the feature `node-editor`: large networks (`network-layouts@v1`), a hierarchy
//! (`tree-diagram@v1`), systems (`topology-view@v1`), the node editor (`node-editor@v1`) and
//! circuits (`circuit-drawings@v1`). Each one is
//! made when it is opened first.

#[path = "graphs/circuits.rs"]
mod circuits;
#[path = "graphs/editor.rs"]
mod editor;
#[path = "graphs/networks.rs"]
mod networks;
#[path = "graphs/topology.rs"]
mod topology;
#[path = "graphs/tree.rs"]
mod tree;

use rune::{El, col, row};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};

use super::{Gallery, Page, phone};

/// The states of the pages that were open.
#[derive(Default)]
pub struct Graphs {
    networks: Option<networks::Networks>,
    tree: Option<tree::Organization>,
    topology: Option<topology::Systems>,
    editor: Option<editor::Report>,
    circuits: Option<circuits::Circuits>,
}

impl Graphs {
    /// Makes the state of a page if it is one of these.
    pub fn open(&mut self, page: Page) {
        match page {
            Page::Networks if self.networks.is_none() => self.networks = networks::Networks::new(),
            Page::Hierarchy if self.tree.is_none() => self.tree = tree::Organization::new(),
            Page::Topology if self.topology.is_none() => self.topology = topology::Systems::new(),
            Page::NodeEditor if self.editor.is_none() => self.editor = editor::Report::new(),
            Page::Circuits if self.circuits.is_none() => self.circuits = circuits::Circuits::new(),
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
        Page::Circuits => circuits::page(state, k),
        _ => editor::page(state, k),
    };
    // Fixed data without a fault is never refused.
    shown.unwrap_or_else(col)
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
