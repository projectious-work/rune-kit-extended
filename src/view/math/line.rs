//! Formulas on the baseline of a text.

use rune::{Color, El, InlineBox, TextStyle, text};
use rune_kit::Kit;

use super::{WITHIN, math, math_words};
use crate::model::math::{Formula, MathPart, math_parts};
use crate::view::render::{formula_drawing, text_with_boxes};
use crate::view::tokens::text_roles;

/// The most formulas of one text; those after them stay as they are written.
const MOST: usize = 200;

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

/// The words of a text without its formulas, and each formula with its place among them.
struct Line {
    words: String,
    formulas: Vec<(usize, Formula)>,
}

impl Line {
    /// The text with each formula in words.
    fn said(&self, kit: &Kit) -> String {
        let mut said = self.words.clone();
        for (at, formula) in self.formulas.iter().rev() {
            said.insert_str(*at, &math_words(formula, kit));
        }
        said
    }
}

/// What a voice reads for [`math_line`].
pub fn math_line_words(text: &str, kit: &Kit) -> String {
    read(text).said(kit)
}

fn read(text: &str) -> Line {
    let mut line = Line {
        words: String::with_capacity(text.len()),
        formulas: Vec::new(),
    };
    for part in math_parts(text) {
        match part {
            MathPart::Words(words) => line.words.push_str(words),
            MathPart::Formula { tex, style, source } => {
                let room = line.formulas.len() < MOST;
                match room.then(|| math(tex, style)) {
                    Some(Ok(formula)) => line.formulas.push((line.words.len(), formula)),
                    _ => line.words.push_str(source),
                }
            }
        }
    }
    line
}

/// A text with formulas between dollar signs, as [`math_parts`] finds them. A formula that cannot
/// be read stays as it is written. A voice reads the whole as one sentence.
pub fn math_line(text_: &str, style: TextStyle, color: Color, kit: &Kit) -> El {
    let line = read(text_);
    let said = line.said(kit);
    let words = text(line.words).font(style).color(color);
    let whole = line.formulas.iter().fold(words, |words, (at, formula)| {
        let drawing = formula_drawing(formula, style.size * WITHIN, color, style);
        words.inline(*at, slot(formula, style.size), drawing.a11y_hidden())
    });
    if line.formulas.is_empty() {
        whole
    } else {
        whole.label(said)
    }
}

/// The width and height of [`math_line`] on one line, in points.
pub fn math_line_size(text: &str, style: TextStyle) -> [f32; 2] {
    let line = read(text);
    let boxes: Vec<_> = (line.formulas.iter())
        .map(|(at, formula)| (*at, slot(formula, style.size)))
        .collect();
    text_with_boxes(&line.words, &boxes, style)
}

/// The width of [`math_line`] on one line, and how far it reaches above and below the baseline of the
/// text, in points: for texts that stand beside each other in a drawing.
pub fn math_line_reach(text: &str, style: TextStyle) -> [f32; 3] {
    /// Higher than any formula, so that a box of this height alone gives the line its height.
    const HIGH: f32 = 100_000.0;
    let line = read(text);
    let boxes: Vec<_> = (line.formulas.iter())
        .map(|(at, formula)| (*at, slot(formula, style.size)))
        .collect();
    let [width, height] = text_with_boxes(&line.words, &boxes, style);
    // A box without a width that stands on the baseline: what is below it is left over.
    let mut raised = boxes;
    raised.push((line.words.len(), InlineBox::new(0.0, HIGH).baseline(HIGH)));
    let [_, whole] = text_with_boxes(&line.words, &raised, style);
    let below = (whole - HIGH).clamp(0.0, height);
    [width, height - below, below]
}
