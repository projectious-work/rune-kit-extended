//! Texts of a host that may hold formulas: commutative diagrams and proofs share this.

use super::sketch::{Anchor, Sketch, Tone, Type};

/// Whether the texts have formulas between dollar signs.
#[derive(Clone, Copy, Debug)]
pub(super) struct Texts {
    pub(super) formulas: bool,
}

impl Texts {
    /// The width of a text, and how far it reaches above and below its baseline.
    pub(super) fn measure(self, words: &str, style: Type, pen: &Sketch<'_>) -> [f32; 3] {
        if self.formulas {
            pen.measure_formula(words, style)
        } else {
            pen.measure_line(words, style)
        }
    }

    /// A text beside or at a point, and the box that it takes.
    pub(super) fn put(
        self,
        at: [f32; 2],
        anchor: Anchor,
        words: &str,
        style: Type,
        tone: Tone,
        pen: &mut Sketch<'_>,
    ) -> [f32; 4] {
        if self.formulas {
            pen.formula(at, anchor, words, style, tone)
        } else {
            pen.text(at, anchor, words, style, tone)
        }
    }

    /// A text in the middle of `x` with its letters on the line `baseline`.
    pub(super) fn on_line(
        self,
        [x, baseline]: [f32; 2],
        words: &str,
        style: Type,
        tone: Tone,
        pen: &mut Sketch<'_>,
    ) -> [f32; 4] {
        let [w, above, below] = self.measure(words, style, pen);
        let left = x - w / 2.0;
        if self.formulas {
            pen.formula_on_line([left, baseline], words, style, tone)
        } else {
            let half = baseline + (below - above) / 2.0;
            pen.text([left, half], Anchor::Start, words, style, tone)
        }
    }
}
