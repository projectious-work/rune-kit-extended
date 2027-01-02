//! Module `view.themes`: well-known color themes as Kits (`color-themes`).
//!
//! Each theme is a row of ten colors, and one mapping makes a readable [`Kit`] of any row. The look
//! without a theme stays neutral. The host chooses a theme and keeps its identity:
//!
//! ```
//! use rune_kit_extended::view::themes::{ThemeAppearance, color_theme, family_theme};
//!
//! // One theme.
//! let kit = color_theme("tokyo-night").map(|theme| theme.kit());
//! assert!(kit.is_some());
//!
//! // A family that follows the system; `dark` comes from the host.
//! let dark = true;
//! let appearance = if dark { ThemeAppearance::Dark } else { ThemeAppearance::Light };
//! let theme = family_theme("catppuccin", appearance);
//! assert_eq!(theme.map(|t| t.name()), Some("Catppuccin Mocha"));
//! ```
//!
//! A theme sets colors only. Distances, fonts and motion stay those of the neutral `Kit`, and the host
//! can change the result further, such as with `Kit::increased_contrast`. [`Design::look`] gives Rune's own
//! controls the look of this library too:
//!
//! ```
//! use rune_kit_extended::view::{themes::color_theme, tokens::Design};
//!
//! let kit = color_theme("tokyo-night").map(|theme| Design::look(theme.kit()));
//! assert!(kit.is_some());
//! ```
//!
//! [`Design::look`]: crate::view::tokens::Design::look
//!
//! An application that offers the themes ships [`NOTICE`].

use rune::Color;
use rune_kit::Kit;

mod mapping;
mod table;

/// Sources, copyright and licenses of the themes: the text of `THIRD_PARTY_THEMES.md`, for a host to
/// show.
pub const NOTICE: &str = include_str!("../../THIRD_PARTY_THEMES.md");

/// Whether a theme is light or dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeAppearance {
    /// Dark text on a light background.
    Light,
    /// Light text on a dark background.
    Dark,
}

/// The ten colors of a theme before the mapping, such as for samples in a list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeColors {
    /// The page.
    pub background: Color,
    /// Text.
    pub text: Color,
    /// Labels and other quiet text.
    pub quiet: Color,
    /// The accent.
    pub accent: Color,
    /// Success.
    pub green: Color,
    /// Danger.
    pub red: Color,
    /// Warning.
    pub yellow: Color,
    /// A color for series.
    pub orange: Color,
    /// Information.
    pub cyan: Color,
    /// A color for series.
    pub magenta: Color,
}

/// One color theme of the list.
#[derive(Debug)]
pub struct ColorTheme {
    id: &'static str,
    name: &'static str,
    family: &'static str,
    family_name: &'static str,
    appearance: ThemeAppearance,
    /// Whether it stands for its family and appearance.
    default: bool,
    /// `0xRRGGBB`, in the order of `ThemeColors`.
    colors: [u32; 10],
}

impl ColorTheme {
    /// The stable identity, such as `tokyo-night`, for a host to store.
    pub fn id(&self) -> &'static str {
        self.id
    }

    /// The name to show, such as `Tokyo Night`.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The stable identity of the family.
    pub fn family(&self) -> &'static str {
        self.family
    }

    /// The name of the family to show.
    pub fn family_name(&self) -> &'static str {
        self.family_name
    }

    /// Whether the theme is light or dark.
    pub fn appearance(&self) -> ThemeAppearance {
        self.appearance
    }

    /// The colors of the theme before the mapping. The `Kit` can hold other ones, where these would
    /// be too hard to read.
    pub fn colors(&self) -> ThemeColors {
        let [
            background,
            text,
            quiet,
            accent,
            green,
            red,
            yellow,
            orange,
            cyan,
            magenta,
        ] = self.colors.map(Color::srgb);
        ThemeColors {
            background,
            text,
            quiet,
            accent,
            green,
            red,
            yellow,
            orange,
            cyan,
            magenta,
        }
    }

    /// The `Kit` of the theme. It is calculated on each call, so keep it while the theme is in use.
    pub fn kit(&self) -> Kit {
        mapping::kit(&self.colors())
    }
}

/// All themes, sorted by family.
pub fn color_themes() -> &'static [ColorTheme] {
    &table::THEMES
}

/// The theme with this identity; `None` for an unknown one.
pub fn color_theme(id: &str) -> Option<&'static ColorTheme> {
    color_themes().iter().find(|t| t.id == id)
}

/// The theme that stands for a family in this appearance; `None` if the family is unknown or has no
/// theme of it.
pub fn family_theme(family: &str, appearance: ThemeAppearance) -> Option<&'static ColorTheme> {
    color_themes()
        .iter()
        .find(|t| t.default && t.family == family && t.appearance == appearance)
}

#[cfg(all(test, feature = "charts-statistical-base"))]
mod tests {
    use crate::view::themes::color_themes;
    use crate::view::tokens::cells_hard_to_read;

    #[test]
    fn sta033_numbers_are_easily_read_on_every_cell_in_every_theme() {
        for theme in color_themes() {
            let wrong = cells_hard_to_read(&theme.kit());
            assert!(wrong.is_empty(), "{}: {wrong:?}", theme.id());
        }
    }
}
