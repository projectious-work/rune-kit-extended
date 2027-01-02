//! `SaveStatus`: what of the user's work is saved.

use rune::{El, Tx, TxHandler};
use rune_kit::{Kit, glyphs};

use super::banner::{Action, Banner, Sign};
use crate::view::messages::{Messages, fill};

/// The saving of the user's changes as the host knows it. Only [`SaveState::Saved`] is ever shown as
/// saved; every other state carries the count of changes that are not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SaveState {
    /// Nothing is left to save.
    Saved,
    /// Changes are on their way.
    Saving {
        /// How many.
        count: usize,
    },
    /// Changes wait, such as for the connection.
    Waiting {
        /// How many.
        count: usize,
    },
    /// Changes were refused or lost on the way.
    Failed {
        /// How many.
        count: usize,
    },
}

/// One line that tells what is saved; a failure offers to try again.
#[must_use = "build gives the element"]
pub struct SaveStatus {
    key: String,
    state: SaveState,
    detail: Option<String>,
    retry: Option<TxHandler>,
}

impl SaveStatus {
    /// The line for this state.
    pub fn new(key: impl Into<String>, state: SaveState) -> SaveStatus {
        SaveStatus {
            key: key.into(),
            state,
            detail: None,
            retry: None,
        }
    }

    /// A sentence below the state, such as when or why, in the words of the host.
    pub fn detail(mut self, detail: impl Into<String>) -> SaveStatus {
        self.detail = Some(detail.into());
        self
    }

    /// Reports that the user wants another try. Without it the button is disabled.
    pub fn on_retry<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> SaveStatus {
        self.retry = Some(TxHandler::new(f));
        self
    }

    /// An enabled button that does nothing, for the stories.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn idle(mut self) -> SaveStatus {
        self.retry = Some(TxHandler::any(|_| {}));
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let counted =
            |template: &str, count: usize| fill(template, &[("count", &count.to_string())]);
        let (sign, title) = match self.state {
            SaveState::Saved => (
                Sign::Glyph(&glyphs::CHECK, kit.c.success.icon),
                messages.save_saved.clone(),
            ),
            SaveState::Saving { count } => (Sign::Busy, counted(&messages.save_saving, count)),
            SaveState::Waiting { count } => (
                Sign::Glyph(&glyphs::CLOCK, kit.c.warning.icon),
                counted(&messages.save_waiting, count),
            ),
            SaveState::Failed { count } => (
                Sign::Glyph(&glyphs::WARNING, kit.c.danger.icon),
                counted(&messages.save_failed, count),
            ),
        };
        let failed = matches!(self.state, SaveState::Failed { .. });
        let action = failed.then(|| Action {
            id: "retry",
            label: &messages.retry,
            handler: self.retry,
        });
        Banner {
            key: self.key,
            sign,
            title,
            detail: self.detail,
            alert: failed,
            action,
        }
        .build(kit)
    }
}
