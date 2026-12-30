//! `ChessTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

use super::design::{blend, contrast};

/// How much of the theme's color a light and a dark square have.
const LIGHT: f32 = 0.14;
const DARK: [f32; 5] = [0.62, 0.55, 0.48, 0.41, 0.34];
/// The least contrast of the black pieces to a dark square.
const SEEN: f32 = 4.5;

/// The colors of chess boards. As on a printed board the pieces are dark and white in every theme, so the
/// squares are never dark either.
#[derive(Clone, Debug, PartialEq)]
pub struct ChessTokens {
    /// The light squares.
    pub light: Color,
    /// The dark squares.
    pub dark: Color,
    /// The ground of a printed board, and the lines that fill its dark squares.
    pub print: [Color; 2],
    /// The white pieces, and the lines in the black ones.
    pub paper: Color,
    /// The black pieces, the outlines of all, and the edge of the board.
    pub ink: Color,
    /// Where the last move began and ended.
    pub last: Color,
    /// The chosen piece, and the squares that it can go to.
    pub chosen: Color,
    /// The square of a king that is attacked.
    pub check: Color,
    /// Marks of the author: green, red, yellow and blue.
    pub marks: [Color; 4],
}

impl KitExt for ChessTokens {
    fn derive(kit: &Kit) -> ChessTokens {
        let c = &kit.c;
        let (paper, ink) = (Color::WHITE, blend(c.black, Color::BLACK));
        let hue = blend(c.info.icon, paper);
        let mixes = DARK.map(|share| paper.mix(hue, share));
        let dark = mixes.into_iter().find(|dark| contrast(ink, *dark) >= SEEN);
        ChessTokens {
            light: paper.mix(hue, LIGHT),
            dark: dark.unwrap_or(mixes[4]),
            print: [paper, paper.mix(ink, 0.6)],
            paper,
            ink,
            last: c.warning.icon.alpha(0.45),
            chosen: c.success.icon,
            check: c.danger.icon,
            marks: [c.success.icon, c.danger.icon, c.warning.icon, c.info.icon],
        }
    }
}
