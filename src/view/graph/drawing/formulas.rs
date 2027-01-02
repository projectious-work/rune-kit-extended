//! Texts with formulas in a drawing. Without the feature `math` they are texts as they are written.

use rune::{Color, El, TextStyle};
use rune_kit::Kit;

#[cfg(feature = "formulas")]
mod set {
    use super::{Color, El, Kit, TextStyle};
    use crate::view::math::{math_line, math_line_reach, math_line_words};

    pub(in super::super) fn size(words: &str, style: TextStyle) -> [f32; 3] {
        math_line_reach(words, style)
    }

    pub(in super::super) fn spoken(words: &str, kit: &Kit) -> String {
        math_line_words(words, kit)
    }

    pub(in super::super) fn line(words: &str, style: TextStyle, color: Color, kit: &Kit) -> El {
        math_line(words, style, color, kit)
    }
}

#[cfg(not(feature = "formulas"))]
mod set {
    use super::{Color, El, Kit, TextStyle};
    use crate::view::render::text_size;
    use crate::view::tokens::Readable;

    /// Where the baseline is does not matter much here: all texts are lines of the same height.
    pub(in super::super) fn size(words: &str, style: TextStyle) -> [f32; 3] {
        let [w, h] = text_size(words, style);
        [w, h * 0.74, h * 0.26]
    }

    pub(in super::super) fn spoken(words: &str, _: &Kit) -> String {
        words.to_owned()
    }

    pub(in super::super) fn line(words: &str, style: TextStyle, color: Color, _: &Kit) -> El {
        rune::text(words.to_owned())
            .readable_by(color)
            .font(style)
            .color(color)
    }
}

/// The width, and how far it reaches above and below its baseline.
pub(super) use set::size;
pub(super) use set::{line, spoken};
