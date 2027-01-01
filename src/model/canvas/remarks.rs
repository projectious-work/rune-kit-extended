//! Conversations about places of a drawing, which several people hold at the same time.
//!
//! Everything that someone does is a [`RemarkChange`]. The host sends it to the others, and there it goes
//! into [`Remarks::apply`]. Who comes later gets [`Remarks::log`] into [`Remarks::catch_up`]. Whoever
//! has the same changes has the same conversations, in whatever order the changes came and however often.

mod file;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet, HashSet};

pub use file::{read_remarks, write_remarks};

use super::element::Element;
use super::geometry::turned;
use super::{Canvas, geometry};
use crate::model::base::{Id, ModelError};
use crate::model::time::Instant;

/// The most conversations on a canvas.
pub const REMARKS: usize = 2_000;
/// The most comments of one conversation.
pub const REMARK_NOTES: usize = 200;
/// The most bytes of one comment.
pub const REMARK_TEXT: usize = 10_000;
/// The most bytes of a name or an identity.
const NAME: usize = 200;
/// How many times as many may have been taken away as may be there.
const GONE: usize = 10;
/// The most changes that wait for what they belong to.
const EARLY: usize = 5_000;
/// The most changes of one person that wait, so that nobody pushes out those of the others.
const EARLY_OF_ONE: usize = 500;
/// How far a stamp may be ahead of all that is known, so that one change cannot use up all stamps.
const AHEAD: u64 = 1 << 32;
/// The greatest stamp, which a number in a file can still hold.
const STAMPS: u64 = 1 << 53;
/// The farthest place, in points.
const FAR: f32 = 1_000_000.0;

/// Where a conversation is.
#[derive(Clone, Debug, PartialEq)]
pub struct RemarkSpot {
    /// The point of the drawing; with an element, where it was last seen.
    pub at: [f32; 2],
    /// The element that it goes along with, and the place in its box as shares of width and height.
    pub on: Option<(Id, [f32; 2])>,
}

impl RemarkSpot {
    /// A point of the drawing.
    pub fn free(at: [f32; 2]) -> RemarkSpot {
        RemarkSpot { at, on: None }
    }

    /// A point on an element, which moves, grows and turns with it.
    pub fn on(element: &Element, at: [f32; 2]) -> RemarkSpot {
        let [x, y, w, h] = element.area;
        let own = turned(at, geometry::middle(element.area), -element.angle);
        let share = [(own[0] - x) / w.max(1.0), (own[1] - y) / h.max(1.0)];
        RemarkSpot {
            at,
            on: Some((element.id.clone(), share)),
        }
    }

    /// Where it is now, if `element` is the one that it goes along with.
    pub fn place(&self, element: Option<&Element>) -> [f32; 2] {
        let (Some((_, share)), Some(element)) = (&self.on, element) else {
            return self.at;
        };
        let [x, y, w, h] = element.area;
        let at = [x + share[0] * w.max(1.0), y + share[1] * h.max(1.0)];
        turned(at, geometry::middle(element.area), element.angle)
    }

    fn check(&self) -> Result<(), ModelError> {
        let (id, share) = match &self.on {
            Some((id, share)) => (Some(id), *share),
            None => (None, [0.0; 2]),
        };
        let mut all = self.at.iter().chain(&share);
        if let Some(index) = all.position(|v| !v.is_finite()) {
            return Err(ModelError::NonFinite { index });
        }
        let far = self.at.iter().chain(&share).any(|v| v.abs() > FAR);
        if far || id.is_some_and(|id| id.as_str().len() > NAME) {
            return Err(ModelError::LimitExceeded { limit: "remarks" });
        }
        Ok(())
    }
}

/// A new comment.
#[derive(Clone, PartialEq, Eq)]
pub struct RemarkNote {
    /// The identity.
    pub id: Id,
    /// The name of who wrote it, for those who do not know them any more.
    pub name: String,
    /// When it was written, if the host said the time.
    pub when: Option<Instant>,
    /// The words.
    pub text: String,
}

impl std::fmt::Debug for RemarkNote {
    /// Without the name and the words, which may be confidential.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut out = f.debug_struct("RemarkNote");
        out.field("id", &self.id).finish_non_exhaustive()
    }
}

/// What someone does with the conversations.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub enum RemarkAct {
    /// Begins a conversation with its first comment.
    Begin(Id, RemarkSpot, RemarkNote),
    /// Answers in a conversation.
    Answer(Id, RemarkNote),
    /// Changes the words of an own comment: the conversation, the comment and the new words.
    Rewrite(Id, Id, String),
    /// Takes an own comment away; with the first one the whole conversation.
    Remove(Id, Id),
    /// Says that a conversation is done, or that it goes on.
    Resolve(Id, bool),
    /// Puts a conversation at another place.
    Move(Id, RemarkSpot),
}

impl std::fmt::Debug for RemarkAct {
    /// Without the words, which may be confidential.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            RemarkAct::Begin(..) => "Begin",
            RemarkAct::Answer(..) => "Answer",
            RemarkAct::Rewrite(..) => "Rewrite",
            RemarkAct::Remove(..) => "Remove",
            RemarkAct::Resolve(..) => "Resolve",
            RemarkAct::Move(..) => "Move",
        };
        f.debug_tuple(name).field(self.thread()).finish()
    }
}

impl RemarkAct {
    /// The conversation that it is about.
    pub fn thread(&self) -> &Id {
        match self {
            RemarkAct::Begin(id, ..)
            | RemarkAct::Answer(id, _)
            | RemarkAct::Rewrite(id, ..)
            | RemarkAct::Remove(id, _)
            | RemarkAct::Resolve(id, _)
            | RemarkAct::Move(id, _) => id,
        }
    }

    fn check(&self) -> Result<(), ModelError> {
        let limit = || Err(ModelError::LimitExceeded { limit: "remarks" });
        let long = |id: &Id| id.as_str().len() > NAME;
        let note = match self {
            RemarkAct::Begin(_, spot, note) => {
                spot.check()?;
                Some(note)
            }
            RemarkAct::Answer(_, note) => Some(note),
            RemarkAct::Move(_, spot) => {
                spot.check()?;
                None
            }
            RemarkAct::Rewrite(_, note, text) => {
                if long(note) || text.len() > REMARK_TEXT {
                    return limit();
                }
                None
            }
            RemarkAct::Remove(_, note) if long(note) => return limit(),
            RemarkAct::Remove(..) | RemarkAct::Resolve(..) => None,
        };
        let note_long =
            note.is_some_and(|n| long(&n.id) || n.name.len() > NAME || n.text.len() > REMARK_TEXT);
        if long(self.thread()) || note_long {
            return limit();
        }
        Ok(())
    }
}

/// One change of the conversations, as a value that the host sends to the others.
#[derive(Clone, Debug, PartialEq)]
pub struct RemarkChange {
    /// Tells later from earlier: greater than all that its author had seen.
    pub stamp: u64,
    /// What was done.
    pub act: RemarkAct,
}

/// When something was set, and by whom: of two at the same time everyone takes the same one.
type Stamp = (u64, Id);

/// A comment as it is now.
#[derive(Clone, PartialEq)]
pub struct Remark {
    /// What was written, with the words of now.
    pub note: RemarkNote,
    /// Who wrote it.
    pub author: Id,
    since: u64,
    rewritten: Option<Stamp>,
}

impl std::fmt::Debug for Remark {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Remark").field(&self.note.id).finish()
    }
}

impl Remark {
    /// Whether the words were changed later.
    pub fn is_edited(&self) -> bool {
        self.rewritten.is_some()
    }
}

/// A conversation as it is now.
#[derive(Clone, Debug, PartialEq)]
pub struct RemarkThread {
    id: Id,
    spot: RemarkSpot,
    placed: Stamp,
    resolved: bool,
    settled: Option<Stamp>,
    /// The first one began the conversation; the others stand in the order of their stamps.
    notes: Vec<Remark>,
    gone: BTreeMap<Id, Stamp>,
}

impl RemarkThread {
    /// The identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Where it is.
    pub fn spot(&self) -> &RemarkSpot {
        &self.spot
    }

    /// Whether it is done.
    pub fn is_resolved(&self) -> bool {
        self.resolved
    }

    /// The comments, from the first to the last. There is always one.
    pub fn notes(&self) -> &[Remark] {
        &self.notes
    }

    fn answer(&mut self, note: RemarkNote, stamp: Stamp) -> Result<bool, ModelError> {
        let known =
            self.gone.contains_key(&note.id) || self.notes.iter().any(|n| n.note.id == note.id);
        if known {
            return Ok(false);
        }
        // What was taken away still counts for a while, so that it cannot grow without end.
        if self.notes.len() >= REMARK_NOTES || self.gone.len() >= GONE * REMARK_NOTES {
            return Err(ModelError::LimitExceeded { limit: "remarks" });
        }
        let key = |r: &Remark| (r.since, r.author.clone(), r.note.id.clone());
        let new = Remark {
            note,
            author: stamp.1,
            since: stamp.0,
            rewritten: None,
        };
        let own = key(&new);
        let at = self.notes[1..].partition_point(|r| key(r) < own);
        self.notes.insert(at + 1, new);
        Ok(true)
    }
}

/// Refuses what no change can be.
fn check(change: &RemarkChange, by: &Id) -> Result<(), ModelError> {
    change.act.check()?;
    if change.stamp > STAMPS || by.as_str().len() > NAME {
        return Err(ModelError::LimitExceeded { limit: "remarks" });
    }
    Ok(())
}

/// What came of a change.
enum Came {
    /// Something is different now.
    New,
    /// Nothing is: it was known, is older than what is there, or was not allowed.
    Old,
    /// What it belongs to is not there yet.
    Early,
}

/// The conversations on a canvas. They are no part of the drawing: undoing a step takes no words of others
/// away.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Remarks {
    threads: Vec<RemarkThread>,
    /// The conversations that were taken away, with who did it.
    gone: BTreeMap<Id, (Id, Stamp)>,
    /// Changes of conversations or comments that did not arrive yet.
    early: Vec<(Id, RemarkChange)>,
    last: u64,
}

impl Remarks {
    /// No conversations.
    pub fn new() -> Remarks {
        Remarks::default()
    }

    /// The conversations, in the order in which they began.
    pub fn threads(&self) -> &[RemarkThread] {
        &self.threads
    }

    /// One of them.
    pub fn get(&self, id: &Id) -> Option<&RemarkThread> {
        self.threads.iter().find(|thread| thread.id == *id)
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.threads.is_empty()
    }

    /// The change that does this now, later than all that are known. It still has to be applied.
    pub fn change(&self, act: RemarkAct) -> RemarkChange {
        RemarkChange {
            stamp: (self.last + 1).min(STAMPS),
            act,
        }
    }

    /// An identity for something new of this person, which no other has.
    pub fn free_id(&self, by: &Id, when: Option<Instant>) -> Id {
        let when = when.map_or(0, Instant::millis);
        let tail = format!("/{when}/{}", self.last + 1);
        let mut name = by.to_string();
        // Names that begin the same way are told apart by the time and the stamp.
        name.truncate(name.floor_char_boundary(NAME - tail.len()));
        Id::new(name + &tail)
    }

    /// Takes a change of a person in; `by` is who the host knows it to come from, not who it says.
    /// Gives whether something is different now: a change that is known already, that came too late, or
    /// that would rewrite or remove the comment of someone else does nothing. All that others know,
    /// such as a file, goes into [`Self::catch_up`].
    ///
    /// # Errors
    ///
    /// `limit_exceeded` or `non_finite` for a change beyond the limits, which does nothing either.
    pub fn apply(&mut self, change: &RemarkChange, by: &Id) -> Result<bool, ModelError> {
        check(change, by)?;
        if change.stamp > self.last.saturating_add(AHEAD) {
            return Err(ModelError::LimitExceeded { limit: "remarks" });
        }
        self.enter(change, by)
    }

    /// Takes in all that somebody else knows, a [`Remarks::log`], from a file or for a user who comes later
    /// or missed something. Its stamps may be far ahead of what is known here, so the host calls this only
    /// with what comes from whom it trusts, such as its own server. Gives whether something is different
    /// now. Conversations and comments for which there is no room are left out.
    ///
    /// # Errors
    ///
    /// `limit_exceeded` or `non_finite` if one of the changes is beyond the limits. Nothing changes then.
    pub fn catch_up(&mut self, log: &[(Id, RemarkChange)]) -> Result<bool, ModelError> {
        for (by, change) in log {
            check(change, by)?;
        }
        let mut new = false;
        for (by, change) in log {
            new |= self.enter(change, by).unwrap_or(false);
        }
        Ok(new)
    }

    fn enter(&mut self, change: &RemarkChange, by: &Id) -> Result<bool, ModelError> {
        let came = self.take(change, by)?;
        self.last = self.last.max(change.stamp);
        match came {
            Came::Old => Ok(false),
            Came::Early => {
                self.wait(change, by);
                Ok(false)
            }
            Came::New => {
                if matches!(change.act, RemarkAct::Begin(..) | RemarkAct::Answer(..)) {
                    self.join_early(change.act.thread());
                }
                Ok(true)
            }
        }
    }

    /// Keeps a change for later. Where one person has too many, their oldest one goes; where all have too
    /// many together, the new one.
    fn wait(&mut self, change: &RemarkChange, by: &Id) {
        let waits = (by.clone(), change.clone());
        if self.early.contains(&waits) {
            return;
        }
        let own = |(_, (who, _)): &(usize, &(Id, RemarkChange))| who == by;
        let mut own = self.early.iter().enumerate().filter(own).map(|(at, _)| at);
        let first = own.next();
        if let Some(first) = first
            && own.count() + 1 >= EARLY_OF_ONE
        {
            self.early.remove(first);
        }
        if self.early.len() < EARLY {
            self.early.push(waits);
        }
    }

    /// Takes in what waited for a conversation or a comment of it.
    fn join_early(&mut self, thread: &Id) {
        loop {
            let all = std::mem::take(&mut self.early);
            let (own, rest) = all.into_iter().partition(|(_, c)| c.act.thread() == thread);
            self.early = rest;
            let mut some = false;
            let own: Vec<(Id, RemarkChange)> = own;
            for (by, change) in own {
                match self.take(&change, &by) {
                    Ok(Came::Early) => self.early.push((by, change)),
                    Ok(Came::New) => some = true,
                    // Too many comments: this one is left out as if it came now.
                    Ok(Came::Old) | Err(_) => {}
                }
            }
            if !some {
                return;
            }
        }
    }

    fn take(&mut self, change: &RemarkChange, by: &Id) -> Result<Came, ModelError> {
        let stamp = (change.stamp, by.clone());
        let id = change.act.thread();
        if self.gone.contains_key(id) {
            return Ok(Came::Old);
        }
        if let RemarkAct::Begin(id, spot, note) = &change.act {
            if self.get(id).is_some() {
                return Ok(Came::Old);
            }
            if self.threads.len() >= REMARKS || self.gone.len() >= GONE * REMARKS {
                return Err(ModelError::LimitExceeded { limit: "remarks" });
            }
            let thread = RemarkThread {
                id: id.clone(),
                spot: spot.clone(),
                placed: stamp.clone(),
                resolved: false,
                settled: None,
                notes: vec![Remark {
                    note: note.clone(),
                    author: by.clone(),
                    since: change.stamp,
                    rewritten: None,
                }],
                gone: BTreeMap::new(),
            };
            let key =
                |t: &RemarkThread| (t.notes[0].since, t.notes[0].author.clone(), t.id.clone());
            let own = key(&thread);
            let at = self.threads.partition_point(|t| key(t) < own);
            self.threads.insert(at, thread);
            return Ok(Came::New);
        }
        let Some(at) = self.threads.iter().position(|thread| thread.id == *id) else {
            return Ok(Came::Early);
        };
        if let RemarkAct::Remove(id, note) = &change.act
            && self.threads[at].notes[0].note.id == *note
        {
            if self.threads[at].notes[0].author != *by {
                return Ok(Came::Old);
            }
            self.threads.remove(at);
            self.gone.insert(id.clone(), (note.clone(), stamp));
            return Ok(Came::New);
        }
        self.threads[at].take(&change.act, stamp)
    }

    /// The changes that make these conversations, for a file or for someone who joins, with who did them:
    /// what [`Remarks::catch_up`] takes in. What was removed is in it without its words, so that it does
    /// not come back.
    pub fn log(&self) -> Vec<(Id, RemarkChange)> {
        let mut out = Vec::new();
        for thread in &self.threads {
            thread.log(&mut out);
        }
        for (id, (note, (stamp, by))) in &self.gone {
            let act = RemarkAct::Remove(id.clone(), note.clone());
            out.push((by.clone(), RemarkChange { stamp: *stamp, act }));
        }
        out.extend(self.early.iter().cloned());
        out
    }

    /// Lets the conversations about elements that `now` does not have any more stay where these were in
    /// `before`. They go along again if the element comes back.
    pub fn let_go(&mut self, before: &Canvas, now: &Canvas) {
        let on = |thread: &RemarkThread| thread.spot.on.as_ref().map(|(id, _)| id.clone());
        let mut lost: BTreeSet<Id> = self.threads.iter().filter_map(on).collect();
        if lost.is_empty() {
            return;
        }
        for element in now.elements() {
            lost.remove(&element.id);
        }
        if lost.is_empty() {
            return;
        }
        for element in before.elements().filter(|e| lost.contains(&e.id)) {
            for thread in &mut self.threads {
                if thread
                    .spot
                    .on
                    .as_ref()
                    .is_some_and(|(id, _)| *id == element.id)
                {
                    thread.spot.at = thread.spot.place(Some(element));
                }
            }
        }
    }

    /// Where the conversations are on this drawing, in their order.
    pub fn places(&self, canvas: &Canvas) -> Vec<[f32; 2]> {
        let on = |thread: &RemarkThread| thread.spot.on.as_ref().map(|(id, _)| id.clone());
        let wanted: HashSet<Id> = self.threads.iter().filter_map(on).collect();
        let found: std::collections::HashMap<&Id, &Element> = if wanted.is_empty() {
            Default::default()
        } else {
            let all = canvas.elements().filter(|e| wanted.contains(&e.id));
            all.map(|e| (&e.id, e)).collect()
        };
        let place = |thread: &RemarkThread| {
            let on = thread.spot.on.as_ref();
            thread
                .spot
                .place(on.and_then(|(id, _)| found.get(id).copied()))
        };
        self.threads.iter().map(place).collect()
    }
}

impl RemarkThread {
    /// Takes a change in that does not begin or end the conversation.
    fn take(&mut self, act: &RemarkAct, stamp: Stamp) -> Result<Came, ModelError> {
        let came = |new: bool| if new { Came::New } else { Came::Old };
        match act {
            RemarkAct::Begin(..) => Ok(Came::Old),
            RemarkAct::Answer(_, note) => self.answer(note.clone(), stamp).map(came),
            RemarkAct::Resolve(_, resolved) => {
                if self.settled.as_ref().is_some_and(|old| *old >= stamp) {
                    return Ok(Came::Old);
                }
                self.settled = Some(stamp);
                Ok(came(
                    std::mem::replace(&mut self.resolved, *resolved) != *resolved,
                ))
            }
            RemarkAct::Move(_, spot) => {
                if self.placed >= stamp {
                    return Ok(Came::Old);
                }
                self.placed = stamp;
                Ok(came(
                    std::mem::replace(&mut self.spot, spot.clone()) != *spot,
                ))
            }
            RemarkAct::Rewrite(_, note, _) | RemarkAct::Remove(_, note) => {
                if self.gone.contains_key(note) {
                    return Ok(Came::Old);
                }
                let Some(at) = self.notes.iter().position(|n| n.note.id == *note) else {
                    return Ok(Came::Early);
                };
                let own = &mut self.notes[at];
                if own.author != stamp.1 {
                    return Ok(Came::Old);
                }
                if let RemarkAct::Rewrite(_, _, text) = act {
                    if own.rewritten.as_ref().is_some_and(|old| *old >= stamp) {
                        return Ok(Came::Old);
                    }
                    own.rewritten = Some(stamp);
                    own.note.text.clone_from(text);
                } else {
                    self.notes.remove(at);
                    self.gone.insert(note.clone(), stamp);
                }
                Ok(Came::New)
            }
        }
    }

    fn log(&self, out: &mut Vec<(Id, RemarkChange)>) {
        let id = || self.id.clone();
        let mut add = |by: &Id, stamp: u64, act| {
            out.push((by.clone(), RemarkChange { stamp, act }));
        };
        for (at, remark) in self.notes.iter().enumerate() {
            let note = remark.note.clone();
            let act = if at == 0 {
                RemarkAct::Begin(id(), self.spot.clone(), note)
            } else {
                RemarkAct::Answer(id(), note)
            };
            add(&remark.author, remark.since, act);
            if let Some((stamp, by)) = &remark.rewritten {
                let text = remark.note.text.clone();
                add(
                    by,
                    *stamp,
                    RemarkAct::Rewrite(id(), remark.note.id.clone(), text),
                );
            }
        }
        if self.placed != (self.notes[0].since, self.notes[0].author.clone()) {
            add(
                &self.placed.1,
                self.placed.0,
                RemarkAct::Move(id(), self.spot.clone()),
            );
        }
        if let Some((stamp, by)) = &self.settled {
            add(by, *stamp, RemarkAct::Resolve(id(), self.resolved));
        }
        for (note, (stamp, by)) in &self.gone {
            add(by, *stamp, RemarkAct::Remove(id(), note.clone()));
        }
    }
}
