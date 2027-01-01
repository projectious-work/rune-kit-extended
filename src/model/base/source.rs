//! What helps a user to write a source text: what can stand at the caret, how the parts are written,
//! and what is wrong (`edit-beside`). The models of the notations give it, the editor shows it.

use std::ops::Range;

/// The longest text for which a notation works out what can follow, in bytes. It does so with each
/// key.
pub const MOST_AIDED: usize = 100_000;

/// Something that can be written at the caret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceOption {
    /// How it shows in the list. It is also what the letters before the caret are compared with.
    pub label: String,
    /// What it means, in a few words.
    pub detail: String,
    /// The bytes of the text that it replaces. They end at the caret; the letters in them are what
    /// the user has typed of it.
    pub replace: Range<usize>,
    /// The text that is put there.
    pub insert: String,
    /// Where the caret goes, in bytes of `insert`.
    pub caret: usize,
}

impl SourceOption {
    /// An option that replaces `replace` and leaves the caret behind it.
    pub fn new(
        label: impl Into<String>,
        detail: impl Into<String>,
        replace: Range<usize>,
        insert: impl Into<String>,
    ) -> SourceOption {
        let insert = insert.into();
        SourceOption {
            label: label.into(),
            detail: detail.into(),
            replace,
            caret: insert.len(),
            insert,
        }
    }

    /// The same with the caret within the text, `back` bytes before its end.
    #[must_use]
    pub fn back(mut self, back: usize) -> SourceOption {
        let caret = self.insert.len().saturating_sub(back);
        self.caret = self.insert.floor_char_boundary(caret);
        self
    }

    /// What the user has typed of it, if its bytes are a part of `text`.
    pub fn typed<'t>(&self, text: &'t str) -> Option<&'t str> {
        text.get(self.replace.clone())
    }

    /// Whether the text holds all of it already.
    pub(crate) fn is_there(&self, text: &str) -> bool {
        let typed = self.typed(text).filter(|typed| !typed.is_empty());
        typed.is_some_and(|typed| typed == self.insert.trim() || typed == self.label)
    }
}

/// The options that fit what is typed: those that begin with it first, then those that hold it.
/// Upper and lower case count as the same. An option that is already there as a whole is left out.
pub fn fitting(text: &str, options: Vec<SourceOption>) -> Vec<SourceOption> {
    let mut ranked: Vec<(bool, SourceOption)> = options
        .into_iter()
        .filter_map(|option| {
            let typed = option.typed(text)?;
            if typed.is_empty() {
                return Some((false, option));
            }
            if option.is_there(text) {
                return None;
            }
            let (typed, label) = (typed.to_lowercase(), option.label.to_lowercase());
            let begins = label.starts_with(&typed);
            (begins || label.contains(&typed)).then_some((!begins, option))
        })
        .collect();
    // The order of the notation stays within each group.
    ranked.sort_by_key(|(later, _)| *later);
    ranked.into_iter().map(|(_, option)| option).collect()
}

/// A line of the help: how something is written, and what it means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceHint {
    /// How it is written.
    pub write: String,
    /// What it means.
    pub means: String,
    /// What a press puts at the caret; `None` for a line that only explains.
    pub insert: Option<String>,
}

impl SourceHint {
    /// A line that a press puts into the text as it stands there.
    pub fn new(write: impl Into<String>, means: impl Into<String>) -> SourceHint {
        let write = write.into();
        SourceHint {
            insert: Some(write.clone()),
            write,
            means: means.into(),
        }
    }

    /// The same, but a press puts in this text.
    #[must_use]
    pub fn insert(mut self, text: impl Into<String>) -> SourceHint {
        self.insert = Some(text.into());
        self
    }
}

/// What is wrong with a source text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceMistake {
    /// The bytes of the text that are wrong. An empty range is a place where something is missing.
    pub at: Option<Range<usize>>,
    /// What is wrong, for the user. It names no part of the text that the user did not write.
    pub words: String,
    /// Whether the drawing shows the text all the same, as a document does with a reference that leads
    /// nowhere yet.
    pub drawn: bool,
}

impl SourceMistake {
    /// A mistake at these bytes.
    pub fn new(at: Range<usize>, words: impl Into<String>) -> SourceMistake {
        SourceMistake {
            at: Some(at),
            words: words.into(),
            drawn: false,
        }
    }

    /// A mistake that has no place in the text.
    pub fn anywhere(words: impl Into<String>) -> SourceMistake {
        SourceMistake {
            at: None,
            words: words.into(),
            drawn: false,
        }
    }

    /// The same for a mistake that does not keep the text from being drawn. An editor does not say then
    /// that the drawing is an older one.
    #[must_use]
    pub fn still_drawn(mut self) -> SourceMistake {
        self.drawn = true;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_that_begin_with_the_typed_letters_come_first() {
        let option = |label: &str| SourceOption::new(label, "", 0..2, label);
        let all = ["condition", "date", "On", "on"].map(option).to_vec();
        let found = fitting("on", all);
        let names: Vec<_> = found.iter().map(|o| o.label.as_str()).collect();
        // "on" is there already.
        assert_eq!(names, ["On", "condition"]);
        assert!(fitting("é", vec![SourceOption::new("a", "", 0..1, "a")]).is_empty());
    }

    #[test]
    fn the_caret_never_splits_a_letter() {
        let option = SourceOption::new("é", "", 0..0, "é").back(1);
        assert_eq!(option.caret, 0);
        assert_eq!(SourceOption::new("a", "", 0..0, "a").back(9).caret, 0);
    }
}
