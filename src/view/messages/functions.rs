//! `FunctionMessages`: the texts beside functions that a user writes (`function-text`).

use std::collections::BTreeMap;

use rune_kit::{Kit, KitExt};

/// The German texts by the English ones.
const GERMAN: &[(&str, &str)] = &[
    // The help.
    ("a function of x", "eine Funktion von x"),
    ("a function with a name", "eine Funktion mit einem Namen"),
    (
        "drawn from one place to another only",
        "nur von einer Stelle bis zu einer anderen gezeichnet",
    ),
    (
        "with the area between it and zero",
        "mit der Fläche zwischen ihr und null",
    ),
    (
        "a curve: x and y while t goes from 0 to 2 pi",
        "eine Kurve: x und y, während t von 0 bis 2 pi geht",
    ),
    ("only for the reader", "nur für den Leser"),
    // What can stand at the caret.
    ("the second end", "das zweite Ende"),
    (
        "what stands before it is the name",
        "was davor steht, ist der Name",
    ),
    ("goes from 0 to 2 pi", "geht von 0 bis 2 pi"),
    ("the place on the axis", "die Stelle auf der Achse"),
    ("sine", "Sinus"),
    ("cosine", "Kosinus"),
    ("power of e", "Potenz von e"),
    ("square root", "Quadratwurzel"),
    ("logarithm to the base e", "Logarithmus zur Basis e"),
    ("logarithm to the base 10", "Logarithmus zur Basis 10"),
    ("without its sign", "ohne Vorzeichen"),
    ("3.14159", "3,14159"),
    ("2.71828", "2,71828"),
    ("tangent", "Tangens"),
    ("arc sine", "Arkussinus"),
    ("arc cosine", "Arkuskosinus"),
    ("arc tangent", "Arkustangens"),
    ("hyperbolic sine", "Sinus hyperbolicus"),
    ("hyperbolic cosine", "Kosinus hyperbolicus"),
    ("hyperbolic tangent", "Tangens hyperbolicus"),
    (
        "the smallest of some values",
        "der kleinste von mehreren Werten",
    ),
    (
        "the largest of some values",
        "der größte von mehreren Werten",
    ),
    ("the whole number below", "die ganze Zahl darunter"),
    ("the whole number above", "die ganze Zahl darüber"),
    ("the nearest whole number", "die nächste ganze Zahl"),
    ("-1, 0 or 1", "-1, 0 oder 1"),
    // Mistakes.
    (
        "Write a function, such as: sin(x)",
        "Schreiben Sie eine Funktion, etwa: sin(x)",
    ),
    (
        "Write a formula here, such as: sin(x)",
        "Schreiben Sie hier eine Formel, etwa: sin(x)",
    ),
    (
        "There is no function or variable with this name.",
        "Eine Funktion oder Variable mit diesem Namen gibt es nicht.",
    ),
    (
        "The formula cannot be read here.",
        "Die Formel lässt sich hier nicht lesen.",
    ),
    (
        "Write two ends, such as: for 0 to 2 pi",
        "Schreiben Sie zwei Enden, etwa: for 0 to 2 pi",
    ),
    (
        "Write two ends, such as: fill 0 to pi",
        "Schreiben Sie zwei Enden, etwa: fill 0 to pi",
    ),
    (
        "The first end must be smaller than the second one.",
        "Das erste Ende muss kleiner als das zweite sein.",
    ),
    (
        "Behind a semicolon stands: for 0 to 10, or: fill 0 to 1",
        "Hinter einem Semikolon steht: for 0 to 10, oder: fill 0 to 1",
    ),
    ("This text is too long.", "Dieser Text ist zu lang."),
    ("Too many functions.", "Zu viele Funktionen."),
    (
        "There is a function with this name already.",
        "Eine Funktion mit diesem Namen gibt es schon.",
    ),
    (
        "Write a name before the equals sign.",
        "Schreiben Sie einen Namen vor das Gleichheitszeichen.",
    ),
    (
        "Only a function of x can be filled.",
        "Nur eine Funktion von x kann gefüllt werden.",
    ),
    ("This stands here twice.", "Das steht hier zweimal."),
    (
        "This end is too far away or no number.",
        "Dieses Ende liegt zu weit weg oder ist keine Zahl.",
    ),
    (
        "This formula has too many parts within each other.",
        "Diese Formel hat zu viele Teile ineinander.",
    ),
    ("This formula is too long.", "Diese Formel ist zu lang."),
];

/// The texts beside functions that a user writes, in English by default. The `Kit` carries them, so a
/// host replaces them once with `Kit::with_ext` (`RKA-097`). A text is known by its English form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FunctionMessages(BTreeMap<String, String>);

impl FunctionMessages {
    /// The German texts.
    pub fn german() -> FunctionMessages {
        let all = GERMAN.iter();
        all.fold(FunctionMessages::default(), |all, (english, german)| {
            all.with(*english, *german)
        })
    }

    /// The same with another text for an English one.
    #[must_use]
    pub fn with(mut self, english: impl Into<String>, text: impl Into<String>) -> FunctionMessages {
        self.0.insert(english.into(), text.into());
        self
    }

    /// The texts that differ from the English ones, by those.
    pub fn texts(&self) -> impl Iterator<Item = (&str, &str)> {
        let all = self.0.iter();
        all.map(|(english, text)| (english.as_str(), text.as_str()))
    }

    /// The text for an English one.
    pub fn say<'a>(&'a self, english: &'a str) -> &'a str {
        self.0.get(english).map_or(english, String::as_str)
    }
}

impl KitExt for FunctionMessages {
    fn derive(_: &Kit) -> FunctionMessages {
        FunctionMessages::default()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeSet;

    use super::*;
    use crate::model::chart::Functions;

    /// Each text that the model says has a German one, and each German one is said.
    #[test]
    fn the_german_texts_are_those_of_the_model() {
        let said = RefCell::new(BTreeSet::new());
        let say = |text: &str| {
            said.borrow_mut().insert(text.to_owned());
            String::new()
        };
        Functions::hints(&say);
        for text in ["a", "a ", "cos(t), ", "x ", "x; ", "x; for 0 "] {
            Functions::suggest(text, text.len(), &say);
        }
        let long = [
            "x".repeat(501),
            "(".repeat(100),
            "#".repeat(20_001),
            (0..21).map(|n| format!("{n}\n")).collect(),
        ];
        let short = [
            "",
            "a =",
            "y",
            "x)",
            "x; for",
            "x; fill",
            "x; for 2 to 1",
            "x; a",
            "x\nx",
            "=x",
            "t, t; fill 0 to 1",
            "x; for 0 to 1; for 0 to 1",
            "x; for 0 to 1/0",
        ];
        for text in long.iter().map(String::as_str).chain(short) {
            Functions::parse(text).unwrap_err().mistake(&say);
        }
        let german: BTreeSet<_> = GERMAN
            .iter()
            .map(|(english, _)| (*english).to_owned())
            .collect();
        assert_eq!(said.into_inner(), german);
    }
}
