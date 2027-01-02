//! What the view of a conversation shows and remembers.

use rune::{ScrollPos, Tx};

use super::draft::TalkDraft;
use super::rows::scroll_key;
use super::weights::{Weight, settle};
use crate::model::base::{Id, ModelError, Person};
use crate::model::talk::{Row, TalkMessage, TalkText, clip, rows};
use crate::model::time::{Instant, Zone};

/// How much a conversation takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TalkLimits {
    /// Messages. When a new one comes, the oldest goes and can be loaded again. The pages that the user
    /// loads by scrolling up may be as many again; they go when the user is back at the end.
    pub messages: usize,
    /// Bytes of one message. What is above them is not shown, and the view says so.
    pub text_bytes: usize,
    /// Characters of a message that the user writes.
    pub letters: usize,
}

impl Default for TalkLimits {
    fn default() -> TalkLimits {
        TalkLimits {
            messages: 10_000,
            text_bytes: 65_536,
            letters: 8_000,
        }
    }
}

/// How far someone has read.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TalkRead {
    /// Who.
    pub person: Person,
    /// The last message that they have read.
    pub message: Id,
}

impl TalkRead {
    /// `person` has read everything up to `message`.
    pub fn new(person: Person, message: Id) -> TalkRead {
        TalkRead { person, message }
    }
}

/// What lies before the first message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Older {
    /// Nothing, or nothing that the host tells.
    None,
    /// Messages that the user gets by scrolling up.
    More,
    /// They are on their way.
    Loading,
    /// They did not come.
    Failed(String),
}

/// Which menu of a message is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Open {
    Actions,
    Signs,
}

/// The one thing of a message that is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Shown {
    /// Who gave it which sign, and who has read it.
    Details(Id),
    /// The question whether it is to be deleted.
    Delete(Id),
}

/// A conversation. The host keeps it and passes on what its service says.
///
/// The state of a thread is one more of them: a thread has messages, a field and answers of its own.
pub struct TalkState {
    pub(super) key: String,
    pub(super) me: Id,
    pub(super) zone: Zone,
    pub(super) now: Instant,
    pub(super) limits: TalkLimits,
    messages: Vec<TalkMessage>,
    pub(super) weights: Vec<Weight>,
    /// Which messages are longer than the limit, by their identity.
    cut: Vec<Id>,
    pub(super) rows: Vec<Row>,
    pub(super) older: Older,
    unread: Option<Id>,
    pub(super) typing: Vec<Person>,
    pub(super) reads: Vec<TalkRead>,
    pub(super) draft: TalkDraft,
    /// What stood in the field before the user began to change a message, and what it answered.
    kept: Option<(TalkDraft, Option<Id>)>,
    pub(super) reply: Option<Id>,
    pub(super) editing: Option<Id>,
    /// Whether the end is in view, so that a new message stays there.
    pub(super) following: bool,
    /// How many messages came while it was not.
    pub(super) unseen: usize,
    /// The newest message that was in view.
    seen: Option<usize>,
    /// The last message of the user that is not deleted.
    own: Option<usize>,
    pub(super) menu: Option<(Id, Open)>,
    pub(super) shown: Option<Shown>,
    /// The message to which the view went last.
    pub(super) marked: Option<Id>,
    /// Counts the times that other messages came in the place of all. Each has a list of its own, which
    /// begins at its end.
    pub(super) page: usize,
    /// Whether the messages of this page were not drawn yet.
    fresh: bool,
}

impl TalkState {
    /// An empty conversation of the person `me`, whose times are written for `zone`. `key` starts
    /// the keys of the elements.
    pub fn new(key: impl Into<String>, me: Id, zone: Zone, limits: TalkLimits) -> TalkState {
        TalkState {
            key: key.into(),
            me,
            zone,
            now: Instant::EPOCH,
            limits,
            messages: Vec::new(),
            weights: Vec::new(),
            cut: Vec::new(),
            rows: Vec::new(),
            older: Older::None,
            unread: None,
            typing: Vec::new(),
            reads: Vec::new(),
            draft: TalkDraft::new(limits.letters),
            kept: None,
            reply: None,
            editing: None,
            following: true,
            unseen: 0,
            seen: None,
            own: None,
            menu: None,
            shown: None,
            marked: None,
            page: 0,
            fresh: true,
        }
    }

    /// Tells the present time, so that the view can say "today". The library does not read it.
    pub fn set_now(&mut self, now: Instant) {
        self.now = now;
    }

    /// The messages from the oldest to the newest.
    pub fn messages(&self) -> &[TalkMessage] {
        &self.messages
    }

    /// The message with this identity.
    pub fn message(&self, id: &Id) -> Option<&TalkMessage> {
        self.at(id).map(|at| &self.messages[at])
    }

    pub(super) fn at(&self, id: &Id) -> Option<usize> {
        self.messages.iter().rposition(|message| message.id == *id)
    }

    fn arrange(&mut self) {
        settle(self.messages.iter().zip(&mut self.weights));
        let own = |m: &TalkMessage| *m.author.id() == self.me && !m.deleted;
        self.own = self.messages.iter().rposition(own);
        let older = self.older != Older::None;
        self.rows = rows(&self.messages, &self.zone, self.unread.as_ref(), older);
        let there = |messages: &[TalkMessage], id: &Id| {
            messages.iter().rev().any(|m| m.id == *id && !m.deleted)
        };
        let gone = |id: &Option<Id>, messages: &[TalkMessage]| {
            id.as_ref().is_some_and(|id| !there(messages, id))
        };
        if gone(&self.editing, &self.messages) {
            self.leave_edit();
        }
        if gone(&self.reply, &self.messages) {
            self.reply = None;
        }
    }

    /// Takes the words above the limit off a message and measures the rest.
    fn take_in(&mut self, message: &mut TalkMessage) -> Weight {
        self.cut.retain(|id| *id != message.id);
        message.tidy();
        if clip(&mut message.text, self.limits.text_bytes) {
            self.cut.push(message.id.clone());
        }
        Weight::of(message)
    }

    pub(super) fn is_cut(&self, id: &Id) -> bool {
        self.cut.contains(id)
    }

    /// The most messages while the user reads above, with the pages that they loaded.
    fn most(&self) -> usize {
        self.limits.messages.saturating_mul(2)
    }

    /// Checks that no identity comes twice and that there are not more than `most`.
    fn check(&self, new: &[TalkMessage], with_old: bool, most: usize) -> Result<(), ModelError> {
        let old = self.messages.iter().filter(|_| with_old);
        let count = new.len() + old.clone().count();
        if count > most {
            return Err(ModelError::LimitExceeded { limit: "messages" });
        }
        let mut known = std::collections::HashSet::with_capacity(count);
        let twice = old.chain(new).find(|message| !known.insert(&message.id));
        match twice {
            Some(message) => Err(ModelError::DuplicateId {
                id: message.id.clone(),
            }),
            None => Ok(()),
        }
    }

    /// Shows these messages, from the oldest to the newest, instead of those before. `more` says
    /// whether the host has older ones. The view goes to the end, and the draft stays. To begin at
    /// another message, such as the first unread one, call [`show`](Self::show) at once after this: then
    /// those below are not reported as seen.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] for more than [`TalkLimits::messages`], and
    /// [`ModelError::DuplicateId`] for an identity that comes twice. Nothing changes then.
    pub fn set_messages(
        &mut self,
        mut messages: Vec<TalkMessage>,
        more: bool,
    ) -> Result<(), ModelError> {
        self.check(&messages, false, self.limits.messages)?;
        self.cut.clear();
        self.weights = messages.iter_mut().map(|m| self.take_in(m)).collect();
        self.messages = messages;
        self.older = if more { Older::More } else { Older::None };
        (self.following, self.unseen, self.seen) = (true, 0, None);
        (self.menu, self.shown, self.marked) = (None, None, None);
        (self.page, self.fresh) = (self.page.wrapping_add(1), true);
        self.arrange();
        Ok(())
    }

    /// Adds a message at the end. While the user reads above, the view stays where it is and counts
    /// what came.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`] if the identity is there; then use [`replace`](Self::replace).
    pub fn push(&mut self, mut message: TalkMessage) -> Result<(), ModelError> {
        if self.at(&message.id).is_some() {
            return Err(ModelError::DuplicateId { id: message.id });
        }
        if !self.following && *message.author.id() != self.me {
            self.unseen += 1;
        }
        let weight = self.take_in(&mut message);
        self.messages.push(message);
        self.weights.push(weight);
        self.trim();
        self.arrange();
        Ok(())
    }

    /// Takes the oldest messages away that are too many. Whether there were any.
    fn trim(&mut self) -> bool {
        // What the user reads above stays as long as it can, and so does the message before which a
        // page is on its way.
        let most = if self.following && self.older != Older::Loading {
            self.limits.messages
        } else {
            self.most()
        };
        let above = self.messages.len().saturating_sub(most);
        if above == 0 {
            return false;
        }
        self.messages.drain(..above);
        self.weights.drain(..above);
        self.seen = self.seen.and_then(|seen| seen.checked_sub(above));
        if self.older == Older::None {
            self.older = Older::More;
        }
        true
    }

    /// Puts a message in the place of the one with the identity `id`: with other words, other signs,
    /// another state, or the identity that the service gave to one that was sent.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownId`] if `id` is not there, and [`ModelError::DuplicateId`] if another
    /// message has the new identity.
    pub fn replace(&mut self, id: &Id, mut message: TalkMessage) -> Result<(), ModelError> {
        let at = self
            .at(id)
            .ok_or_else(|| ModelError::UnknownId { id: id.clone() })?;
        if self.at(&message.id).is_some_and(|other| other != at) {
            return Err(ModelError::DuplicateId { id: message.id });
        }
        self.cut.retain(|cut| cut != id);
        self.weights[at] = self.take_in(&mut message);
        let kept = self.kept.as_mut().map(|(_, reply)| reply);
        let known = [&mut self.reply, &mut self.editing, &mut self.marked];
        for known in known.into_iter().chain(kept) {
            if known.as_ref() == Some(id) {
                *known = Some(message.id.clone());
            }
        }
        self.messages[at] = message;
        self.arrange();
        Ok(())
    }

    /// Takes a message away without a trace. One that others may have read is better replaced by
    /// one that says that it was deleted.
    pub fn remove(&mut self, id: &Id) {
        let Some(at) = self.at(id) else {
            return;
        };
        self.messages.remove(at);
        self.weights.remove(at);
        self.cut.retain(|cut| cut != id);
        let moved = |seen: usize| seen.checked_sub(usize::from(seen >= at));
        self.seen = self.seen.and_then(moved);
        self.arrange();
    }

    /// Adds messages before the first one. What the user reads stays at its place. `more` says
    /// whether the host has still older ones.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] for more than twice [`TalkLimits::messages`]; then the view offers
    /// no older ones until the user is back at the end. [`ModelError::DuplicateId`] for an identity that
    /// comes twice; the host says [`older_failed`](Self::older_failed) then. No message changes.
    pub fn prepend(
        &mut self,
        mut messages: Vec<TalkMessage>,
        more: bool,
    ) -> Result<(), ModelError> {
        let checked = self.check(&messages, true, self.most());
        if matches!(checked, Err(ModelError::LimitExceeded { .. })) {
            self.older = Older::None;
            self.trim();
            self.arrange();
        }
        checked?;
        let count = messages.len();
        let mut weights: Vec<Weight> = messages.iter_mut().map(|m| self.take_in(m)).collect();
        messages.append(&mut self.messages);
        weights.append(&mut self.weights);
        (self.messages, self.weights) = (messages, weights);
        self.seen = self.seen.map(|seen| seen + count);
        self.older = if more { Older::More } else { Older::None };
        self.arrange();
        Ok(())
    }

    /// Says that the older messages could not be loaded, with the reason in words for the user. The
    /// view offers to try again.
    pub fn older_failed(&mut self, reason: impl Into<String>) {
        self.older = Older::Failed(reason.into());
        self.arrange();
    }

    /// Notes that the user wants older messages. Whether the host is to be asked.
    pub(super) fn ask_older(&mut self) -> bool {
        let asks = matches!(self.older, Older::More | Older::Failed(_));
        if asks {
            self.older = Older::Loading;
        }
        asks
    }

    /// The first message that the user has not read; a line stands before it until the host says
    /// otherwise.
    pub fn set_unread(&mut self, first: Option<Id>) {
        self.unread = first;
        self.arrange();
    }

    /// Who is writing now, without the user.
    pub fn set_typing(&mut self, people: Vec<Person>) {
        self.typing = people;
        let me = &self.me;
        self.typing.retain(|person| person.id() != me);
    }

    /// How far the others have read. Their signs stand below the last message that each has read.
    pub fn set_reads(&mut self, reads: Vec<TalkRead>) {
        self.reads = reads;
        let me = &self.me;
        self.reads.retain(|read| read.person.id() != me);
    }

    /// What the user writes.
    pub fn draft(&self) -> &TalkDraft {
        &self.draft
    }

    /// What the user writes, to add a file or to answer with suggestions.
    pub fn draft_mut(&mut self) -> &mut TalkDraft {
        &mut self.draft
    }

    /// Begins an answer to a message: it stands above the field and goes with what is sent.
    pub fn reply_to(&mut self, id: &Id) {
        let there = self.message(id).is_some_and(|message| !message.deleted);
        if there {
            self.leave_edit();
            self.reply = Some(id.clone());
        }
    }

    /// Puts the words of a message into the field to change them. The draft comes back afterwards. A
    /// message of which the view shows only the beginning cannot be changed here.
    pub fn edit(&mut self, id: &Id) {
        let message = self.message(id).filter(|m| self.can_edit(m));
        let Some(text) = message.map(|message| message.text.clone()) else {
            return;
        };
        self.leave_edit();
        if let Some(before) = self.draft.change(text) {
            self.kept = Some((before, self.reply.take()));
            self.editing = Some(id.clone());
        }
    }

    /// Whether the user may change the words of a message, and all of them are there.
    pub(super) fn can_edit(&self, message: &TalkMessage) -> bool {
        message.editable && !message.deleted && !self.is_cut(&message.id)
    }

    /// Ends the change of a message and brings the draft back. Whether one was changed.
    pub(super) fn leave_edit(&mut self) -> bool {
        if let Some((before, reply)) = self.kept.take() {
            self.draft.restore(before);
            let there = |id: &Id| self.message(id).is_some_and(|message| !message.deleted);
            self.reply = reply.filter(there);
        }
        self.editing.take().is_some()
    }

    /// Ends what the field is for besides a new message. Whether it was for something.
    pub(super) fn leave(&mut self) -> bool {
        let replied = self.reply.take().is_some();
        self.leave_edit() || replied
    }

    /// Whether the words of a changed message are others than before.
    pub(super) fn is_changed(&self, id: &Id, text: &TalkText) -> bool {
        self.message(id).is_none_or(|message| message.text != *text)
    }

    /// The last message of the user that they may change.
    pub(super) fn last_own(&self) -> Option<Id> {
        let mut own = self.messages.iter().rev();
        let own = own.find(|m| *m.author.id() == self.me && !m.deleted)?;
        self.can_edit(own).then(|| own.id.clone())
    }

    /// The place of the last message of the user, which says how far it came.
    pub(super) fn last_own_at(&self) -> Option<usize> {
        self.own
    }

    /// Goes to a message and marks it. Whether it is there; if not, load the messages around it first.
    pub fn show(&mut self, id: &Id, tx: &mut Tx) -> bool {
        let there = self.at(id).is_some();
        if there {
            self.marked = Some(id.clone());
            let (list, row) = (
                scroll_key(&self.key),
                format!("{}/row", self.message_key(id)),
            );
            if self.fresh {
                tx.scroll_center_in_instant(list, row);
            } else {
                tx.scroll_center_in(list, row);
            }
        }
        there
    }

    pub(super) fn message_key(&self, id: &Id) -> String {
        format!("{}/message/{}", self.key, id.key_part())
    }

    /// Whether the view stays at the newest message. It does until the user scrolls up.
    pub fn is_following(&self) -> bool {
        self.following
    }

    /// Notes whether the end is in view. It says whether that changed.
    pub(super) fn scrolled(&mut self, at: ScrollPos, near: f32) -> bool {
        let end = at.max[1] - at.offset[1] <= near;
        let changed = end != self.following || (end && self.unseen > 0);
        self.fresh = false;
        self.following = end;
        if end {
            self.unseen = 0;
            if self.trim() {
                self.arrange();
                return true;
            }
        }
        changed
    }

    /// Whether the message at this place was not in view yet.
    pub(super) fn is_new(&self, at: usize) -> bool {
        self.seen.is_none_or(|seen| at > seen)
    }

    /// Notes that a message is in view. Whether the host is to hear of it.
    pub(super) fn saw(&mut self, id: &Id) -> bool {
        let Some(at) = self.at(id) else {
            return false;
        };
        self.fresh = false;
        let new = self.is_new(at);
        if new {
            self.seen = Some(at);
        }
        new && *self.messages[at].author.id() != self.me
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::talk::SendState;

    fn message(at: usize, who: &str) -> TalkMessage {
        let time = i64::try_from(at).unwrap_or(0) * 600_000;
        let time = Instant::from_millis(time).unwrap_or(Instant::EPOCH);
        let who = Person::new(Id::new(who), who);
        TalkMessage::new(format!("m{at}"), who, time, format!("words {at}"))
    }

    fn state(range: std::ops::Range<usize>) -> TalkState {
        let limits = TalkLimits::default();
        let mut state = TalkState::new("t", Id::new("me"), Zone::utc(), limits);
        let all = range.map(|at| message(at, "ann")).collect();
        assert!(state.set_messages(all, true).is_ok());
        state
    }

    fn ids(state: &TalkState) -> Vec<String> {
        state.messages().iter().map(|m| m.id.to_string()).collect()
    }

    #[test]
    fn tlk001_what_comes_twice_changes_nothing() {
        let mut state = state(5..8);
        assert!(state.push(message(7, "bob")).is_err());
        assert!(
            state
                .prepend(vec![message(4, "a"), message(5, "a")], false)
                .is_err()
        );
        assert!(
            state
                .set_messages(vec![message(1, "a"), message(1, "a")], false)
                .is_err()
        );
        assert_eq!(ids(&state), ["m5", "m6", "m7"]);
        assert_eq!(state.older, Older::More);
        assert!(state.prepend(vec![message(4, "a")], false).is_ok());
        assert_eq!(
            (ids(&state)[0].as_str(), &state.older),
            ("m4", &Older::None)
        );
    }

    #[test]
    fn tlk002_a_sent_message_gets_the_identity_of_the_service() {
        let mut state = state(0..2);
        let own = message(2, "me").editable(true);
        assert!(state.push(own.clone().state(SendState::Sending)).is_ok());
        state.reply_to(&Id::new("m2"));
        let mut sent = own;
        sent.id = Id::new("service");
        assert!(state.replace(&Id::new("m2"), sent.clone()).is_ok());
        assert_eq!(ids(&state), ["m0", "m1", "service"]);
        assert_eq!(state.reply, Some(Id::new("service")));
        assert!(state.replace(&Id::new("m1"), sent.clone()).is_err());
        assert!(state.replace(&Id::new("gone"), sent).is_err());
    }

    #[test]
    fn tlk003_the_oldest_goes_when_there_are_too_many() {
        let mut state = state(0..3);
        state.limits.messages = 3;
        state.older = Older::None;
        assert!(state.push(message(3, "bob")).is_ok());
        assert_eq!(ids(&state), ["m1", "m2", "m3"]);
        assert_eq!(state.older, Older::More, "it can be loaded again");
        // The pages that the user loads may be as many again, until they are back at the end.
        state.following = false;
        assert!(state.prepend(vec![message(0, "ann")], true).is_ok());
        assert!(state.push(message(4, "bob")).is_ok() && state.messages().len() == 5);
        let page = || vec![message(10, "ann"), message(11, "ann")];
        state.older = Older::Loading;
        assert!(state.prepend(page(), true).is_err());
        assert_eq!(state.older, Older::None, "nothing is on its way");
        state.following = true;
        assert!(state.push(message(5, "bob")).is_ok());
        assert_eq!(ids(&state), ["m3", "m4", "m5"]);
        assert_eq!(state.older, Older::More);
    }

    #[test]
    fn tlk003_no_message_is_missing_after_a_page_that_came_late() {
        let mut state = state(3..6);
        state.limits.messages = 3;
        state.older = Older::Loading;
        // The user is at the end when a new one comes, and the page comes after it.
        assert!(state.push(message(6, "bob")).is_ok());
        let page = (0..3).map(|at| message(at, "ann")).collect();
        assert!(state.prepend(page, true).is_err(), "more than twice");
        assert_eq!(ids(&state), ["m4", "m5", "m6"]);
        assert_eq!(state.older, Older::More);
        state.older = Older::Loading;
        assert!(state.push(message(7, "bob")).is_ok());
        let page = vec![message(2, "ann"), message(3, "ann")];
        assert!(state.prepend(page, true).is_ok());
        assert_eq!(ids(&state), ["m2", "m3", "m4", "m5", "m6", "m7"]);
        // Back at the end, the oldest go and can be loaded again.
        state.following = false;
        assert!(state.prepend(vec![message(1, "ann")], true).is_err());
        assert_eq!(state.older, Older::None);
        assert!(state.scrolled(ScrollPos::default(), 1.0));
        assert_eq!(ids(&state), ["m5", "m6", "m7"]);
        assert_eq!(state.older, Older::More);
    }

    #[test]
    fn tlk013_what_comes_while_the_user_reads_above_is_counted() {
        let mut state = state(0..3);
        let at = |offset: f32| {
            let mut at = ScrollPos::default();
            (at.offset, at.max) = ([0.0, offset], [0.0, 100.0]);
            at
        };
        assert!(state.scrolled(at(20.0), 1.0) && !state.is_following());
        assert!(state.push(message(3, "ann")).is_ok());
        assert!(state.push(message(4, "me")).is_ok());
        assert_eq!(state.unseen, 1);
        assert!(state.scrolled(at(100.0), 1.0) && state.unseen == 0);
        assert!(!state.scrolled(at(100.0), 1.0));
    }

    #[test]
    fn tlk015_each_message_is_seen_once() {
        let mut state = state(2..5);
        let id = |at: usize| Id::new(format!("m{at}"));
        assert!(state.saw(&id(3)) && !state.saw(&id(3)) && !state.saw(&id(2)));
        assert!(
            state
                .prepend(vec![message(0, "a"), message(1, "a")], false)
                .is_ok()
        );
        assert!(!state.saw(&id(3)) && state.saw(&id(4)));
        assert!(state.push(message(5, "me")).is_ok());
        assert!(!state.saw(&id(5)), "the user wrote it");
        // Without the only one that was seen, the next one is new.
        let mut state = self::state(0..1);
        assert!(state.saw(&id(0)) && state.push(message(1, "ann")).is_ok());
        state.remove(&id(0));
        assert!(state.saw(&id(1)));
    }

    #[test]
    fn tlk042_the_draft_comes_back_after_a_change() {
        let mut state = state(0..2);
        assert!(state.push(message(2, "me").editable(true)).is_ok());
        state.draft_mut().set("half a thought");
        state.edit(&Id::new("m1"));
        assert_eq!(state.draft().text().text, "half a thought", "not theirs");
        state.edit(&Id::new("m2"));
        assert_eq!(state.draft().text().text, "words 2");
        assert!(state.leave());
        assert_eq!(state.draft().text().text, "half a thought");
        // A message that is gone cannot be changed.
        state.edit(&Id::new("m2"));
        state.remove(&Id::new("m2"));
        assert_eq!(state.editing, None);
        assert_eq!(state.draft().text().text, "half a thought");
    }

    #[test]
    fn tlk042_an_answer_and_its_files_wait_for_the_end_of_a_change() {
        use crate::model::form::{Attachment, AttachmentState};
        let mut state = state(0..2);
        assert!(state.push(message(2, "me").editable(true)).is_ok());
        let file = Attachment::new("f", "offer.pdf");
        state.reply_to(&Id::new("m1"));
        state.draft_mut().set("here");
        let running = file.clone().state(AttachmentState::Running(None));
        state.draft_mut().attach(running);
        state.edit(&Id::new("m2"));
        assert!(state.reply.is_none() && state.draft.shown_files().is_empty());
        state.draft_mut().attach(file);
        let changed = state.draft.take();
        assert!(changed.is_some_and(|(_, files)| files.is_empty()));
        assert!(state.leave_edit());
        assert_eq!(state.reply, Some(Id::new("m1")));
        let sent = state.draft.take();
        assert!(sent.is_some_and(|(text, files)| text.text == "here" && files[0].is_ready()));
    }

    #[test]
    fn tlk060_a_long_message_is_cut_and_says_so() {
        let mut state = state(0..1);
        state.limits.text_bytes = 10;
        let mut long = message(1, "ann");
        long.text = "Größe über Maß".into();
        assert!(state.push(long).is_ok());
        assert_eq!(state.messages()[1].text.text, "Größe üb"[..10].to_owned());
        assert!(state.is_cut(&Id::new("m1")) && !state.is_cut(&Id::new("m0")));
        let mut own = message(2, "me").editable(true);
        own.text = "Größe über Maß".into();
        assert!(state.push(own).is_ok() && state.last_own().is_none());
        state.edit(&Id::new("m2"));
        assert_eq!(state.editing, None, "the rest would be lost");
        assert!(state.replace(&Id::new("m1"), message(1, "ann")).is_ok());
        assert!(!state.is_cut(&Id::new("m1")));
    }

    #[test]
    fn tlk062_dense_marks_count_over_the_whole_conversation() {
        let mut state = state(0..0);
        let (dense, everyday) = ("క్ష్మ్యై".repeat(60), "మానవులెల్లరును జన్మతః ".repeat(60));
        for at in 0..40 {
            let mut message = message(at, "ann");
            message.text = if at % 2 == 0 { &dense } else { &everyday }.as_str().into();
            assert!(state.push(message).is_ok());
        }
        let thin: Vec<bool> = state.weights.iter().map(|w| w.thin.is_some()).collect();
        assert!(thin[0] && !thin[38], "the newest ones fit");
        assert!(thin.chunks(2).all(|pair| !pair[1]), "everyday text");
        assert_eq!(state.messages()[0].text.text, dense, "what is copied stays");
    }
}
