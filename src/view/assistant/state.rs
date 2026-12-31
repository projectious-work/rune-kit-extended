//! What a conversation remembers.

use rune::{ScrollPos, TextEdit};

use super::message::{AnswerEnd, AttachedFile, Author, Message, Source, Step, StepState};
use crate::model::base::effort::slow_layout;
use crate::model::base::{Id, ModelError};
use crate::view::document::DocumentLimits;

/// No line of so few bytes takes a ninth of the most work.
const HEAVY_BYTES: usize = 1_000;

/// The most lines of a draft that take that much, so that many of them do not stop the window
/// together.
const HEAVY_LINES: usize = 6;

/// How much a conversation takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConversationLimits {
    /// Bytes of one answer.
    pub answer_bytes: usize,
    /// Characters of one question.
    pub question_letters: usize,
    /// Steps of one answer, and as many sources.
    pub parts: usize,
}

impl Default for ConversationLimits {
    fn default() -> ConversationLimits {
        ConversationLimits {
            answer_bytes: 262_144,
            question_letters: 16_000,
            parts: 200,
        }
    }
}

/// A conversation. The host keeps it, sends the questions to the service and passes on what arrives.
pub struct ConversationState {
    pub(super) key: String,
    pub(super) limits: ConversationLimits,
    messages: Vec<Message>,
    pub(super) draft: TextEdit,
    pub(super) files: Vec<AttachedFile>,
    /// Whether the last paste into the field was taken back.
    pub(super) refused: bool,
    /// Whether the end is in view, so that an answer that grows stays there.
    pub(super) following: bool,
}

impl ConversationState {
    /// An empty conversation. `key` starts the keys of the elements.
    pub fn new(key: impl Into<String>, limits: ConversationLimits) -> ConversationState {
        ConversationState {
            key: key.into(),
            limits,
            messages: Vec::new(),
            draft: TextEdit::new(""),
            files: Vec::new(),
            refused: false,
            following: true,
        }
    }

    fn free(&self, id: &Id) -> Result<(), ModelError> {
        match self.find(id) {
            Some(_) => Err(ModelError::DuplicateId { id: id.clone() }),
            None => Ok(()),
        }
    }

    pub(super) fn find(&self, id: &Id) -> Option<&Message> {
        self.messages.iter().find(|message| message.id == *id)
    }

    pub(super) fn find_mut(&mut self, id: &Id) -> Option<&mut Message> {
        self.messages.iter_mut().find(|message| message.id == *id)
    }

    /// Adds a question of the user.
    pub fn ask(
        &mut self,
        id: impl Into<String>,
        text: impl Into<String>,
        files: Vec<AttachedFile>,
    ) -> Result<(), ModelError> {
        let id = Id::new(id);
        self.free(&id)?;
        let mut message = Message::new(&self.key, id, Author::User);
        message.question = text.into();
        message.files = files;
        self.messages.push(message);
        self.following = true;
        Ok(())
    }

    /// Starts an answer, to which the next parts belong. An answer that still runs is stopped.
    pub fn begin(&mut self, id: impl Into<String>) -> Result<(), ModelError> {
        let id = Id::new(id);
        self.free(&id)?;
        self.finish(AnswerEnd::Stopped);
        self.messages
            .push(Message::new(&self.key, id, Author::Assistant));
        Ok(())
    }

    /// Starts an answer again at its place, without what it held.
    pub fn restart(&mut self, id: &Id) -> Result<(), ModelError> {
        let at = self
            .messages
            .iter()
            .position(|m| m.id == *id && m.author == Author::Assistant)
            .ok_or_else(|| ModelError::UnknownId { id: id.clone() })?;
        self.finish(AnswerEnd::Stopped);
        self.messages[at] = Message::new(&self.key, id.clone(), Author::Assistant);
        Ok(())
    }

    fn running(&mut self) -> Option<&mut Message> {
        self.messages
            .iter_mut()
            .rfind(|m| m.author == Author::Assistant && m.end.is_none())
    }

    /// Adds the next part of the text to the running answer; without one it does nothing. A part that
    /// takes the answer above a limit is refused, and so is all that follows: the answer keeps its
    /// text, and the view says that the rest is missing.
    pub fn append(&mut self, part: &str) -> Result<(), ModelError> {
        let limit = self.limits.answer_bytes;
        let Some(answer) = self.running() else {
            return Ok(());
        };
        let above = ModelError::LimitExceeded {
            limit: "answer_bytes",
        };
        if answer.cut {
            return Err(above);
        }
        let length = answer.text.source().len().saturating_add(part.len());
        if length > limit {
            answer.cut = true;
            return Err(above);
        }
        let mut text = String::with_capacity(length);
        text.push_str(answer.text.source());
        text.push_str(part);
        let set = answer.text.set_source(text, &DocumentLimits::default());
        answer.cut = set.is_err();
        set
    }

    /// Adds a step to the running answer, or replaces the one with the same identity.
    pub fn step(&mut self, step: Step) -> Result<(), ModelError> {
        let most = self.limits.parts;
        let Some(answer) = self.running() else {
            return Ok(());
        };
        let full = answer.steps.len() >= most;
        match answer.steps.iter_mut().find(|s| s.id == step.id) {
            Some(known) => *known = step,
            None if full => {
                return Err(ModelError::LimitExceeded { limit: "parts" });
            }
            None => answer.steps.push(step),
        }
        Ok(())
    }

    /// Adds a source to the running answer, or replaces the one with the same identity.
    pub fn source(&mut self, source: Source) -> Result<(), ModelError> {
        let most = self.limits.parts;
        let Some(answer) = self.running() else {
            return Ok(());
        };
        let full = answer.sources.len() >= most;
        match answer.sources.iter_mut().find(|s| s.id == source.id) {
            Some(known) => *known = source,
            None if full => {
                return Err(ModelError::LimitExceeded { limit: "parts" });
            }
            None => answer.sources.push(source),
        }
        Ok(())
    }

    /// Ends the running answer; without one it does nothing. Steps that still ran are skipped then,
    /// or failed with an answer that broke off.
    pub fn finish(&mut self, end: AnswerEnd) {
        let Some(answer) = self.running() else {
            return;
        };
        let left = match end {
            AnswerEnd::Failed(_) => StepState::Failed,
            AnswerEnd::Done | AnswerEnd::Stopped => StepState::Skipped,
        };
        for step in &mut answer.steps {
            if step.state == StepState::Running {
                step.state = left;
            }
        }
        answer.end = Some(end);
    }

    /// Removes a message. The host does so when it takes a question back.
    pub fn remove(&mut self, id: &Id) {
        self.messages.retain(|message| message.id != *id);
    }

    /// Removes every message. The draft stays.
    pub fn clear(&mut self) {
        self.messages.clear();
        self.following = true;
    }

    /// The messages from the first to the newest.
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// The answer that runs.
    pub fn answering(&self) -> Option<&Message> {
        let answers = self.messages.iter().rev();
        answers
            .filter(|m| m.author == Author::Assistant)
            .find(|m| m.end.is_none())
    }

    /// What the user has written and not sent.
    pub fn draft(&self) -> &str {
        &self.draft.text
    }

    /// Puts a text into the field, such as an example or a question that could not be sent. A text
    /// that no field can show changes nothing, and the view says so.
    pub fn set_draft(&mut self, text: impl Into<String>) {
        let text = text.into();
        self.refused = self.is_too_much(&text);
        if !self.refused {
            self.draft = TextEdit::new(text);
        }
    }

    /// Whether a text would hold the window for too long.
    fn is_too_much(&self, text: &str) -> bool {
        if text.len() > self.limits.answer_bytes {
            return true;
        }
        // Three times the length is nine times the work: lines that cost a ninth of the most.
        let long = text.split('\n').filter(|line| line.len() > HEAVY_BYTES);
        let heavy = long.clone().filter(|line| slow_layout(&line.repeat(3)));
        long.clone().any(slow_layout) || heavy.count() > HEAVY_LINES
    }

    /// Reads what the user typed, pasted or dropped, and takes it back if it is too much.
    pub(super) fn typed(&mut self) {
        self.refused = self.is_too_much(&self.draft.text);
        if self.refused {
            self.draft.undo();
        }
    }

    /// The files that go with the next question.
    pub fn files(&self) -> &[AttachedFile] {
        &self.files
    }

    /// Adds a file to the next question, or replaces the one with the same identity.
    pub fn attach(&mut self, file: AttachedFile) {
        match self.files.iter_mut().find(|known| known.id == file.id) {
            Some(known) => *known = file,
            None => self.files.push(file),
        }
    }

    /// Takes a file from the next question.
    pub fn detach(&mut self, id: &Id) {
        self.files.retain(|file| file.id != *id);
    }

    /// Whether the view stays at the newest message. It does until the user looks back.
    pub fn is_following(&self) -> bool {
        self.following
    }

    /// How many characters the draft is above the limit.
    pub(super) fn over(&self) -> usize {
        let letters = self.draft.text.chars().count();
        letters.saturating_sub(self.limits.question_letters)
    }

    /// Whether the draft can be sent now.
    pub(super) fn can_send(&self) -> bool {
        self.answering().is_none() && !self.draft.text.trim().is_empty() && self.over() == 0
    }

    /// Takes the draft and its files out of the field.
    pub(super) fn take_draft(&mut self) -> Option<(String, Vec<AttachedFile>)> {
        if !self.can_send() {
            return None;
        }
        let draft = std::mem::replace(&mut self.draft, TextEdit::new(""));
        Some((
            draft.text.trim().to_owned(),
            std::mem::take(&mut self.files),
        ))
    }

    /// Notes whether the end is in view. It says whether that changed.
    pub(super) fn scrolled(&mut self, at: ScrollPos, near: f32) -> bool {
        let end = at.max[1] - at.offset[1] <= near;
        let changed = end != self.following;
        self.following = end;
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> ConversationState {
        let mut state = ConversationState::new("c", ConversationLimits::default());
        assert!(
            state
                .ask("q1", "Which orders are late?", Vec::new())
                .is_ok()
        );
        assert!(state.begin("a1").is_ok());
        state
    }

    #[test]
    fn aic002_an_answer_grows_until_it_ends() {
        let mut state = state();
        for part in ["Two **or", "ders** are", " late."] {
            assert!(state.append(part).is_ok());
        }
        state.finish(AnswerEnd::Done);
        assert!(state.append(" More.").is_ok(), "too late, and no error");
        assert_eq!(state.messages()[1].text(), "Two **orders** are late.");
        assert_eq!(state.messages()[1].end(), Some(&AnswerEnd::Done));
        assert!(state.answering().is_none());
        assert!(state.begin("q1").is_err(), "the identity is taken");
    }

    #[test]
    fn aic003_after_a_refused_part_nothing_follows() {
        let mut state = state();
        state.limits.answer_bytes = 10;
        assert!(state.append("12345678").is_ok());
        assert!(state.append("90abc").is_err());
        assert!(state.append("d").is_err(), "it would hide the hole");
        assert_eq!(state.messages()[1].text(), "12345678");
        assert!(state.messages()[1].is_cut());
        let id = Id::new("a1");
        assert!(state.restart(&id).is_ok());
        assert!(state.append("again").is_ok() && !state.messages()[1].is_cut());
    }

    #[test]
    fn aic004_steps_and_sources_are_replaced_by_their_identity() {
        let mut state = state();
        state.limits.parts = 2;
        assert!(state.step(Step::new("s", "Search")).is_ok());
        assert!(state.step(Step::new("t", "Read")).is_ok());
        assert!(state.step(Step::new("u", "Write")).is_err());
        let done = Step::new("s", "Search").state(StepState::Done);
        assert!(state.step(done).is_ok());
        state.finish(AnswerEnd::Failed("No connection".into()));
        let states: Vec<_> = state.messages()[1]
            .steps()
            .iter()
            .map(|s| s.state)
            .collect();
        assert_eq!(states, [StepState::Done, StepState::Failed]);
    }

    #[test]
    fn aic030_a_draft_is_sent_only_whole_and_never_into_a_running_answer() {
        let mut state = state();
        state.set_draft("  And why?\n");
        state.attach(AttachedFile::new("f", "orders.csv"));
        assert!(state.take_draft().is_none(), "an answer runs");
        state.finish(AnswerEnd::Stopped);
        state.limits.question_letters = 4;
        assert_eq!(state.over(), 7);
        assert!(state.take_draft().is_none(), "it is too long");
        state.limits.question_letters = 100;
        let sent = state.take_draft();
        assert!(sent.is_some_and(|(text, files)| text == "And why?" && files.len() == 1));
        assert!(state.draft().is_empty() && state.files().is_empty());
        state.set_draft(" \n ");
        assert!(state.take_draft().is_none(), "nothing to send");
    }
}
