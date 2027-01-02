//! `MarkTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

/// Tokens of the feature `marks`.
#[derive(Clone, Debug, PartialEq)]
pub struct MarkTokens {
    /// Lines and number signs of a mark, by its color.
    pub line: [Color; 6],
    /// The ground of highlighted words, by the color of the mark. What is below shows through.
    pub ground: [Color; 6],
    /// The number on its sign.
    pub number: Color,
    /// The box while the user draws, and the part that the keys have chosen.
    pub drawing: Color,
}

/// How much of a highlight covers what is below.
const COVER: [f32; 2] = [0.28, 0.36];

impl KitExt for MarkTokens {
    fn derive(kit: &Kit) -> Self {
        let c = &kit.c;
        let line = [
            c.danger.fg,
            c.warning.fg,
            c.success.fg,
            c.info.fg,
            c.icon_accent,
            c.text_base,
        ];
        let icon = [
            c.danger.icon,
            c.warning.icon,
            c.success.icon,
            c.info.icon,
            c.icon_accent,
            c.icon_muted,
        ];
        MarkTokens {
            line,
            ground: icon.map(|color| color.alpha(COVER[usize::from(kit.dark)])),
            number: c.bg_base.alpha(1.0),
            drawing: c.border_focus,
        }
    }
}
