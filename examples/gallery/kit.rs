//! The one place where the gallery gets its `Kit` (`GAL-010`). A repository that shows the gallery
//! with a look of its own gives [`super::Gallery::set_kit`] another function.

use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::tokens::Design;

/// Rune's neutral Kit with the design layer attached. The plain neutral Kit draws the edges of
/// controls almost in the color of the background; here they reach a contrast of 3 to 1 and texts
/// 4.5 to 1.
pub fn neutral(dark: bool) -> Kit {
    let kit = Kit::neutral(dark).increased_contrast();
    let mut design = Design::derive(&kit);
    // The stronger of the gallery's own edge and the one of the layer: each falls short of
    // 3 to 1 in one of the appearances.
    let own = kit.c.icon_muted.mix(kit.c.bg_base, 0.3);
    let layer = design.state.control_edge;
    design.state.control_edge = if (layer.luminance() > own.luminance()) == dark {
        layer
    } else {
        own
    };
    design.apply(kit)
}
