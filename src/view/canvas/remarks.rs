//! Conversations on the canvas: their marks on the drawing, and their list in a panel.

mod marks;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rune::{El, Tx};
use rune_kit::Kit;

pub(super) use marks::marks;

use super::panel::CanvasPanel;
use super::state::CanvasState;
use super::tool::CanvasTool;
use super::view::{CanvasEvent, Link};
use crate::model::base::{Id, ModelError, RequestId};
use crate::model::canvas::{
    Canvas, Element, Form, RemarkAct, RemarkChange, RemarkNote, RemarkSpot, Remarks, bounds,
    inside, outline,
};
use crate::model::time::{DAY_MS, Date, Instant, Zone};
use crate::view::comments::{Comment, CommentEvent, CommentThread, Comments, CommentsState};
use crate::view::messages::{CanvasMessages, CanvasRemarkMessages, Written};

/// The texts with which conversations are told, as the view was built last.
#[derive(Clone, Debug, PartialEq)]
struct Words {
    canvas: Rc<CanvasMessages>,
    own: CanvasRemarkMessages,
    written: Option<Written>,
}

impl Default for Words {
    fn default() -> Words {
        Words {
            canvas: Rc::new(CanvasMessages::default()),
            own: CanvasRemarkMessages::default(),
            written: None,
        }
    }
}

/// The conversations on a canvas and what the user does with them.
#[derive(Debug)]
pub(super) struct Talk {
    book: Remarks,
    list: CommentsState,
    /// The place of the comment that is being written.
    draft: Option<RemarkSpot>,
    /// The mark that is dragged, and the point of the drawing where it is.
    held: Option<(Id, [f32; 2])>,
    pub(super) hidden: bool,
    closed: bool,
    zone: Zone,
    /// Whether the field for a new comment gets the keyboard next.
    writes: bool,
    /// A point that shows as soon as the panel beside the drawing has its room.
    seeks: Option<[f32; 2]>,
    words: RefCell<Words>,
    /// Whether the list was made with other texts.
    stale: Cell<bool>,
}

impl Default for Talk {
    fn default() -> Talk {
        Talk {
            book: Remarks::new(),
            list: CommentsState::new("canvas/remarks"),
            draft: None,
            held: None,
            hidden: false,
            closed: false,
            zone: Zone::utc(),
            writes: false,
            seeks: None,
            words: RefCell::default(),
            stale: Cell::new(false),
        }
    }
}

impl Talk {
    /// Remembers the texts of the application.
    pub(super) fn learn(&self, canvas: &Rc<CanvasMessages>, kit: &Kit) {
        let words = Words {
            canvas: Rc::clone(canvas),
            own: kit.ext::<CanvasRemarkMessages>().into_owned(),
            written: Some(Written::of(kit)),
        };
        if *self.words.borrow() != words {
            self.stale.set(true);
            self.words.replace(words);
        }
    }

    pub(super) fn set_key(&mut self, key: String) {
        self.list.set_key(key);
    }

    /// The panel closes: a comment without words is given up.
    pub(super) fn put_away(&mut self) {
        if self.list.drop_empty_draft() {
            self.draft = None;
        }
    }

    /// When something was said, as people read it.
    fn told(&self, when: Instant, now: Option<Instant>) -> String {
        let words = self.words.borrow();
        let Some(written) = &words.written else {
            return String::new();
        };
        let wall = self.zone.wall_millis(when);
        let day = |wall: i64| Date::from_day_number(wall.div_euclid(DAY_MS));
        let (Some(date), today) = (day(wall), now.map(|now| self.zone.wall_millis(now))) else {
            return String::new();
        };
        let today = today.and_then(day);
        let minutes = wall.rem_euclid(DAY_MS) / 60_000;
        let clock = format!("{:02}:{:02}", minutes / 60, minutes % 60);
        if today == Some(date) {
            return clock;
        }
        let year = i32::from(date.year());
        let [month, of_month] = [date.month(), date.day()].map(|v| v.unsigned_abs());
        let day = if today.is_some_and(|today| today.year() == date.year()) {
            written.day_short(year, month, of_month)
        } else {
            written.day(year, month, of_month)
        };
        format!("{day}, {clock}")
    }
}

impl CanvasState {
    /// The conversations on the canvas. They are no part of the drawing and of its steps to undo; the host
    /// saves their [`Remarks::log`], such as with `write_remarks`.
    pub fn remarks(&self) -> &Remarks {
        &self.talk.book
    }

    /// Shows these conversations, such as those that the host saved.
    pub fn set_remarks(&mut self, remarks: Remarks) {
        self.talk.book = remarks;
        self.retell();
    }

    /// Takes in what someone else did with the conversations, whom the host knows as `by`: the value of a
    /// [`CanvasEvent::Remarked`] on their side. Gives whether something is different now. What came twice
    /// or too late does nothing, and nobody can change the comment of someone else.
    ///
    /// # Errors
    ///
    /// A change beyond the limits of [`Remarks::apply`], which does nothing.
    pub fn apply_remark(&mut self, change: &RemarkChange, by: &Id) -> Result<bool, ModelError> {
        let new = self.talk.book.apply(change, by)?;
        if new {
            self.retell();
        }
        Ok(new)
    }

    /// Takes in all that somebody else knows of the conversations, a [`Remarks::log`], for a user who comes
    /// later or missed something. Only for what comes from whom the host trusts. Gives whether something is
    /// different now.
    ///
    /// # Errors
    ///
    /// As in [`Remarks::catch_up`]. Nothing changes then.
    pub fn catch_up_remarks(&mut self, log: &[(Id, RemarkChange)]) -> Result<bool, ModelError> {
        let new = self.talk.book.catch_up(log)?;
        if new {
            self.retell();
        }
        Ok(new)
    }

    /// Whether conversations can only be read. Otherwise everyone can write whom the host named in
    /// [`Self::set_people`], also on a drawing that is read only.
    pub fn set_remarks_closed(&mut self, closed: bool) {
        self.talk.closed = closed;
        if closed && self.tool == CanvasTool::Comment {
            self.set_tool(CanvasTool::Select);
        }
    }

    /// The time zone in which times are written. It is that of UTC until the host says another one.
    pub fn set_zone(&mut self, zone: Zone) {
        self.talk.zone = zone;
        self.retell();
    }

    /// Whether the user can write comments.
    pub(super) fn talks(&self) -> bool {
        cfg!(feature = "canvas-comments") && !self.talk.closed && self.people().me().is_some()
    }

    /// Whether there is something to show of conversations.
    pub(super) fn hears(&self) -> bool {
        self.talks() || (cfg!(feature = "canvas-comments") && !self.talk.book.is_empty())
    }

    /// Makes the list new if its texts were those of another language.
    pub(super) fn retell_stale(&mut self) {
        if self.talk.stale.take() {
            self.retell();
        }
    }

    /// The drawing is not as it was `before`.
    pub(super) fn talk_on(&mut self, before: &Canvas) {
        if !self.talk.book.is_empty() {
            self.talk.book.let_go(before, &self.canvas);
            self.retell();
        }
    }

    /// Makes the list new from the conversations, the drawing and the people.
    pub(super) fn retell(&mut self) {
        let talk = &self.talk;
        let words = talk.words.borrow().clone();
        let elements: std::collections::HashMap<&Id, &Element> = if talk.book.is_empty() {
            Default::default()
        } else {
            self.canvas.elements().map(|e| (&e.id, e)).collect()
        };
        let me = self.people().me();
        let threads = talk.book.threads().iter().map(|thread| CommentThread {
            id: thread.id().clone(),
            about: match &thread.spot().on {
                None => words.own.ground.clone(),
                Some((id, _)) => elements.get(id).map_or_else(
                    || words.own.gone.clone(),
                    |element| self.called(element, &words.canvas),
                ),
            },
            lost: false,
            resolved: thread.is_resolved(),
            comments: thread
                .notes()
                .iter()
                .map(|remark| Comment {
                    id: remark.note.id.clone(),
                    author: self.name_of(&remark.author, &remark.note.name, &words.own),
                    when: remark
                        .note
                        .when
                        .map_or_else(String::new, |when| talk.told(when, self.now)),
                    text: remark.note.text.clone(),
                    edited: remark.is_edited(),
                    own: me == Some(&remark.author),
                })
                .collect(),
        });
        let mut threads: Vec<CommentThread> = threads.collect();
        for thread in &mut threads {
            // A text that is written on an element can be longer than a comment.
            let end = thread.about.floor_char_boundary(ABOUT);
            thread.about.truncate(end);
        }
        // The conversations have the same limits as the list.
        let _ = self.talk.list.set_threads(threads);
    }

    /// The name of someone: that of the host counts before the one that came with a comment.
    fn name_of(&self, id: &Id, told: &str, words: &CanvasRemarkMessages) -> String {
        let known = self.people().get(id).map(|person| person.name());
        let name = known.unwrap_or(told).trim();
        if name.is_empty() {
            words.someone.clone()
        } else {
            name.to_owned()
        }
    }

    /// Where a conversation at this point belongs: on the element there, also within one that is only an
    /// outline, or on the ground.
    fn spot_at(&self, at: [f32; 2], reach: f32) -> RemarkSpot {
        let found = self.found(at, reach, false);
        let found = found.or_else(|| self.found(at, reach, true));
        let around = || {
            let mut all = self.canvas.elements().rev();
            all.find(|element| {
                let open = matches!(element.form, Form::Line(_) | Form::Pen(_));
                !open && inside(at, &outline(element).0)
            })
        };
        match found.or_else(around) {
            Some(element) => RemarkSpot::on(element, at),
            None => RemarkSpot::free(at),
        }
    }

    /// Asks for a comment about a place.
    pub(super) fn begin_remark(&mut self, spot: RemarkSpot) -> bool {
        if !self.talks() {
            return false;
        }
        let messages = self.talk.words.borrow().clone();
        let element = spot.on.as_ref().and_then(|(id, _)| self.canvas.get(id));
        let about = element.map_or_else(
            || messages.own.ground.clone(),
            |element| self.called(element, &messages.canvas),
        );
        let seeks = spot.at;
        #[cfg(feature = "canvas-comments")]
        if !self.panel_is_open(CanvasPanel::Remarks) {
            self.set_panel(CanvasPanel::Remarks, true);
            self.talk.seeks = Some(seeks);
        }
        if !self.talk.list.start_quietly(about) {
            return false;
        }
        self.talk.hidden = false;
        self.talk.draft = Some(spot);
        self.talk.writes = true;
        true
    }

    /// Asks for a comment about what is there.
    pub(super) fn remark_at(&mut self, at: [f32; 2], reach: f32) -> bool {
        let spot = self.spot_at(at, reach);
        self.begin_remark(spot)
    }

    /// Asks for a comment about what is chosen, or takes the tool for one.
    pub(super) fn remark_chosen(&mut self) -> bool {
        if !self.talks() {
            return false;
        }
        let spot = self.picked().last().map(|element| {
            let [x, y, w, _] = bounds(element);
            RemarkSpot::on(element, [x + w, y])
        });
        match spot {
            Some(spot) => self.begin_remark(spot),
            None => {
                self.set_tool(CanvasTool::Comment);
                true
            }
        }
    }

    /// Whether the field for a new comment gets the keyboard now, and its key.
    pub(super) fn wants_words(&mut self) -> Option<String> {
        std::mem::take(&mut self.talk.writes).then(|| self.talk.list.new_key())
    }

    /// Does something with the conversations as the user.
    fn remark(&mut self, act: RemarkAct) -> Option<RemarkChange> {
        let me = self.people().me().filter(|_| self.talks())?.clone();
        let change = self.talk.book.change(act);
        let done = self.apply_remark(&change, &me);
        (done == Ok(true)).then_some(change)
    }

    /// A comment of the user.
    fn own_note(&self, text: String) -> RemarkNote {
        let me = self.people().me();
        let name = me.and_then(|me| self.people().get(me));
        RemarkNote {
            id: self.free_remark(),
            name: name.map(|p| p.name().to_owned()).unwrap_or_default(),
            when: self.now,
            text,
        }
    }

    fn free_remark(&self) -> Id {
        let nobody = Id::new("");
        let me = self.people().me().unwrap_or(&nobody);
        self.talk.book.free_id(me, self.now)
    }

    /// Moves the drawing just so far that a point of it shows, with room around it.
    fn show_point(&mut self, at: [f32; 2]) {
        let place = self.look_at().place(at);
        let view = self.view.get();
        let by = [0, 1].map(|i| {
            let edge = EDGE.min(view[i] / 2.0);
            place[i].clamp(edge, view[i] - edge) - place[i]
        });
        if by != [0.0; 2] {
            self.camera_mut().pan(by);
        }
    }

    /// The view has another size now.
    pub(super) fn seek(&mut self, view: [f32; 2]) {
        if let Some(at) = self.talk.seeks.take() {
            self.view.set(view);
            self.show_point(at);
        }
    }

    /// Opens a conversation in the list and shows its place.
    fn open_remark(&mut self, id: &Id) {
        let places = self.talk.book.places(&self.canvas);
        let threads = self.talk.book.threads();
        let at = threads.iter().position(|thread| thread.id() == id);
        if let Some(at) = at.and_then(|at| places.get(at)) {
            self.show_point(*at);
            #[cfg(feature = "canvas-comments")]
            if !self.panel_is_open(CanvasPanel::Remarks) {
                self.talk.seeks = Some(*at);
            }
        }
        #[cfg(feature = "canvas-comments")]
        self.set_panel(CanvasPanel::Remarks, true);
    }

    /// Puts a conversation at another place.
    fn move_remark(&mut self, id: &Id, to: [f32; 2], reach: f32) -> Option<RemarkChange> {
        let spot = self.spot_at(to, reach);
        self.remark(RemarkAct::Move(id.clone(), spot))
    }

    /// Does what the user did in the list. The answer to the list, and the change for the others.
    fn said(&mut self, event: CommentEvent) -> Option<(RequestId, Option<RemarkChange>)> {
        let (request, change) = match event {
            CommentEvent::Add { request, text } => {
                let spot = self.talk.draft.clone()?;
                let note = self.own_note(text);
                let id = note.id.clone();
                let change = self.remark(RemarkAct::Begin(id, spot, note));
                if change.is_some() {
                    self.talk.draft = None;
                }
                (request, change)
            }
            CommentEvent::Reply {
                request,
                thread,
                text,
            } => {
                let note = self.own_note(text);
                (request, self.remark(RemarkAct::Answer(thread, note)))
            }
            CommentEvent::Edit {
                request,
                thread,
                comment,
                text,
            } => {
                let act = RemarkAct::Rewrite(thread, comment, text);
                (request, self.remark(act))
            }
            CommentEvent::Delete {
                request,
                thread,
                comment,
            } => (request, self.remark(RemarkAct::Remove(thread, comment))),
            CommentEvent::Resolve {
                request,
                thread,
                resolved,
            } => (request, self.remark(RemarkAct::Resolve(thread, resolved))),
            CommentEvent::Discarded => {
                self.talk.draft = None;
                return None;
            }
            CommentEvent::Opened(id) => {
                self.open_remark(&id);
                return None;
            }
        };
        Some((request, change))
    }
}

/// The most bytes of the name of a place.
const ABOUT: usize = 1_000;
/// The room between a place that is shown and the edge of the view, in points.
const EDGE: f32 = 60.0;

impl<S: 'static> Link<S> {
    /// Tells the host what the others need to know.
    fn tell(&self, s: &mut S, change: Option<RemarkChange>, tx: &mut Tx) {
        if let (Some(emit), Some(change)) = (&self.emit, change) {
            emit(s, CanvasEvent::Remarked(change), tx);
        }
    }

    fn talk(&self, s: &mut S, event: CommentEvent, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let adds = matches!(event, CommentEvent::Add { .. });
        let Some((request, change)) = state.said(event) else {
            return;
        };
        let list = &mut state.talk.list;
        let _ = match &change {
            Some(_) => list.done(request),
            None => {
                let full = state.talk.words.borrow().own.full.clone();
                list.failed(request, full)
            }
        };
        if let Some(change) = change.as_ref().filter(|_| adds) {
            state.talk.list.show(change.act.thread(), tx);
        }
        self.tell(s, change, tx);
    }

    /// Opens the conversation of a mark.
    fn open_mark(&self, s: &mut S, id: &Id, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.open_remark(id);
        state.talk.list.show(id, tx);
    }
}

/// The list of the conversations, for the panel.
pub(super) fn list<S: 'static>(link: &Link<S>, s: &S, kit: &Kit) -> El {
    let (get, get_mut, does) = (link.get, link.get_mut, link.clone());
    let list = Comments::new(
        move |s: &S| &get(s).talk.list,
        move |s: &mut S| &mut get_mut(s).talk.list,
    )
    .untitled();
    let list = if get(s).talks() {
        list.on_event(move |s: &mut S, event, tx| does.talk(s, event, tx))
    } else {
        list
    };
    list.build(s, kit)
}
