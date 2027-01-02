//! The pieces of a line as one text with formulas in it.

use crate::view::tokens::Readable;
use std::ops::Range;

use rune::{Color, El, Span, text};

use super::{Look, REMARK};
use crate::model::algorithm::{AlgorithmLine, AlgorithmPiece, StepKind};
use crate::model::math::{Formula, MathStyle};
use crate::view::math::{in_place, math, math_inline, math_words};

/// The most formulas of one line; those after them stay as they are written.
const MOST: usize = 100;

/// A text, how its parts look, the formulas drawn in place of their source in it, and what a voice says for all of it.
#[derive(Default)]
pub(super) struct Composed {
    words: String,
    spans: Vec<Span>,
    formulas: Vec<(Range<usize>, Formula)>,
    /// What is drawn for words that would be too much work. A copy has the words.
    eased: Vec<(Range<usize>, String)>,
    said: String,
    small: bool,
}

impl Composed {
    pub(super) fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    pub(super) fn said(&self) -> &str {
        self.said.trim()
    }

    fn add(&mut self, words: &str, look: &Look<'_>, style: impl Fn(Span) -> Span) {
        let shown = look.room.coded(look.room.text(words.to_owned()));
        let start = self.words.len();
        self.words.push_str(words);
        self.said.push_str(&shown);
        if shown != words {
            self.eased.push((start..self.words.len(), shown));
        }
        let span = style(Span::new(start, self.words.len()));
        if span != Span::new(start, self.words.len()) {
            self.spans.push(span);
        }
    }

    /// One of the words that make the control flow.
    fn keyword(&mut self, word: &str, look: &Look<'_>) {
        if word.is_empty() {
            return;
        }
        let after_formula =
            (self.formulas.last()).is_some_and(|(at, _)| at.end == self.words.len());
        let gap = !self.is_empty() && (after_formula || !self.words.ends_with(' '));
        if gap {
            self.add(" ", look, |span| span);
        }
        let ink = look.kit.c.text_strong;
        self.add(word, look, |span| span.bold().color(ink));
    }

    fn pieces(&mut self, pieces: &[AlgorithmPiece], look: &Look<'_>) {
        for piece in pieces {
            match piece {
                AlgorithmPiece::Words(words) => self.add(words, look, |span| span),
                AlgorithmPiece::Strong(words) => self.add(words, look, Span::bold),
                AlgorithmPiece::Name(words) | AlgorithmPiece::Code(words) => {
                    self.add(words, look, Span::mono);
                }
                AlgorithmPiece::Return => {
                    self.keyword(&look.messages.hand_back, look);
                }
                AlgorithmPiece::Formula(tex) => {
                    let room = self.formulas.len() < MOST;
                    match room.then(|| math(tex, MathStyle::Text)) {
                        Some(Ok(formula)) => {
                            self.said.push_str(&math_words(&formula, look.kit));
                            let from = self.words.len();
                            self.words.extend(["$", tex, "$"]);
                            self.formulas.push((from..self.words.len(), formula));
                        }
                        // Nothing gets lost: what cannot be read stays as it is written.
                        _ => self.add(&format!("${tex}$"), look, |span| span),
                    }
                }
            }
        }
    }

    pub(super) fn title(pieces: &[AlgorithmPiece], look: &Look<'_>) -> Composed {
        let mut out = Composed::default();
        out.pieces(pieces, look);
        out.spans.push(Span::new(0, out.words.len()).bold());
        out
    }

    pub(super) fn remark(pieces: &[AlgorithmPiece], look: &Look<'_>) -> Composed {
        let mut out = Composed {
            small: true,
            ..Composed::default()
        };
        if pieces.is_empty() {
            return out;
        }
        out.words = format!("{REMARK} ");
        out.said = format!("{} ", look.messages.remark);
        out.pieces(pieces, look);
        out
    }

    pub(super) fn line(line: &AlgorithmLine, look: &Look<'_>) -> Composed {
        let mut out = Composed::default();
        let (before, after) = look.messages.words(line.kind());
        out.keyword(before, look);
        let block = matches!(line.kind(), StepKind::Procedure | StepKind::Function);
        if !before.is_empty() && (block || !line.text().is_empty()) {
            out.add(" ", look, |span| span);
        }
        if block {
            out.pieces(line.name(), look);
            out.add("(", look, |span| span);
        }
        out.pieces(line.text(), look);
        if block {
            out.add(")", look, |span| span);
        }
        out.keyword(after, look);
        out
    }

    /// The text, which wraps where its room ends. The row that holds it speaks for it.
    pub(super) fn element(self, look: &Look<'_>, color: Color) -> El {
        let style = if self.small { look.small() } else { look.body };
        let words = text(self.words)
            .readable_by(color)
            .font(style)
            .color(color)
            .spans(self.spans)
            .wrap()
            .max_w_full()
            .min_w(0.0);
        let words = (self.eased.into_iter())
            .fold(words, |words, (at, shown)| words.replace_range(at, shown));
        let whole = self.formulas.iter().fold(words, |words, (at, formula)| {
            let (slot, drawing) = math_inline(formula, style.size, color, look.kit);
            in_place(words, at.clone(), slot, drawing.a11y_hidden())
        });
        whole
            .a11y_hidden()
            .selectable(true)
            .selection_color(look.kit.selection())
    }
}

/// The text of a line without styles, with its formulas as they are written.
#[cfg(feature = "file-export")]
pub(super) fn plain(pieces: &[AlgorithmPiece], hand_back: &str) -> String {
    let mut out = String::new();
    for piece in pieces {
        match piece {
            AlgorithmPiece::Words(words)
            | AlgorithmPiece::Strong(words)
            | AlgorithmPiece::Name(words)
            | AlgorithmPiece::Code(words) => out.push_str(words),
            AlgorithmPiece::Return => out.push_str(hand_back),
            AlgorithmPiece::Formula(tex) => {
                out.push('$');
                out.push_str(tex);
                out.push('$');
            }
        }
    }
    out
}
