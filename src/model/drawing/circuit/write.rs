//! Names with a line over them, as negated signals have.

use crate::model::drawing::{Anchor, Sketch, Stroke, Tone, Type, Weight};

/// The sign that Unicode puts over the letter before it.
const OVER: char = '\u{305}';

/// A name without the line over it, and whether it has one.
fn plain(name: &str) -> (String, bool) {
    let without: String = name.chars().filter(|sign| *sign != OVER).collect();
    let over = without.len() < name.len();
    (without, over)
}

/// The width of a name.
pub(in crate::model::drawing) fn width(pen: &Sketch<'_>, name: &str, style: Type) -> f32 {
    pen.measure(&plain(name).0, style)[0]
}

/// Writes a name. If a letter of it has a line over it (U+0305), the whole name gets one.
pub(in crate::model::drawing) fn write(
    pen: &mut Sketch<'_>,
    at: [f32; 2],
    anchor: Anchor,
    name: &str,
    style: Type,
    tone: Tone,
) -> [f32; 4] {
    let (name, over) = plain(name);
    let rect = pen.text(at, anchor, &name, style, tone);
    if over {
        let [x, y, w, h] = rect;
        // Close above the capital letters.
        let y = y + h * 0.1;
        pen.line([[x, y], [x + w, y]], Stroke::new(tone, Weight::Line));
    }
    rect
}

/// Joins what there is to say about a part.
pub(in crate::model::drawing) fn said(parts: &[String]) -> String {
    let there = parts.iter().filter(|part| !part.is_empty());
    there.map(String::as_str).collect::<Vec<_>>().join("; ")
}

/// The most names that are read out one by one.
const MOST_LISTED: usize = 10;

/// Names without the later ones that are the same. Of many, only the number of the last ones.
pub(in crate::model::drawing) fn listed(
    pen: &Sketch<'_>,
    names: impl IntoIterator<Item = String>,
) -> String {
    let mut all: Vec<String> = Vec::new();
    let mut more = 0_usize;
    for name in names {
        if all.contains(&name) {
            continue;
        }
        if all.len() < MOST_LISTED {
            all.push(name);
        } else {
            more += 1;
        }
    }
    let names = all.join(", ");
    if more == 0 {
        return names;
    }
    let count = more.to_string();
    pen.words(
        "{names} and {count} more",
        &[("names", &names), ("count", &count)],
    )
}

/// A name as it is read out: one with a line over it is "not" that name.
pub(in crate::model::drawing) fn spoken(pen: &Sketch<'_>, name: &str) -> String {
    match plain(name) {
        (name, true) => pen.words("not {name}", &[("name", &name)]),
        (name, false) => name,
    }
}
