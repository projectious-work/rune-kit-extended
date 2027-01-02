//! The texts of the feature `drawings`. The kinds of drawings say a text by its English form, so that
//! each kind keeps its own list of the German ones here and all of them grow without each other.

mod arrows_diagram;
mod automaton;
mod chain;
mod circuit;
mod feynman;
mod fields;
mod figure;
mod gates;
mod mindmap;
mod parts;
mod petri;
mod phrase;
mod proof;
mod quantum;
mod relations;
mod sets;
mod syntax;
mod tikz;
mod timing;

use std::collections::BTreeMap;

use rune_kit::{Kit, KitExt};

/// The German texts by the English ones.
type Texts = &'static [(&'static str, &'static str)];

/// The German texts of all kinds.
const GERMAN: [Texts; 19] = [
    arrows_diagram::GERMAN,
    automaton::GERMAN,
    chain::GERMAN,
    circuit::GERMAN,
    fields::GERMAN,
    feynman::GERMAN,
    figure::GERMAN,
    gates::GERMAN,
    mindmap::GERMAN,
    parts::GERMAN,
    petri::GERMAN,
    phrase::GERMAN,
    proof::GERMAN,
    quantum::GERMAN,
    relations::GERMAN,
    sets::GERMAN,
    syntax::GERMAN,
    tikz::GERMAN,
    timing::GERMAN,
];

/// The texts of the feature `drawings`, in English by default. The `Kit` carries them, so a host
/// replaces them once with `Kit::with_ext` (`RKA-097`). A text is known by its English form, with the
/// places that are filled in, such as `"{from} to {to}"`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrawingMessages {
    language: String,
    texts: BTreeMap<String, String>,
}

impl DrawingMessages {
    /// The English texts.
    pub fn english() -> DrawingMessages {
        DrawingMessages::default()
    }

    /// The German texts.
    pub fn german() -> DrawingMessages {
        let texts = GERMAN.iter().copied().flatten();
        texts.fold(DrawingMessages::new("de"), |all, (english, german)| {
            all.with(*english, *german)
        })
    }

    /// No texts yet for a language, which `language` names. What is missing stays English.
    pub fn new(language: impl Into<String>) -> DrawingMessages {
        DrawingMessages {
            language: language.into(),
            texts: BTreeMap::new(),
        }
    }

    /// The same with this text in place of the English one.
    #[must_use]
    pub fn with(mut self, english: impl Into<String>, text: impl Into<String>) -> DrawingMessages {
        self.texts.insert(english.into(), text.into());
        self
    }

    /// The name of the language; empty for English.
    pub fn language(&self) -> &str {
        &self.language
    }

    /// The English texts that have another one here, each with it.
    pub fn texts(&self) -> impl Iterator<Item = (&str, &str)> {
        let texts = self.texts.iter();
        texts.map(|(english, text)| (english.as_str(), text.as_str()))
    }

    /// The text for an English one.
    pub fn say<'a>(&'a self, english: &'a str) -> &'a str {
        self.texts.get(english).map_or(english, String::as_str)
    }
}

impl KitExt for DrawingMessages {
    fn derive(_: &Kit) -> Self {
        DrawingMessages::english()
    }
}
