//! The one place where the gallery gets its `Kit` (`GAL-010`). A repository that shows the gallery
//! with a look of its own gives [`super::Gallery::set_kit`] another function.

use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::tokens::Design;

/// Rune's neutral Kit in the look of this library. When the system asks for more contrast, the view
/// raises its lines (`GAL-063`).
pub fn neutral(dark: bool) -> Kit {
    Design::look(Kit::neutral(dark))
}
