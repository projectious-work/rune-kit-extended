//! `PeopleTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

/// Tokens of the people who work on something together.
#[derive(Clone, Debug, PartialEq)]
pub struct PeopleTokens {
    /// The colors of the people; someone has the one of their number, counted round. The initials or
    /// the name always stand beside them, so that nobody has to tell colors apart.
    pub people: [Color; 8],
    /// How much of the color the ground behind words has that someone has selected.
    pub selection: f32,
}

/// Blue, orange, teal, magenta, violet, green, brown and slate. No red, which says that something
/// is wrong.
const LIGHT: [u32; 8] = [
    0x001f_5fbf,
    0x00a8_4b0c,
    0x000d_7568,
    0x00a3_2a78,
    0x0067_43c4,
    0x0045_7320,
    0x0081_5636,
    0x0050_6278,
];
/// The same on a dark background.
const DARK: [u32; 8] = [
    0x0078_aef5,
    0x00ec_9f5c,
    0x0046_c2b1,
    0x00ec_86bf,
    0x00b3_98f2,
    0x008d_c96c,
    0x00d3_a685,
    0x00a4_b7cc,
];

impl KitExt for PeopleTokens {
    fn derive(kit: &Kit) -> Self {
        PeopleTokens {
            people: if kit.dark { DARK } else { LIGHT }.map(Color::srgb),
            selection: 0.22,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::tokens::design::{blend, contrast};

    #[test]
    fn coe050_every_color_can_be_read_on_a_card_and_carries_letters() {
        for kit in [Kit::neutral(false), Kit::neutral(true)] {
            let tokens = PeopleTokens::derive(&kit);
            for color in tokens.people {
                let card = contrast(color, blend(kit.c.bg_base, kit.c.white));
                assert!(card >= 4.5, "{color:?} on a card: {card}");
            }
        }
    }
}
