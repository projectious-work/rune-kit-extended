//! The themes of the gallery and the control that chooses one (`theme_choice`, `color_theme_choice`,
//! `theme_control`, `GAL-066`, `GAL-074`).

use std::cell::RefCell;

use rune::{Color, El, Tx, el, row};
use rune_kit_extended::rune_kit::{
    Combobox, ComboboxOption, ComboboxState, IconButton, IconButtonVariant, Kit, KitEnv,
};
use rune_kit_extended::view::theme_projectious::{
    self as projectious, AppearanceChoice, rune_theme_projectious::icons,
};
use rune_kit_extended::view::themes::{
    ColorTheme, ThemeAppearance, color_theme, color_themes, family_theme,
};
use rune_kit_extended::view::tokens::Design;
use serde_json::json;

use super::{Appearance, Gallery, space};

/// A look that the user can choose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    /// The Kit of the host: Rune's neutral one with the design layer.
    #[default]
    Neutral,
    /// The brand, with Navy Dark for dark.
    Projectious,
    /// The brand, with Deep Dark for dark.
    ProjectiousDeep,
    /// A color theme by its identity; the default of a family stands for the family.
    Color(&'static str),
}

/// The theme that stands for a family in the list: its default for dark, or the one for light.
fn head(family: &str) -> Option<&'static ColorTheme> {
    family_theme(family, ThemeAppearance::Dark)
        .or_else(|| family_theme(family, ThemeAppearance::Light))
}

/// Whether the theme is a default of its family, so that the entry of the family offers it.
fn is_default(theme: &ColorTheme) -> bool {
    family_theme(theme.family(), theme.appearance()).is_some_and(|t| t.id() == theme.id())
}

impl Theme {
    /// All, in the order of the list.
    pub const ALL: [Theme; 3] = [Theme::Neutral, Theme::Projectious, Theme::ProjectiousDeep];

    /// Every entry of the list: `theme_choice`, then the color themes. A family is one entry; its
    /// themes that are no default follow it.
    pub fn entries() -> Vec<Theme> {
        let mut entries = Theme::ALL.to_vec();
        let mut family = "";
        for theme in color_themes() {
            if theme.family() != family {
                family = theme.family();
                entries.extend(head(family).map(|t| Theme::Color(t.id())));
            }
            if !is_default(theme) {
                entries.push(Theme::Color(theme.id()));
            }
        }
        entries
    }

    /// The identity used in keys and picture names.
    pub fn id(self) -> &'static str {
        match self {
            Theme::Neutral => "neutral",
            Theme::Projectious => "projectious",
            Theme::ProjectiousDeep => "projectious-deep",
            Theme::Color(id) => id,
        }
    }

    /// The name in the list.
    pub fn title(self) -> &'static str {
        match self {
            Theme::Neutral => "Neutral",
            Theme::Projectious => "projectious.work",
            Theme::ProjectiousDeep => "projectious.work Deep",
            Theme::Color(id) => match color_theme(id) {
                Some(theme) if is_default(theme) => theme.family_name(),
                Some(theme) => theme.name(),
                None => id,
            },
        }
    }

    /// The theme with this identity.
    pub fn from_id(id: &str) -> Option<Theme> {
        Theme::entries().into_iter().find(|t| t.id() == id)
    }

    /// The fonts for text and code; those of the neutral theme are the ones that Rune starts with.
    pub fn families(self) -> (&'static str, &'static str) {
        match self {
            Theme::Neutral | Theme::Color(_) => ("Inter", "ui-monospace"),
            Theme::Projectious | Theme::ProjectiousDeep => projectious::FAMILIES,
        }
    }

    /// The color theme that is drawn when `wanted` is asked for: a family has up to two.
    fn color(self, wanted: Appearance) -> Option<&'static ColorTheme> {
        let Theme::Color(id) = self else { return None };
        let theme = color_theme(id)?;
        let wanted = match wanted {
            Appearance::Light => ThemeAppearance::Light,
            Appearance::Dark => ThemeAppearance::Dark,
        };
        let other = is_default(theme).then(|| family_theme(theme.family(), wanted));
        other.flatten().or(Some(theme))
    }

    /// The appearance that is drawn when `wanted` is asked for.
    pub fn drawn(self, wanted: Appearance) -> Appearance {
        match self.color(wanted).map(ColorTheme::appearance) {
            None => wanted,
            Some(ThemeAppearance::Light) => Appearance::Light,
            Some(ThemeAppearance::Dark) => Appearance::Dark,
        }
    }

    /// The one appearance of a theme that has no other.
    pub fn only(self) -> Option<Appearance> {
        let light = self.drawn(Appearance::Light);
        (light == self.drawn(Appearance::Dark)).then_some(light)
    }

    /// Whether every word of the search is in the title or in the name of the family.
    fn found(self, query: &str) -> bool {
        let family = self
            .color(Appearance::Dark)
            .map_or("", ColorTheme::family_name);
        let names = format!("{} {family}", self.title()).to_lowercase();
        let query = query.to_lowercase();
        query.split_whitespace().all(|word| names.contains(word))
    }

    /// Background, text and accent, for the list.
    fn samples(self, neutral: fn(bool) -> Kit, appearance: Appearance) -> [Color; 3] {
        if let Some(theme) = self.color(appearance) {
            let colors = theme.colors();
            return [colors.background, colors.text, colors.accent];
        }
        let c = self.kit(neutral, appearance == Appearance::Dark, false).c;
        [c.bg_base, c.text_base, c.bg_accent]
    }

    /// The Kit in an appearance; `contrast` asks for more of it.
    fn kit(self, neutral: fn(bool) -> Kit, dark: bool, contrast: bool) -> Kit {
        let wanted = if dark {
            Appearance::Dark
        } else {
            Appearance::Light
        };
        if let Some(theme) = self.color(wanted) {
            let kit = theme.kit();
            return Design::look(if contrast {
                kit.increased_contrast()
            } else {
                kit
            });
        }
        let choice = match (self, dark) {
            (Theme::Neutral, _) if contrast => return neutral(dark).increased_contrast(),
            (Theme::Neutral | Theme::Color(_), _) => return neutral(dark),
            (_, false) => AppearanceChoice::Light,
            (Theme::Projectious, true) => AppearanceChoice::NavyDark,
            (Theme::ProjectiousDeep, true) => AppearanceChoice::DeepDark,
        };
        let env = KitEnv::new(dark)
            .srgb_blend(rune::theme::blends_srgb())
            .increased_contrast(contrast);
        projectious::kit(choice, &env)
    }
}

/// What the gallery keeps for its themes.
#[derive(Default)]
pub struct Themes {
    chosen: Theme,
    list: ComboboxState,
    /// The Kit of the drawn color theme, which takes a while to calculate.
    kept: RefCell<Option<(&'static str, bool, Kit)>>,
}

impl Gallery {
    /// The chosen theme.
    pub fn theme(&self) -> Theme {
        self.themes.chosen
    }

    /// Draws every part in `theme`; pages keep their state.
    pub fn set_theme(&mut self, theme: Theme) {
        let before = self.appearance();
        if theme != std::mem::replace(&mut self.themes.chosen, theme) {
            self.log_theme();
            if before != self.appearance() {
                self.log_appearance();
            }
        }
    }

    /// Writes the drawn theme into a running recording.
    pub fn log_theme(&self) {
        let theme = self.themes.chosen.id();
        self.log.event("theme", json!({ "theme": theme }));
    }

    /// The Kit of the chosen theme in the drawn appearance.
    pub fn kit_with(&self, contrast: bool) -> Kit {
        let appearance = self.appearance();
        let dark = appearance == Appearance::Dark;
        let Some(theme) = self.theme().color(appearance) else {
            return self.theme().kit(self.kit_of, dark, contrast);
        };
        let mut kept = self.themes.kept.borrow_mut();
        match &*kept {
            Some((id, more, kit)) if *id == theme.id() && *more == contrast => kit.clone(),
            _ => {
                let kit = self.theme().kit(self.kit_of, dark, contrast);
                *kept = Some((theme.id(), contrast, kit.clone()));
                kit
            }
        }
    }
}

/// The colors of a theme side by side.
fn samples(k: &Kit, colors: [Color; 3]) -> El {
    let sample = |color| el().size(space::SAMPLE, space::SAMPLE).fill(color);
    // The line stands around the samples: a background may be that of the list.
    row()
        .size(space::SAMPLE * 3.0 + 2.0, space::SAMPLE + 2.0)
        .center()
        .border(1.0, k.c.border_strong)
        .a11y_hidden()
        .children(colors.map(sample))
}

/// The list of the themes. In a narrow window it opens from an icon button.
pub fn control(state: &Gallery, k: &Kit, width: f32) -> El {
    let options: Vec<_> = Theme::entries()
        .into_iter()
        .map(|t| ComboboxOption::new(t.id(), t.title()))
        .collect();
    let appearance = state.wanted_appearance();
    let neutral = state.kit_of;
    let kit = k.clone();
    let list = Combobox::new(
        "theme-list",
        &state.themes.list,
        &options,
        |s: &mut Gallery| &mut s.themes.list,
    )
    .label("Theme")
    .search_label("Search themes")
    .search_placeholder("Search themes")
    .empty_message("No theme found")
    .filter(|option, query| Theme::from_id(&option.id).is_some_and(|t| t.found(query)))
    .current(Some(state.theme().id()))
    .option_leading(move |option: &ComboboxOption| {
        let theme = Theme::from_id(&option.id)?;
        let samples = samples(&kit, theme.samples(neutral, appearance));
        Some(samples.key(format!("theme/{}", theme.id())))
    })
    .menu_width(space::THEMES)
    .on_choose(|s: &mut Gallery, id: &str, tx: &mut Tx| {
        if let Some(theme) = Theme::from_id(id) {
            s.set_theme(theme);
            let (text, code) = theme.families();
            tx.set_font_families(text, code);
            tx.set_color_scheme(s.color_scheme());
        }
    });
    let list = if width < space::WIDE {
        let button = IconButton::new(&icons::PALETTE)
            .label("Theme")
            .variant(IconButtonVariant::Ghost)
            .build(k)
            .role("combobox")
            .a11y_value(state.theme().title())
            .press_on_return();
        list.trigger(button)
    } else {
        list.width(space::THEME)
    };
    // The list finds the control by its own key.
    let control = list.build(k, &mut state.layers.borrow_mut());
    row().key("theme").child(control)
}
