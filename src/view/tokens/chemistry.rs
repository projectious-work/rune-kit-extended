//! `ChemistryTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

use super::design::readable_text;
use crate::model::chemistry::Ink;

/// Common hues of the elements: oxygen, nitrogen, sulfur, phosphorus, halogens.
const HUES: [u32; 5] = [
    0x00D9_2D20,
    0x0025_63EB,
    0x00A1_6207,
    0x00C2_410C,
    0x0015_803D,
];

/// Tokens of the feature `chemistry`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChemistryTokens {
    /// Bonds, arrows and letters.
    pub ink: Color,
    /// Letters of oxygen, where a drawing has the colors of the elements.
    pub oxygen: Color,
    /// Letters of nitrogen.
    pub nitrogen: Color,
    /// Letters of sulfur and selenium.
    pub sulfur: Color,
    /// Letters of phosphorus and boron.
    pub phosphorus: Color,
    /// Letters of fluorine, chlorine, bromine and iodine.
    pub halogen: Color,
}

impl ChemistryTokens {
    /// The color of a part of a drawing.
    pub fn of(&self, ink: Ink) -> Color {
        match ink {
            Ink::Text => self.ink,
            Ink::Oxygen => self.oxygen,
            Ink::Nitrogen => self.nitrogen,
            Ink::Sulfur => self.sulfur,
            Ink::Phosphorus => self.phosphorus,
            Ink::Halogen => self.halogen,
        }
    }
}

impl KitExt for ChemistryTokens {
    /// The hues that chemists use, toward the color of text until they can be read.
    fn derive(kit: &Kit) -> ChemistryTokens {
        let [oxygen, nitrogen, sulfur, phosphorus, halogen] =
            HUES.map(|hue| readable_text(kit, Color::srgb(hue)));
        ChemistryTokens {
            ink: kit.c.text_base,
            oxygen,
            nitrogen,
            sulfur,
            phosphorus,
            halogen,
        }
    }
}
