//! What a message remembers that the user writes.

use std::sync::atomic::{AtomicU64, Ordering};

use rune::TextEdit;

use super::markdown::ready;
use crate::model::base::{Applied, Id, ModelError, RequestId, effort};
use crate::model::editor::BlockDocument;
use crate::model::form::{Attachment, AttachmentState};
use crate::model::mailbox::{MailAddress, MailBody, plain_as_markdown, read_addresses};
use crate::model::time::{Instant, Zone};
use crate::view::document::{DocumentLimits, DocumentState};
use crate::view::editor::BlockEditorState;

/// The last number that a draft got. None is given twice, so that an answer for one draft is never
/// taken for one to another.
static VERSIONS: AtomicU64 = AtomicU64::new(0);

fn next_version() -> u64 {
    VERSIONS.fetch_add(1, Ordering::Relaxed) + 1
}

/// The most recipients of one field. More belong into a list of the server.
pub(super) const RECIPIENTS: usize = 500;

/// The most letters of an unfinished recipient, and of a subject.
pub(super) const TYPED: usize = 2_000;

/// The suggestions that show.
const OFFERED: usize = 8;

/// A field for recipients.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum MailField {
    /// Who gets the message.
    To,
    /// Who gets a copy.
    Cc,
    /// Who gets a copy without the others knowing.
    Bcc,
}

impl MailField {
    pub(super) const ALL: [MailField; 3] = [MailField::To, MailField::Cc, MailField::Bcc];

    pub(super) fn part(self) -> &'static str {
        match self {
            MailField::To => "to",
            MailField::Cc => "cc",
            MailField::Bcc => "bcc",
        }
    }
}

/// How the draft stands. The host says it; what the user changes makes it unsaved.
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum MailDraftStatus {
    /// Nothing was written yet.
    #[default]
    New,
    /// It has changes that the host has not saved.
    Unsaved,
    /// The host saves it.
    Saving,
    /// The host saved it, then.
    Saved(Option<Instant>),
    /// The host could not save it, for this reason.
    SaveFailed(String),
    /// The host sends it. The user cannot change it now.
    Sending,
    /// The host could not send it, for this reason.
    SendFailed(String),
}

impl std::fmt::Debug for MailDraftStatus {
    /// Without the reasons, which may name people.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            MailDraftStatus::New => "New",
            MailDraftStatus::Unsaved => "Unsaved",
            MailDraftStatus::Saving => "Saving",
            MailDraftStatus::Saved(_) => "Saved",
            MailDraftStatus::SaveFailed(_) => "SaveFailed",
            MailDraftStatus::Sending => "Sending",
            MailDraftStatus::SendFailed(_) => "SendFailed",
        })
    }
}

/// A message as the user wrote it.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct MailDraft {
    /// Who gets it.
    pub to: Vec<MailAddress>,
    /// Who gets a copy.
    pub cc: Vec<MailAddress>,
    /// Who gets a copy without the others knowing.
    pub bcc: Vec<MailAddress>,
    /// What it is about.
    pub subject: String,
    /// What the user wrote. [`BlockDocument::to_markdown`] gives it as Markdown.
    pub body: BlockDocument,
    /// The text that it answers, unless the user left it out.
    pub quote: Option<MailBody>,
    /// Its files.
    pub attachments: Vec<Attachment>,
}

impl std::fmt::Debug for MailDraft {
    /// Without people and texts, which may be confidential.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let all = self.to.len() + self.cc.len() + self.bcc.len();
        write!(
            f,
            "MailDraft({all} recipients, {} files)",
            self.attachments.len()
        )
    }
}

/// What keeps a message from being sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Missing {
    Recipient,
    Addresses,
    Files,
    Subject,
}

/// The recipients of one field and what the user types there.
pub(super) struct Recipients {
    pub(super) edit: TextEdit,
    pub(super) all: Vec<MailAddress>,
    pub(super) offered: Vec<MailAddress>,
    pub(super) active: usize,
    request: Option<RequestId>,
    /// The user wanted more than fit.
    pub(super) full: bool,
    /// The field shows also while it is empty.
    pub(super) shown: bool,
}

impl Recipients {
    fn new(shown: bool) -> Recipients {
        Recipients {
            edit: TextEdit::new(""),
            all: Vec::new(),
            offered: Vec::new(),
            active: 0,
            request: None,
            full: false,
            shown,
        }
    }

    fn set(&mut self, all: Vec<MailAddress>) {
        self.all.clear();
        self.full = false;
        self.add(all);
        self.shown |= !self.all.is_empty();
    }

    /// Adds those that are not there yet, and returns how many.
    fn add(&mut self, all: Vec<MailAddress>) -> usize {
        let before = self.all.len();
        for one in all {
            let known = |a: &MailAddress| crate::model::mailbox::same(a.address(), one.address());
            if self.all.iter().any(known) {
                continue;
            }
            if self.all.len() == RECIPIENTS {
                self.full = true;
                break;
            }
            self.all.push(one);
        }
        self.all.len() - before
    }

    fn write(&mut self, words: &str) {
        self.edit.replace_text(words.to_owned());
        self.edit.set_selection(words.len(), words.len());
    }

    pub(super) fn hide(&mut self) {
        self.offered.clear();
        self.request = None;
    }

    /// Makes what is written into recipients.
    pub(super) fn commit(&mut self) -> bool {
        let all = read_addresses(&self.edit.text);
        self.hide();
        if all.is_empty() {
            return false;
        }
        self.write("");
        self.add(all) > 0
    }

    pub(super) fn choose(&mut self, at: usize) -> bool {
        let Some(one) = self.offered.get(at).cloned() else {
            return false;
        };
        self.hide();
        self.write("");
        self.add(vec![one]) > 0
    }
}

/// The text that a message answers.
pub(super) struct Quote {
    pub(super) body: MailBody,
    pub(super) text: DocumentState,
    pub(super) shown: bool,
}

/// The state of a [`MailComposer`](super::MailComposer). The host keeps it from the first letter
/// until the message is sent or thrown away.
pub struct MailDraftState {
    pub(super) key: String,
    pub(super) fields: [Recipients; 3],
    pub(super) subject: TextEdit,
    pub(super) body: BlockEditorState,
    pub(super) quote: Option<Quote>,
    pub(super) files: Vec<Attachment>,
    pub(super) status: MailDraftStatus,
    /// What the user has to do before the message can be sent, since they tried.
    pub(super) missing: Option<Missing>,
    pub(super) zone: Zone,
    requests: u64,
    version: u64,
}

impl MailDraftState {
    /// An empty message. `key` starts the keys of the elements; the zone is for the time when the
    /// draft was saved.
    pub fn new(key: impl Into<String>, zone: Zone) -> MailDraftState {
        let key = key.into();
        MailDraftState {
            fields: MailField::ALL.map(|field| Recipients::new(field == MailField::To)),
            subject: TextEdit::new(""),
            body: BlockEditorState::new(format!("{key}/text")),
            quote: None,
            files: Vec::new(),
            status: MailDraftStatus::default(),
            missing: None,
            zone,
            requests: 0,
            version: next_version(),
            key,
        }
    }

    pub(super) fn field(&self, field: MailField) -> &Recipients {
        &self.fields[field as usize]
    }

    pub(super) fn field_mut(&mut self, field: MailField) -> &mut Recipients {
        &mut self.fields[field as usize]
    }

    /// The recipients of a field.
    pub fn recipients(&self, field: MailField) -> &[MailAddress] {
        &self.field(field).all
    }

    /// Puts other recipients into a field, each address once.
    pub fn set_recipients(&mut self, field: MailField, all: Vec<MailAddress>) {
        self.field_mut(field).set(all);
    }

    /// What it is about.
    pub fn subject(&self) -> &str {
        &self.subject.text
    }

    /// Writes another subject.
    pub fn set_subject(&mut self, subject: impl Into<String>) {
        self.subject = TextEdit::new(line(&subject.into()));
    }

    /// The text that the user writes. [`BlockEditorState::document`] has what they wrote.
    pub fn text(&self) -> &BlockEditorState {
        &self.body
    }

    /// The same to change it, such as to open the text of a saved draft with
    /// [`BlockEditorState::open`].
    pub fn text_mut(&mut self) -> &mut BlockEditorState {
        &mut self.body
    }

    /// The text that the message answers. It stands folded below the message. A text that is too
    /// large to show changes nothing.
    pub fn set_quote(&mut self, quote: Option<MailBody>) -> Result<(), ModelError> {
        let Some(body) = quote else {
            self.quote = None;
            return Ok(());
        };
        let mut text = DocumentState::new(format!("{}/quote", self.key));
        #[cfg(feature = "math")]
        text.set_formulas(false);
        let source = match &body {
            MailBody::Plain(text) => plain_as_markdown(text),
            MailBody::Markdown(text) => ready(text).source.into_owned(),
        };
        text.set_source(source, &DocumentLimits::default())?;
        let shown = false;
        self.quote = Some(Quote { body, text, shown });
        Ok(())
    }

    /// The files.
    pub fn attachments(&self) -> &[Attachment] {
        &self.files
    }

    /// Adds a file, or says how one with the same identity stands now. A new one is a change that is not
    /// saved yet.
    pub fn attach(&mut self, file: Attachment) {
        match self.files.iter_mut().find(|old| old.id == file.id) {
            Some(old) => *old = file,
            None => {
                self.files.push(file);
                self.changed();
            }
        }
        self.recheck();
    }

    /// Takes a file away, which is a change that is not saved yet.
    pub fn detach(&mut self, file: &Id) {
        let before = self.files.len();
        self.files.retain(|old| old.id != *file);
        if self.files.len() != before {
            self.changed();
        }
    }

    /// The number of the draft as it is now. Each change gives it a new one, so that [`Self::saved`]
    /// knows what the host has saved.
    pub fn version(&self) -> RequestId {
        RequestId(self.version)
    }

    /// The host has saved the draft with this number, at this time. If the user went on writing since
    /// then, the draft still counts as not saved.
    pub fn saved(&mut self, version: RequestId, at: Option<Instant>) -> Applied {
        self.answered(version, MailDraftStatus::Saved(at))
    }

    /// The host could not save the draft with this number; the reason is for the user.
    pub fn save_failed(&mut self, version: RequestId, reason: impl Into<String>) -> Applied {
        self.answered(version, MailDraftStatus::SaveFailed(reason.into()))
    }

    fn answered(&mut self, version: RequestId, status: MailDraftStatus) -> Applied {
        if version != self.version() || self.sends() {
            return Applied::Stale;
        }
        self.status = status;
        Applied::Accepted
    }

    /// How the draft stands.
    pub fn status(&self) -> &MailDraftStatus {
        &self.status
    }

    /// Says how the draft stands. What came of saving is for [`Self::saved`] and
    /// [`Self::save_failed`], which pass over an answer to an older draft.
    pub fn set_status(&mut self, status: MailDraftStatus) {
        self.status = status;
    }

    /// The suggestions for what the user typed, the best first. One for a request that nobody waits for
    /// any more changes nothing.
    pub fn suggest(&mut self, request: RequestId, offered: Vec<MailAddress>) -> Applied {
        let field = self.fields.iter_mut().find(|f| f.request == Some(request));
        let Some(field) = field else {
            return Applied::Stale;
        };
        let taken = |one: &MailAddress| {
            let same = |a: &MailAddress| crate::model::mailbox::same(a.address(), one.address());
            field.all.iter().any(same)
        };
        let offered = offered.into_iter().filter(|one| !taken(one));
        field.offered = offered.take(OFFERED).collect();
        field.active = 0;
        Applied::Accepted
    }

    /// The message as it is now.
    pub fn draft(&self) -> MailDraft {
        let all = |field| self.recipients(field).to_vec();
        MailDraft {
            to: all(MailField::To),
            cc: all(MailField::Cc),
            bcc: all(MailField::Bcc),
            subject: self.subject.text.trim().to_owned(),
            body: self.body.document().clone(),
            quote: self.quote.as_ref().map(|quote| quote.body.clone()),
            attachments: self.files.clone(),
        }
    }

    /// Asks for suggestions for what is written in a field.
    pub(super) fn ask(&mut self, field: MailField) -> Option<(RequestId, String)> {
        self.requests += 1;
        let request = RequestId(self.requests);
        let field = self.field_mut(field);
        let query = field.edit.text.trim().to_owned();
        if query.is_empty() {
            field.hide();
            return None;
        }
        field.request = Some(request);
        Some((request, query))
    }

    /// The draft is another one now.
    pub(super) fn changed(&mut self) {
        self.version = next_version();
        self.status = MailDraftStatus::Unsaved;
        self.recheck();
    }

    /// What is done now is not asked for any more.
    fn recheck(&mut self) {
        if self.missing.is_some() && self.missing != self.lacks() {
            self.missing = None;
        }
    }

    /// What keeps the message from being sent.
    pub(super) fn lacks(&self) -> Option<Missing> {
        let mut all = self.fields.iter().flat_map(|field| &field.all);
        let ready = |file: &Attachment| file.state == AttachmentState::Ready;
        if self.fields.iter().all(|field| field.all.is_empty()) {
            Some(Missing::Recipient)
        } else if !all.all(MailAddress::is_valid) {
            Some(Missing::Addresses)
        } else if !self.files.iter().all(ready) {
            Some(Missing::Files)
        } else if self.subject.text.trim().is_empty() {
            Some(Missing::Subject)
        } else {
            None
        }
    }

    /// Makes everything that is written into recipients, and says whether the message can be sent. Only a
    /// missing subject lets a second try pass.
    pub(super) fn ready(&mut self) -> bool {
        for field in &mut self.fields {
            field.commit();
        }
        let asked = self.missing == Some(Missing::Subject);
        self.missing = self.lacks();
        self.missing.is_none() || (asked && self.missing == Some(Missing::Subject))
    }

    pub(super) fn sends(&self) -> bool {
        self.status == MailDraftStatus::Sending
    }
}

/// A subject is one line, and a pasted book would stop the field.
pub(super) fn line(words: &str) -> String {
    let end = words.char_indices().nth(TYPED);
    let words = &words[..end.map_or(words.len(), |(end, _)| end)];
    let words = words.replace(['\n', '\r'], " ");
    if effort::slow_layout(&words) {
        effort::name(&words).into_owned()
    } else {
        words
    }
}
