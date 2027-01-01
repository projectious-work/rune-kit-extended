//! How a color is written.

use super::{Extra, Read, Scale, Slot, numbers, point};
use crate::model::drawing::Tone;

/// The group of the words that say a color.
const COLOR: u8 = 100;

/// The colors of a series are counted from 1 in a text.
const SERIES: Scale = Scale {
    whole: true,
    least: 1.0,
    most: 1_000_000.0,
    mistake: "Write the number of a color, such as: color 1",
};

/// A color of the series and how much of the ink it has.
const MIXED: Scale = Scale {
    whole: true,
    least: 0.0,
    most: 1_000_000.0,
    mistake: "Write the number of a color and percent of ink, such as: mixed 1, 40",
};

const fn word(word: &'static str, means: &'static str) -> Extra {
    Extra::new(word, means).one_of(COLOR)
}

/// The words for a [`Tone`].
pub(in crate::model::drawing) const TONES: &[Extra] = &[
    word("color", "one of the colors, by its number").with(&[Slot::Number(&SERIES, "1")]),
    word("good", "the color of something good"),
    word("warning", "the color of something to look at"),
    word("bad", "the color of something bad"),
    word("quiet", "less important"),
    word("faint", "hardly to be seen"),
    word("ground", "the color of the ground"),
    word("mixed", "a color with so much ink, in percent").with(&[Slot::Point(&MIXED)]),
];

/// The color that a line says.
pub(in crate::model::drawing) fn tone(read: &Read) -> Tone {
    let plain = [
        ("good", Tone::Good),
        ("warning", Tone::Warning),
        ("bad", Tone::Bad),
        ("quiet", Tone::Quiet),
        ("faint", Tone::Faint),
        ("ground", Tone::Ground),
    ];
    let series = |number: f64| (number as usize).saturating_sub(1);
    if let Some(number) = numbers(read.extra("color")).first() {
        return Tone::Series(series(*number));
    }
    if let Some([number, ink]) = point(read.extra("mixed")) {
        return Tone::Toward {
            series: series(number),
            ink: ink.min(100.0) as u8,
        };
    }
    let found = plain.into_iter().find(|(word, _)| read.has(word));
    found.map_or(Tone::Ink, |(_, tone)| tone)
}

/// The words for a color, with a space before them; nothing for the ink.
pub(in crate::model::drawing) fn written_tone(tone: Tone) -> String {
    match tone {
        Tone::Ink => String::new(),
        Tone::Quiet => " quiet".into(),
        Tone::Faint => " faint".into(),
        Tone::Ground => " ground".into(),
        Tone::Good => " good".into(),
        Tone::Warning => " warning".into(),
        Tone::Bad => " bad".into(),
        Tone::Series(at) => format!(" color {}", at.saturating_add(1)),
        Tone::Toward { series, ink } => {
            format!(" mixed {}, {}", series.saturating_add(1), ink.min(100))
        }
    }
}
