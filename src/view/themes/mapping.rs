//! From the ten colors of a theme to its `Kit` (`mapping` and `series` of the catalog).

use rune::Color;
use rune_kit::{Kit, PaletteFocus, PaletteSeed, StateColors, legible_on_all};

use super::ThemeColors;

/// The least contrast of text.
const TEXT: f32 = 4.5;
/// The least contrast of signs, lines and areas that carry information.
const MARK: f32 = 3.0;

fn contrast(a: Color, b: Color) -> f32 {
    let (a, b) = (a.luminance() + 0.05, b.luminance() + 0.05);
    a.max(b) / a.min(b)
}

/// The text without its hue, so that Rune tints raised surfaces with the background and not with the
/// text.
fn gray(text: Color) -> Color {
    let [lightness, ..] = text.to_oklab();
    Color::from_oklab([lightness, 0.0, 0.0, 1.0])
}

/// The background with as much of `color`, up to 14 percent, as leaves `text` readable.
fn tint(background: Color, text: Color, color: Color) -> Color {
    (1..=14_u8)
        .rev()
        .map(|percent| background.mix(color, f32::from(percent) / 100.0))
        .find(|mixed| contrast(text, *mixed) >= TEXT)
        .unwrap_or(background)
}

/// How much darker the ground of the window is than the background of a dark theme, in OKLab lightness.
const GROUND: f32 = 0.03;

/// The ground of the window, on which cards, tables and fields in the background of the theme stand
/// out: a little darker, as the side bars of most editors.
fn ground(kit: &Kit, background: Color) -> Color {
    if !kit.dark {
        return kit.c.layer_01;
    }
    let [lightness, a, b, alpha] = background.to_oklab();
    Color::from_oklab([(lightness - GROUND).max(0.0), a, b, alpha])
}

pub(super) fn kit(colors: &ThemeColors) -> Kit {
    let ThemeColors {
        background,
        text,
        accent,
        ..
    } = *colors;
    let seed = PaletteSeed {
        bg: background,
        fg: gray(text),
        accent,
    };
    let mut kit = Kit::from_palette_focus(seed, PaletteFocus::Accent);
    kit.c.page = ground(&kit, background);
    let c = &mut kit.c;
    let surfaces = [c.bg_base, c.layer_01, c.layer_02];
    let held = |color, least| legible_on_all(color, &surfaces, least);

    for field in [
        &mut c.text_base,
        &mut c.text_strong,
        &mut c.std_text,
        &mut c.icon_base,
        &mut c.std_icon_strong,
        &mut c.bg_inverse,
        &mut c.bg_contrast,
        &mut c.bg_icon_button_contrast,
        &mut c.surface_float,
        &mut c.knob,
        &mut c.knob_on,
    ] {
        *field = text;
    }
    let quiet = held(colors.quiet, TEXT);
    for field in [
        &mut c.text_muted,
        &mut c.text_weak,
        &mut c.icon_muted,
        &mut c.std_icon,
    ] {
        *field = quiet;
    }
    for field in [&mut c.text_faint, &mut c.icon_faint, &mut c.icon_weaker] {
        *field = held(*field, MARK);
    }
    c.text_accent = held(accent, TEXT);
    for field in [&mut c.icon_accent, &mut c.border_focus, &mut c.bg_accent] {
        *field = held(accent, MARK);
    }
    let on_accent = legible_on_all(background, &[c.bg_accent], TEXT);
    c.submit_fg = on_accent;
    c.submit_icon = on_accent;

    let [base, first, second] = surfaces;
    let state = |color| {
        let bg = tint(background, text, color);
        StateColors {
            bg,
            fg: legible_on_all(color, &[base, first, second, bg], TEXT),
            border: background.mix(color, 0.4),
            icon: held(color, MARK),
        }
    };
    c.success = state(colors.green);
    c.warning = state(colors.yellow);
    c.danger = state(colors.red);
    c.info = state(colors.cyan);

    #[cfg(any(feature = "charts-base", feature = "planning-base"))]
    let kit = with_series(kit, colors, &surfaces);
    kit
}

/// The least distance between two series, in OKLab times 100.
#[cfg(any(feature = "charts-base", feature = "planning-base"))]
const LEAST_DISTANCE: f32 = 7.0;

#[cfg(any(feature = "charts-base", feature = "planning-base"))]
fn with_series(kit: Kit, colors: &ThemeColors, surfaces: &[Color]) -> Kit {
    use crate::view::tokens::ChartTokens;
    use rune_kit::KitExt;

    let chart = ChartTokens {
        series: series(kit.dark, colors, surfaces),
        ..ChartTokens::derive(&kit)
    };
    kit.with_ext(chart)
}

#[cfg(any(feature = "charts-base", feature = "planning-base"))]
fn distance(a: Color, b: Color) -> f32 {
    let ([l, a, b, _], [m, c, d, _]) = (a.to_oklab(), b.to_oklab());
    100.0 * (l - m).hypot(a - c).hypot(b - d)
}

/// Five colors that stand out from the surfaces and from each other: those of the theme, then, where
/// too few of them differ enough, other lightnesses of its accent.
#[cfg(any(feature = "charts-base", feature = "planning-base"))]
fn series(dark: bool, colors: &ThemeColors, surfaces: &[Color]) -> [Color; 5] {
    let first = legible_on_all(colors.accent, surfaces, MARK);
    let mut taken = vec![first];
    let apart =
        |taken: &[Color], color: Color| taken.iter().all(|t| distance(*t, color) >= LEAST_DISTANCE);
    for candidate in [
        colors.orange,
        colors.green,
        colors.magenta,
        colors.cyan,
        colors.yellow,
        colors.red,
    ] {
        let color = legible_on_all(candidate, surfaces, MARK);
        if taken.len() < 5 && apart(&taken, color) {
            taken.push(color);
        }
    }
    let [_, a, b, _] = first.to_oklab();
    // From the side of the text toward the background. A color that is taken rules out those near it,
    // and none that was passed over fits later, so one pass finds what a new start for each would.
    for step in 0..=100_u8 {
        let share = f32::from(step) / 100.0;
        let lightness = if dark { 1.0 - share } else { share };
        let color = Color::from_oklab([lightness, a, b, 1.0]);
        let readable = surfaces.iter().all(|s| contrast(color, *s) >= MARK);
        if taken.len() < 5 && readable && apart(&taken, color) {
            taken.push(color);
        }
    }
    // The tests hold that every theme fills all five; the first color stands in for a missing one.
    std::array::from_fn(|i| taken.get(i).copied().unwrap_or(first))
}
