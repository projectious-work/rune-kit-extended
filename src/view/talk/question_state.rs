//! What the page of a question shows and remembers.

use super::draft::TalkDraft;
use super::state::TalkLimits;
use super::weights::{Weight, settle};
use crate::model::base::{Id, ModelError};
use crate::model::talk::{Answer, AnswerOrder, Question, TalkMessage, clip, in_order};
use crate::model::time::{Instant, Zone};

/// A question of a forum with its answers. The host keeps it and passes on what its service says.
pub struct QuestionState {
    pub(super) key: String,
    pub(super) me: Id,
    pub(super) zone: Zone,
    pub(super) now: Instant,
    limits: TalkLimits,
    question: Question,
    answers: Vec<Answer>,
    /// Those of the question, then those of the answers.
    weights: Vec<Weight>,
    cut: Vec<Id>,
    /// The places of the answers as the page shows them.
    pub(super) places: Vec<usize>,
    pub(super) order: AnswerOrder,
    pub(super) draft: TalkDraft,
}

impl QuestionState {
    /// A question without answers, seen by the person `me`, with times for `zone`. `key` starts the
    /// keys of the elements.
    pub fn new(
        key: impl Into<String>,
        me: Id,
        zone: Zone,
        question: Question,
        limits: TalkLimits,
    ) -> QuestionState {
        let mut state = QuestionState {
            key: key.into(),
            me,
            zone,
            now: Instant::EPOCH,
            limits,
            question,
            answers: Vec::new(),
            weights: Vec::new(),
            cut: Vec::new(),
            places: Vec::new(),
            order: AnswerOrder::Votes,
            draft: TalkDraft::new(limits.letters),
        };
        state.measure();
        state
    }

    /// Tells the present time, so that the page can say "today". The library does not read it.
    pub fn set_now(&mut self, now: Instant) {
        self.now = now;
    }

    /// The question.
    pub fn question(&self) -> &Question {
        &self.question
    }

    /// Puts another question, or the same one with other votes, in its place.
    pub fn set_question(&mut self, question: Question) {
        // A text that was cut stays so until the host gives the message again.
        let old = &self.question.message.id;
        self.cut.retain(|id| id != old);
        self.question = question;
        self.measure();
    }

    /// The answers in the order of the host.
    pub fn answers(&self) -> &[Answer] {
        &self.answers
    }

    /// Shows these answers.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] for more than [`TalkLimits::messages`], and
    /// [`ModelError::DuplicateId`] for an identity that comes twice. Nothing changes then.
    pub fn set_answers(&mut self, answers: Vec<Answer>) -> Result<(), ModelError> {
        if answers.len() > self.limits.messages {
            return Err(ModelError::LimitExceeded { limit: "messages" });
        }
        let mut known = std::collections::HashSet::from([&self.question.message.id]);
        if let Some(twice) = answers.iter().find(|answer| !known.insert(answer.id())) {
            return Err(ModelError::DuplicateId {
                id: twice.id().clone(),
            });
        }
        let question = &self.question.message.id;
        self.cut.retain(|id| id == question);
        self.answers = answers;
        self.measure();
        Ok(())
    }

    /// The order in which the page shows the answers.
    pub fn order(&self) -> AnswerOrder {
        self.order
    }

    /// Shows the answers in another order.
    pub fn set_order(&mut self, order: AnswerOrder) {
        self.order = order;
        self.measure();
    }

    /// The answer that the user writes.
    pub fn draft(&self) -> &TalkDraft {
        &self.draft
    }

    /// The same, to add a file or to answer with suggestions.
    pub fn draft_mut(&mut self) -> &mut TalkDraft {
        &mut self.draft
    }

    fn measure(&mut self) {
        let most = self.limits.text_bytes;
        let cut = &mut self.cut;
        let all = std::iter::once(&mut self.question.message);
        let all = all.chain(self.answers.iter_mut().map(|answer| &mut answer.message));
        self.weights = all
            .map(|message| {
                message.tidy();
                let long = clip(&mut message.text, most);
                if long && !cut.contains(&message.id) {
                    cut.push(message.id.clone());
                }
                Weight::of(message)
            })
            .collect();
        self.places = in_order(&self.answers, self.order);
        // The question and the first answers come first here, so they count first.
        let mut weights: Vec<Option<&mut Weight>> = self.weights.iter_mut().map(Some).collect();
        let shown = std::iter::once(0).chain(self.places.iter().map(|at| at + 1));
        let mut all = Vec::with_capacity(self.answers.len() + 1);
        for at in shown {
            let message = match at.checked_sub(1) {
                None => Some(&self.question.message),
                Some(at) => self.answers.get(at).map(|answer| &answer.message),
            };
            if let (Some(message), Some(weight)) =
                (message, weights.get_mut(at).and_then(Option::take))
            {
                all.push((message, weight));
            }
        }
        settle(all.into_iter().rev());
    }

    /// The words with codes for a message that is too much with the others, and whether it is cut.
    pub(super) fn look(&self, message: &TalkMessage, at: usize) -> (Option<&str>, bool) {
        let thin = self
            .weights
            .get(at)
            .and_then(|weight| weight.thin.as_deref());
        (thin, self.cut.contains(&message.id))
    }

    pub(super) fn message_key(&self, id: &Id) -> String {
        format!("{}/message/{}", self.key, id.key_part())
    }
}
