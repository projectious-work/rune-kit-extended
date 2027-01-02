//! Texts that the user can select and copy.

use rune::{Color, El};
use rune_kit::Kit;

/// A text that the user can select and copy, as on a web page (`text-copying@v3`).
#[allow(dead_code, reason = "not every feature shows texts")]
pub(in crate::view) trait Readable {
    /// What is selected stands on the selection color of the theme.
    fn readable(self, kit: &Kit) -> El;

    /// The same where only the color of the letters is known: what is selected stands on a pale
    /// shade of it.
    fn readable_by(self, ink: Color) -> El;
}

impl Readable for El {
    fn readable(self, kit: &Kit) -> El {
        self.selectable(true).selection_color(kit.selection())
    }

    fn readable_by(self, ink: Color) -> El {
        self.selectable(true).selection_color(ink.alpha(0.3))
    }
}
