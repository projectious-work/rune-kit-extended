//! What an example has to know about the chosen theme. Written for this gallery: the source knows its own
//! appearances, and here the theme is chosen for the whole window.

use rune::Color;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::theme_projectious::AppearanceChoice;
use rune_kit_extended::view::theme_projectious::rune_theme_projectious::ThemeOptions;
use rune_kit_extended::view::theme_projectious::rune_theme_projectious::values::BrandValues;

use super::super::Theme;
use super::G;

/// The appearance of the brand that the window shows, if the theme is one of the brand.
fn brand(s: &G, k: &Kit) -> Option<AppearanceChoice> {
    match (s.theme(), k.dark) {
        (Theme::Neutral | Theme::Color(_), _) => None,
        (_, false) => Some(AppearanceChoice::Light),
        (Theme::Projectious, true) => Some(AppearanceChoice::NavyDark),
        (Theme::ProjectiousDeep, true) => Some(AppearanceChoice::DeepDark),
    }
}

/// The `Kit` for one of Rune's charts: with the brand's series colors and quiet grid lines, where the theme
/// has them.
pub(super) fn chart(s: &G, k: &Kit) -> Kit {
    brand(s, k).map_or_else(
        || k.clone(),
        |choice| ThemeOptions::new().with_appearance(choice).chart_kit(k),
    )
}

/// The accent as text. The brand has a color for it; `c.text_accent` is that of its links.
pub(super) fn accent_text(s: &G, k: &Kit) -> Color {
    brand(s, k).map_or(k.c.text_accent, |choice| {
        BrandValues::of(choice.resolve(k.dark)).accent_text
    })
}
