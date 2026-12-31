use rune::Color;
use rune_kit::{Kit, KitExt};

/// Tokens of the colors, bars and marks that follow the values of a table, and of entry into blocks
/// of cells. The colors of a cell lie below its text, so they have to leave the text at least 4.5:1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridFormatTokens {
    /// Below the largest value of a color scale. Smaller values get less of it.
    pub scale: Color,
    /// Below the smallest value of a scale with a middle, clearly another hue than `scale`.
    pub scale_below: Color,
    /// The bar of a value.
    pub bar: Color,
    /// The bar of a value below zero.
    pub bar_below: Color,
    /// The sign of a value that is as it should be.
    pub good: Color,
    /// The sign of a value that is worth a look.
    pub attention: Color,
    /// The sign of a value that is wrong.
    pub bad: Color,
    /// Below the cells of a selected block.
    pub block: Color,
    /// Below the cells that a fill would reach.
    pub block_fill: Color,
}

impl KitExt for GridFormatTokens {
    fn derive(kit: &Kit) -> Self {
        let c = &kit.c;
        GridFormatTokens {
            scale: c.bg_accent.alpha(0.42),
            scale_below: c.warning.icon.alpha(0.42),
            bar: c.bg_accent.alpha(0.3),
            bar_below: c.danger.icon.alpha(0.3),
            good: c.success.icon,
            attention: c.warning.icon,
            bad: c.danger.icon,
            block: c.bg_accent.alpha(0.16),
            block_fill: c.bg_accent.alpha(0.08),
        }
    }
}
