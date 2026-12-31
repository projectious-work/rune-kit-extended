//! Colors: those of the theme stand for those that Excalidraw offers first.

use crate::model::canvas::element::{CanvasColor, Hue};

/// The names in our own values, in the order of [`Hue::ALL`].
const NAMES: [&str; 9] = [
    "ink", "gray", "red", "orange", "yellow", "green", "teal", "blue", "violet",
];
/// The colors of lines in the palette of Excalidraw, in the same order.
const INKS: [u32; 9] = [
    0x001e_1e1e,
    0x0086_8e96,
    0x00e0_3131,
    0x00e8_590c,
    0x00f0_8c00,
    0x002f_9e44,
    0x0009_9268,
    0x0019_71c2,
    0x0067_41d9,
];
/// The colors of areas.
const FILLS: [u32; 9] = [
    0x00ce_d4da,
    0x00e9_ecef,
    0x00ff_c9c9,
    0x00ff_d8a8,
    0x00ff_ec99,
    0x00b2_f2bb,
    0x0096_f2d7,
    0x00a5_d8ff,
    0x00d0_bfff,
];

/// What a color is for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Use {
    Ink,
    Fill,
}

fn table(for_: Use) -> [u32; 9] {
    match for_ {
        Use::Ink => INKS,
        Use::Fill => FILLS,
    }
}

fn split(color: u32) -> [u8; 3] {
    let [_, r, g, b] = color.to_be_bytes();
    [r, g, b]
}

fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn of_hue(hue: Hue, for_: Use) -> [u8; 3] {
    let at = Hue::ALL.iter().position(|h| *h == hue).unwrap_or(0);
    split(table(for_)[at])
}

/// A color as Excalidraw writes it.
pub(super) fn write(color: CanvasColor, for_: Use) -> String {
    hex(match color {
        CanvasColor::Named(hue) => of_hue(hue, for_),
        CanvasColor::Rgb(rgb) => rgb,
    })
}

/// Whether the color comes back as another one, because it is by chance one of the palette.
pub(super) fn by_chance(color: CanvasColor, for_: Use) -> bool {
    matches!(color, CanvasColor::Rgb(rgb) if named(rgb, for_) != color)
}

/// A color of the theme where this is one of the palette.
pub(super) fn named(rgb: [u8; 3], for_: Use) -> CanvasColor {
    // Older files have pure black for the first color of lines.
    if for_ == Use::Ink && rgb == [0; 3] {
        return CanvasColor::Named(Hue::Ink);
    }
    let found = table(for_).iter().position(|c| split(*c) == rgb);
    match found {
        Some(at) => CanvasColor::Named(Hue::ALL[at]),
        None => CanvasColor::Rgb(rgb),
    }
}

/// What a text says about a color.
pub(super) enum Said {
    Clear,
    Rgb([u8; 3]),
    Unknown,
}

pub(super) fn read(text: &str) -> Said {
    let text = text.trim();
    match text {
        "transparent" | "none" | "" => return Said::Clear,
        "black" => return Said::Rgb([0; 3]),
        "white" => return Said::Rgb([255; 3]),
        _ => {}
    }
    let digits: Option<Vec<u8>> = text.strip_prefix('#').filter(|t| t.len() <= 8).map(|t| {
        t.chars()
            .filter_map(|c| u8::try_from(c.to_digit(16)?).ok())
            .collect()
    });
    let Some(digits) = digits.filter(|d| d.len() + 1 == text.len()) else {
        return Said::Unknown;
    };
    match digits.as_slice() {
        [_, _, _, 0] | [_, _, _, _, _, _, 0, 0] => Said::Clear,
        [r, g, b] | [r, g, b, _] => Said::Rgb([r * 17, g * 17, b * 17]),
        [a, b, c, d, e, f] | [a, b, c, d, e, f, _, _] => {
            Said::Rgb([a * 16 + b, c * 16 + d, e * 16 + f])
        }
        _ => Said::Unknown,
    }
}

/// A color in our own values, which is exact.
pub(super) fn own(color: CanvasColor) -> String {
    match color {
        CanvasColor::Named(hue) => {
            let at = Hue::ALL.iter().position(|h| *h == hue).unwrap_or(0);
            NAMES[at].to_owned()
        }
        CanvasColor::Rgb(rgb) => hex(rgb),
    }
}

pub(super) fn from_own(text: &str) -> Option<CanvasColor> {
    if let Some(at) = NAMES.iter().position(|name| *name == text) {
        return Some(CanvasColor::Named(Hue::ALL[at]));
    }
    match read(text) {
        Said::Rgb(rgb) => Some(CanvasColor::Rgb(rgb)),
        _ => None,
    }
}
