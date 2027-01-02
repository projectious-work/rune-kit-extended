//! `CanvasView`: the ground to draw on with its tools (`canvas`).

use std::rc::Rc;

use rune::{
    Drag, El, KeyEvent, LiveRegion, Phase, PointerButton, PointerPress, Tx, col, el, text_input,
};
use rune_kit::Kit;

use super::bar;
use super::camera::Camera;
use super::command::{CanvasCommand, command_of};
use super::frame::frame;
use super::gesture::{Asks, Doing, Pointer};
use super::landing::Told;
use super::menu;
use super::object::{Carry, ListSizes, ObjectLink, ObjectState, landed};
use super::paint::{Colors, Painter, aligned, frames};
use super::panel::{self, CanvasPanel};
use super::presence;
use super::remarks;
use super::state::{CanvasState, GRID};
use super::tool::CanvasTool;
use super::votes;
use super::writing::{Fonts, make_room, text_box};
use crate::model::base::Id;
use crate::model::base::effort::Room;
use crate::model::canvas::{
    Element, Form, Loss, Mind, Note, Object, PokerChange, RemarkChange, SessionChange, Slot, Words,
    add_notes, note_texts, read_excalidraw, write_clipboard,
};
use crate::view::messages::{
    CanvasLibraryMessages, CanvasMessages, CanvasPresenceMessages, CanvasRecordsMessages,
    PeopleMessages, fill,
};
use crate::view::patterns::people::described;
use crate::view::render::{CanvasRoll, canvas_rolled, dotted};
use crate::view::tokens::{measures, text_roles};

/// The size of the view before its room is known, in points.
const FIRST: [f32; 2] = [720.0, 480.0];
/// How far around a pointer a thing is still hit, in points of the view. A finger needs more.
const REACH: f32 = 8.0;

/// What happened on a canvas that the host may want to know.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum CanvasEvent {
    /// The drawing was changed by one step. The host reads and saves [`CanvasState::canvas`].
    Changed,
    /// The user wants to put a picture here, a point of the drawing. The host lets them choose a file
    /// and calls [`CanvasState::put_image`].
    PictureWanted([f32; 2]),
    /// The user opens the address of an element: `https`, `http` or `mailto`, without characters that hide
    /// something. The host decides whether it follows it.
    Opened(String),
    /// The user is somewhere else: their pointer, what they have chosen, or the part that they see. The
    /// host asks [`CanvasState::moved`] and tells the others. It comes only where others are there.
    Moved,
    /// What the user pasted came from elsewhere, and these parts of it were left out or simplified.
    Simplified(Vec<Loss>),
    /// The user wants to open a library file. The host lets them choose it and gives its text to
    /// `read` of [`CanvasState::library_mut`].
    LibraryWanted,
    /// The user wants the library as a file: `write_library` gives the text of [`CanvasState::library`].
    LibrarySaved,
    /// The library changed, so that a host that keeps it can store it.
    LibraryChanged,
    /// The user did something with the conversations. The host sends it to the others, whose canvas takes
    /// it with [`CanvasState::apply_remark`], and saves [`CanvasState::remarks`].
    Remarked(RemarkChange),
    /// The user did something in planning poker. The host sends it to the others, who give it to
    /// [`CanvasState::apply_poker`].
    Poker(PokerChange),
    /// The user did something in the session. The host sends it to the others, who give it to
    /// [`CanvasState::apply_session`].
    Session(SessionChange),
}

type Handler<S> = Rc<dyn Fn(&mut S, CanvasEvent, &mut Tx)>;
/// Builds the view of the host for a slot of this size.
pub(super) type SlotView<S> = Rc<dyn Fn(&S, &Slot, [f32; 2], &Kit) -> El>;

/// How the handlers reach the state in that of the host.
pub(super) struct Link<S> {
    pub(super) key: Rc<str>,
    pub(super) get: fn(&S) -> &CanvasState,
    pub(super) get_mut: fn(&mut S) -> &mut CanvasState,
    pub(super) emit: Option<Handler<S>>,
    pub(super) fonts: Fonts,
    pub(super) messages: Rc<CanvasMessages>,
    /// What is said about the others.
    others: Rc<(CanvasPresenceMessages, PeopleMessages)>,
    lists: Rc<CanvasRecordsMessages>,
    pub(super) library: Rc<CanvasLibraryMessages>,
    /// The day of the host, in days since 1970-01-01.
    pub(super) today: Option<i64>,
    /// The size of a touch target.
    touch: f32,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            key: Rc::clone(&self.key),
            emit: self.emit.clone(),
            messages: Rc::clone(&self.messages),
            others: Rc::clone(&self.others),
            lists: Rc::clone(&self.lists),
            library: Rc::clone(&self.library),
            ..*self
        }
    }
}

impl<S: 'static> Link<S> {
    /// A link that tells the host nothing yet.
    pub(super) fn new(
        key: Rc<str>,
        get: fn(&S) -> &CanvasState,
        get_mut: fn(&mut S) -> &mut CanvasState,
        colors: &Colors,
        kit: &Kit,
    ) -> Link<S> {
        let families = text_roles(kit).families;
        Link {
            key,
            get,
            get_mut,
            emit: None,
            today: None,
            fonts: Fonts {
                hand: colors.tokens.hand.unwrap_or(families.body),
                plain: families.body,
                code: families.code,
            },
            messages: Rc::new(kit.ext::<CanvasMessages>().into_owned()),
            others: Rc::new((
                kit.ext::<CanvasPresenceMessages>().into_owned(),
                kit.ext::<PeopleMessages>().into_owned(),
            )),
            lists: Rc::new(kit.ext::<CanvasRecordsMessages>().into_owned()),
            library: Rc::new(kit.ext::<CanvasLibraryMessages>().into_owned()),
            touch: measures(kit).size.touch,
        }
    }

    pub(super) fn stage(&self) -> String {
        format!("{}/stage", self.key)
    }

    fn field(&self) -> String {
        format!("{}/write", self.key)
    }

    /// Changes the state, and tells the host and assistive technology what came of it.
    pub(super) fn act<R>(
        &self,
        s: &mut S,
        tx: &mut Tx,
        f: impl FnOnce(&mut CanvasState) -> R,
    ) -> R {
        let state = (self.get_mut)(s);
        let (revision, writes) = (state.revision(), state.writing.is_some());
        let chosen = state.chosen.clone();
        let live = state.live.clone();
        state.retell_stale();
        let out = f(state);
        if state.revision() != revision {
            state.fit_objects(&self.fonts);
        }
        if state.chosen != chosen {
            state.panels.chosen();
        }
        if let Some(words) = state.told.take().and_then(|told| self.told(state, told)) {
            tx.announce(words, LiveRegion::Polite);
        } else if state.chosen != chosen && state.doing.is_none() {
            let words = match state.picked().as_slice() {
                [] => None,
                [only] => {
                    let said = state.said_at(&only.id, &self.others.1);
                    Some(described(state.called(only, &self.messages), said))
                }
                all => Some(fill(
                    &self.messages.chosen,
                    &[("count", &all.len().to_string())],
                )),
            };
            if let Some(words) = words {
                tx.announce(words, LiveRegion::Polite);
            }
        }
        let now = state.writing.is_some();
        let changed = state.revision() != revision;
        // The part of an object that has the key of its setting takes the keys of who went into it.
        if let Some(id) = state.live.as_ref().filter(|id| live.as_ref() != Some(id)) {
            tx.focus(format!("{}/object/{}", self.key, id.key_part()), true);
        }
        if let Some(field) = state.wants_words() {
            tx.focus(field, true);
        } else if now && !writes {
            tx.focus(self.field(), true);
        } else if writes && !now {
            tx.focus(self.stage(), true);
        }
        if changed && let Some(emit) = &self.emit {
            emit(s, CanvasEvent::Changed, tx);
        }
        self.send(s, tx);
        self.say_moved(s, tx);
        out
    }

    /// What came of a card that went into a list or out of it, in words.
    fn told(&self, state: &CanvasState, what: Told) -> Option<String> {
        match what {
            Told::Landed(list, records) => match &state.canvas.get(&list)?.form {
                Form::Object(object) => match &**object {
                    Object::Records(list) => landed(list, &records, &self.lists),
                    _ => None,
                },
                _ => None,
            },
            Told::TakenOut(name) => Some(fill(&self.lists.taken_out, &[("name", &name)])),
        }
    }

    pub(super) fn run(&self, s: &mut S, command: CanvasCommand, tx: &mut Tx) -> bool {
        let count = (self.get)(s).chosen.len();
        if command == CanvasCommand::Panel(CanvasPanel::Library) {
            (self.get_mut)(s).name_library(&self.library);
        }
        let done = self.act(s, tx, |state| state.run(command));
        if command == CanvasCommand::Find {
            tx.focus(self.query(), true);
        }
        if done && command == CanvasCommand::Remove {
            let words = fill(&self.messages.removed, &[("count", &count.to_string())]);
            tx.announce(words, LiveRegion::Polite);
        }
        if done && command == CanvasCommand::Gather {
            tx.announce(self.others.0.gathered.clone(), LiveRegion::Polite);
        }
        done
    }

    fn answer(&self, s: &mut S, asks: Asks, tx: &mut Tx) {
        let Some(emit) = &self.emit else {
            return;
        };
        if let Some(at) = asks.picture {
            emit(s, CanvasEvent::PictureWanted(at), tx);
        }
        if let Some(link) = asks.link {
            emit(s, CanvasEvent::Opened(link), tx);
        }
    }

    fn drag(&self, s: &mut S, drag: &Drag, tx: &mut Tx) {
        let mods = tx.mods();
        let there = [drag.x, drag.y];
        self.point(s, Some(there), tx);
        let state = (self.get)(s);
        let camera = state.look_at();
        let reach = if drag.touch() {
            self.touch / 2.0
        } else {
            REACH
        };
        let pointer = Pointer {
            at: camera.point(there),
            reach: reach / camera.scale,
            shift: mods.shift,
            alt: mods.alt,
            cmd: mods.cmd || mods.ctrl,
            clicks: drag.clicks,
            pans: tx.button() == PointerButton::Middle,
            pressure: drag.metrics().and_then(|m| m.pressure),
            time: drag.time(),
        };
        let fonts = self.fonts;
        match drag.phase {
            _ if drag.cancelled() => {
                self.act(s, tx, CanvasState::cancel);
            }
            Phase::Down => {
                tx.focus(self.stage(), false);
                let asks = self.act(s, tx, |state| state.press(pointer, there));
                self.answer(s, asks, tx);
            }
            Phase::Move => self.act(s, tx, |state| state.drag(pointer, there, &fonts)),
            Phase::Up => self.act(s, tx, |state| state.release(pointer)),
        }
    }

    fn roll(&self, s: &mut S, roll: CanvasRoll, tx: &mut Tx) {
        match roll {
            CanvasRoll::Pan(by) => {
                (self.get_mut)(s).camera_mut().pan(by);
                self.say_moved(s, tx);
            }
            CanvasRoll::Zoom(factor, at) => {
                (self.get_mut)(s).camera_mut().zoom(factor, at);
                self.say_moved(s, tx);
            }
            // What the first finger began was not meant.
            CanvasRoll::Fingers => {
                self.act(s, tx, CanvasState::cancel);
            }
            CanvasRoll::Over(there) => {
                self.point(s, Some(there), tx);
                let state = (self.get_mut)(s);
                if !matches!(state.doing, Some(Doing::Line { .. })) {
                    return;
                }
                let camera = state.look_at();
                let mods = tx.mods();
                state.hover(Pointer {
                    at: camera.point(there),
                    reach: REACH / camera.scale,
                    shift: mods.shift,
                    cmd: mods.cmd || mods.ctrl,
                    ..Pointer::default()
                });
            }
        }
    }

    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        // What is written and what is inside an object has its own keys.
        let state = (self.get)(s);
        if state.writing.is_none()
            && state.live.is_some()
            && let Some(command @ (CanvasCommand::Undo | CanvasCommand::Redo)) = command_of(event)
        {
            return self.act(s, tx, |state| state.step_inside(command));
        }
        if state.writing.is_some() || state.live.is_some() {
            return event.key == rune::Key::Escape && self.run(s, CanvasCommand::Stop, tx);
        }
        if space(event) {
            (self.get_mut)(s).holds = true;
            return true;
        }
        if event.is_command('c') {
            return self.copy(s, tx);
        }
        if event.is_command('x') {
            return self.copy(s, tx) && self.run(s, CanvasCommand::Remove, tx);
        }
        if event.is_command('v') {
            self.paste(s, tx);
            return true;
        }
        match command_of(event) {
            Some(CanvasCommand::Take(CanvasTool::Image)) => {
                self.picture(s, tx);
                true
            }
            Some(command) => self.run(s, command, tx),
            None => false,
        }
    }

    /// Asks the host for a picture in the middle of the view.
    pub(super) fn picture(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.reads {
            return;
        }
        state.stop();
        let at = state.middle();
        if let Some(emit) = &self.emit {
            emit(s, CanvasEvent::PictureWanted(at), tx);
        }
    }

    pub(super) fn copy(&self, s: &mut S, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        let Some(copy) = state.copied() else {
            return false;
        };
        let mut words = write_clipboard(&copy);
        if words.is_empty() {
            let texts = copy.elements().filter_map(Element::words);
            let texts: Vec<&str> = texts.map(|words| words.text.as_str()).collect();
            words = texts.join("\n");
        }
        state.clip = Some((copy, words.clone()));
        if !words.is_empty() {
            tx.copy(words);
        }
        true
    }

    /// Puts the lines or the cells of the clipboard on the canvas, as notes or as a mind map.
    pub(super) fn paste_lines(&self, s: &mut S, mind: bool, tx: &mut Tx) {
        let link = self.clone();
        tx.read_clipboard(move |s: &mut S, content, tx| {
            let words = content.text();
            let done = link.act(s, tx, |state| state.put_lines(words, mind));
            if !done {
                tx.announce(link.messages.no_lines.clone(), LiveRegion::Polite);
            }
        });
        // The menu that was open had the focus.
        let _ = s;
    }

    pub(super) fn paste(&self, s: &mut S, tx: &mut Tx) {
        if (self.get)(s).reads {
            return;
        }
        let link = self.clone();
        tx.read_clipboard(move |s: &mut S, content, tx| {
            let words = content.text().to_owned();
            let mut lost = Vec::new();
            link.act(s, tx, |state| state.insert(&words, &link.fonts, &mut lost));
            if lost.is_empty() {
                return;
            }
            tx.announce(link.messages.simplified.clone(), LiveRegion::Polite);
            if let Some(emit) = &link.emit {
                emit(s, CanvasEvent::Simplified(lost), tx);
            }
        });
    }

    fn objects(&self) -> ObjectLink<S> {
        let [change, state, leave, carry] = std::array::from_fn(|_| self.clone());
        let get = self.get;
        ObjectLink {
            change: Rc::new(move |s, object, size, tx| {
                change.act(s, tx, |state| state.change_live(object, size));
            }),
            object: Rc::new(move |s| {
                let state = get(s);
                let element = state.canvas.get(state.live.as_ref()?)?;
                match &element.form {
                    Form::Object(object) => Some((**object).clone()),
                    _ => None,
                }
            }),
            state_mut: Rc::new(move |s| &mut (state.get_mut)(s).inner),
            show: Rc::new(move |s, area| (state.get_mut)(s).show_inside(area)),
            leave: Rc::new(move |s, tx| {
                leave.act(s, tx, CanvasState::leave);
                tx.focus(leave.stage(), true);
            }),
            carry: Rc::new(move |s, what, tx| {
                carry.act(s, tx, |state| state.carry(&what));
                if matches!(what, Carry::Aside(_)) {
                    tx.focus(carry.stage(), true);
                }
            }),
        }
    }
}

impl CanvasState {
    /// Puts a note on the canvas for each line or cell of a text, or a mind map of its indented lines.
    /// Gives whether there was something, and room for it.
    pub fn put_lines(&mut self, text: &str, mind: bool) -> bool {
        if self.reads || text.trim().is_empty() {
            return false;
        }
        if mind {
            let map = Mind::from_outline(text).map(Object::Mind);
            return map.is_ok_and(|map| self.put_object(map, None).is_ok());
        }
        self.stop();
        let before = self.canvas.clone();
        let (texts, at) = (note_texts(text), self.middle());
        let notes = add_notes(
            &mut self.canvas,
            &texts,
            &Note::default(),
            self.look.fill,
            at,
        );
        let Ok(notes) = notes else {
            return false;
        };
        self.chosen = notes;
        self.tool = CanvasTool::Select;
        self.fresh = true;
        self.commit(before)
    }

    /// Puts in what the clipboard holds: what was copied here, a drawing from elsewhere, or a text.
    fn insert(&mut self, words: &str, fonts: &Fonts, lost: &mut Vec<Loss>) -> bool {
        if let Some((copy, own)) = &self.clip
            && own == words
        {
            let copy = copy.clone();
            return self.put(&copy, None);
        }
        if let Ok(opened) = read_excalidraw(words) {
            *lost = opened.losses;
            return self.put(&opened.canvas, None);
        }
        if words.trim().is_empty() {
            return false;
        }
        self.stop();
        let before = self.canvas.clone();
        let id = self.canvas.free_id("text");
        let words = Words {
            text: words.to_owned(),
            align: crate::model::canvas::TextAlign::Left,
            ..self.words.clone()
        };
        let [x, y] = self.middle();
        let mut element = Element::new(id.clone(), Form::Text(words), [x, y, 0.0, 0.0]);
        element.look = self.look;
        if self.canvas.add(element).is_err() {
            return false;
        }
        make_room(&mut self.canvas, std::slice::from_ref(&id), fonts);
        self.chosen = vec![id];
        self.tool = CanvasTool::Select;
        self.commit(before)
    }
}

/// A ground without edges, to draw on with shapes, arrows, texts, pictures and by hand, and to put
/// notes, tables and views of the host on. The host stores the [`CanvasState`]; the drawing in it is
/// that of [`CanvasState::canvas`].
///
/// ```
/// # use rune_kit_extended::model::base::Id;
/// # use rune_kit_extended::model::canvas::{Canvas, Element, Form};
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::canvas::{CanvasEvent, CanvasState, CanvasView};
/// struct App {
///     sketch: CanvasState,
///     saved: Canvas,
/// }
/// let mut canvas = Canvas::new();
/// canvas.add(Element::new(Id::new("start"), Form::Ellipse, [0.0, 0.0, 160.0, 80.0]))?;
/// let app = App { sketch: CanvasState::new(canvas.clone()), saved: canvas };
/// let element = CanvasView::new(
///     "sketch",
///     "Plan of the kitchen",
///     |app: &App| &app.sketch,
///     |app: &mut App| &mut app.sketch,
/// )
/// .on_event(|app, event, _| {
///     if event == CanvasEvent::Changed {
///         app.saved = app.sketch.canvas().clone();
///     }
/// })
/// .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct CanvasView<S> {
    key: Rc<str>,
    label: String,
    get: fn(&S) -> &CanvasState,
    get_mut: fn(&mut S) -> &mut CanvasState,
    emit: Option<Handler<S>>,
    slot: Option<SlotView<S>>,
    bar: bool,
    today: Option<i64>,
}

#[cfg(feature = "marks")]
impl<S: 'static> crate::view::marks::Zooms<S> for CanvasView<S> {
    fn plane(&self, _s: &S) -> crate::view::marks::Way<S> {
        super::marked::way(format!("{}/stage", self.key), self.get, self.get_mut)
    }
}

impl<S: 'static> CanvasView<S> {
    /// The view of the host's state. `label` says what is drawn.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        state: fn(&S) -> &CanvasState,
        state_mut: fn(&mut S) -> &mut CanvasState,
    ) -> CanvasView<S> {
        CanvasView {
            key: key.into().into(),
            label: label.into(),
            get: state,
            get_mut: state_mut,
            emit: None,
            slot: None,
            bar: true,
            today: None,
        }
    }

    /// Reports changes and wishes. Without it there is no tool for pictures.
    pub fn on_event(mut self, f: impl Fn(&mut S, CanvasEvent, &mut Tx) + 'static) -> CanvasView<S> {
        self.emit = Some(Rc::new(f));
        self
    }

    /// Builds the views of the host that stand on the canvas as an `Object::Slot`, such as charts, at
    /// this size. While the user has gone into one, it takes their input.
    pub fn slots(mut self, f: impl Fn(&S, &Slot, [f32; 2], &Kit) -> El + 'static) -> CanvasView<S> {
        self.slot = Some(Rc::new(f));
        self
    }

    /// Which day it is, in days since 1970-01-01, for lists with dates. The library has no clock.
    pub fn today(mut self, day: Option<i64>) -> CanvasView<S> {
        self.today = day;
        self
    }

    /// Leaves out the toolbar, for a host that has one of its own and calls [`CanvasState::run`].
    pub fn without_toolbar(mut self) -> CanvasView<S> {
        self.bar = false;
        self
    }

    /// The element, which takes the size its parent gives it. Open menus are part of it, which a page
    /// that scrolls may cut off; [`Self::build_in`] puts them above all.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.build_in(s, kit, &mut layer);
        view.children(layer)
    }

    /// Like [`Self::build`], with open menus in `layer`, which the host draws last.
    pub fn build_in(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let layout = measures(kit);
        let colors = Colors::new(kit, (self.get)(s).canvas.ground);
        let mut link = Link::new(self.key, self.get, self.get_mut, &colors, kit);
        link.emit = self.emit;
        link.today = self.today;
        let state = (link.get)(s);
        if let Some(room) = rune::memo::layout_size(&link.key) {
            state.room.set(room);
        }
        *state.name.borrow_mut() = Rc::clone(&link.key);
        state.talk.learn(&link.messages, kit);
        let mut parts = Vec::new();
        if self.bar {
            parts.push(bar::toolbar(&link, state, kit, layer));
        }
        let stage = stage(&link, s, kit, colors, self.label, self.slot.as_ref());
        let around = menu::around(stage, &link, state, kit, layer);
        let around = around.grow(1.0).min_w(0.0).min_h(0.0).self_stretch();
        parts.push(panel::beside(around, &link, s, self.slot.as_ref(), kit));
        panel::presentation(&link, s, self.slot.as_ref(), kit, layer);
        if state.help {
            menu::keys(&link, kit, layer);
        }
        col()
            .key(link.key.to_string())
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .gap(layout.space.related)
            .children(parts)
    }
}

/// Whether this is the space bar alone.
fn space(event: &KeyEvent) -> bool {
    let bare = !event.mods.ctrl && !event.mods.cmd && !event.mods.alt;
    bare && event.key == rune::Key::Text(" ".into())
}

/// What draws the elements of the state with this camera.
pub(super) fn painter<'a, S: 'static>(
    link: &'a Link<S>,
    host: &'a S,
    kit: &'a Kit,
    colors: Colors,
    camera: Camera,
    slot: Option<&'a SlotView<S>>,
) -> Painter<'a, S> {
    let state = (link.get)(host);
    Painter {
        state,
        kit,
        messages: &link.messages,
        fonts: link.fonts,
        colors,
        camera,
        key: &link.key,
        link: link.objects(),
        slot,
        host,
        idle: ObjectState::default(),
        today: link.today,
        still: false,
        frames: frames(state),
        room: Room::new(),
    }
}

/// The grid and the elements in a view of this size.
pub(super) fn drawn<S: 'static>(painter: &Painter<'_, S>, size: [f32; 2]) -> Vec<El> {
    let camera = painter.camera;
    let mut parts = Vec::new();
    if painter.state.grid {
        let first = camera.place([0.0, 0.0]);
        // Far away, only each fifth line shows.
        let step = if camera.scale < 0.4 { 5.0 * GRID } else { GRID };
        let dot = 2.0 * measures(painter.kit).shape.line;
        let color = painter.colors.tokens.grid;
        parts.push(dotted(first, step * camera.scale, dot, color));
    }
    parts.extend(painter.elements(size));
    parts
}

fn stage<S: 'static>(
    link: &Link<S>,
    s: &S,
    kit: &Kit,
    colors: Colors,
    label: String,
    slot: Option<&SlotView<S>>,
) -> El {
    let layout = measures(kit);
    let state = (link.get)(s);
    let key = link.stage();
    let size = rune::memo::layout_size(&key).filter(|[w, h]| *w > 1.0 && *h > 1.0);
    let size = size.unwrap_or(FIRST);
    state.view.set(size);
    state.theme.set(Some((ListSizes::of(kit), link.today)));
    let camera = state.look_at();
    let stands = state.stands(&camera);
    let ground = colors.ground;
    let painter = painter(link, s, kit, colors, camera, slot);
    // While a presentation runs, it draws the elements, and a view of the host is there only once.
    let presents = state.panels.slides.presents().is_some();
    let mut parts = if presents {
        Vec::new()
    } else {
        let mut parts = drawn(&painter, size);
        parts.extend(painter.floating());
        parts
    };
    parts.push(frame(state, &camera, &painter.colors, kit, &link.key));
    parts.extend(votes::badges(link, state, &camera, size, kit));
    parts.extend(field(link, state, &painter));
    parts.extend(presence::others(state, &camera, kit, &link.key));
    parts.extend(remarks::marks(link, state, kit, &painter.colors, camera));
    if !presents {
        parts.extend(painter.raised());
    }
    let [drags, rolls, keys, ups, blurs, menus, places, gone] =
        std::array::from_fn(|_| link.clone());
    let count = state.canvas.elements().len().to_string();
    let words = format!(
        "{} {}",
        fill(&link.messages.count, &[("count", &count)]),
        link.messages.help
    );
    let pans = matches!(state.doing, Some(Doing::Pan(_)));
    let tool = if state.holds {
        CanvasTool::Hand
    } else {
        state.tool
    };
    let stage = el()
        .key(key)
        .role("application")
        .label(label)
        .description(words)
        .focusable(true)
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .self_stretch()
        .radius(layout.shape.panel)
        .border(layout.shape.line, kit.c.border_base)
        .fill(ground)
        .clip_soft(0.0)
        .cursor(tool.cursor(pans))
        .hit()
        .on_layout_tx(move |s: &mut S, [x, y, w, h], _| {
            let state = (places.get_mut)(s);
            state.origin = [x, y];
            state.seek([w, h]);
            state.retell_stale();
            // Before the first look nobody knew how much room the letters take.
            state.fit_objects(&places.fonts);
        })
        .pointer_buttons([PointerButton::Middle])
        .on_drag(move |s: &mut S, drag: &mut Drag, tx| drags.drag(s, drag, tx))
        .on_secondary_press(move |s: &mut S, press: PointerPress, tx| {
            menus.act(s, tx, |state| state.open_menu(press));
        })
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx))
        .on_key_up(move |s: &mut S, event: &KeyEvent, _| {
            let state = (ups.get_mut)(s);
            let ends = state.holds && event.key == rune::Key::Text(" ".into());
            state.holds &= !ends;
            ends
        })
        .on_focus_change(move |s: &mut S, here, _| {
            // The release of the space bar goes elsewhere then.
            (blurs.get_mut)(s).holds &= here;
        })
        .on_hover_change(move |s: &mut S, inside, tx| {
            if !inside {
                gone.point(s, None, tx);
            }
        })
        .children(parts);
    // All parts follow a pan or zoom at once. Letters that change their size over many pictures
    // would also be much work.
    let stage = if stands {
        stage
    } else {
        stage.instant_changes()
    };
    canvas_rolled(stage, move |s: &mut S, roll, tx| rolls.roll(s, roll, tx))
}

/// The field over the text that is being written.
fn field<S: 'static>(link: &Link<S>, state: &CanvasState, painter: &Painter<'_, S>) -> Option<El> {
    let camera = painter.camera;
    let writing = state.writing.as_ref()?;
    let element = state.canvas.get(&writing.id)?;
    let words = element.words()?;
    let (area, wraps) = text_box(element, &link.fonts)?;
    let [x, y, w, h] = painter.placed(area, element);
    // A free text grows while it is written, and needs room for the next letter.
    let more = if wraps {
        0.0
    } else {
        2.0 * words.size * camera.scale
    };
    let left = match words.align {
        crate::model::canvas::TextAlign::Left => x,
        crate::model::canvas::TextAlign::Center => x - more / 2.0,
        crate::model::canvas::TextAlign::Right => x - more,
    };
    let get_mut = link.get_mut;
    let [typed, keys, left_] = std::array::from_fn(|_| link.clone());
    let id: Id = writing.id.clone();
    let ground = if matches!(element.form, Form::Line(_)) {
        painter.colors.ground
    } else {
        rune::Color::TRANSPARENT
    };
    Some(
        text_input(&writing.edit, link.fonts.style(words, camera.scale))
            .key(link.field())
            .label(link.messages.write.clone())
            .color(painter.colors.ink(element.look.ink))
            .align(aligned(words.align))
            .fill(ground)
            .absolute(left, y)
            .w(w + more + 1.0)
            .min_h(h)
            .return_inserts_newline(true)
            .indent_with_tab(false)
            .on_edit_opt(move |s: &mut S| get_mut(s).writing.as_mut().map(|w| &mut w.edit))
            .on_input_change(move |s: &mut S, _| {
                let fonts = typed.fonts;
                (typed.get_mut)(s).typed(&fonts);
            })
            .on_key_preview(move |s: &mut S, event: &KeyEvent, tx| {
                let ends = event.key == rune::Key::Escape
                    || (event.key == rune::Key::Enter && (event.mods.cmd || event.mods.ctrl));
                if ends {
                    keys.act(s, tx, CanvasState::finish_writing);
                }
                ends
            })
            .on_focus_change(move |s: &mut S, here, tx| {
                let state = (left_.get)(s);
                let own = state.writing.as_ref().is_some_and(|w| w.id == id);
                if !here && own {
                    // The focus is where the user went; it must not come back.
                    let state = (left_.get_mut)(s);
                    let before = state.revision();
                    state.finish_writing();
                    if state.revision() != before
                        && let Some(emit) = &left_.emit
                    {
                        emit(s, CanvasEvent::Changed, tx);
                    }
                }
            }),
    )
}
