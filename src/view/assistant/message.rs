//! What a conversation consists of.

use super::parts::shown;
use crate::model::base::Id;
use crate::model::base::effort::{density, thinned};
use crate::view::document::{DocumentLimits, DocumentState};

/// Who wrote a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Author {
    /// The person in front of the window.
    User,
    /// The AI service.
    Assistant,
}

/// How an answer ended.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnswerEnd {
    /// It is whole.
    Done,
    /// The user stopped it.
    Stopped,
    /// It broke off. The reason is the host's, in words for the user.
    Failed(String),
}

/// A file that goes with a question. The host holds what is in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachedFile {
    /// Unique among the files of a question.
    pub id: Id,
    /// Its name.
    pub name: String,
    /// Its size or kind; empty if that says nothing.
    pub detail: String,
}

impl AttachedFile {
    /// A file without more words.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> AttachedFile {
        AttachedFile {
            id: Id::new(id),
            name: name.into(),
            detail: String::new(),
        }
    }

    /// Its size or kind.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> AttachedFile {
        self.detail = detail.into();
        self
    }
}

/// How a step of an agent stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StepState {
    /// It runs.
    Running,
    /// It is done.
    Done,
    /// It failed.
    Failed,
    /// The user did not allow it.
    Rejected,
    /// The agent or the host left it out.
    Skipped,
}

/// Something that the agent did on the way to its answer, such as a search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// Unique in its message.
    pub id: Id,
    /// What it did, in words of the host.
    pub title: String,
    /// With what, and what came back. It may come from the agent, so the view shows signs that a
    /// reader could miss. Empty if there is nothing to say.
    pub detail: String,
    /// How it stands.
    pub state: StepState,
}

impl Step {
    /// A step that runs.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Step {
        Step {
            id: Id::new(id),
            title: title.into(),
            detail: String::new(),
            state: StepState::Running,
        }
    }

    /// With what, and what came back.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Step {
        self.detail = detail.into();
        self
    }

    /// Another state.
    #[must_use]
    pub fn state(mut self, state: StepState) -> Step {
        self.state = state;
        self
    }
}

/// What an answer is based on. The answer cites the first one as `[1](#source-1)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// Unique in its message.
    pub id: Id,
    /// Its title.
    pub title: String,
    /// Where it is, such as a web address or a folder; empty if that says nothing.
    pub place: String,
    /// The passage that the answer rests on; empty if there is none.
    pub passage: String,
}

impl Source {
    /// A source without a place and a passage.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Source {
        Source {
            id: Id::new(id),
            title: title.into(),
            place: String::new(),
            passage: String::new(),
        }
    }

    /// Where it is.
    #[must_use]
    pub fn place(mut self, place: impl Into<String>) -> Source {
        self.place = place.into();
        self
    }

    /// The passage that the answer rests on.
    #[must_use]
    pub fn passage(mut self, passage: impl Into<String>) -> Source {
        self.passage = passage.into();
        self
    }
}

/// A text with a code in place of each mark that is too much with the other messages.
pub(super) enum Thin {
    /// An answer as it is read.
    Document(Box<DocumentState>),
    /// A question, or an answer that no document holds with its codes.
    Plain(String),
}

/// One question or answer of a conversation.
pub struct Message {
    key: String,
    pub(super) id: Id,
    pub(super) author: Author,
    /// The text of an answer is read as Markdown; that of a question is shown as it is.
    pub(super) text: DocumentState,
    pub(super) question: String,
    pub(super) files: Vec<AttachedFile>,
    pub(super) steps: Vec<Step>,
    pub(super) sources: Vec<Source>,
    /// `None` while the answer runs.
    pub(super) end: Option<AnswerEnd>,
    /// Whether a part of the answer was refused. Nothing may follow it, or the text would have a
    /// hole that nobody sees.
    pub(super) cut: bool,
    pub(super) steps_open: bool,
    pub(super) source_open: Option<Id>,
    /// What its text takes of the marks that a conversation holds, and what its steps and sources take.
    text_density: usize,
    parts_density: usize,
    /// What the names of its files, steps and sources take together.
    names_density: usize,
    /// The text to draw where the message is too much with those before it.
    pub(super) thin: Option<Thin>,
}

impl Message {
    pub(super) fn new(key: &str, id: Id, author: Author) -> Message {
        Message {
            key: key.to_owned(),
            text: DocumentState::new(message_key(key, &id)),
            id,
            author,
            question: String::new(),
            files: Vec::new(),
            steps: Vec::new(),
            sources: Vec::new(),
            end: None,
            cut: false,
            steps_open: false,
            source_open: None,
            text_density: 0,
            parts_density: 0,
            names_density: 0,
            thin: None,
        }
    }

    /// What it takes of the marks that a conversation holds.
    pub(super) fn density(&self) -> usize {
        let parts = self.parts_density.saturating_add(self.names_density);
        self.text_density.saturating_add(parts)
    }

    /// Measures the text after it changed.
    pub(super) fn measure(&mut self) {
        self.text_density = density(self.text());
        self.thin = None;
    }

    /// Measures the names after one of them changed.
    pub(super) fn measure_names(&mut self) {
        let files = self.files.iter().flat_map(|f| [&f.name, &f.detail]);
        let steps = self.steps.iter().map(|step| &step.title);
        let sources = self.sources.iter().flat_map(|s| [&s.title, &s.place]);
        let names = files.chain(steps).chain(sources);
        let all: Vec<_> = names
            .filter(|name| !name.is_ascii())
            .map(|name| shown(name))
            .collect();
        self.names_density = density(&all.join("\n"));
    }

    /// Notes that a detail of a step or the passage of a source took the place of another one.
    pub(super) fn exchange(&mut self, before: usize, after: &str) {
        let others = self.parts_density.saturating_sub(before);
        self.parts_density = others.saturating_add(density(after));
    }

    /// Draws the marks of the text that are too much as their codes. The text itself stays.
    pub(super) fn make_thin(&mut self) {
        let text = thinned(self.text());
        let mut document = DocumentState::new(self.text_key());
        let read = self.author == Author::Assistant
            && document
                .set_source(text.clone(), &DocumentLimits::default())
                .is_ok();
        self.thin = Some(if read {
            Thin::Document(Box::new(document))
        } else {
            Thin::Plain(text)
        });
    }

    /// The key of its element; the keys of its parts begin with it.
    pub(super) fn text_key(&self) -> String {
        message_key(&self.key, &self.id)
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Who wrote it.
    pub fn author(&self) -> Author {
        self.author
    }

    /// Its text; that of an answer is Markdown.
    pub fn text(&self) -> &str {
        match self.author {
            Author::User => &self.question,
            Author::Assistant => self.text.source(),
        }
    }

    /// The files of a question.
    pub fn files(&self) -> &[AttachedFile] {
        &self.files
    }

    /// What the agent did for an answer.
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// What an answer is based on.
    pub fn sources(&self) -> &[Source] {
        &self.sources
    }

    /// How an answer ended; `None` while it runs and for a question.
    pub fn end(&self) -> Option<&AnswerEnd> {
        self.end.as_ref()
    }

    /// Whether a part of the answer is missing at its end, because it was above a limit.
    pub fn is_cut(&self) -> bool {
        self.cut
    }
}

fn message_key(key: &str, id: &Id) -> String {
    format!("{key}/message/{}", id.key_part())
}
