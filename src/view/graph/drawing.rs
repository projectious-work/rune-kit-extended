//! [`DrawingView`]: any [`Picture`], such as an automaton or a circuit, to zoom, to select and to
//! read (`drawings@v1`).

mod formulas;
mod grab;
mod inks;

use crate::view::tokens::Readable;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use rune::{Cursor, El, Key, KeyEvent, LiveRegion, OpticalSize, TextStyle, Tx, col, el, text};
use rune_kit::Kit;

use super::board::{self, Board, Reach, Start, Tap, touch};
use super::pane;
use crate::model::base::effort::{Room, brief};
use crate::model::base::{Id, Loadable};
use crate::model::drawing::{Area, Drawing, Mark, Part, Picture, Sketch, Spacing, Type};
use crate::view::messages::{DrawingMessages, Written};
use crate::view::patterns::{StatePanel, loadable};
use crate::view::render::{drawing, text_size};
use crate::view::tokens::{caption, measures, text_roles};

use grab::Grabbed;
use inks::Inks;

/// Below this scale texts are left out: they could not be read.
const READABLE: f32 = 0.3;
/// The most letters of a text in a drawing.
const LONGEST: usize = 200;
/// How near a press has to be to a line, in points of the pane.
const NEAR: f32 = 8.0;

/// What a user did in a [`DrawingView`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DrawingEvent {
    /// Another part is selected, or none.
    Selected(Option<Id>),
    /// The selected part was opened, by Enter or a double press.
    Activated(Id),
    /// The user dragged a part, or moved it with Alt and an arrow key. The host changes its data and
    /// shows the new picture, or leaves the part where it was. Only a view that is
    /// [editable](DrawingView::editable) tells it.
    Moved {
        /// The part.
        id: Id,
        /// How far it went.
        by: PartShift,
    },
    /// The user dropped a part on another one, such as an element on another set, or sent it there with
    /// Alt and an arrow key. Only a view that is [editable](DrawingView::editable) tells it, for parts
    /// that are [movable onto](Sketch::movable_onto) others.
    Dropped {
        /// The part.
        id: Id,
        /// Where it landed.
        onto: Id,
    },
}

/// How far the user moved a part, in units of its place such as columns and rows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartShift([f32; 2]);

// Only a move makes one, and it is always a number.
impl Eq for PartShift {}

impl PartShift {
    /// To the right and down; below 0 to the left and up.
    pub fn get(self) -> [f32; 2] {
        self.0
    }
}

/// The fonts and distances of a drawing: what changes its places.
#[derive(Clone, PartialEq)]
struct Letters {
    styles: [TextStyle; 4],
    spacing: Spacing,
}

impl Letters {
    fn of(kit: &Kit) -> Letters {
        let roles = text_roles(kit);
        let space = measures(kit).space;
        Letters {
            styles: [
                caption(kit),
                roles.style(roles.body),
                kit.ty.ui_medium,
                TextStyle {
                    size: roles.caption.size,
                    ..roles.style(roles.code)
                },
            ],
            spacing: Spacing {
                control: space.control,
                related: space.related,
                group: space.group,
                section: space.group * 3.0,
                node: space.group * 2.0,
            },
        }
    }

    fn style(&self, style: Type) -> TextStyle {
        self.styles[style as usize]
    }

    /// The same letters at another scale, as wide as in the drawing.
    fn at_scale(&self, style: Type, scale: f32) -> TextStyle {
        let style = self.style(style);
        TextStyle {
            size: style.size * scale,
            line_height: style.line_height * scale,
            tracking: style.tracking * scale,
            optical_size: match style.optical_size {
                OpticalSize::Auto => OpticalSize::Fixed(style.size),
                own => own,
            },
            ..style
        }
    }
}

/// What a [`DrawingView`] shows and how it is looked at. The host owns it.
pub struct DrawingState {
    key: String,
    picture: Rc<dyn Picture>,
    board: Board,
    selected: Option<Id>,
    /// The part that the user drags.
    grabbed: Option<Grabbed>,
    /// The drawing as last made, with what it was made for.
    made: RefCell<Option<(Letters, Said, Rc<Drawing>)>>,
    /// The width that it was made for.
    room: Cell<f32>,
}

impl fmt::Debug for DrawingState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DrawingState")
            .field("key", &self.key)
            .field("board", &self.board)
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

/// The texts that a drawing was made with, and a number as it was written then.
type Said = (DrawingMessages, String);

/// The least scale at which a drawing opens as a whole.
const WHOLE: f32 = 0.7;
/// The widest edge around a drawing, as a share of the width of its pane.
const EDGE: f32 = 0.04;
/// The largest scale at which a drawing opens.
const LARGEST: f32 = 1.4;

impl DrawingState {
    /// A state that shows this picture; `key` is unique in the window.
    pub fn new(key: impl Into<String>, picture: impl Picture + 'static) -> DrawingState {
        DrawingState {
            key: key.into(),
            picture: Rc::new(picture),
            board: Board::default(),
            selected: None,
            grabbed: None,
            made: RefCell::new(None),
            room: Cell::new(0.0),
        }
    }

    /// Shows another picture. The zoom stays, and so does the selection if its part is still there.
    pub fn set_picture(&mut self, picture: impl Picture + 'static) {
        self.picture = Rc::new(picture);
        self.made.replace(None);
    }

    /// Shows all of the drawing again, as at first.
    pub fn show_all(&mut self) {
        self.board.forget();
    }

    /// The selected part.
    pub fn selected(&self) -> Option<&Id> {
        self.selected.as_ref()
    }

    /// Selects a part for the host, or none.
    pub fn select(&mut self, id: Option<&Id>) {
        self.selected = id.cloned();
    }

    /// The scale of the view; 1 is the natural size.
    pub fn scale(&self) -> f32 {
        self.board.scale()
    }

    /// Shows the overview map or hides it; `None` shows it where there is room and part of the
    /// drawing lies outside of the pane.
    pub fn set_overview(&mut self, shows: Option<bool>) {
        self.board.set_overview(shows);
    }

    /// The drawing for the pane as last laid out.
    fn drawing(&self, kit: &Kit) -> Rc<Drawing> {
        let [width, _] = pane::viewport(&format!("{}/pane", self.key), kit);
        self.drawing_within(width, kit)
    }

    /// The drawing for a pane of this width, and for these fonts, distances and language.
    fn drawing_within(&self, width: f32, kit: &Kit) -> Rc<Drawing> {
        let width = (width - 2.0 * padding(width, kit)).max(0.0).floor();
        let (letters, written) = (Letters::of(kit), Written::of(kit));
        // What tells one way to write numbers from another.
        let texts = kit.ext::<DrawingMessages>();
        let sample = written.number("-1234567.5");
        if let Some((before, (words, numbers), drawing)) = &*self.made.borrow()
            && *before == letters
            && (words, numbers) == (&*texts, &sample)
            && (!drawing.follows_room() || self.room.get() == width)
        {
            return Rc::clone(drawing);
        }
        let sizes = RefCell::new(HashMap::new());
        let room = Room::new();
        let measure = |words: &str, style: Type| {
            let known = sizes.borrow().get(&(words.to_owned(), style)).copied();
            known.unwrap_or_else(|| {
                let shown = room.text(short(words));
                let size = text_size(&shown, letters.style(style));
                sizes.borrow_mut().insert((words.to_owned(), style), size);
                size
            })
        };
        let number = |value: f64, decimals: usize| {
            let plain = format!("{value:.decimals$}");
            let plain = if plain.contains('.') {
                plain.trim_end_matches('0').trim_end_matches('.')
            } else {
                &plain
            };
            written.number(plain)
        };
        let say = |english: &str| texts.say(english).to_owned();
        let measured = RefCell::new(HashMap::new());
        let measure_formula = |words: &str, style: Type| {
            let known = measured.borrow().get(&(words.to_owned(), style)).copied();
            known.unwrap_or_else(|| {
                let shown = room.text(short(words));
                let size = formulas::size(&shown, letters.style(style));
                let key = (words.to_owned(), style);
                measured.borrow_mut().insert(key, size);
                size
            })
        };
        let mut pen = Sketch::new(&measure, &number, letters.spacing)
            .say(&say)
            .within(width)
            .formulas(&measure_formula);
        self.picture.sketch(&mut pen);
        let drawing = Rc::new(pen.finish());
        self.room.set(width);
        let said = (texts.clone().into_owned(), sample);
        self.made
            .replace(Some((letters, said, Rc::clone(&drawing))));
        drawing
    }

    /// The part that is selected, if it is there.
    fn current(&self) -> Option<(usize, Rc<Drawing>)> {
        let id = self.selected.as_ref()?;
        let made = self.made.borrow();
        let (_, _, drawing) = made.as_ref()?;
        let at = drawing.parts().iter().position(|p| p.id == *id)?;
        Some((at, Rc::clone(drawing)))
    }

    /// What the line below the drawing says.
    fn said(&self) -> String {
        match self.current() {
            Some((at, drawing)) => say(&drawing.parts()[at]),
            None => {
                let made = self.made.borrow();
                let drawing = made.as_ref().map(|(_, _, drawing)| drawing);
                drawing.map_or_else(String::new, |d| d.summary().to_owned())
            }
        }
    }
}

/// A text of the host that is not too long for a drawing.
fn short(words: &str) -> String {
    match words.char_indices().nth(LONGEST) {
        Some((end, _)) => format!("{}…", &words[..end]),
        None => words.to_owned(),
    }
}

/// A part in words.
fn say(part: &Part) -> String {
    match (part.name.is_empty(), part.detail.is_empty()) {
        (false, false) => format!("{}: {}", part.name, part.detail),
        (false, true) => part.name.clone(),
        (true, _) => part.detail.clone(),
    }
}

/// A name, a detail or a summary of a drawing as a voice reads it.
fn aloud(drawing: &Drawing, words: &str, kit: &Kit) -> String {
    if drawing.has_formulas_in_names() {
        formulas::spoken(words, kit)
    } else {
        words.to_owned()
    }
}

fn middle_of(part: &Part) -> [f32; 2] {
    if let Area::Along(points) = &part.area {
        return crate::model::drawing::middle(points).0;
    }
    let [x, y, w, h] = part.area.bounds();
    [x + w / 2.0, y + h / 2.0]
}

type Get<S> = Rc<dyn Fn(&S) -> &DrawingState>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut DrawingState>;
type Report<S> = Rc<dyn Fn(&mut S, DrawingEvent, &mut Tx)>;

/// What the handlers of one build share.
struct Hands<S> {
    get_mut: GetMut<S>,
    report: Option<Report<S>>,
    /// How near a press has to be, in points of the pane.
    near: f32,
    /// What a voice says for a text with formulas.
    speak: Rc<dyn Fn(&str) -> String>,
    /// Whether parts can be moved.
    edits: bool,
    /// For the size of a drawing that the host changed.
    kit: Rc<Kit>,
}

impl<S> Clone for Hands<S> {
    fn clone(&self) -> Hands<S> {
        Hands {
            get_mut: Rc::clone(&self.get_mut),
            report: self.report.clone(),
            near: self.near,
            speak: Rc::clone(&self.speak),
            edits: self.edits,
            kit: Rc::clone(&self.kit),
        }
    }
}

impl<S: 'static> Hands<S> {
    fn report(&self, s: &mut S, event: DrawingEvent, tx: &mut Tx) {
        if let Some(report) = &self.report {
            report(s, event, tx);
        }
    }

    fn choose(&self, s: &mut S, at: Option<usize>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let Some(drawing) = state.made.borrow().as_ref().map(|(_, _, d)| Rc::clone(d)) else {
            return;
        };
        let part = at.and_then(|at| drawing.parts().get(at));
        let id = part.map(|part| part.id.clone());
        if state.selected == id {
            return;
        }
        tx.instant();
        state.selected.clone_from(&id);
        if let Some(part) = part {
            state.board.reveal(part.area.bounds(), tx);
        }
        let said = state.said();
        let said = if drawing.has_formulas_in_names() {
            (self.speak)(&said)
        } else {
            said
        };
        tx.announce(said, LiveRegion::Polite);
        self.report(s, DrawingEvent::Selected(id), tx);
    }

    fn open(&self, s: &mut S, tx: &mut Tx) -> bool {
        let current = (self.get_mut)(s).current();
        let Some((at, drawing)) = current else {
            return false;
        };
        let id = drawing.parts()[at].id.clone();
        self.report(s, DrawingEvent::Activated(id), tx);
        true
    }

    fn tap(&self, s: &mut S, tap: Tap, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let reach = self.near / state.scale().max(0.01);
        let made = state.made.borrow();
        let hit = made.as_ref().and_then(|(_, _, d)| d.hit(tap.at, reach));
        drop(made);
        let same = hit.is_some() && state.current().map(|(at, _)| at) == hit;
        if tap.twice && same {
            self.open(s, tx);
        } else {
            self.choose(s, hit, tx);
        }
    }

    fn key(&self, s: &mut S, event: &KeyEvent, by: f32, tx: &mut Tx) -> bool {
        if self.nudge(s, event, tx) {
            return true;
        }
        let state = (self.get_mut)(s);
        if event.key == Key::Escape && state.grabbed.take_if(|g| g.is_moving()).is_some() {
            return true;
        }
        if let Some(step) = pane::step_of(event, by, true) {
            state.board.step(step, tx);
            return true;
        }
        let mods = event.mods;
        if mods.ctrl || mods.cmd || mods.alt || mods.shift {
            return false;
        }
        let current = state.current();
        let count = |state: &DrawingState| {
            let made = state.made.borrow();
            made.as_ref().map_or(0, |(_, _, d)| d.parts().len())
        };
        let to = match (&event.key, &current) {
            (Key::Enter, _) => return self.open(s, tx),
            (Key::Escape, Some(_)) => None,
            (Key::Home, _) => Some(0),
            (Key::End, _) => count(state).checked_sub(1),
            (Key::Left | Key::Right | Key::Up | Key::Down, None) => Some(0),
            (key, Some((at, drawing))) => {
                let way = match key {
                    Key::Left => [-1.0, 0.0],
                    Key::Right => [1.0, 0.0],
                    Key::Up => [0.0, -1.0],
                    Key::Down => [0.0, 1.0],
                    _ => return false,
                };
                Some(toward(drawing, *at, way).unwrap_or(*at))
            }
            _ => return false,
        };
        let count = count(state);
        self.choose(s, to.filter(|at| *at < count), tx);
        true
    }
}

/// The part that is nearest to another one in a direction; what lies to the side counts as farther.
fn toward(drawing: &Drawing, from: usize, way: [f32; 2]) -> Option<usize> {
    let [x, y] = middle_of(&drawing.parts()[from]);
    let far = |at: usize| {
        let [a, b] = middle_of(&drawing.parts()[at]);
        let along = (a - x) * way[0] + (b - y) * way[1];
        let aside = ((a - x) * way[1]).abs() + ((b - y) * way[0]).abs();
        // Within half a right angle to each side.
        (along > 0.5 && aside <= along * 1.01).then_some(along + 2.0 * aside)
    };
    let found = (0..drawing.parts().len()).filter(|at| *at != from);
    let found = found.filter_map(|at| Some((at, far(at)?)));
    found.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(at, _)| at)
}

/// Draws a [`DrawingState`] with buttons to zoom, and says below it what is selected.
#[must_use = "build gives the element"]
pub struct DrawingView<S> {
    label: String,
    get: Get<S>,
    get_mut: GetMut<S>,
    report: Option<Report<S>>,
    data: Loadable<()>,
    edits: bool,
}

impl<S: 'static> DrawingView<S> {
    /// A view named `label` of the state that `get` and `get_mut` reach.
    pub fn new(
        label: impl Into<String>,
        get: impl Fn(&S) -> &DrawingState + 'static,
        get_mut: impl Fn(&mut S) -> &mut DrawingState + 'static,
    ) -> DrawingView<S> {
        DrawingView {
            label: label.into(),
            get: Rc::new(get),
            get_mut: Rc::new(get_mut),
            report: None,
            data: Loadable::Ready(()),
            edits: false,
        }
    }

    /// Lets the user move the parts that the picture says are [movable](Sketch::movable), by a drag or
    /// with Alt and the arrow keys. The host gets [`DrawingEvent::Moved`] or [`DrawingEvent::Dropped`].
    /// Off if nothing is said.
    pub fn editable(mut self, edits: bool) -> Self {
        self.edits = edits;
        self
    }

    /// What the host does with the user's actions.
    pub fn on_event(mut self, f: impl Fn(&mut S, DrawingEvent, &mut Tx) + 'static) -> Self {
        self.report = Some(Rc::new(f));
        self
    }

    /// Whether the data is there; the view shows the preset for anything but `Ready`.
    pub fn data(mut self, data: Loadable<()>) -> Self {
        self.data = data;
        self
    }

    /// The element. It grows with its parent and keeps a least height. An open menu of its buttons is
    /// part of it, which a page that scrolls may cut off; [`Self::build_in`] puts it above all.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.build_in(s, kit, &mut layer);
        view.children(layer)
    }

    /// Like [`Self::build`], with an open menu in `layer`, which the host draws last.
    pub fn build_in(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.get)(s);
        let place = format!("{}/state", state.key);
        let frame = col()
            .key(state.key.clone())
            .role("group")
            .label(self.label.clone())
            .grow(1.0)
            .min_h(pane::least_height(kit))
            .self_stretch()
            .gap(measures(kit).space.related)
            .fill(kit.c.bg_base);
        if !matches!(self.data, Loadable::Ready(())) {
            return frame.child(loadable(place, &self.data, kit, |()| col()));
        }
        let drawing = state.drawing(kit);
        if drawing.marks().is_empty() {
            return frame.child(StatePanel::empty(place).build(kit));
        }
        let layout = measures(kit);
        let hands = Hands {
            get_mut: Rc::clone(&self.get_mut),
            report: self.report.clone(),
            near: NEAR.max(layout.target / 2.0),
            speak: {
                let kit = kit.clone();
                Rc::new(move |words| formulas::spoken(words, &kit))
            },
            edits: self.edits,
            kit: Rc::new(kit.clone()),
        };
        let get_mut = Rc::clone(&self.get_mut);
        let reach: Reach<S> = Rc::new(move |s: &mut S| &mut get_mut(s).board);
        let key = format!("{}/pane", state.key);
        let viewport = pane::viewport(&key, kit);
        look(state, &drawing, viewport, kit);
        let said = state.said();
        let label = format!("{}: {}", self.label, aloud(&drawing, &said, kit));
        let (grabs, taps) = (hands.clone(), hands.clone());
        let (keys, by) = (hands, pane::pan_step(kit));
        let mut view = board::pane(
            &key,
            label,
            &state.board,
            &reach,
            Some(Rc::new(move |s, drag, tx| grabs.grab(s, drag, tx))),
            move |s, tap, tx| taps.tap(s, tap, tx),
        )
        .role("listbox")
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, by, tx))
        .children(contents(state, &drawing, kit));
        if state.grabbed.as_ref().is_some_and(Grabbed::is_moving) {
            view = view.cursor(Cursor::Grabbing);
        }
        if state.board.overview_shows(kit) {
            let ink = kit.c.icon_muted;
            let nodes = drawing.parts().iter();
            let nodes: Vec<_> = nodes
                .filter(|p| !matches!(p.area, Area::Along(_)))
                .map(|p| (p.area.bounds(), ink))
                .collect();
            let size = drawing.size();
            let nodes = nodes.into_iter();
            view = view.child(board::overview(
                &state.key,
                &state.board,
                size,
                nodes,
                &reach,
                kit,
            ));
        }
        // The scale is read after the pane has measured.
        let bar = board::bar(&state.key, &state.board, &reach, kit);
        let bar = bar.build(&state.board.tools, kit, layer);
        frame.child(bar).child(view).child(
            if drawing.has_formulas_in_names() {
                formulas::line(&said, caption(kit), kit.c.text_base, kit).wrap()
            } else {
                text(brief(said))
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_base)
            }
            .key(format!("{}/summary", state.key))
            .role("status"),
        )
    }
}

/// The space around a drawing. A narrow pane has no room to give away.
fn padding(width: f32, kit: &Kit) -> f32 {
    measures(kit).space.section.min(width * EDGE)
}

/// Takes the sizes of this build. A drawing that fits with letters that can still be read shows as a
/// whole; a larger one starts at its upper left corner.
fn look(state: &DrawingState, drawing: &Drawing, viewport: [f32; 2], kit: &Kit) {
    let padding = padding(viewport[0], kit);
    let fits = [0, 1].map(|i| (viewport[i] - 2.0 * padding) / drawing.size()[i].max(1.0));
    let least = pane::least(viewport, kit);
    let start = Start {
        // What continues in further rows is there to be read, not to be seen as a whole.
        least: if !drawing.follows_room() && fits[0].min(fits[1]) >= WHOLE {
            WHOLE.min(least)
        } else {
            least
        },
        toward: [0.0, 0.0],
        grows: true,
    };
    // A small drawing is enlarged a little, and has a wider edge instead of growing further.
    let size = drawing.size();
    let edges = [0, 1].map(|i| (viewport[i] - LARGEST * size[i]) / 2.0);
    let padding = padding.max(edges[0].min(edges[1]));
    state
        .board
        .measure(drawing.size(), viewport, padding, Some(start));
}

/// What stands in the pane: the drawing, its texts and its parts for assistive technology.
fn contents(state: &DrawingState, drawing: &Drawing, kit: &Kit) -> Vec<El> {
    let scale = state.board.scale();
    let seen = state.board.visible();
    let inks = Inks::new(kit, scale, |at| state.board.place(at));
    let current = state.current().map(|(at, _)| at);
    let mut drawn = Vec::new();
    if let Some(at) = current {
        inks.select(&drawing.parts()[at].area, &mut drawn);
    }
    if let Some(area) = state.grabbed.as_ref().and_then(|g| g.shadow(drawing)) {
        inks.select(&area, &mut drawn);
    }
    if let Some(area) = state.grabbed.as_ref().and_then(|g| g.target(drawing)) {
        inks.select(area, &mut drawn);
    }
    let near = |[x, y, w, h]: [f32; 4]| touch([x, y, x + w, y + h], seen);
    let letters = Letters::of(kit);
    let room = Room::new();
    // A scaled element would draw its letters anew in every picture of a zoom, which is much work in some
    // scripts. Letters of the right size are kept.
    let placed = |[x, y, w, h]: [f32; 4]| {
        let [x, y] = state.board.place([x, y]);
        el().absolute(x, y).size(w * scale, h * scale)
    };
    let mut words = Vec::new();
    for (at, mark) in drawing.marks().iter().enumerate() {
        match mark {
            Mark::Text {
                rect,
                words: said,
                style,
                tone,
            } => {
                if scale >= READABLE && near(*rect) {
                    let color = inks.letters(*tone, drawing, at, *rect);
                    words.push(
                        placed(*rect).child(
                            text(room.text(short(said)))
                                .readable_by(color)
                                .font(letters.at_scale(*style, scale))
                                .color(color)
                                .single_line()
                                .a11y_hidden(),
                        ),
                    );
                }
            }
            Mark::Formula {
                rect,
                words: said,
                style,
                tone,
            } => {
                if scale >= READABLE && near(*rect) {
                    let color = inks.letters(*tone, drawing, at, *rect);
                    let shown = room.text(short(said));
                    let style = letters.at_scale(*style, scale);
                    let line = formulas::line(&shown, style, color, kit).single_line();
                    words.push(placed(*rect).child(line.a11y_hidden()));
                }
            }
            other => inks.mark(other, &mut drawn),
        }
    }
    let parts = drawing.parts().iter().enumerate();
    let parts = parts.filter(|(_, p)| near(p.area.bounds()));
    words.extend(parts.map(|(at, part)| {
        let [x, y, w, h] = part.area.bounds();
        placed([x, y, w.max(1.0), h.max(1.0)])
            .key(format!("{}/part/{}", state.key, part.id.key_part()))
            .role("option")
            .label(aloud(drawing, &say(part), kit))
            .a11y_selected(current == Some(at))
    }));
    words.insert(0, drawing_of(state, drawn, scale));
    words
}

fn drawing_of(state: &DrawingState, drawn: Vec<crate::view::render::Drawn>, scale: f32) -> El {
    drawing(format!("{}/drawing", state.key), drawn, scale)
}

#[cfg(feature = "export")]
impl crate::view::export::Exportable for DrawingState {
    fn export_name(&self, kit: &Kit) -> String {
        let words = kit.ext::<crate::view::messages::ExportMessages>();
        words.file_diagram.clone()
    }

    /// The parts of the drawing in the order in which they are read.
    fn export_sheet(
        &self,
        _: &crate::model::time::Zone,
        kit: &Kit,
    ) -> Option<crate::model::export::Sheet> {
        use crate::model::export::{Sheet, SheetCell};
        let words = kit.ext::<crate::view::messages::ExportMessages>();
        let columns = [
            (words.column_id.as_str(), 14.0),
            (words.column_name.as_str(), 28.0),
            (words.column_detail.as_str(), 60.0),
        ];
        let mut out = Sheet::titled(&words.file_diagram, columns);
        let cell = |words: &str| SheetCell::Text(words.to_owned());
        let drawing = self.drawing(kit);
        let row = |p: &Part| vec![cell(p.id.as_str()), cell(&p.name), cell(&p.detail)];
        out.rows = drawing.parts().iter().map(row).collect();
        Some(out)
    }
}

/// A drawing as a whole in a room that it may not leave, without handlers. Its element is no higher
/// than it has to be.
#[cfg(feature = "latex")]
pub(in crate::view) fn whole_drawing(state: &DrawingState, room: [f32; 2], kit: &Kit) -> El {
    let drawing = state.drawing_within(room[0], kit);
    let edge = padding(room[0], kit).min(room[1] / 4.0);
    let size = drawing.size();
    let fits = [0, 1].map(|i| (room[i] - 2.0 * edge) / size[i].max(1.0));
    let scale = fits[0].min(fits[1]).min(1.0);
    let high = (size[1] * scale + 2.0 * edge).min(room[1]);
    let start = Start {
        least: 0.0,
        toward: [0.0, 0.0],
        grows: false,
    };
    let viewport = [room[0], high];
    state.board.measure(size, viewport, edge, Some(start));
    let inner = el()
        .size(room[0], high)
        .a11y_hidden()
        .children(contents(state, &drawing, kit));
    el().role("img")
        .label(aloud(&drawing, &state.said(), kit))
        .child(inner)
}

/// A drawing without a pane and without handlers, for the stories.
#[cfg(feature = "stories")]
pub(super) fn story_drawing(state: &DrawingState, viewport: [f32; 2], kit: &Kit) -> El {
    let drawing = state.drawing_within(viewport[0], kit);
    look(state, &drawing, viewport, kit);
    el().role("listbox")
        .label(aloud(&drawing, &state.said(), kit))
        .size(viewport[0], viewport[1])
        .children(contents(state, &drawing, kit))
}

#[cfg(feature = "marks")]
mod marked;
#[cfg(test)]
mod tests;
