//! A question of a forum with its answers.

use super::message::TalkMessage;
use crate::model::base::Id;

/// A question: a message with a title and votes.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Question {
    /// What it is about, in one line.
    pub title: String,
    /// Its words, its author and its files.
    pub message: TalkMessage,
    /// The votes for it less those against it.
    pub votes: i64,
    /// Whether the user voted for it (`true`) or against it.
    pub mine: Option<bool>,
    /// Short words that say where it belongs.
    pub tags: Vec<String>,
}

impl Question {
    /// A question without votes.
    pub fn new(title: impl Into<String>, message: TalkMessage) -> Question {
        Question {
            title: title.into(),
            message,
            votes: 0,
            mine: None,
            tags: Vec::new(),
        }
    }

    /// The votes, and the one of the user.
    #[must_use]
    pub fn votes(mut self, votes: i64, mine: Option<bool>) -> Question {
        (self.votes, self.mine) = (votes, mine);
        self
    }

    /// Short words that say where it belongs.
    #[must_use]
    pub fn tags(mut self, tags: Vec<String>) -> Question {
        self.tags = tags;
        self
    }
}

/// An answer to a question.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Answer {
    /// Its words, its author and its files.
    pub message: TalkMessage,
    /// The votes for it less those against it.
    pub votes: i64,
    /// Whether the user voted for it (`true`) or against it.
    pub mine: Option<bool>,
    /// Whether it is the best one, as who asked says.
    pub best: bool,
}

impl Answer {
    /// An answer without votes.
    pub fn new(message: TalkMessage) -> Answer {
        Answer {
            message,
            votes: 0,
            mine: None,
            best: false,
        }
    }

    /// The votes, and the one of the user.
    #[must_use]
    pub fn votes(mut self, votes: i64, mine: Option<bool>) -> Answer {
        (self.votes, self.mine) = (votes, mine);
        self
    }

    /// Whether it is the best one.
    #[must_use]
    pub fn best(mut self, best: bool) -> Answer {
        self.best = best;
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.message.id
    }
}

/// The order of the answers. The best one is always the first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AnswerOrder {
    /// Those with the most votes first.
    #[default]
    Votes,
    /// The newest first.
    Newest,
    /// The oldest first.
    Oldest,
}

/// The places of the answers in an order.
pub(crate) fn in_order(answers: &[Answer], order: AnswerOrder) -> Vec<usize> {
    let mut places: Vec<usize> = (0..answers.len()).collect();
    places.sort_by(|&a, &b| {
        let (a, b) = (&answers[a], &answers[b]);
        let (older, newer) = (a.message.sent, b.message.sent);
        let by = match order {
            AnswerOrder::Votes => b.votes.cmp(&a.votes).then(older.cmp(&newer)),
            AnswerOrder::Newest => newer.cmp(&older),
            AnswerOrder::Oldest => older.cmp(&newer),
        };
        b.best.cmp(&a.best).then(by)
    });
    places
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::base::Person;
    use crate::model::time::Instant;

    #[test]
    fn tlk072_the_best_answer_is_first_in_every_order() {
        let answer = |id: &str, minute: i64, votes: i64| {
            let at = Instant::from_millis(minute * 60_000).unwrap_or(Instant::EPOCH);
            let who = Person::new(Id::new("ann"), "Ann");
            Answer::new(TalkMessage::new(id, who, at, "x")).votes(votes, None)
        };
        let all = [
            answer("a", 1, 2),
            answer("b", 2, 9),
            answer("c", 3, -1).best(true),
            answer("d", 4, 2),
        ];
        let read = |order| -> String {
            let places = in_order(&all, order).into_iter();
            places.map(|at| all[at].id().to_string()).collect()
        };
        assert_eq!(read(AnswerOrder::Votes), "cbad");
        assert_eq!(read(AnswerOrder::Newest), "cdba");
        assert_eq!(read(AnswerOrder::Oldest), "cabd");
    }
}
