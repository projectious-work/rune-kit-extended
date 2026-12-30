//! Module `view.math`: formulas as views of their own and within text (`math-typesetting`).

use rune::{Color, El, row};
use rune_kit::Kit;

use crate::model::math::Formula;
use crate::view::render::formula_drawing;
use crate::view::tokens::text_roles;

mod kept;
mod line;

pub use kept::{math, math_words};
pub use line::{math_inline, math_line, math_line_size};

/// How large the letters of a formula of its own are beside those of the text, as KaTeX sets them:
/// the letters of its fonts are small for their size.
const OWN: f32 = 1.21;
/// The same within a line, where digits are to be as high as those of the text.
const WITHIN: f32 = 1.1;

/// A formula as a view of its own. One that is wider than its room scrolls sideways.
///
/// ```
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::model::math::{Formula, MathStyle};
/// # use rune_kit_extended::view::math::MathView;
/// let kit = Kit::neutral(false);
/// let formula = Formula::parse(r"\frac{a}{b}", MathStyle::Display)?;
/// let _view = MathView::new(&formula).size(18.0).build("half", &kit);
/// # Ok::<(), rune_kit_extended::model::math::MathError>(())
/// ```
#[must_use = "build gives the element"]
#[derive(Clone, Debug)]
pub struct MathView {
    formula: Formula,
    size: Option<f32>,
    color: Option<Color>,
    label: Option<String>,
}

impl MathView {
    /// The formula in the size and color of running text.
    pub fn new(formula: &Formula) -> MathView {
        MathView {
            formula: formula.clone(),
            size: None,
            color: None,
            label: None,
        }
    }

    /// The size of the text around it, in points.
    pub fn size(mut self, points: f32) -> Self {
        self.size = Some(points);
        self
    }

    /// The color of everything that the formula gives none of its own.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// What a voice says for it, instead of the formula in words.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The element, as wide as its parent lets it and no wider than the formula.
    pub fn build(self, key: impl Into<String>, kit: &Kit) -> El {
        let roles = text_roles(kit);
        let body = roles.style(roles.body);
        let points = self.size.unwrap_or(body.size);
        let color = self.color.unwrap_or(kit.c.text_strong);
        let label = self.label.unwrap_or_else(|| math_words(&self.formula, kit));
        let em = points * OWN;
        row()
            .key(key.into())
            .role("img")
            .label(label)
            .max_w_full()
            .min_w(0.0)
            .scroll_x()
            .child(formula_drawing(&self.formula, em, color, body))
    }
}
