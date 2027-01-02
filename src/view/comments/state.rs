//! The conversations and what the user writes in them.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use rune::{TextEdit, Tx};

use crate::model::base::effort::slow_layout;
use crate::model::base::{Applied, Id, ModelError, RequestId};

/// One comment. Its debug output does not contain the text and the name.
#[derive(Clone, PartialEq, Eq)]
pub struct Comment {
    /// The identity.
    pub id: Id,
    /// Who wrote it.
    pub author: String,
    /// When, as the user shall read it.
    pub when: String,
    /// The words.
    pub text: String,
    /// Whether the text was changed later.
    pub edited: bool,
    /// Whether the user may change and delete it.
    pub own: bool,
}

impl Comment {
    /// A comment of somebody else that was not edited.
    pub fn new(
        id: Id,
        author: impl Into<String>,
        when: impl Into<String>,
        text: impl Into<String>,
    ) -> Comment {
        Comment {
            id,
            author: author.into(),
            when: when.into(),
            text: text.into(),
            edited: false,
            own: false,
        }
    }
}

/// A conversation about one place. Its debug output contains no words.
#[derive(Clone, PartialEq, Eq)]
pub struct CommentThread {
    /// The identity; in a document also that of the mark.
    pub id: Id,
    /// What it is about: the marked words, or the name of a record or field.
    pub about: String,
    /// Whether the marked words are gone.
    pub lost: bool,
    /// Whether the conversation is done.
    pub resolved: bool,
    /// The comments from the first to the last.
    pub comments: Vec<Comment>,
}

impl CommentThread {
    /// An open conversation about a place that is still there.
    pub fn new(id: Id, about: impl Into<String>, comments: Vec<Comment>) -> CommentThread {
        CommentThread {
            id,
            about: about.into(),
            lost: false,
            resolved: false,
            comments,
        }
    }
}

impl fmt::Debug for Comment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = f.debug_struct("Comment");
        out.field("id", &self.id).finish_non_exhaustive()
    }
}

impl fmt::Debug for CommentThread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommentThread")
            .field("id", &self.id)
            .field("resolved", &self.resolved)
            .field("comments", &self.comments.len())
            .finish_non_exhaustive()
    }
}

/// Which conversations show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommentFilter {
    /// Those that go on.
    #[default]
    Open,
    /// Those that are done.
    Resolved,
    /// All.
    All,
}

/// The largest conversations that show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommentLimits {
    /// Conversations.
    pub threads: usize,
    /// Comments of one conversation.
    pub comments: usize,
    /// Bytes of one comment, and of what a conversation is about.
    pub text_bytes: usize,
}

impl Default for CommentLimits {
    fn default() -> CommentLimits {
        CommentLimits {
            threads: 2_000,
            comments: 200,
            text_bytes: 10_000,
        }
    }
}

/// What the user does or did last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Work {
    Add,
    Reply(Id),
    Edit(Id, Id),
    Delete(Id, Id),
    Resolve(Id),
}

impl Work {
    /// The conversation that it belongs to.
    fn thread(&self) -> Option<&Id> {
        match self {
            Work::Add => None,
            Work::Reply(id) | Work::Edit(id, _) | Work::Delete(id, _) | Work::Resolve(id) => {
                Some(id)
            }
        }
    }
}

/// A comment on a place that has none yet.
pub(super) struct Draft {
    pub(super) about: String,
    pub(super) edit: TextEdit,
}

/// The state of [`Comments`](super::Comments). The host keeps it. Its debug output does not contain
/// any words.
pub struct CommentsState {
    pub(super) key: String,
    pub(super) threads: Vec<Arc<CommentThread>>,
    pub(super) filter: CommentFilter,
    pub(super) active: Option<Id>,
    pub(super) draft: Option<Draft>,
    replies: HashMap<Id, TextEdit>,
    pub(super) empty: TextEdit,
    /// The comments that are being changed, with the new words.
    editing: Vec<(Id, Id, TextEdit)>,
    /// The comment that may go.
    pub(super) asking: Option<(Id, Id)>,
    pub(super) waiting: Option<(RequestId, Work)>,
    pub(super) failed: Option<(Work, String)>,
    pub(super) limits: CommentLimits,
    next: u64,
    /// Rises when other conversations show.
    pub(super) version: u64,
}

impl fmt::Debug for CommentsState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommentsState")
            .field("key", &self.key)
            .field("threads", &self.threads.len())
            .field("filter", &self.filter)
            .finish_non_exhaustive()
    }
}

impl CommentsState {
    /// No conversations, with the element key `key`.
    pub fn new(key: impl Into<String>) -> CommentsState {
        CommentsState {
            key: key.into(),
            threads: Vec::new(),
            filter: CommentFilter::default(),
            active: None,
            draft: None,
            replies: HashMap::new(),
            empty: TextEdit::new(""),
            editing: Vec::new(),
            asking: None,
            waiting: None,
            failed: None,
            limits: CommentLimits::default(),
            next: 0,
            version: 0,
        }
    }

    /// The start of the keys of all parts, for a view that is part of another one.
    #[cfg_attr(not(feature = "canvas"), allow(dead_code))]
    pub(in crate::view) fn set_key(&mut self, key: String) {
        self.key = key;
    }

    /// Takes the field for a new place away if nothing was written in it. Whether it is gone.
    #[cfg_attr(not(feature = "canvas"), allow(dead_code))]
    pub(in crate::view) fn drop_empty_draft(&mut self) -> bool {
        let empty = |draft: &mut Draft| draft.edit.text.trim().is_empty();
        self.draft.take_if(empty).is_some()
    }

    /// Other limits for what comes from now on.
    pub fn set_limits(&mut self, limits: CommentLimits) {
        self.limits = limits;
    }

    /// Shows these conversations in their order, instead of those before. What the user writes
    /// stays. Above one of [`CommentLimits`] nothing changes.
    pub fn set_threads(&mut self, threads: Vec<CommentThread>) -> Result<(), ModelError> {
        let limits = self.limits;
        let limit = |limit| Err(ModelError::LimitExceeded { limit });
        if threads.len() > limits.threads {
            return limit("threads");
        }
        if threads.iter().any(|t| t.comments.len() > limits.comments) {
            return limit("comments");
        }
        let long = |text: &String| text.len() > limits.text_bytes;
        let any = |t: &CommentThread| {
            long(&t.about)
                || t.comments
                    .iter()
                    .any(|c| long(&c.text) || long(&c.author) || long(&c.when))
        };
        if threads.iter().any(any) {
            return limit("text_bytes");
        }
        self.threads = threads.into_iter().map(Arc::new).collect();
        let threads = &self.threads;
        let there = |thread: &Id, comment: &Id| {
            let thread = threads.iter().find(|t| t.id == *thread);
            thread.is_some_and(|t| t.comments.iter().any(|c| c.id == *comment))
        };
        self.editing.retain(|(t, c, _)| there(t, c));
        self.asking.take_if(|(t, c)| !there(t, c));
        self.replies
            .retain(|id, _| threads.iter().any(|t| t.id == *id));
        self.active
            .take_if(|id| !threads.iter().any(|t| t.id == *id));
        self.version += 1;
        Ok(())
    }

    /// The conversations.
    pub fn threads(&self) -> impl Iterator<Item = &CommentThread> {
        self.threads.iter().map(|t| &**t)
    }

    /// The conversation that is open.
    pub fn active(&self) -> Option<&Id> {
        self.active.as_ref()
    }

    /// Which conversations show.
    pub fn filter(&self) -> CommentFilter {
        self.filter
    }

    /// Shows other conversations.
    pub fn set_filter(&mut self, filter: CommentFilter) {
        self.filter = filter;
        self.version += 1;
    }

    /// Asks the user for a comment about a new place, and puts the focus there. Words that the user
    /// wrote already stay. `false` while the comment before it waits for the host: nothing changes
    /// then, so that its words cannot get to the wrong place.
    #[must_use = "without a new comment the host marks no place"]
    pub fn start(&mut self, about: impl Into<String>, tx: &mut Tx) -> bool {
        let starts = self.start_quietly(about);
        if starts {
            tx.focus(self.new_key(), tx.by_keys());
        }
        starts
    }

    /// The field for a comment about a new place.
    pub(in crate::view) fn new_key(&self) -> String {
        format!("{}/new", self.key)
    }

    /// Like [`CommentsState::start`], without the focus.
    pub(in crate::view) fn start_quietly(&mut self, about: impl Into<String>) -> bool {
        if self.is_waiting(&Work::Add) {
            return false;
        }
        let edit = self.draft.take().map(|draft| draft.edit);
        let mut about = about.into();
        about.truncate(about.floor_char_boundary(self.limits.text_bytes));
        self.draft = Some(Draft {
            about,
            edit: edit.unwrap_or_default(),
        });
        self.active = None;
        true
    }

    /// Whether the user writes a comment about a new place.
    pub fn is_starting(&self) -> bool {
        self.draft.is_some()
    }

    /// Opens a conversation and scrolls to it. `false` if there is none.
    pub fn show(&mut self, id: &Id, tx: &mut Tx) -> bool {
        let Some(thread) = self.threads.iter().find(|t| t.id == *id) else {
            return false;
        };
        if !self.shows(thread) {
            self.set_filter(CommentFilter::All);
        }
        self.active = Some(id.clone());
        tx.scroll_into_view_in(self.scroll_key(), self.thread_key(id));
        true
    }

    /// The host has done what the request asked for. It calls [`CommentsState::set_threads`] too.
    pub fn done(&mut self, request: RequestId) -> Applied {
        let Some((_, work)) = self.waiting.take_if(|(open, _)| *open == request) else {
            return Applied::Stale;
        };
        match work {
            Work::Add => self.draft = None,
            Work::Reply(id) => {
                self.replies.remove(&id);
            }
            Work::Edit(thread, comment) => self.close_edit(&thread, &comment),
            Work::Delete(thread, comment) => {
                let own = (thread, comment);
                self.asking.take_if(|asked| *asked == own);
            }
            Work::Resolve(_) => {}
        }
        Applied::Accepted
    }

    /// The host could not do it; the reason is for the user, whose words stay.
    pub fn failed(&mut self, request: RequestId, reason: impl Into<String>) -> Applied {
        let Some((_, work)) = self.waiting.take_if(|(open, _)| *open == request) else {
            return Applied::Stale;
        };
        let mut reason = reason.into();
        reason.truncate(reason.floor_char_boundary(self.limits.text_bytes));
        self.failed = Some((work, reason));
        Applied::Accepted
    }

    /// Opens the field that changes a comment.
    pub(super) fn edit(&mut self, thread: &Id, comment: &Id, words: &str) {
        self.asking = None;
        if !self
            .editing
            .iter()
            .any(|(t, c, _)| t == thread && c == comment)
        {
            let mut edit = TextEdit::new(words);
            edit.set_selection(words.len(), words.len());
            self.editing.push((thread.clone(), comment.clone(), edit));
        }
    }

    pub(super) fn close_edit(&mut self, thread: &Id, comment: &Id) {
        self.editing.retain(|(t, c, _)| (t, c) != (thread, comment));
    }

    /// The work that failed where the user does not see it now, with its conversation.
    pub(super) fn failed_elsewhere(&self) -> Option<(&Work, Option<&CommentThread>)> {
        let (work, _) = self.failed.as_ref()?;
        let id = work.thread()?;
        let thread = self.threads().find(|t| t.id == *id);
        let open = self.active.as_ref() == Some(id);
        let seen = thread.is_some_and(|thread| {
            self.shows(thread)
                && match work {
                    Work::Reply(_) => open && !thread.resolved,
                    Work::Delete(thread, comment) => {
                        let asked = self.asking.as_ref();
                        open && asked.is_some_and(|(t, c)| (t, c) == (thread, comment))
                    }
                    Work::Edit(..) => self.field(work).is_some(),
                    Work::Add | Work::Resolve(_) => true,
                }
        });
        (!seen).then_some((work, thread))
    }

    /// Opens a conversation, also one that is hidden, with the question that failed in it.
    pub(super) fn open(&mut self, id: &Id) {
        let hidden = self.threads().any(|t| t.id == *id && !self.shows(t));
        if hidden {
            self.set_filter(CommentFilter::All);
        }
        if let Some((Work::Delete(thread, comment), _)) = &self.failed
            && thread == id
        {
            self.asking = Some((thread.clone(), comment.clone()));
        }
        self.active = Some(id.clone());
    }

    /// Begins some work; `None` while other work waits for the host.
    pub(super) fn begin(&mut self, work: Work) -> Option<RequestId> {
        if self.waiting.is_some() {
            return None;
        }
        self.next += 1;
        let request = RequestId(self.next);
        self.failed = None;
        self.waiting = Some((request, work));
        Some(request)
    }

    pub(super) fn is_waiting(&self, work: &Work) -> bool {
        self.waiting.as_ref().is_some_and(|(_, own)| own == work)
    }

    /// Why the work was not done.
    pub(super) fn reason(&self, work: &Work) -> Option<&String> {
        let failed = self.failed.as_ref().filter(|(own, _)| own == work);
        failed.map(|(_, reason)| reason)
    }

    /// The field of the work, if the user writes for it.
    pub(super) fn field(&self, work: &Work) -> Option<&TextEdit> {
        match work {
            Work::Add => self.draft.as_ref().map(|draft| &draft.edit),
            Work::Reply(id) => Some(self.replies.get(id).unwrap_or(&self.empty)),
            Work::Edit(thread, comment) => {
                let mut all = self.editing.iter();
                let own = all.find(|(t, c, _)| t == thread && c == comment);
                own.map(|(_, _, edit)| edit)
            }
            Work::Delete(..) | Work::Resolve(_) => None,
        }
    }

    pub(super) fn field_mut(&mut self, work: &Work) -> Option<&mut TextEdit> {
        match work {
            Work::Add => self.draft.as_mut().map(|draft| &mut draft.edit),
            Work::Reply(id) => Some(self.replies.entry(id.clone()).or_default()),
            Work::Edit(thread, comment) => {
                let mut all = self.editing.iter_mut();
                let own = all.find(|(t, c, _)| t == thread && c == comment);
                own.map(|(_, _, edit)| edit)
            }
            Work::Delete(..) | Work::Resolve(_) => None,
        }
    }

    /// Whether a text is too long to be sent.
    pub(super) fn too_long(&self, edit: &TextEdit) -> bool {
        edit.text.len() > self.limits.text_bytes
    }

    /// Takes a change of a field back that would stop the application.
    pub(super) fn typed(&mut self, work: &Work) {
        let most = self.limits.text_bytes.saturating_mul(4);
        if let Some(edit) = self.field_mut(work)
            && (edit.text.len() > most || slow_layout(&edit.text))
        {
            edit.undo();
        }
        self.failed.take_if(|(own, _)| own == work);
    }

    pub(in crate::view) fn shows(&self, thread: &CommentThread) -> bool {
        match self.filter {
            CommentFilter::Open => !thread.resolved,
            CommentFilter::Resolved => thread.resolved,
            CommentFilter::All => true,
        }
    }

    /// The places of the conversations that show.
    pub(super) fn shown(&self) -> Vec<usize> {
        let all = self.threads.iter().enumerate();
        let shown = all.filter(|(_, thread)| self.shows(thread));
        shown.map(|(at, _)| at).collect()
    }

    pub(super) fn scroll_key(&self) -> String {
        format!("{}/scroll", self.key)
    }

    /// The words of a conversation, which open it.
    pub(super) fn open_key(&self, id: &Id) -> String {
        format!("{}/open", self.thread_key(id))
    }

    /// The field for an answer in a conversation.
    #[cfg(feature = "marks")]
    pub(in crate::view) fn reply_key(&self, id: &Id) -> String {
        format!("{}/reply", self.thread_key(id))
    }

    pub(super) fn thread_key(&self, id: &Id) -> String {
        format!("{}/thread/{}", self.key, id.key_part())
    }
}
