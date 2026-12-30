//! Names with a line over them, as negated signals have.

use crate::model::drawing::{Anchor, Sketch, Stroke, Tone, Type, Weight};

/// The sign that Unicode puts over the letter before it.
const OVER: char = '\u{305}';

/// A name without the line over it, and whether it has one.
pub(in crate::model::drawing) fn plain(name: &str) -> (String, bool) {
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
        let [x, y, w, _] = rect;
        pen.line(
            [[x, y + 1.0], [x + w, y + 1.0]],
            Stroke::new(tone, Weight::Line),
        );
    }
    rect
}
