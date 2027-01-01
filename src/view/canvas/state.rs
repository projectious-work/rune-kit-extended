//! `CanvasState`: the drawing, its history, and what the user is doing.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use rune::{Pixels, PointerPress};

use super::camera::Camera;
use super::command::CanvasCommand;
use super::gesture::Doing;
use super::landing::{Came, Landing, Told};
use super::menu::Submenu;
use super::object::{ListSizes, ObjectState};
use super::paint::Kept;
use super::panel::Panels;
use super::presence::Others;
use super::remarks::Talk;
use super::session::Meeting;
use super::tool::CanvasTool;
use super::writing::Writing;
use crate::model::base::{Id, ModelError, Received, Sent, Shared, Snapshot};
use crate::model::canvas::{
    Canvas, CanvasChange, CanvasImage, Course, Element, Form, Guide, Head, Look, Object, Poker,
    Words, around, bounds, fill_frame, mark, refit, turned, whole,
};
use crate::model::time::Instant;
use crate::view::patterns::Fold;

/// The most steps that can be undone.
const STEPS: usize = 200;
/// The distance of the lines of the grid, in points of the drawing.
pub(super) const GRID: f32 = 20.0;
/// The room around the drawing when all of it shows, in points.
const AROUND: f32 = 32.0;
/// The room between a new object and what is there, in points of the drawing.
pub(super) const BESIDE: f32 = 40.0;
/// A drawing that is shown smaller than this cannot be read.
const READABLE: f32 = 0.3;
/// The longest side of a picture that is put on the canvas, in points of the drawing.
const PICTURE: f32 = 480.0;

/// Whether two boxes have a point in common.
pub(super) fn meet(a: [f32; 4], b: [f32; 4]) -> bool {
    [0, 1]
        .iter()
        .all(|&i| a[i] < b[i] + b[i + 2] && b[i] < a[i] + a[i + 2])
}

/// The look that new elements get.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasStyle {
    /// Colors, width and strokes.
    pub look: Look,
    /// The font, the size and the place of texts; its text means nothing.
    pub words: Words,
    /// How lines and arrows go from point to point.
    pub course: Course,
    /// What stands at the ends of arrows.
    pub heads: [Head; 2],
}

impl Default for CanvasStyle {
    fn default() -> CanvasStyle {
        CanvasStyle {
            look: Look::default(),
            words: Words::new(""),
            course: Course::default(),
            heads: [Head::None, Head::Arrow],
        }
    }
}

/// The state of a [`CanvasView`](super::CanvasView), which the host stores: the drawing, the steps
/// to undo, what is chosen and which part shows.
#[derive(Debug, Default)]
pub struct CanvasState {
    pub(super) canvas: Canvas,
    undo: Vec<Canvas>,
    redo: Vec<Canvas>,
    /// How often the drawing was changed for good.
    revision: u64,
    /// Which part shows; without one, all of it.
    pub(super) camera: Option<Camera>,
    /// Whether the user or the host wanted to see all of it.
    all: bool,
    /// The size of the view when it was built last.
    pub(super) view: Cell<[f32; 2]>,
    pub(super) tool: CanvasTool,
    pub(super) keeps: bool,
    pub(super) chosen: Vec<Id>,
    /// The group whose members are chosen one by one.
    pub(super) inside: Option<Id>,
    pub(super) look: Look,
    pub(super) words: Words,
    pub(super) course: Course,
    pub(super) heads: [Head; 2],
    pub(super) doing: Option<Doing>,
    /// The drawing before the gesture that goes on.
    pub(super) before: Option<Canvas>,
    pub(super) writing: Option<Writing>,
    /// The object that the user went into, and what they do in it.
    pub(super) live: Option<Id>,
    pub(super) inner: ObjectState,
    pub(super) guides: Vec<Guide>,
    /// The element that the end of an arrow would hold on to.
    pub(super) aim: Option<Id>,
    /// The trail of the laser, with the time of each point.
    pub(super) trail: Vec<([f32; 2], f64)>,
    pub(super) grid: bool,
    pub(super) snaps: bool,
    pub(super) reads: bool,
    pub(super) menu: Option<PointerPress>,
    /// The part of the menu that is open beside it.
    pub(super) submenu: Option<Submenu>,
    /// Where the view is in the window.
    pub(super) origin: [f32; 2],
    /// What was copied last, and the text that went to the clipboard for it.
    pub(super) clip: Option<(Canvas, String)>,
    pub(super) help: bool,
    /// Whether the space bar is held, with which the pointer moves the drawing.
    pub(super) holds: bool,
    pub(super) pixels: HashMap<Id, Pixels>,
    pub(super) kept: RefCell<Kept>,
    pub(super) tools: Fold,
    pub(super) panels: Panels,
    /// Whether there may be objects whose texts were not measured yet.
    pub(super) fresh: bool,
    /// The size of the whole view with its panels when it was built last.
    pub(super) room: Cell<[f32; 2]>,
    /// The key of the view, with which those of its panels begin.
    pub(super) name: RefCell<Rc<str>>,
    /// The drawing before a look that is only tried.
    pub(super) tried: Option<Canvas>,
    /// Whether a picture of the whole drawing is being made.
    pub(super) whole: Cell<bool>,
    /// The drawing as several people change it, if they do.
    joint: Option<Shared<Canvas>>,
    pub(super) others: Others,
    /// What the pointer holds over the drawing as cards of a list.
    pub(super) landing: Option<Landing>,
    /// What came of it, until it is said.
    pub(super) told: Option<Told>,
    /// The card that was taken out of a list last.
    pub(super) came: Option<Came>,
    /// The heights of lists in the theme that showed last, and the day.
    pub(super) theme: Cell<Option<(ListSizes, Option<i64>)>>,
    /// The time of the host.
    pub(super) now: Option<Instant>,
    pub(super) talk: Talk,
    pub(super) poker: Poker,
    pub(super) meeting: Meeting,
}

impl CanvasState {
    /// The time that the host said last.
    pub fn now(&self) -> Option<Instant> {
        self.now
    }

    /// Says what time it is. The library has no clock: a host that offers a timer calls this each second
    /// while one runs, with a time that is the same for all people.
    pub fn set_now(&mut self, now: Instant) {
        self.now = Some(now);
    }

    /// Goes into an object, whose parts then take input.
    pub(super) fn enter(&mut self, id: &Id) -> bool {
        let there = self.canvas.get(id);
        let enters =
            there.is_some_and(|e| !e.locked && matches!(e.form, Form::Object(_)) && !self.hides(e));
        if enters {
            self.stop();
            self.chosen = vec![id.clone()];
            self.live = Some(id.clone());
        }
        enters
    }

    /// Adds an object with its middle at a point and goes into it. Without a point it stands in the middle
    /// of the view, or to the right of everything if something is there.
    ///
    /// # Errors
    ///
    /// More than the limits of the object or of the canvas allow.
    pub fn put_object(&mut self, object: Object, at: Option<[f32; 2]>) -> Result<Id, ModelError> {
        self.stop();
        let [w, h] = object.usual_size();
        let [x, y] = at.unwrap_or_else(|| self.middle());
        let id = self.canvas.free_id("object");
        let mut area = [x - w / 2.0, y - h / 2.0, w, h];
        let beside = at.is_none() && self.canvas.elements().any(|e| meet(bounds(e), area));
        if beside {
            let all = CanvasState::box_of(self.canvas.elements()).unwrap_or_default();
            area = [all[0] + all[2] + BESIDE, all[1], w, h];
        }
        let mut element = Element::new(id.clone(), Form::Object(Box::new(object)), area);
        element.look = self.look;
        let before = self.canvas.clone();
        self.canvas.add(element)?;
        self.fresh = true;
        self.commit(before);
        self.tool = CanvasTool::Select;
        if beside {
            self.show(area);
        } else {
            self.reveal(&id);
        }
        self.enter(&id);
        Ok(id)
    }

    /// The state of this drawing.
    pub fn new(canvas: Canvas) -> CanvasState {
        let style = CanvasStyle::default();
        CanvasState {
            canvas,
            words: style.words,
            heads: style.heads,
            snaps: true,
            fresh: true,
            ..CanvasState::default()
        }
    }

    /// The drawing as it is now.
    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    /// Shows another drawing. The steps to undo, the choice and the part that shows begin anew, and nobody
    /// else changes it until [`CanvasState::share`].
    pub fn open(&mut self, canvas: Canvas) {
        let used = |id: &Id| canvas.image(id).is_some();
        self.pixels.retain(|id, _| used(id));
        *self = CanvasState {
            look: self.look,
            words: self.words.clone(),
            course: self.course,
            heads: self.heads,
            grid: self.grid,
            snaps: self.snaps,
            reads: self.reads,
            pixels: std::mem::take(&mut self.pixels),
            tools: std::mem::take(&mut self.tools),
            panels: std::mem::take(&mut self.panels),
            others: std::mem::take(&mut self.others),
            now: self.now,
            meeting: std::mem::take(&mut self.meeting),
            ..CanvasState::new(canvas)
        };
    }

    /// Changes the drawing in one step, which the user can undo.
    pub fn edit(&mut self, f: impl FnOnce(&mut Canvas)) {
        self.stop();
        let before = self.canvas.clone();
        f(&mut self.canvas);
        self.commit(before);
        let there: HashSet<&Id> = self.canvas.elements().map(|e| &e.id).collect();
        self.chosen.retain(|id| there.contains(id));
    }

    /// How often the drawing was changed. A host that saves compares it with the number it saved.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Makes the way from `before` to the drawing of now one step.
    pub(super) fn commit(&mut self, before: Canvas) -> bool {
        if before == self.canvas {
            return false;
        }
        self.hold_view(&before);
        self.house(&before);
        self.talk_on(&before);
        self.claim(&before);
        if self.joint.is_some() {
            self.publish(false);
            self.revision += 1;
            return true;
        }
        self.undo.push(before);
        if self.undo.len() > STEPS {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.revision += 1;
        true
    }

    /// The part that showed at the beginning stays, also when the drawing changes.
    fn hold_view(&mut self, before: &Canvas) {
        if self.revision == 0 && self.camera.is_none() && !self.all {
            let shown = Self::box_of(before.elements()).unwrap_or_default();
            let shown = Camera::around(shown, self.view.get(), AROUND);
            if let Some(first) = self.opening(shown) {
                self.camera = Some(first);
            }
        }
    }

    /// Gives what is new, moved or resized since `before` to the frame where it is now.
    fn house(&mut self, before: &Canvas) {
        let (mut moved, mut frames) = (Vec::new(), Vec::new());
        for element in self.canvas.elements() {
            let old = before.get(&element.id);
            if old.is_some_and(|old| old.area == element.area && old.angle == element.angle) {
                continue;
            }
            if !matches!(element.form, Form::Frame(_)) {
                moved.push(element.id.clone());
            } else if old.is_none_or(|old| old.area[2..] != element.area[2..]) {
                // One that only moved took what it holds along, and nothing else.
                frames.push(element.id.clone());
            }
        }
        refit(&mut self.canvas, &moved);
        for frame in frames {
            fill_frame(&mut self.canvas, &frame);
        }
    }

    /// Whether there is a step to undo.
    pub fn can_undo(&self) -> bool {
        let joint = self.joint.as_ref();
        joint.map_or(!self.undo.is_empty(), |joint| joint.steps().0)
    }

    /// Whether there is a step to take again.
    pub fn can_redo(&self) -> bool {
        let joint = self.joint.as_ref();
        joint.map_or(!self.redo.is_empty(), |joint| joint.steps().1)
    }

    /// Takes the last step back. Gives whether there was one. Where several people draw, it is the last
    /// one of the user, and what someone else has changed since stays.
    pub fn undo(&mut self) -> bool {
        self.stop();
        if let Some(joint) = &mut self.joint {
            let done = !joint.undo().is_empty();
            return done && self.shown_again();
        }
        let Some(canvas) = self.undo.pop() else {
            return false;
        };
        let before = std::mem::replace(&mut self.canvas, canvas);
        self.talk_on(&before);
        self.redo.push(before);
        self.stepped();
        true
    }

    /// Takes the step again that was taken back last.
    pub fn redo(&mut self) -> bool {
        self.stop();
        if let Some(joint) = &mut self.joint {
            let done = !joint.redo().is_empty();
            return done && self.shown_again();
        }
        let Some(canvas) = self.redo.pop() else {
            return false;
        };
        let before = std::mem::replace(&mut self.canvas, canvas);
        self.talk_on(&before);
        self.undo.push(before);
        self.stepped();
        true
    }

    /// Shows what several people have, after a step was taken back or again.
    fn shown_again(&mut self) -> bool {
        if let Some(joint) = &self.joint {
            let before = std::mem::replace(&mut self.canvas, joint.data().clone());
            self.talk_on(&before);
        }
        self.stepped();
        true
    }

    /// Lets several people change the drawing. It has to be the same one everywhere; who comes later
    /// begins with [`CanvasState::join`]. `site` names this window among all that are open: the same
    /// person in two windows has two.
    ///
    /// The steps to undo begin anew. From now on, the host sends [`CanvasState::outgoing`] after each
    /// [`CanvasEvent::Changed`](super::CanvasEvent::Changed) and after each message, and gives every
    /// message to [`CanvasState::receive`], the own ones too, for all in the same order.
    ///
    /// ```
    /// # use rune_kit_extended::model::base::Id;
    /// # use rune_kit_extended::model::canvas::{Canvas, Element, Form};
    /// # use rune_kit_extended::view::canvas::CanvasState;
    /// let [mut ann, mut ben] = ["ann-1", "ben-1"].map(|site| {
    ///     let mut state = CanvasState::new(Canvas::new());
    ///     state.share(Id::new(site));
    ///     state
    /// });
    /// ann.edit(|canvas| {
    ///     let id = canvas.free_id("box");
    ///     let _ = canvas.add(Element::new(id, Form::Ellipse, [0.0, 0.0, 90.0, 60.0]));
    /// });
    /// while let Some(message) = ann.outgoing() {
    ///     // A server would give it to everyone; `write_message` makes a text of it.
    ///     ben.receive(message.clone());
    ///     ann.receive(message);
    /// }
    /// assert_eq!(ann.canvas(), ben.canvas());
    /// // Nobody takes back what someone else did.
    /// assert!(ann.can_undo() && !ben.can_undo());
    /// ```
    pub fn share(&mut self, site: Id) {
        self.stop();
        self.canvas.set_mark(Some(mark(&site, 0)));
        self.joint = Some(Shared::new(site, self.canvas.clone()));
        self.undo.clear();
        self.redo.clear();
    }

    /// Opens the drawing on which others work already, from [`CanvasState::snapshot`] of one of them or of
    /// a server. The host then gives all messages that came after it to [`CanvasState::receive`].
    pub fn join(&mut self, site: Id, mut start: Snapshot<Canvas>) {
        let number = start.numbers.get(&site).copied().unwrap_or_default();
        start.data.set_mark(Some(mark(&site, number)));
        self.open(start.data.clone());
        self.joint = Some(Shared::join(site, start));
    }

    /// What everyone has, for someone who joins and to store it. `None` where nobody else draws.
    pub fn snapshot(&self) -> Option<Snapshot<Canvas>> {
        self.joint.as_ref().map(Shared::snapshot)
    }

    /// Whether everyone has all changes of the user.
    pub fn is_settled(&self) -> bool {
        self.joint.as_ref().is_none_or(Shared::is_settled)
    }

    /// The message that the host sends now. `None` while the last one is on its way, and if there is
    /// nothing to tell.
    pub fn outgoing(&mut self) -> Option<Sent<CanvasChange>> {
        self.joint.as_mut()?.outgoing()
    }

    /// The message that is on its way, to send it once more after the network was gone.
    pub fn again(&self) -> Option<Sent<CanvasChange>> {
        self.joint.as_ref()?.again()
    }

    /// Takes a message in the common order. What the user is doing goes on: a gesture, or a text that they
    /// write.
    pub fn receive(&mut self, message: Sent<CanvasChange>) -> Received<CanvasChange> {
        let Some(joint) = &mut self.joint else {
            return Received::Gap;
        };
        let old = joint.data().clone();
        let known = joint.again().map(|sent| sent.number);
        let earlier = message.site == *joint.site() && known != Some(message.number);
        let number = message.number;
        let done = joint.receive(message);
        if earlier && matches!(done, Received::Own | Received::Others(_)) {
            // This window sent it before it was opened again, and gave names then that must not come twice.
            old.change_mark(mark(joint.site(), number));
        }
        self.others.missed |= joint.lost();
        let new = joint.data();
        let Some(change) = CanvasChange::between(&old, new) else {
            return done;
        };
        let shown = self.canvas.clone();
        // What the pointer holds over a list is worked out again at the next move: the list may be
        // another one now.
        if self.landing.take().is_some()
            && let Some(before) = &self.before
        {
            self.canvas = before.clone();
        }
        let writing = self.writing.as_mut().map(|writing| &mut writing.before);
        let mut before: Vec<&mut Canvas> = [self.before.as_mut(), self.tried.as_mut(), writing]
            .into_iter()
            .flatten()
            .collect();
        if before.is_empty() {
            self.canvas = new.clone();
        } else {
            before.push(&mut self.canvas);
            for canvas in before {
                change.put(canvas, Some(&old));
            }
            // A gesture does not bring back what is gone, also when it ends without another move.
            if self.doing.is_some() {
                self.canvas.remove(change.gone());
            }
        }
        self.hold_view(&shown);
        self.talk_on(&shown);
        self.stepped();
        if self
            .live
            .as_ref()
            .is_some_and(|id| self.canvas.get(id).is_none())
        {
            self.live = None;
            self.inner = ObjectState::default();
        }
        done
    }

    /// Tells the others what is different now. `joined` makes it a part of the last step of the user, if there is one.
    pub(super) fn publish(&mut self, joined: bool) {
        let Some(joint) = &mut self.joint else {
            return;
        };
        self.canvas.mark_lists();
        if let Some(change) = CanvasChange::between(joint.data(), &self.canvas) {
            if joined {
                joint.settle(change);
            } else {
                joint.change(change, false);
            }
            self.others.missed = false;
            // Arrows find their way again, for everyone alike.
            if !joint.data().same(&self.canvas) {
                self.canvas = joint.data().clone();
            }
        }
    }

    fn stepped(&mut self) {
        self.revision += 1;
        let there: HashSet<&Id> = self.canvas.elements().map(|e| &e.id).collect();
        self.chosen.retain(|id| there.contains(id));
    }

    /// Ends what the user is doing: a text stays, a gesture is taken back.
    pub(super) fn stop(&mut self) {
        self.cancel();
        self.finish_writing();
        self.leave();
    }

    /// Undoes or redoes a step while the user is in an object, and stays in it if it is still there.
    pub(super) fn step_inside(&mut self, command: CanvasCommand) -> bool {
        let live = self.live.clone();
        let done = self.run(command);
        if let Some(id) = live {
            self.enter(&id);
        }
        done
    }

    /// Goes out of the object that the user went into.
    pub(super) fn leave(&mut self) -> bool {
        let mut inner = std::mem::take(&mut self.inner);
        let Some(id) = self.live.clone() else {
            return false;
        };
        let object = self.canvas.get(&id).and_then(|e| match &e.form {
            Form::Object(object) => Some((**object).clone()),
            _ => None,
        });
        if let Some((object, size)) = object.and_then(|object| inner.finish(&object)) {
            self.inner.shift = inner.shift;
            self.change_live(object, size);
        }
        self.live = None;
        true
    }

    /// Takes the changed object that the user is in, as one step.
    pub(super) fn change_live(&mut self, object: Object, size: Option<[f32; 2]>) {
        let Some(id) = self.live.clone() else {
            return;
        };
        let before = self.canvas.clone();
        let shift = std::mem::take(&mut self.inner.shift);
        self.canvas.change(&[id], |element| {
            element.form = Form::Object(Box::new(object.clone()));
            if let Some([w, h]) = size {
                // A turned element turns about its middle, so the new one is found first.
                let [x, y, old_w, old_h] = element.area;
                let old = [x + old_w / 2.0, y + old_h / 2.0];
                let new = [x + shift[0] + w / 2.0, y + shift[1] + h / 2.0];
                let [mx, my] = turned(new, old, element.angle);
                element.area = [mx - w / 2.0, my - h / 2.0, w, h];
            }
        });
        self.commit(before);
    }

    /// The tool that is taken.
    pub fn tool(&self) -> CanvasTool {
        self.tool
    }

    /// Takes a tool.
    pub fn set_tool(&mut self, tool: CanvasTool) {
        self.stop();
        if tool != CanvasTool::Select && tool != CanvasTool::Hand {
            self.chosen.clear();
            self.inside = None;
        }
        self.tool = tool;
    }

    /// The tool that comes back after a comment was put on the drawing.
    pub(super) fn usual_tool(&self) -> CanvasTool {
        match (self.keeps, self.reads) {
            (true, _) => self.tool,
            (false, true) => CanvasTool::Hand,
            (false, false) => CanvasTool::Select,
        }
    }

    /// Whether a tool stays taken after an element was drawn. Otherwise the arrow to choose comes back.
    pub fn set_keeps_tool(&mut self, keeps: bool) {
        self.keeps = keeps;
    }

    /// Whether the grid shows, and elements stand on it.
    pub fn set_grid(&mut self, grid: bool) {
        self.grid = grid;
    }

    /// Whether elements snap to others.
    pub fn set_snaps(&mut self, snaps: bool) {
        self.snaps = snaps;
    }

    /// Whether the drawing can only be looked at.
    pub fn set_read_only(&mut self, reads: bool) {
        self.stop();
        self.reads = reads;
        if reads {
            self.chosen.clear();
            self.tool = CanvasTool::Hand;
        } else if self.tool == CanvasTool::Hand {
            self.tool = CanvasTool::Select;
        }
    }

    /// The look that new elements get.
    pub fn style(&self) -> CanvasStyle {
        CanvasStyle {
            look: self.look,
            words: self.words.clone(),
            course: self.course,
            heads: self.heads,
        }
    }

    /// Sets the look that new elements get.
    pub fn set_style(&mut self, style: CanvasStyle) {
        self.look = style.look;
        self.words = style.words;
        self.course = style.course;
        self.heads = style.heads;
    }

    /// What is chosen.
    pub fn chosen(&self) -> &[Id] {
        &self.chosen
    }

    /// Chooses these elements.
    pub fn choose(&mut self, ids: impl IntoIterator<Item = Id>) {
        self.stop();
        self.inside = None;
        let ids: HashSet<Id> = ids.into_iter().collect();
        let known = self.canvas.elements().filter(|e| ids.contains(&e.id));
        self.chosen = known.map(|e| e.id.clone()).collect();
        self.tool = CanvasTool::Select;
    }

    /// The chosen elements.
    pub(super) fn picked(&self) -> Vec<&Element> {
        let ids: HashSet<&Id> = self.chosen.iter().collect();
        let elements = self.canvas.elements();
        elements.filter(|e| ids.contains(&e.id)).collect()
    }

    /// The box around the elements as they are turned.
    pub(super) fn box_of<'a>(elements: impl IntoIterator<Item = &'a Element>) -> Option<[f32; 4]> {
        let corners = elements.into_iter().flat_map(|element| {
            let [x, y, w, h] = bounds(element);
            [[x, y], [x + w, y + h]]
        });
        let corners: Vec<[f32; 2]> = corners.collect();
        (!corners.is_empty()).then(|| around(&corners))
    }

    /// Which part of the drawing shows.
    pub(super) fn look_at(&self) -> Camera {
        self.camera
            .filter(|_| !self.whole.get())
            .unwrap_or_else(|| {
                let all = Self::box_of(self.canvas.elements()).unwrap_or_default();
                let all = Camera::around(all, self.view.get(), AROUND);
                self.opening(all).unwrap_or(all)
            })
    }

    /// The first frame, where the whole drawing would be too small to read when it opens, as on a phone.
    fn opening(&self, all: Camera) -> Option<Camera> {
        if self.revision > 0 || self.all || self.whole.get() || all.scale >= READABLE {
            return None;
        }
        let first = self.canvas.deck.slides(&self.canvas).into_iter().next()?;
        Some(Camera::around(first.area, self.view.get(), AROUND))
    }

    /// The camera, which stays where it is from now on.
    pub(super) fn camera_mut(&mut self) -> &mut Camera {
        self.stop_following();
        let now = self.look_at();
        self.camera.get_or_insert(now)
    }

    /// Shows the whole drawing, also when it grows.
    pub fn show_all(&mut self) {
        self.stop_following();
        self.camera = None;
        self.all = true;
    }

    /// Shows this box of the drawing as large as it fits, but not larger than life.
    pub fn show(&mut self, area: [f32; 4]) {
        self.stop_following();
        self.camera = Some(Camera::around(area, self.view.get(), AROUND));
    }

    /// Moves the drawing just so far that a box of the object shows that the user is in.
    pub(super) fn show_inside(&mut self, [x, y, w, h]: [f32; 4]) {
        let own = self.live.as_ref().and_then(|id| self.canvas.get(id));
        let Some(own) = own.filter(|own| own.angle == 0.0) else {
            return;
        };
        let from = [own.area[0] + x, own.area[1] + y];
        let camera = self.look_at();
        let room = AROUND / camera.scale;
        let [left, top, wide, high] = camera.shown(self.view.get());
        let by = [(from[0], w, left, wide), (from[1], h, top, high)].map(
            |(from, size, start, shown)| {
                let before = from - room - start;
                let after = from + size + room - start - shown;
                // What is larger than the view shows where it begins.
                if before < 0.0 {
                    before
                } else {
                    after.clamp(0.0, before)
                }
            },
        );
        if by != [0.0; 2] {
            let camera = self.camera_mut();
            camera.at = [camera.at[0] + by[0], camera.at[1] + by[1]];
        }
    }

    /// Moves the drawing so that an element shows.
    pub(super) fn reveal(&mut self, id: &Id) {
        if let Some(area) = self.canvas.get(id).map(bounds) {
            self.reveal_box(area);
        }
    }

    /// Moves the drawing so that a box of it shows.
    pub(super) fn reveal_box(&mut self, area: [f32; 4]) {
        let camera = self.look_at();
        let [x, y, w, h] = camera.shown(self.view.get());
        let out =
            area[0] < x || area[1] < y || area[0] + area[2] > x + w || area[1] + area[3] > y + h;
        if out {
            let target = Camera::around(area, self.view.get(), AROUND);
            let scale = target.scale.min(camera.scale);
            let middle = [area[0] + area[2] / 2.0, area[1] + area[3] / 2.0];
            let view = self.view.get();
            self.camera = Some(Camera {
                at: [0, 1].map(|i| middle[i] - view[i] / scale / 2.0),
                scale,
            });
        }
    }

    /// The scale at which the drawing shows; 1 is life size.
    pub fn scale(&self) -> f32 {
        self.look_at().scale
    }

    /// The pixels of a picture of the drawing. The library decodes no files, so the host gives them,
    /// also for each picture of a drawing that it opens.
    pub fn set_pixels(&mut self, image: Id, pixels: Pixels) {
        self.pixels.insert(image, pixels);
    }

    /// The pictures of the drawing whose pixels the host has not given yet.
    pub fn missing_pixels(&self) -> impl Iterator<Item = (&Id, &CanvasImage)> {
        let images = self.canvas.images();
        images.filter(|(id, _)| !self.pixels.contains_key(*id))
    }

    /// Puts a picture of `size` pixels on the canvas, with its middle at `at`, a point of the drawing,
    /// or in the middle of the view.
    ///
    /// # Errors
    ///
    /// A picture without a size, or a canvas that is full.
    pub fn put_image(
        &mut self,
        image: CanvasImage,
        pixels: Pixels,
        size: (u32, u32),
        at: Option<[f32; 2]>,
    ) -> Result<Id, ModelError> {
        if size.0 == 0 || size.1 == 0 {
            return Err(ModelError::InvalidDomain);
        }
        self.stop();
        let at = at.unwrap_or_else(|| self.middle());
        let side = [size.0 as f32, size.1 as f32];
        let share = (PICTURE / side[0].max(side[1])).min(1.0);
        let [w, h] = side.map(|v| v * share);
        let before = self.canvas.clone();
        let picture = self.canvas.free_id("picture");
        self.canvas.add_image(picture.clone(), image)?;
        let id = self.canvas.free_id("image");
        let area = [at[0] - w / 2.0, at[1] - h / 2.0, w, h];
        let element = Element::new(id.clone(), Form::Image(picture.clone()), area);
        if let Err(error) = self.canvas.add(element) {
            self.canvas = before;
            return Err(error);
        }
        self.pixels.insert(picture, pixels);
        self.commit(before);
        self.tool = CanvasTool::Select;
        self.chosen = vec![id.clone()];
        Ok(id)
    }

    /// The point of the drawing in the middle of the view.
    pub(super) fn middle(&self) -> [f32; 2] {
        self.look_at().point(self.view.get().map(|v| v / 2.0))
    }

    /// All that is chosen together with an element: its group as a whole, or a part of the group that
    /// the user went into.
    pub(super) fn together(&self, element: &Element) -> Vec<Id> {
        whole(&self.canvas, &element.id, self.inside.as_ref())
    }

    /// The shared elements that a view of this part of the drawing needs.
    pub(super) fn seen(&self, [x, y, w, h]: [f32; 4]) -> impl Iterator<Item = &Rc<Element>> {
        self.canvas.shared().iter().filter(move |element| {
            // A turned box lies in the circle around it.
            let [left, top, wide, high] = element.area;
            let far = if element.angle == 0.0 {
                0.0
            } else {
                (wide.hypot(high) - wide.min(high)) / 2.0
            };
            // Lines are drawn a little outside, heads of arrows and curves a little more, and the label
            // of a line and the name of a frame stand beside the box.
            let far = far
                + 20.0
                + 4.0 * element.look.width
                + match &element.form {
                    Form::Line(_) => 140.0 + (wide + high) / 8.0,
                    Form::Frame(_) => 20.0 / self.look_at().scale,
                    _ => 0.0,
                };
            left - far <= x + w
                && left + wide + far >= x
                && top - far <= y + h
                && top + high + far >= y
        })
    }
}
