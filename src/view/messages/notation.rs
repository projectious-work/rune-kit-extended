//! The texts of the help for source texts (`notation-source`). A notation says a text by its English
//! form, so each area keeps its own list of the German ones and all of them grow without each other.

mod algorithms;
mod biology;
mod chemistry;
mod chess;
mod chords;
mod diagrams;
mod latex;
mod markdown;
mod timing;
mod works;

use std::collections::BTreeMap;

use rune_kit::{Kit, KitExt};

/// The German texts by the English ones.
type Texts = &'static [(&'static str, &'static str)];

/// The German texts of all areas.
const GERMAN: [Texts; 10] = [
    algorithms::GERMAN,
    biology::GERMAN,
    chemistry::GERMAN,
    chess::GERMAN,
    chords::GERMAN,
    diagrams::GERMAN,
    latex::GERMAN,
    markdown::GERMAN,
    timing::GERMAN,
    works::GERMAN,
];

/// The texts of the suggestions, the short help and the mistakes of the notations, in English by default.
/// The `Kit` carries them, so a host replaces them once with `Kit::with_ext` (`RKA-097`). A text is known
/// by its English form.
///
/// ```
/// use rune_kit_extended::view::messages::NotationMessages;
/// let german = NotationMessages::german();
/// assert_eq!(german.say("a fraction"), "ein Bruch");
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotationMessages {
    texts: BTreeMap<String, String>,
}

impl NotationMessages {
    /// The English texts.
    pub fn english() -> NotationMessages {
        NotationMessages::default()
    }

    /// The German texts.
    pub fn german() -> NotationMessages {
        let texts = GERMAN.iter().copied().flatten();
        texts.fold(NotationMessages::english(), |all, (english, german)| {
            all.with(*english, *german)
        })
    }

    /// The same with this text in place of the English one. What is missing stays English.
    #[must_use]
    pub fn with(mut self, english: impl Into<String>, text: impl Into<String>) -> NotationMessages {
        self.texts.insert(english.into(), text.into());
        self
    }

    /// The English texts that have another one here, each with it.
    pub fn texts(&self) -> impl Iterator<Item = (&str, &str)> {
        let texts = self.texts.iter();
        texts.map(|(english, text)| (english.as_str(), text.as_str()))
    }

    /// The text for an English one.
    pub fn say(&self, english: &str) -> String {
        self.texts
            .get(english)
            .map_or(english, String::as_str)
            .to_owned()
    }
}

impl KitExt for NotationMessages {
    fn derive(_: &Kit) -> Self {
        NotationMessages::english()
    }
}
