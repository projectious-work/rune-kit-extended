//! Rune's own standard components (`gallery-application@v4`, GAL-067 to GAL-071): the examples of
//! Rune's gallery and of the kitchen sink of `rune-theme-projectious`, with the names, groups and order of
//! the specification. `README.md` says where they come from and what differs.
//!
//! The folder stands beside the gallery and not in it, because its files are copies: they keep the
//! distances and the layout of their source.

#[rustfmt::skip] // As in the source, so that the next copy shows what changed.
mod icons;
mod looks;
mod pages;
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)] // Copied code.
#[allow(dead_code, missing_docs, unreachable_pub, unused_imports)]
mod state;
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)] // Copied code.
#[allow(dead_code, missing_docs, unreachable_pub, unused_imports)]
mod stories;

use rune::{App, El, Icon, Tx};
use rune_kit_extended::rune_kit::Kit;
use std::fmt;
use std::ops::{Deref, DerefMut};

use super::Gallery as G;
use super::catalog::Example;
pub use pages::GROUPS;
pub use state::{State, state};

/// A page of standard components.
pub struct Standard {
    /// The page identity.
    pub id: &'static str,
    /// The page title.
    pub title: &'static str,
    /// One sentence below the title.
    pub lead: &'static str,
    /// The icon in the navigation and on the start page.
    pub icon: &'static Icon,
    /// The examples in order.
    pub examples: &'static [Example],
}

impl PartialEq for Standard {
    fn eq(&self, other: &Standard) -> bool {
        self.id == other.id
    }
}

impl Eq for Standard {}

impl fmt::Debug for Standard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id)
    }
}

// The examples and their handlers read and write their state as if it were that of the window.
impl Deref for G {
    type Target = State;

    fn deref(&self) -> &State {
        &self.standard
    }
}

impl DerefMut for G {
    fn deref_mut(&mut self) -> &mut State {
        &mut self.standard
    }
}

/// The example `id`; what it opens goes to the layers above the page.
pub fn story(id: &str, s: &G, k: &Kit) -> El {
    let found = stories::STORIES.iter().find(|(name, _)| *name == id);
    found.map_or_else(rune::el, |(_, build)| {
        build(s, k, &mut s.layers.borrow_mut())
    })
}

/// Another page or example is open: nothing of the last one stays open above it. An example alone
/// starts as its source prepares it, but closed.
pub fn opened(s: &mut G, id: &'static str) {
    s.story = id;
    if let Some((_, prepare)) = stories::SCENES.iter().find(|(name, _)| *name == id) {
        prepare(s);
    }
    s.open = None;
    s.menu_at = None;
    s.link_popover = None;
    s.link_hover = None;
    s.field_menu = None;
    s.popup_menu = None;
    s.tree_menu = None;
    s.table_menu = None;
    s.combo = Default::default();
    s.combo_animated = Default::default();
    s.combo_localized = Default::default();
    for key in ["kp-tip", "kp-list", "fm-preview"] {
        s.on.remove(key);
    }
}

/// What stands above the page: menus, dialogs and messages.
pub fn layers(s: &G, k: &Kit) -> Vec<El> {
    let mut layers = Vec::new();
    stories::field_menu::mount_live_field_menu(s, k, &mut layers);
    stories::popup_menu::mount_live_popup_menu(s, k, &mut layers);
    stories::notes::layer(s, k, &mut layers);
    layers
}

/// Decodes the pictures of the open page, and takes away messages that had their time.
pub fn tick(s: &mut G, now: f64, tx: &mut Tx) -> bool {
    if matches!(s.page(), super::Page::Standard(_)) && !s.images.is_loaded() {
        s.images.enter(false);
    }
    s.notes.tick(now, tx)
}

/// Decodes the pictures at once: a headless test has no window to wake for them.
#[allow(dead_code)] // Used by some tests.
pub fn decode_pictures(s: &mut G) {
    s.images.enter(true);
}

/// Lets the window draw the menus of text fields and pop-ups where the system has none.
#[allow(dead_code)] // Used by the window and some tests.
pub fn hooks(app: App<G>) -> App<G> {
    app.on_field_menu(|s: &mut G, request, _| {
        if s.standard.there().is_none() {
            s.loading.field_menu = Some(request);
            return;
        }
        s.field_menu = Some(request);
        s.on.remove("fm-preview");
    })
    .on_popup_menu(|s: &mut G, request, _| {
        if s.standard.there().is_none() {
            s.loading.popup_menu = Some(request);
            return;
        }
        s.popup_menu = Some(request);
    })
}
