//! `LibraryPanel`: drawings to use again and again, beside a canvas.

mod parts;
mod picture;
mod state;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use rune::{El, Key, KeyEvent, Tx, col};
use rune_kit::Kit;

pub use state::LibraryState;

use crate::model::canvas::LibraryItem;
use crate::view::messages::CanvasLibraryMessages;
use crate::view::tokens::measures;

/// The width of a panel beside a canvas, in points.
const WIDTH: f32 = 300.0;
/// The least width of a tile, in points.
const TILE: f32 = 84.0;

/// What the user wants of the host.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum LibraryEvent {
    /// This drawing on the canvas: `CanvasState::put` takes its [`canvas`](LibraryItem::canvas).
    Insert(LibraryItem),
    /// What is chosen on the canvas in the library: [`LibraryState::add`] takes
    /// [`CanvasState::copied`](super::CanvasState::copied).
    Add,
    /// A library file: the host asks for it, and [`LibraryState::read`] takes its text.
    Open,
    /// The library as a file: [`write_library`](crate::model::canvas::write_library) gives its text.
    Save,
    /// The library changed, so that a host that keeps it can store it.
    Changed,
}

type Get<S> = Rc<dyn Fn(&S) -> &LibraryState>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut LibraryState>;
type Emit<S> = Rc<dyn Fn(&mut S, LibraryEvent, &mut Tx)>;

/// What the handlers of the panel need.
struct Link<S> {
    get: Get<S>,
    get_mut: GetMut<S>,
    emit: Emit<S>,
    messages: Rc<CanvasLibraryMessages>,
    tiles: Tiles,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            emit: Rc::clone(&self.emit),
            messages: Rc::clone(&self.messages),
            tiles: self.tiles,
        }
    }
}

/// How the tiles stand.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tiles {
    /// How many beside each other.
    count: usize,
    /// The width of each.
    width: f32,
}

impl Tiles {
    fn fit(width: f32, gap: f32) -> Tiles {
        let own = |count: u8| (width + gap) / f32::from(count) - gap;
        let count = (2..=12).take_while(|count| own(*count) >= TILE).last();
        let count = count.unwrap_or(1);
        Tiles {
            count: usize::from(count),
            width: own(count).floor(),
        }
    }

    /// The place that a key leads to, among so many.
    fn step(self, from: Option<usize>, count: usize, key: &Key) -> Option<usize> {
        let last = count.checked_sub(1)?;
        let Some(at) = from.filter(|at| *at <= last) else {
            return match key {
                Key::End => Some(last),
                Key::Home | Key::Left | Key::Right | Key::Up | Key::Down => Some(0),
                _ => None,
            };
        };
        Some(match key {
            Key::Home => 0,
            Key::End => last,
            Key::Left => at.saturating_sub(1),
            Key::Right => last.min(at + 1),
            Key::Up => at.checked_sub(self.count).unwrap_or(at),
            // From a full line to a shorter last one the way ends at its last tile.
            Key::Down if at / self.count < last / self.count => last.min(at + self.count),
            Key::Down => at,
            _ => return None,
        })
    }
}

impl<S: 'static> Link<S> {
    fn send(&self, s: &mut S, event: LibraryEvent, tx: &mut Tx) {
        (self.emit)(s, event, tx);
    }

    /// A press on a tile: takes the drawing, or chooses it while the drawings are edited.
    fn take(&self, s: &mut S, at: usize, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.choose(Some(at));
        if state.edits() {
            return;
        }
        if let Some(item) = state.library().items.get(at).cloned() {
            self.send(s, LibraryEvent::Insert(item), tx);
        }
    }

    fn remove(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.remove() {
            tx.focus(state.place(&self.messages), true);
            self.send(s, LibraryEvent::Changed, tx);
        }
    }

    fn undo(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.bring_back() {
            tx.focus(state.part("list"), true);
            self.send(s, LibraryEvent::Changed, tx);
        }
    }

    /// Asks the host for what is chosen on the canvas; the name of a new drawing can be typed at once.
    fn add(&self, s: &mut S, tx: &mut Tx) {
        let before = (self.get)(s).revision();
        self.send(s, LibraryEvent::Add, tx);
        let state = (self.get)(s);
        if state.revision() == before {
            return;
        }
        if let Some(at) = state.current {
            tx.scroll_into_view_in(state.part("scroll"), state.tile(at));
            tx.focus(state.part("name"), true);
        }
        self.send(s, LibraryEvent::Changed, tx);
    }

    fn starter(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.merge(self.messages.library()) {
            tx.focus(state.part("list"), true);
            self.send(s, LibraryEvent::Changed, tx);
        }
    }

    /// The keys in the grid of tiles.
    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        let state = (self.get)(s);
        let shown = state.shown(&self.messages);
        let shown = &shown[..shown.len().min(state.count)];
        let current = state
            .current
            .and_then(|at| shown.iter().position(|a| *a == at));
        let space = matches!(&event.key, Key::Text(text) if text == " ");
        if let (true, Some(at)) = (space || event.key == Key::Enter, current) {
            if state.edits() {
                tx.focus(state.part("name"), true);
            } else {
                self.take(s, shown[at], tx);
            }
            return true;
        }
        if matches!(event.key, Key::Delete | Key::Backspace) && state.edits() && current.is_some() {
            self.remove(s, tx);
            return true;
        }
        let Some(next) = self.tiles.step(current, shown.len(), &event.key) else {
            return false;
        };
        tx.scroll_into_view_in(state.part("scroll"), state.tile(shown[next]));
        (self.get_mut)(s).choose(Some(shown[next]));
        true
    }

    /// The keys in the search: down goes to the first drawing found, Enter takes it.
    fn search_key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let state = (self.get)(s);
        let first = || state.shown(&self.messages).first().copied();
        match event.key {
            Key::Down => {
                let Some(first) = first() else {
                    return false;
                };
                tx.focus(state.part("list"), true);
                (self.get_mut)(s).choose(Some(first));
                true
            }
            Key::Enter if state.searches() => {
                let Some(first) = first() else {
                    return false;
                };
                self.take(s, first, tx);
                true
            }
            Key::Escape if !state.query.text.is_empty() => {
                (self.get_mut)(s).set_query("");
                true
            }
            _ => false,
        }
    }
}

/// A library of drawings with a picture and a name of each, a search, and what adds, renames and
/// deletes them. It fills the height that its parent gives it. A press on a drawing gives it to the
/// host, which puts it on its canvas.
///
/// ```
/// # use rune_kit_extended::model::canvas::Library;
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::canvas::{CanvasState, LibraryEvent, LibraryPanel, LibraryState};
/// struct App {
///     sketch: CanvasState,
///     library: LibraryState,
/// }
/// let app = App {
///     sketch: CanvasState::new(Default::default()),
///     library: LibraryState::new("library", Library::starter()),
/// };
/// let element = LibraryPanel::new(
///     |app: &App| &app.library,
///     |app: &mut App| &mut app.library,
///     |app, event, _| match event {
///         LibraryEvent::Insert(item) => {
///             if let Ok(drawing) = item.canvas() {
///                 app.sketch.put(&drawing, None);
///             }
///         }
///         LibraryEvent::Add => {
///             if let Some(chosen) = app.sketch.copied() {
///                 app.library.add(&chosen, "");
///             }
///         }
///         _ => {} // Files, and storing what changed.
///     },
/// )
/// .adds(!app.sketch.chosen().is_empty())
/// .build(&app, &Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct LibraryPanel<S> {
    get: Get<S>,
    get_mut: GetMut<S>,
    emit: Emit<S>,
    width: f32,
    adds: bool,
    files: bool,
    named: bool,
}

impl<S: 'static> LibraryPanel<S> {
    /// The panel of the host's state. `emit` takes what the user wants.
    pub fn new(
        state: impl Fn(&S) -> &LibraryState + 'static,
        state_mut: impl Fn(&mut S) -> &mut LibraryState + 'static,
        emit: impl Fn(&mut S, LibraryEvent, &mut Tx) + 'static,
    ) -> LibraryPanel<S> {
        LibraryPanel {
            get: Rc::new(state),
            get_mut: Rc::new(state_mut),
            emit: Rc::new(emit),
            width: WIDTH,
            adds: false,
            files: true,
            named: true,
        }
    }

    /// Is no region with a name of its own, for a panel that is one.
    pub fn untitled(mut self) -> LibraryPanel<S> {
        self.named = false;
        self
    }

    /// Another width in points than that of a panel beside a canvas, such as that of a sheet on a
    /// phone. The tiles fill it.
    pub fn width(mut self, width: f32) -> LibraryPanel<S> {
        self.width = width;
        self
    }

    /// Whether something is chosen on the canvas that can be added. Until then the button for it is off
    /// and says why.
    pub fn adds(mut self, adds: bool) -> LibraryPanel<S> {
        self.adds = adds;
        self
    }

    /// Without the buttons for library files, for a host that has none.
    pub fn without_files(mut self) -> LibraryPanel<S> {
        self.files = false;
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let space = measures(kit).space;
        // The bar of a list that scrolls stands beside the tiles.
        let inner = (self.width - space.group).max(TILE);
        let link = Link {
            get: Rc::clone(&self.get),
            get_mut: self.get_mut,
            emit: self.emit,
            messages: Rc::new(kit.ext::<CanvasLibraryMessages>().into_owned()),
            tiles: Tiles::fit(inner, space.related),
        };
        let state = (link.get)(s);
        let shown = state.shown(&link.messages);
        let draw = parts::Draw {
            link: &link,
            state,
            kit,
        };
        let all = col().key(state.key.clone());
        let all = if self.named {
            all.role("region").label(link.messages.title.clone())
        } else {
            all
        };
        all.w(self.width)
            .grow(1.0)
            .min_h(0.0)
            .gap(space.group)
            .child(draw.search())
            .child(draw.buttons(self.adds, self.files))
            .children(draw.note(shown.len()))
            .child(draw.main(&shown))
            .children(draw.footer())
    }
}
