//! Module `view.math`: formulas as views of their own and within text (`math-typesetting`).

use rune::{Color, El, InlineAlign, InlineBox, TextStyle, row, text};
use rune_kit::Kit;

use crate::model::math::Formula;
#[cfg(feature = "stories")]
use crate::model::math::MathStyle;
use crate::view::render::formula_drawing;
use crate::view::tokens::text_roles;

#[cfg(feature = "file-export")]
mod export;
mod input;
mod kept;
mod line;

pub use input::{FormulaDraft, FormulaInput, FormulaInputEvent};
pub use kept::{math, math_words};
pub(in crate::view) use line::in_place;
pub use line::{math_inline, math_line, math_line_reach, math_line_size, math_line_words};

/// The licenses of what sets and draws formulas, for the notices of an application.
pub const NOTICE: &str = include_str!("../../THIRD_PARTY_FORMULAS.md");

/// How large the letters of a formula of its own are beside those of the text, as KaTeX sets them:
/// the letters of its fonts are small for their size.
const OWN: f32 = 1.21;
/// The room around a formula of its own, in the size of its letters. Round letters reach a little
/// further than their size says, and what scrolls is cut at its edge.
const AIR: f32 = 0.06;
/// How large they are within a line, where digits are to be as high as those of the text.
const WITHIN: f32 = 1.1;

/// A formula as a view of its own. One that is wider than its room scrolls sideways. The user can
/// select it and copy its source.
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
    copied: Option<String>,
}

impl MathView {
    /// The formula in the size and color of running text.
    pub fn new(formula: &Formula) -> MathView {
        MathView {
            formula: formula.clone(),
            size: None,
            color: None,
            label: None,
            copied: None,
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

    /// What a copy holds instead of the source alone, for a formula among the text of a document.
    #[cfg(feature = "document-reader")]
    pub(in crate::view) fn copied(mut self, text: String) -> Self {
        self.copied = Some(text);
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
        let drawing = formula_drawing(&self.formula, em, color, body);
        let extent = self.formula.extent();
        let size = [extent.width * em, (extent.height + extent.depth) * em];
        let copied = self.copied.unwrap_or_else(|| self.formula.tex().to_owned());
        let air = (em * AIR).max(1.0);
        row()
            .key(key.into())
            .role("img")
            .label(label)
            .max_w_full()
            .min_w(0.0)
            .scroll_x()
            .padding(air)
            .child(selectable(drawing, size, copied, body, kit).a11y_hidden())
    }
}

/// A drawing of this size that is selected as one sign and copied as this text.
fn selectable(
    drawing: El,
    [width, height]: [f32; 2],
    copied: String,
    font: TextStyle,
    kit: &Kit,
) -> El {
    if copied.is_empty() || height <= 0.0 {
        return drawing;
    }
    // A line as high as the drawing, so that all of it is marked and it gets no more room.
    let style = TextStyle {
        size: font.size.min(height),
        line_height: height,
        ..font
    };
    let slot = InlineBox::new(width, height).align(InlineAlign::TextCenter);
    let whole = 0..copied.len();
    let words = text(copied)
        .font(style)
        .selectable(true)
        .selection_color(kit.selection());
    in_place(words, whole, slot, drawing)
}

/// Formulas for the stories, one below the other.
#[cfg(feature = "stories")]
pub(crate) fn story_formula(kit: &Kit) -> El {
    let shown = [
        r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}",
        r"\sum_{k=1}^{n} k = \frac{n(n+1)}{2}",
        r"\begin{pmatrix} \cos\varphi & -\sin\varphi \\ \sin\varphi & \cos\varphi \end{pmatrix}",
    ];
    let formulas = (0..).zip(shown).filter_map(|(at, tex): (usize, _)| {
        let formula = math(tex, MathStyle::Display).ok()?;
        Some(MathView::new(&formula).build(format!("formula-{at}"), kit))
    });
    let gap = crate::view::tokens::measures(kit).space.group;
    rune::col().gap(gap).children(formulas.collect::<Vec<_>>())
}

/// A text with formulas for the stories, one of which cannot be read.
#[cfg(feature = "stories")]
pub(crate) fn story_text(kit: &Kit) -> El {
    let text = r"For $a \neq 0$ the equation $ax^2 + bx + c = 0$ has two roots, $x_1$ and $x_2$. This one stays as it is written: $\frac{1$.";
    let roles = text_roles(kit);
    math_line(text, roles.style(roles.body), kit.c.text_strong, kit).wrap()
}
