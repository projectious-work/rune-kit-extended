//! The marks of a view and what the user does with them.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

use rune::TextEdit;

use super::measure::Want;
use super::place::Known;
use super::scene::{Area, Scene};
use super::talk::Told;
use crate::model::base::{Applied, Id, ModelError, RequestId};
use crate::model::marks::{MARK_TINTS, Mark, MarkAnchor, MarkBook, MarkChange, MarkKind};
use crate::model::time::{Instant, Zone};
use crate::view::comments::{CommentLimits, CommentsState};
use crate::view::patterns::Fold;

/// The most words that wait to be found at once. Others follow.
const WANTS: usize = 60;
/// The most words whose places are remembered.
const KNOWN: usize = 4_000;

/// Whether what a mark is on is there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum MarkStanding {
    /// It is in the view.
    #[default]
    Here,
    /// It does not show now, such as a row further down or another page.
    Away,
    /// It is gone, or its text is another one.
    Lost,
}

/// What the user chose for a mark: an element, a part that the view told, or words of one.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Pick {
    /// The name of the element.
    pub(super) name: Rc<str>,
    /// The part of it that the view told.
    pub(super) part: Option<MarkAnchor>,
    pub(super) range: Option<Range<usize>>,
    /// In shares of the element, or of the part.
    pub(super) area: Option<Area>,
}

/// A place between two letters.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Caret {
    pub(super) name: Rc<str>,
    pub(super) part: Option<MarkAnchor>,
    pub(super) byte: usize,
}

/// What is chosen for the next mark.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Draft {
    pub(super) picks: Vec<Pick>,
    /// The line around it that the pointer draws, from the corner of the stage.
    pub(super) drawn: Option<Area>,
    /// Where the choice of words began.
    pub(super) from: Option<Caret>,
    /// The words that the keys chose: the first one, and the one that moves.
    pub(super) words: Option<[usize; 2]>,
    /// Whether it becomes a mark as soon as the places of its words are known.
    pub(super) ready: bool,
    /// What is said once it is a mark.
    pub(super) made: Option<Rc<str>>,
}

/// A change that the host has not answered yet, with the request of the list of comments.
#[derive(Debug)]
struct Waiting {
    request: RequestId,
    change: MarkChange,
    comment: Option<RequestId>,
}

/// The user who marks.
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Writer {
    pub(super) id: Id,
    pub(super) name: String,
}

/// The state of a [`MarkLayer`](super::MarkLayer). The host keeps it, one for each thing that has
/// marks of its own, such as a file. Its debug output contains no words.
pub struct MarksState {
    pub(super) key: String,
    pub(super) book: MarkBook,
    pub(super) list: CommentsState,
    pub(super) tool: Option<MarkKind>,
    /// The color that the user took.
    tint: Option<u8>,
    pub(super) writer: Option<Writer>,
    pub(super) now: Option<Instant>,
    pub(super) zone: Zone,
    pub(super) active: Option<Id>,
    pub(super) hidden: bool,
    pub(super) listed: bool,
    pub(super) bare: bool,
    next: u64,
    waiting: Vec<Waiting>,
    pub(super) failed: Option<String>,
    pub(super) scene: Rc<Scene>,
    pub(super) known: Known,
    pending: HashSet<(Rc<str>, usize, usize)>,
    /// What the last build could not place yet.
    pub(super) wants: RefCell<Vec<Want>>,
    /// Counts how often the view was built.
    pub(super) builds: Cell<u64>,
    /// How often the layer still looks for what came after the last build.
    pub(super) late: Cell<u8>,
    pub(super) draft: Draft,
    /// The mark that gets another place.
    pub(super) moving: Option<Id>,
    /// A mark that shows, and whether its field for a comment gets the keyboard.
    pub(super) seeks: Option<(Id, bool)>,
    pub(super) standing: HashMap<Id, MarkStanding>,
    pub(super) fold: Fold,
    pub(super) label: TextEdit,
    pub(super) told: RefCell<Told>,
    pub(super) stale: Cell<bool>,
}

impl std::fmt::Debug for MarksState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MarksState")
            .field("key", &self.key)
            .field("marks", &self.book.marks().len())
            .field("tool", &self.tool)
            .finish_non_exhaustive()
    }
}

impl MarksState {
    /// No marks, with the element key `key`.
    pub fn new(key: impl Into<String>) -> MarksState {
        let key = key.into();
        let mut list = CommentsState::new(format!("{key}/comments"));
        list.set_limits(CommentLimits {
            threads: crate::model::marks::MARKS,
            comments: crate::model::marks::MARK_NOTES,
            text_bytes: crate::model::marks::MARK_TEXT,
        });
        MarksState {
            key,
            book: MarkBook::new(),
            list,
            tool: None,
            tint: None,
            writer: None,
            now: None,
            zone: Zone::utc(),
            active: None,
            hidden: false,
            listed: false,
            bare: false,
            next: 0,
            waiting: Vec::new(),
            failed: None,
            scene: Rc::default(),
            known: Known::new(),
            pending: HashSet::new(),
            wants: RefCell::default(),
            builds: Cell::new(0),
            late: Cell::new(0),
            draft: Draft::default(),
            moving: None,
            seeks: None,
            standing: HashMap::new(),
            fold: Fold::default(),
            label: TextEdit::default(),
            told: RefCell::default(),
            stale: Cell::new(false),
        }
    }

    /// The marks.
    pub fn marks(&self) -> &MarkBook {
        &self.book
    }

    /// Shows these marks, such as those that the host saved. What waits for an answer is forgotten.
    pub fn set_marks(&mut self, marks: MarkBook) {
        self.book = marks;
        self.waiting.clear();
        self.after();
    }

    /// Takes in what someone else did, such as on another computer. The host has checked that they
    /// may.
    ///
    /// # Errors
    ///
    /// Those of [`MarkBook::apply`]. Nothing changes then.
    pub fn apply(&mut self, change: &MarkChange) -> Result<(), ModelError> {
        self.book.apply(change)?;
        self.after();
        Ok(())
    }

    /// Who marks and writes now. Nobody can mark before the host says it.
    pub fn set_user(&mut self, id: Id, name: impl Into<String>) {
        let mut name = name.into();
        name.truncate(name.floor_char_boundary(crate::model::marks::MARK_NAME));
        self.writer = Some(Writer { id, name });
        self.after();
    }

    /// Nobody can mark or write from now on.
    pub fn clear_user(&mut self) {
        self.writer = None;
        self.set_tool(None);
        self.after();
    }

    /// The time now, which marks and comments get. The host says it from time to time, such as before
    /// it builds the view.
    pub fn set_now(&mut self, now: Option<Instant>) {
        self.now = now;
    }

    /// The time zone in which times are written. It is that of UTC until the host says another one.
    pub fn set_zone(&mut self, zone: Zone) {
        self.zone = zone;
        self.after();
    }

    /// The tool that the user has taken.
    pub fn tool(&self) -> Option<MarkKind> {
        self.tool
    }

    /// Takes a tool, or puts it away with `None`.
    pub fn set_tool(&mut self, tool: Option<MarkKind>) {
        self.tool = tool.filter(|_| self.writer.is_some());
        self.draft = Draft::default();
        self.moving = None;
        self.hidden &= self.tool.is_none();
    }

    /// The color of the next mark, from 0 to 5: the one that the user took last, or else one that
    /// fits the tool.
    pub fn tint(&self) -> u8 {
        let light = self.tool == Some(MarkKind::Highlight);
        self.tint.unwrap_or(u8::from(light))
    }

    /// Takes another color for the next mark.
    pub fn set_tint(&mut self, tint: u8) {
        self.tint = Some(tint.min(MARK_TINTS - 1));
    }

    /// The mark that is chosen.
    pub fn active(&self) -> Option<&Id> {
        self.active.as_ref()
    }

    /// Chooses a mark and brings it into view. `false` if there is none.
    pub fn show(&mut self, mark: &Id) -> bool {
        let there = self.book.get(mark).is_some();
        if there {
            self.choose(Some(mark.clone()));
            self.seeks = Some((mark.clone(), false));
        }
        there
    }

    /// Whether the marks show on the view.
    pub fn is_shown(&self) -> bool {
        !self.hidden
    }

    /// Shows the marks on the view, or hides them.
    pub fn set_shown(&mut self, shown: bool) {
        self.hidden = !shown;
        if self.hidden {
            self.set_tool(None);
            self.hidden = true;
        }
    }

    /// Whether the comments show beside the view.
    pub fn is_listed(&self) -> bool {
        self.listed
    }

    /// Shows the comments beside the view, or hides them.
    pub fn set_listed(&mut self, listed: bool) {
        self.listed = listed;
    }

    /// Whether what a mark is on is there. `None` without such a mark.
    pub fn standing(&self, mark: &Id) -> Option<MarkStanding> {
        self.book.get(mark)?;
        Some(self.standing.get(mark).copied().unwrap_or_default())
    }

    /// The comments, such as for a place of their own outside the layer. Their events belong to the
    /// layer, which has to be there too.
    pub fn comments(&self) -> &CommentsState {
        &self.list
    }

    /// The host has done what the request asked for.
    pub fn done(&mut self, request: RequestId) -> Applied {
        let Some(at) = self.waiting.iter().position(|w| w.request == request) else {
            return Applied::Stale;
        };
        let Waiting {
            change, comment, ..
        } = self.waiting.remove(at);
        if let Some(comment) = comment {
            let _ = self.list.done(comment);
        }
        if let Err(error) = self.book.apply(&change) {
            self.failed = Some(error.to_string());
        } else if let MarkChange::Add(mark) = &change {
            let writes = mark.kind == MarkKind::Pin;
            self.choose(Some(mark.id.clone()));
            self.seeks = Some((mark.id.clone(), writes));
            self.listed = true;
        }
        self.after();
        Applied::Accepted
    }

    /// The host could not do it; the reason is for the user.
    pub fn failed(&mut self, request: RequestId, reason: impl Into<String>) -> Applied {
        let Some(at) = self.waiting.iter().position(|w| w.request == request) else {
            return Applied::Stale;
        };
        let waiting = self.waiting.remove(at);
        let mut reason = reason.into();
        reason.truncate(reason.floor_char_boundary(crate::model::marks::MARK_NAME));
        match waiting.comment {
            Some(comment) => {
                let _ = self.list.failed(comment, reason);
            }
            None => self.failed = Some(reason),
        }
        Applied::Accepted
    }

    /// Notes a change that goes to the host.
    pub(super) fn begin(&mut self, change: MarkChange, comment: Option<RequestId>) -> RequestId {
        self.next += 1;
        let request = RequestId(self.next);
        self.failed = None;
        self.waiting.push(Waiting {
            request,
            change,
            comment,
        });
        request
    }

    /// Whether a mark like this waits for the host already.
    pub(super) fn adds(&self, mark: &Mark) -> bool {
        self.waiting.iter().any(
            |w| matches!(&w.change, MarkChange::Add(own) if own.kind == mark.kind && own.spots == mark.spots),
        )
    }

    /// A new identity, unique also among those that others give at the same time.
    pub(super) fn fresh(&mut self, me: &Id) -> Id {
        self.next += 1;
        let now = self.now.map_or(0, |now| now.millis());
        let at = self.book.marks().len();
        Id::new(format!("{}-{now}-{at}-{}", me.as_str(), self.next))
    }

    pub(super) fn choose(&mut self, mark: Option<Id>) {
        let label = mark.as_ref().and_then(|id| self.book.get(id));
        self.label = TextEdit::new(label.map_or("", |mark| mark.label.as_str()));
        self.active = mark;
    }

    /// Words that were not found yet and that nobody looks for, which the caller does now.
    pub(super) fn take_wants(&mut self) -> Vec<Want> {
        let mut out = Vec::new();
        for want in self.wants.take() {
            let key = (Rc::clone(&want.name), want.range.start, want.range.end);
            if out.len() < WANTS && self.pending.insert(key) {
                out.push(want);
            }
        }
        out
    }

    /// Remembers where words are.
    pub(super) fn learn(&mut self, found: Vec<(Want, Vec<Area>)>) {
        if self.known.len() > KNOWN {
            self.known.clear();
        }
        for (want, boxes) in found {
            let key = (want.name, want.range.start, want.range.end);
            self.pending.remove(&key);
            let writing = want.writing;
            self.known
                .insert(key, super::measure::Lines { writing, boxes });
        }
    }

    /// The marks are other ones.
    fn after(&mut self) {
        if self
            .active
            .as_ref()
            .is_some_and(|id| self.book.get(id).is_none())
        {
            self.active = None;
        }
        self.moving.take_if(|id| self.book.get(id).is_none());
        self.standing.retain(|id, _| self.book.get(id).is_some());
        self.retell();
    }
}
