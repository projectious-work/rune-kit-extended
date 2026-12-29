//! `CodeTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

/// The colors of barcodes. A scanner needs dark modules on a light ground, also in a dark theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CodeTokens {
    /// The dark modules.
    pub ink: Color,
    /// The ground with the quiet zone.
    pub paper: Color,
}

impl KitExt for CodeTokens {
    fn derive(_: &Kit) -> CodeTokens {
        CodeTokens {
            ink: Color::BLACK,
            paper: Color::WHITE,
        }
    }
}
