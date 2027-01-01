//! Formulas on the baseline of a text.

use std::ops::Range;

use rune::{Color, El, InlineBox, TextStyle, text};
use rune_kit::Kit;

use super::{WITHIN, math, math_words};
use crate::model::math::{Formula, MathPart, math_parts};
use crate::view::render::{formula_drawing, text_with_boxes};
use crate::view::tokens::text_roles;

/// The most formulas of one text; those after them stay as they are written.
const MOST: usize = 200;

/// Draws this in place of a part of a text. Who selects and copies the text gets the part.
pub(in crate::view) fn in_place(text: El, part: Range<usize>, slot: InlineBox, shown: El) -> El {
    /// Takes no room, and no line ends at it.
    const UNSEEN: &str = "\u{2060}";
    text.inline(part.start, slot, shown)
        .replace_range(part, UNSEEN)
}

/// The room that a formula needs in a line of text.
fn slot(formula: &Formula, size: f32) -> InlineBox {
    let extent = formula.extent();
    let em = size * WITHIN;
    InlineBox::new(extent.width * em, (extent.height + extent.depth) * em)
        .baseline(extent.height * em)
}

/// A formula for a line of text whose letters have `size` points: the room it needs, with its
/// baseline, and the element. Meant for [`El::inline`] and for the inline boxes of Rune's Markdown.
pub fn math_inline(formula: &Formula, size: f32, color: Color, kit: &Kit) -> (InlineBox, El) {
    let roles = text_roles(kit);
    let body = roles.style(roles.body);
    let style = TextStyle { size, ..body };
    let drawing = formula_drawing(formula, size * WITHIN, color, style);
    let element = drawing.role("img").label(math_words(formula, kit));
    (slot(formula, size), element)
}

/// What is drawn in place of a part of a text.
enum Drawn {
    Formula(Formula),
    /// A dollar sign, which stands behind a backslash where it opens no formula.
    Dollar,
}

/// A text as it is copied, and the parts of it that are drawn in another way.
struct Line {
    text: String,
    parts: Vec<(Range<usize>, Drawn)>,
}

impl Line {
    /// The text with each formula in words.
    fn said(&self, kit: &Kit) -> String {
        let mut said = self.text.clone();
        for (at, drawn) in self.parts.iter().rev() {
            match drawn {
                Drawn::Formula(formula) => {
                    said.replace_range(at.clone(), &math_words(formula, kit));
                }
                Drawn::Dollar => said.replace_range(at.clone(), "$"),
            }
        }
        said
    }

    fn formulas(&self) -> bool {
        let formula = |(_, drawn): &(_, Drawn)| matches!(drawn, Drawn::Formula(_));
        self.parts.iter().any(formula)
    }

    /// What is drawn as letters, and the rooms of the formulas among them.
    fn drawn(&self, size: f32) -> (String, Vec<(usize, InlineBox)>) {
        let mut words = String::with_capacity(self.text.len());
        let mut boxes = Vec::with_capacity(self.parts.len());
        let mut from = 0;
        for (at, drawn) in &self.parts {
            words.push_str(&self.text[from..at.start]);
            match drawn {
                Drawn::Formula(formula) => boxes.push((words.len(), slot(formula, size))),
                Drawn::Dollar => words.push('$'),
            }
            from = at.end;
        }
        words.push_str(&self.text[from..]);
        (words, boxes)
    }
}

/// What a voice reads for [`math_line`].
pub fn math_line_words(text: &str, kit: &Kit) -> String {
    read(text).said(kit)
}

fn read(text: &str) -> Line {
    let mut line = Line {
        text: text.to_owned(),
        parts: Vec::new(),
    };
    let (mut at, mut formulas) = (0, 0);
    for part in math_parts(text) {
        match part {
            MathPart::Words(words) => {
                // The backslash before a dollar sign is in no part.
                if words.starts_with('$') && text[at..].starts_with('\\') {
                    line.parts.push((at..at + 2, Drawn::Dollar));
                    at += 1;
                }
                at += words.len();
            }
            MathPart::Formula { tex, style, source } => {
                let from = at;
                at += source.len();
                let room = formulas < MOST;
                if let Some(Ok(formula)) = room.then(|| math(tex, style)) {
                    line.parts.push((from..at, Drawn::Formula(formula)));
                    formulas += 1;
                }
            }
        }
    }
    line
}

/// A text with formulas between dollar signs, as [`math_parts`] finds them. A formula that cannot
/// be read stays as it is written. A voice reads the whole as one sentence. With
/// [`El::selectable`] it can be copied, each formula as it is written.
pub fn math_line(text_: &str, style: TextStyle, color: Color, kit: &Kit) -> El {
    let line = read(text_);
    let said = line.said(kit);
    let formulas = line.formulas();
    let words = text(line.text)
        .font(style)
        .color(color)
        .selection_color(kit.selection());
    let whole = line.parts.iter().fold(words, |words, (at, drawn)| {
        let Drawn::Formula(formula) = drawn else {
            return words.replace_range(at.clone(), "$");
        };
        let drawing = formula_drawing(formula, style.size * WITHIN, color, style);
        let slot = slot(formula, style.size);
        in_place(words, at.clone(), slot, drawing.a11y_hidden())
    });
    if formulas { whole.label(said) } else { whole }
}

/// The width and height of [`math_line`] on one line, in points.
pub fn math_line_size(text: &str, style: TextStyle) -> [f32; 2] {
    let line = read(text);
    let (words, boxes) = line.drawn(style.size);
    text_with_boxes(&words, &boxes, style)
}

/// The width of [`math_line`] on one line, and how far it reaches above and below the baseline of the
/// text, in points: for texts that stand beside each other in a drawing.
pub fn math_line_reach(text: &str, style: TextStyle) -> [f32; 3] {
    /// Higher than any formula, so that a box of this height alone gives the line its height.
    const HIGH: f32 = 100_000.0;
    let line = read(text);
    let (words, boxes) = line.drawn(style.size);
    let [width, height] = text_with_boxes(&words, &boxes, style);
    // A box without a width that stands on the baseline: what is below it is left over.
    let mut raised = boxes;
    raised.push((words.len(), InlineBox::new(0.0, HIGH).baseline(HIGH)));
    let [_, whole] = text_with_boxes(&words, &raised, style);
    let below = (whole - HIGH).clamp(0.0, height);
    [width, height - below, below]
}
