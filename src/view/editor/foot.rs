//! The line below an editor: the length of the text and how saving stands.

use crate::view::tokens::Readable;
use rune::{El, icon, row, text};
use rune_kit::{Kit, glyphs};

use crate::model::base::RequestId;
use crate::model::editor::TextCounts;
use crate::view::messages::{EditorMessages, fill};
use crate::view::tokens::{caption, measures};

/// How saving stands. `T` is what the host was given.
#[derive(Clone)]
pub(super) enum Saving<T> {
    No,
    Waiting(RequestId, T),
    Failed(String),
}

/// What the line says about saving, and whether it is a failure.
pub(super) type SavingWords = (String, bool);

impl<T> Saving<T> {
    pub(super) fn words(&self, changed: bool, messages: &EditorMessages) -> SavingWords {
        match self {
            Saving::Failed(reason) => (fill(&messages.save_failed, &[("reason", reason)]), true),
            Saving::Waiting(..) => (messages.saving.clone(), false),
            Saving::No if changed => (messages.unsaved.clone(), false),
            Saving::No => (messages.saved.clone(), false),
        }
    }
}

/// The parts of the line.
pub(super) struct Foot<'a> {
    pub(super) key: &'a str,
    pub(super) counts: TextCounts,
    /// Why the last change was refused.
    pub(super) refused: Option<&'a String>,
    pub(super) saving: Option<SavingWords>,
    /// The others in the text.
    pub(super) people: Option<El>,
}

impl Foot<'_> {
    pub(super) fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<EditorMessages>();
        let layout = measures(kit);
        let small = caption(kit);
        let quiet = |words: String| {
            text(words)
                .readable(kit)
                .font(small)
                .color(kit.c.text_muted)
        };
        let counts = fill(
            &messages.counts,
            &[
                ("words", &self.counts.words.to_string()),
                ("characters", &self.counts.characters.to_string()),
            ],
        );
        let line = row()
            .self_stretch()
            .flex_wrap()
            .items_center()
            .px(layout.space.group)
            .py(layout.space.related)
            .gap(layout.space.group)
            .child(quiet(counts).key(format!("{}/counts", self.key)).grow(1.0))
            .children(self.people);
        let warning = |key: &str, words: String| {
            row()
                .key(format!("{}/{key}", self.key))
                .role("alert")
                .label(words.clone())
                .items_center()
                .gap(layout.space.related)
                .child(icon(&glyphs::WARNING, layout.icon.small).color(kit.c.danger.icon))
                .child(
                    text(words)
                        .readable(kit)
                        .font(small)
                        .color(kit.c.text_base)
                        .wrap(),
                )
        };
        if let Some(reason) = self.refused {
            return line.child(warning("refused", reason.clone()));
        }
        match self.saving {
            Some((words, true)) => line.child(warning("save-failed", words)),
            Some((words, false)) => line.child(
                quiet(words)
                    .key(format!("{}/status", self.key))
                    .role("status"),
            ),
            None => line,
        }
    }
}
