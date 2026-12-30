//! `CanvasTokens`.

use rune::{Color, Family};
use rune_kit::{Kit, KitExt};

use super::design::blend;

/// The strong colors on a light ground, from gray to violet: each can be read as text.
const LIGHT: [u32; 8] = [
    0x005f_6b7a,
    0x00c9_2a2a,
    0x00ad_4a08,
    0x008f_6500,
    0x002b_7a3b,
    0x000b_7285,
    0x0018_64ab,
    0x0067_41d9,
];
/// The same on a dark ground.
const DARK: [u32; 8] = [
    0x00a5_b0bd,
    0x00ff_8787,
    0x00ff_a94d,
    0x00f2_c94c,
    0x0069_db7c,
    0x003b_c9db,
    0x0074_c0fc,
    0x00b1_97fc,
];
/// How much color a filled area has, which is that of the other appearance: bright on a light ground
/// and deep on a dark one. Letters in the strong color stay readable on it.
const AREA: [f32; 2] = [0.3, 0.2];
/// How much of its strong color the lines have that fill an area.
const HATCH: f32 = 0.55;

/// Tokens of the feature `canvas`. The nine colors stand in the order of `Hue::ALL`.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasTokens {
    /// The ground of a drawing without a color of its own.
    pub ground: Color,
    /// The points of the grid.
    pub grid: Color,
    /// Lines and texts.
    pub ink: [Color; 9],
    /// Areas that are filled evenly.
    pub area: [Color; 9],
    /// The slanted lines that fill an area.
    pub hatch: [Color; 9],
    /// The frame and the handles of what is chosen.
    pub chosen: Color,
    /// The lines that show why something snapped.
    pub guide: Color,
    /// The trail of the pointer to show things with.
    pub pointer: Color,
    /// The font of texts that look written by hand. The library brings none; without one it is the
    /// font of the application.
    pub hand: Option<Family>,
}

/// The color of a drawing that comes from elsewhere, or that the user typed.
pub(in crate::view) fn of_drawing([r, g, b]: [u8; 3]) -> Color {
    Color::srgb(u32::from_be_bytes([0, r, g, b]))
}

impl KitExt for CanvasTokens {
    fn derive(kit: &Kit) -> Self {
        let c = &kit.c;
        let ground = blend(c.bg_base, c.page);
        let (strong, other) = if kit.dark {
            (DARK, LIGHT)
        } else {
            (LIGHT, DARK)
        };
        let [gray, red, orange, yellow, green, teal, blue, violet] = strong.map(Color::srgb);
        let text = blend(c.text_base, ground);
        let ink = [text, gray, red, orange, yellow, green, teal, blue, violet];
        CanvasTokens {
            ground,
            grid: c.border_base,
            ink,
            area: std::array::from_fn(|i| {
                // The first is that of text, whose area is a quiet gray.
                let color = other[i.saturating_sub(1)];
                ground.mix(Color::srgb(color), AREA[usize::from(kit.dark)])
            }),
            hatch: ink.map(|color| ground.mix(color, HATCH)),
            chosen: c.border_focus,
            guide: red,
            pointer: red,
            hand: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::tokens::contrast;

    #[test]
    fn cnv052_each_color_can_be_read_on_the_ground_and_on_its_area() {
        for dark in [false, true] {
            let tokens = CanvasTokens::derive(&Kit::neutral(dark));
            for (i, ink) in tokens.ink.iter().enumerate() {
                for under in [tokens.ground, tokens.area[i]] {
                    let found = contrast(*ink, under);
                    assert!(found >= 4.5, "{dark} {i} {found}");
                }
            }
        }
    }
}
