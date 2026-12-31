//! The parts of the gallery that a browser loads one after the other, and how they come.
//!
//! A part is what the pages of one group of the navigation need: their views and their state. In a
//! build that is split (`scripts/build-web.sh`), each part is a file of its own. The frame, the
//! start page and the names of all pages are in the first file, so they are there at once; a part
//! comes when one of its pages is opened, and the others follow while the browser has nothing to
//! do. Everywhere else all parts are there from the start.

use std::time::Duration;

use rune::{Cx, El, FieldMenuRequest, KeyEvent, PopupMenuRequest, Tx, Waker};
use rune_kit_extended::rune_kit::Kit;

#[cfg(not(rune_wasm_split))]
use super::brought;
use super::standard::Run;
use super::{Gallery, Page};

/// What a part brings. A function that a part does not need is the one of [`Brought::NOTHING`].
pub struct Brought {
    /// Makes the state of its pages.
    pub prepare: fn(&mut Gallery),
    /// A page that fills the window; the number is the width beside the navigation. `None` where the
    /// part does not know the page, which `tests/gallery_loading.rs` finds.
    pub page: fn(&Gallery, &mut Cx<Gallery>, &Kit, Page, f32) -> Option<El>,
    /// An example of one of its pages.
    pub example: fn(&Gallery, &Kit, Page, &str) -> Option<El>,
    /// Another page or example is open.
    pub opened: fn(&mut Gallery, &'static str),
    /// The buttons in the head of its pages.
    pub head: fn(&Kit) -> Option<El>,
    /// What stands above the window while one of its pages is open.
    pub layers: fn(&Gallery, &Kit) -> Vec<El>,
    /// What stands above the window on every page.
    pub everywhere: fn(&Gallery, &Kit) -> Vec<El>,
    /// The keys of the window while one of its pages is open.
    pub key: fn(&mut Gallery, &KeyEvent, &mut Tx) -> bool,
    /// Pasted text while one of its pages is open.
    pub paste: fn(&mut Gallery, &str, &mut Tx),
    /// Once per frame, with the clock; whether the view changes.
    pub frame: fn(&mut Gallery, f64, &mut Tx) -> bool,
    /// Advances the standard test (`GAL-035`).
    pub play: fn(&mut Gallery, Run, f64) -> Option<Duration>,
}

impl Brought {
    /// A part that brings nothing.
    pub const NOTHING: Brought = Brought {
        prepare: |_| {},
        page: |_, _, _, _, _| None,
        example: |_, _, _, _| None,
        opened: |_, _| {},
        head: |_| None,
        layers: |_, _| Vec::new(),
        everywhere: |_, _| Vec::new(),
        key: |_, _, _| false,
        paste: |_, _, _| {},
        frame: |_, _, _| false,
        play: |_, _, _| None,
    };
}

/// The names of the parts; those of `rune-kit-extended` are the groups of the navigation.
pub const PARTS: [&str; 12] = [
    "workbenches",
    "frame",
    "components",
    "data",
    "documents",
    "systems",
    "charts",
    "planning",
    "drawings",
    "notation",
    "internals",
    "rune",
];

/// The place of a part in [`PARTS`].
fn place(name: &str) -> Option<usize> {
    PARTS.iter().position(|part| *part == name)
}

/// The part that a page belongs to; the start page and a planned one need none.
fn part_of(page: Page) -> Option<usize> {
    match page {
        Page::Start | Page::Planned(_) => None,
        Page::Standard(_) => place("rune"),
        _ => page.group().and_then(|group| place(group.id)),
    }
}

/// How the part of a page is.
pub enum Ready {
    /// It is there, or the page needs none.
    Yes,
    /// It is on its way.
    Coming,
    /// It did not come; why.
    #[cfg_attr(not(rune_wasm_split), allow(dead_code))]
    Failed(String),
}

/// The parts that are there, and those on their way.
#[derive(Default)]
pub struct Loading {
    there: [Option<&'static Brought>; PARTS.len()],
    #[cfg(rune_wasm_split)]
    slots: split::Slots,
    /// Wakes the window.
    pub waker: Option<Waker>,
    /// Menus that were asked for before the part that draws them was there.
    pub field_menu: Option<FieldMenuRequest>,
    pub popup_menu: Option<PopupMenuRequest>,
}

impl Loading {
    /// What the part of this page brought, if it is there.
    pub fn of(&self, page: Page) -> Option<&'static Brought> {
        self.there[part_of(page)?]
    }

    /// Whether the page can be drawn.
    pub fn ready(&self, page: Page) -> Ready {
        match part_of(page) {
            None => Ready::Yes,
            Some(part) if self.there[part].is_some() => Ready::Yes,
            #[cfg(rune_wasm_split)]
            Some(part) => self.slots.ready(part),
            #[cfg(not(rune_wasm_split))]
            Some(_) => Ready::Coming,
        }
    }

    /// Everything that is there.
    pub fn all(&self) -> impl Iterator<Item = &'static Brought> + use<> {
        self.there.into_iter().flatten()
    }
}

/// Takes a part in: its state is made, and it hears which page is open.
fn arrive(state: &mut Gallery, part: usize, brought: &'static Brought) {
    (brought.prepare)(state);
    state.loading.there[part] = Some(brought);
    let shown = state.example().unwrap_or(state.page().id());
    (brought.opened)(state, shown);
}

/// Before the first frame: everything is there already, unless the build is split.
pub fn start(state: &mut Gallery) {
    #[cfg(not(rune_wasm_split))]
    for (part, brought) in brought::ALL.into_iter().enumerate() {
        arrive(state, part, brought);
    }
    #[cfg(rune_wasm_split)]
    let _ = state;
}

/// Takes in the part of the open page alone, as a browser does that has loaded no other.
#[cfg(not(rune_wasm_split))]
#[allow(dead_code)] // Used by the tests.
pub fn only_open_page(state: &mut Gallery) {
    if let Some(part) = part_of(state.page()) {
        arrive(state, part, brought::ALL[part]);
    }
}

/// Wakes the window when a part has come.
pub fn set_waker(state: &mut Gallery, waker: &Waker) {
    state.loading.waker = Some(waker.clone());
    #[cfg(rune_wasm_split)]
    state.loading.slots.set_waker(waker);
    if let Some(standard) = state.standard.there_mut() {
        standard.images.set_waker(waker.clone());
    }
}

/// Asks for the part of the open page and takes in what has come; whether something has changed.
pub fn frame(state: &mut Gallery, tx: &mut Tx) -> bool {
    #[cfg(rune_wasm_split)]
    return split::frame(state, tx);
    #[cfg(not(rune_wasm_split))]
    {
        let _ = (state, tx);
        false
    }
}

/// Asks again for a part that did not come.
pub fn again(state: &mut Gallery, tx: &mut Tx) {
    #[cfg(rune_wasm_split)]
    if let Some(part) = part_of(state.page()) {
        state.loading.slots.again(part, tx);
    }
    #[cfg(not(rune_wasm_split))]
    let _ = (state, tx);
}

#[cfg(rune_wasm_split)]
mod split {
    use std::time::Duration;

    use rune::lazy::{LazyOptions, LazyState};
    use rune::split::{SplitSlot, prefetch_idle, slot};
    use rune::{Tx, Waker};

    use super::super::{Gallery, brought};
    use super::{Brought, PARTS, Ready, arrive, part_of, place};

    /// A part can have some megabytes: a slow line needs its time.
    const PATIENCE: LazyOptions = LazyOptions::new()
        .with_deadline(Some(Duration::from_secs(120)))
        .with_max_retries(2);

    /// Each part on its way.
    pub struct Slots {
        slots: [SplitSlot<&'static Brought>; PARTS.len()],
        /// Whether the parts of the other pages were asked for.
        rest: bool,
    }

    macro_rules! parts {
        ($($load:ident $name:tt $brought:ident,)*) => {
            $(
                #[rune::split($name)]
                async fn $load() -> &'static Brought {
                    &brought::$brought
                }
            )*

            impl Default for Slots {
                fn default() -> Slots {
                    let mut slots = [$(slot($load)),*];
                    for slot in &mut slots {
                        slot.set_options(PATIENCE);
                    }
                    Slots { slots, rest: false }
                }
            }
        };
    }

    // In the order of `PARTS`.
    parts! {
        load_workbenches "workbenches" WORKBENCHES,
        load_frame "frame" FRAME,
        load_components "components" COMPONENTS,
        load_data "data" DATA,
        load_documents "documents" DOCUMENTS,
        load_systems "systems" SYSTEMS,
        load_charts "charts" CHARTS,
        load_planning "planning" PLANNING,
        load_drawings "drawings" DRAWINGS,
        load_notation "notation" NOTATION,
        load_internals "internals" INTERNALS,
        load_rune "rune" RUNE,
    }

    impl Slots {
        pub fn set_waker(&mut self, waker: &Waker) {
            for slot in &mut self.slots {
                slot.set_waker(waker.clone());
            }
        }

        pub fn ready(&self, part: usize) -> Ready {
            match self.slots[part].state() {
                LazyState::Failed(error) => Ready::Failed(error.to_string()),
                _ => Ready::Coming,
            }
        }

        pub fn again(&mut self, part: usize, tx: &mut Tx) {
            self.slots[part].retry(tx);
        }
    }

    pub fn frame(state: &mut Gallery, tx: &mut Tx) -> bool {
        let mut changed = false;
        let wanted = part_of(state.page());
        // The menus of text fields are drawn by this part.
        let menus = (state.loading.field_menu.is_some() || state.loading.popup_menu.is_some())
            .then(|| place("rune"))
            .flatten();
        for part in wanted.into_iter().chain(menus) {
            if state.loading.slots.slots[part].is_idle() {
                state.loading.slots.slots[part].load(tx);
            }
        }
        for part in 0..PARTS.len() {
            changed |= state.loading.slots.slots[part].poll(tx);
            let come = state.loading.slots.slots[part].value().copied();
            if let Some(brought) = come
                && state.loading.there[part].is_none()
            {
                arrive(state, part, brought);
                changed = true;
            }
        }
        // The open page first; then the others, one by one, while the browser has nothing to do.
        let settled = wanted.is_none_or(|part| state.loading.there[part].is_some());
        if settled && !std::mem::replace(&mut state.loading.slots.rest, true) {
            prefetch_idle();
        }
        changed
    }
}
