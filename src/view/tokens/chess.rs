//! `ChessTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

use super::design::{blend, contrast};

/// How much of the theme's color a light and a dark square have.
const LIGHT: f32 = 0.14;
const DARK: [f32; 5] = [0.62, 0.55, 0.48, 0.41, 0.34];
/// The least contrast of the black pieces to a dark square.
const SEEN: f32 = 4.5;
/// The least contrast of a mark to a light and to a dark square, and how much ink it takes to reach that.
const MARKED: [f32; 2] = [3.0, 2.0];
const DARKER: [f32; 6] = [0.0, 0.15, 0.3, 0.45, 0.6, 0.75];
/// The least contrast of the ground of the shown move to its card, and how much of the theme's color it has.
const GROUND: f32 = 1.35;
const GROUNDS: [f32; 6] = [0.05, 0.1, 0.2, 0.3, 0.4, 0.5];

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
    /// The ground of the shown move in the text.
    pub shown: Color,
}

impl KitExt for ChessTokens {
    fn derive(kit: &Kit) -> ChessTokens {
        let c = &kit.c;
        let (paper, ink) = (Color::WHITE, blend(c.black, Color::BLACK));
        let hue = blend(c.info.icon, paper);
        let mixes = DARK.map(|share| paper.mix(hue, share));
        let dark = mixes.into_iter().find(|dark| contrast(ink, *dark) >= SEEN);
        let (light, dark) = (paper.mix(hue, LIGHT), dark.unwrap_or(mixes[4]));
        // The colors of a dark theme are made for dark grounds, and squares are always bright.
        let mark = |color: Color| {
            let color = blend(color, paper);
            let darker = DARKER.map(|share| color.mix(ink, share));
            let seen =
                |c: &Color| contrast(*c, light) >= MARKED[0] && contrast(*c, dark) >= MARKED[1];
            darker.into_iter().find(seen).unwrap_or(darker[5])
        };
        let card = blend(c.bg_base, c.white);
        // Where the text has little contrast to spare, the ground goes away from it instead.
        let away = if c.text_base.luminance() < card.luminance() {
            paper
        } else {
            ink
        };
        let grounds = [blend(c.info.icon, card), away].map(|to| GROUNDS.map(|s| card.mix(to, s)));
        let readable = grounds.as_flattened().iter().copied();
        let readable = readable.filter(|ground| contrast(c.text_base, *ground) >= SEEN);
        // The first that is seen well, or the one that is seen best.
        let ground = readable.fold(card, |best, ground| {
            let (had, has) = (contrast(best, card), contrast(ground, card));
            if had < GROUND && has > had {
                ground
            } else {
                best
            }
        });
        ChessTokens {
            light,
            dark,
            print: [paper, paper.mix(ink, 0.6)],
            paper,
            ink,
            last: c.warning.icon.alpha(0.45),
            chosen: mark(c.success.icon),
            check: mark(c.danger.icon),
            marks: [c.success.icon, c.danger.icon, c.warning.icon, c.info.icon].map(mark),
            shown: ground,
        }
    }
}
