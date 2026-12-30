//! The one place where the gallery gets its `Kit` (`GAL-010`). A repository that shows the gallery
//! with a look of its own gives [`super::Gallery::set_kit`] another function.

use rune::Color;
use rune_kit_extended::rune_kit::{CheckboxColors, Kit, KitExt};
use rune_kit_extended::view::tokens::{ChartTokens, Design, TextRoles, TypeStyle};

/// Size, weight and line height of the headings from `display` to `h5`. Those of the design layer
/// differ by a point or two, too little to see at a glance what belongs under what.
const HEADINGS: [[f32; 3]; 6] = [
    [40.0, 700.0, 1.1],
    [32.0, 700.0, 1.2],
    [26.0, 600.0, 1.2],
    [22.0, 600.0, 1.25],
    [18.0, 600.0, 1.3],
    [15.0, 600.0, 1.35],
];

/// Rune's neutral Kit with the design layer attached. The plain neutral Kit draws the edges of
/// controls almost in the color of the background; here they reach a contrast of 3 to 1 and texts
/// 4.5 to 1. Lines that only separate or frame stay as quiet as in the plain Kit (`GAL-063`); when
/// the system asks for more contrast, the view raises them.
pub fn neutral(dark: bool) -> Kit {
    let mut plain = Kit::neutral(dark);
    if dark {
        // The first layer of the dark Kit has the color of the window, a dark hole on a card.
        let [lightness, a, b, alpha] = plain.c.bg_base.to_oklab();
        let step = |by| Color::from_oklab([lightness + by, a, b, alpha]);
        (plain.c.layer_01, plain.c.layer_02) = (step(0.03), step(0.06));
    }
    let mut kit = quiet(plain);
    if !dark {
        // Rune's light accent has 3.5 to 1 as text. The charts keep it, the mark and links do not.
        // After the borders, so that the lines of the charts stay quiet too.
        let charts = ChartTokens::derive(&kit);
        kit.c.text_accent = kit.c.text_accent.mix(kit.c.text_base, 0.3);
        kit = kit.with_ext(charts);
    }
    kit
}

/// `plain` with stronger texts and edges of controls, and the design layer. Lines that only separate or
/// frame stay as they are in `plain`.
pub fn quiet(plain: Kit) -> Kit {
    let (muted, base) = (plain.c.border_muted, plain.c.border_base);
    let mut kit = layered(plain.increased_contrast(), false);
    (kit.c.border_muted, kit.c.border_base) = (muted, base);
    kit
}

/// `text` with the headings of the gallery, in the size of the system's text.
fn headings(mut text: TextRoles, scale: f32) -> TextRoles {
    let [display, h1, h2, h3, h4, h5] = HEADINGS.map(|[size, weight, line]| {
        move |role: &mut TypeStyle| {
            role.size = size * scale;
            role.weight = weight;
            role.line_height = size * line * scale;
        }
    });
    display(&mut text.display);
    h1(&mut text.h1);
    h2(&mut text.h2);
    h3(&mut text.h3);
    h4(&mut text.h4);
    h5(&mut text.h5);
    text
}

/// `kit` with the design layer attached, in which the edges of controls reach 3 to 1, headings differ
/// clearly and cards have room. `strong` keeps the edges of controls that the layer takes from the `Kit`.
fn layered(mut kit: Kit, strong: bool) -> Kit {
    // The bars of the window stand out from its ground like a card.
    kit.c.bg_deep = kit.c.bg_base;
    // A checked box is as clear as a switch that is on.
    kit.metrics.checkbox = Some(CheckboxColors {
        fill: kit.c.bg_accent,
        border: kit.c.bg_accent,
        mark: kit.c.submit_icon,
        ..CheckboxColors::kit(&kit)
    });
    let mut design = Design::derive(&kit);
    design.text = headings(design.text, kit.text_scale());
    design.space.panel = design.space.s4;
    design.space.page = design.space.s5;
    if !strong {
        design.state.control_edge = edge(&kit);
    }
    design.apply(kit)
}

/// The quietest edge of controls that still has 3 to 1 on cards and on the ground of the window.
fn edge(kit: &Kit) -> Color {
    let ink = kit.c.icon_muted;
    let steps = (0..=16_u8).rev().map(|step| f32::from(step) * 0.05);
    steps
        .map(|share| ink.mix(kit.c.bg_base, share))
        .find(|edge| {
            [kit.c.bg_base, kit.c.page]
                .iter()
                .all(|ground| contrast(*edge, *ground) >= 3.0)
        })
        .unwrap_or(ink)
}

/// `plain` with all lines stronger, for a system that asks for more contrast.
pub fn strong(plain: Kit) -> Kit {
    layered(plain.increased_contrast(), true)
}

/// The contrast of `color` on the opaque `ground`, blended in linear light.
fn contrast(color: Color, ground: Color) -> f32 {
    let below = ground.luminance();
    let seen = color.luminance() * color.a + below * (1.0 - color.a);
    (seen.max(below) + 0.05) / (seen.min(below) + 0.05)
}
