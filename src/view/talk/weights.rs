//! What the texts of the messages cost, so that no conversation stops the window.

use crate::model::base::effort::{DENSE, brief, density, name, thinned};
use crate::model::base::unseen::revealed_name;
use crate::model::talk::{SendState, TalkMessage};

/// What one message takes of the marks that a conversation holds.
#[derive(Default)]
pub(super) struct Weight {
    density: usize,
    /// Its words with a code for each mark that is too much with the other messages.
    pub(super) thin: Option<String>,
}

impl Weight {
    pub(super) fn of(message: &TalkMessage) -> Weight {
        let name_of = |words: &str| name(&revealed_name(words)).into_owned();
        let mut names = vec![name_of(message.author.name())];
        if let Some(quote) = &message.quote {
            names.push(name_of(&quote.author));
            names.push(brief(revealed_name(&quote.text).into_owned()));
        }
        for file in &message.files {
            names.extend([name_of(&file.name), name_of(&file.detail)]);
        }
        if let SendState::Failed(reason) = &message.state {
            names.push(name_of(reason));
        }
        let names = density(&names.join("\n"));
        Weight {
            density: density(&message.text.text).saturating_add(names),
            thin: None,
        }
    }
}

/// Decides which messages are drawn with codes for their marks. They count from the last one of
/// `all`, which is the one that the user sees first.
pub(super) fn settle<'a>(all: impl DoubleEndedIterator<Item = (&'a TalkMessage, &'a mut Weight)>) {
    let mut sum = 0_usize;
    for (message, weight) in all.rev() {
        let with = sum.saturating_add(weight.density);
        if weight.density == 0 || with <= DENSE {
            sum = with;
            weight.thin = None;
        } else if weight.thin.is_none() {
            weight.thin = Some(thinned(&message.text.text));
        }
    }
}
