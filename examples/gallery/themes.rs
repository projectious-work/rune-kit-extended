//! The themes of the gallery and the control that chooses one (`theme_choice`, `theme_control`,
//! `GAL-066`).

use rune::{El, Tx, el, row};
use rune_kit_extended::rune_kit::{
    Combobox, ComboboxOption, ComboboxState, IconButton, IconButtonVariant, Kit, KitEnv,
};
use rune_kit_extended::view::theme_projectious::{
    self as projectious, AppearanceChoice, rune_theme_projectious::icons,
};

use serde_json::json;

use super::{Gallery, space};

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
}

impl Theme {
    /// All, in the order of the list.
    pub const ALL: [Theme; 3] = [Theme::Neutral, Theme::Projectious, Theme::ProjectiousDeep];

    /// The identity used in keys and picture names.
    pub fn id(self) -> &'static str {
        match self {
            Theme::Neutral => "neutral",
            Theme::Projectious => "projectious",
            Theme::ProjectiousDeep => "projectious-deep",
        }
    }

    /// The name in the list.
    pub fn title(self) -> &'static str {
        match self {
            Theme::Neutral => "Neutral",
            Theme::Projectious => "projectious.work",
            Theme::ProjectiousDeep => "projectious.work Deep",
        }
    }

    /// The theme with this identity.
    pub fn from_id(id: &str) -> Option<Theme> {
        Theme::ALL.into_iter().find(|t| t.id() == id)
    }

    /// The fonts for text and code; those of the neutral theme are the ones that Rune starts with.
    pub fn families(self) -> (&'static str, &'static str) {
        match self {
            Theme::Neutral => ("Inter", "ui-monospace"),
            Theme::Projectious | Theme::ProjectiousDeep => projectious::FAMILIES,
        }
    }

    /// The Kit in an appearance; `contrast` asks for more of it.
    fn kit(self, neutral: fn(bool) -> Kit, dark: bool, contrast: bool) -> Kit {
        let choice = match (self, dark) {
            (Theme::Neutral, _) if contrast => return neutral(dark).increased_contrast(),
            (Theme::Neutral, _) => return neutral(dark),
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
}

impl Gallery {
    /// The chosen theme.
    pub fn theme(&self) -> Theme {
        self.themes.chosen
    }

    /// Draws every part in `theme`; pages keep their state.
    pub fn set_theme(&mut self, theme: Theme) {
        if theme != std::mem::replace(&mut self.themes.chosen, theme) {
            self.log_theme();
        }
    }

    /// Writes the drawn theme into a running recording.
    pub fn log_theme(&self) {
        let theme = self.themes.chosen.id();
        self.log.event("theme", json!({ "theme": theme }));
    }

    /// The Kit of the chosen theme in the drawn appearance.
    pub fn kit_with(&self, contrast: bool) -> Kit {
        let dark = self.appearance() == super::Appearance::Dark;
        self.themes.chosen.kit(self.kit_of, dark, contrast)
    }
}

/// Background, text and accent of a theme in the drawn appearance, side by side.
fn samples(k: &Kit, of: &Kit) -> El {
    let sample = |color| el().size(space::SAMPLE, space::SAMPLE).fill(color);
    // The line stands around the samples: a background may be that of the list.
    row()
        .size(space::SAMPLE * 3.0 + 2.0, space::SAMPLE + 2.0)
        .center()
        .border(1.0, k.c.border_strong)
        .a11y_hidden()
        .child(sample(of.c.bg_base))
        .child(sample(of.c.text_base))
        .child(sample(of.c.bg_accent))
}

/// The list of the themes. In a narrow window it opens from an icon button.
pub fn control(state: &Gallery, k: &Kit, width: f32) -> El {
    let options = Theme::ALL.map(|t| ComboboxOption::new(t.id(), t.title()));
    let dark = state.appearance() == super::Appearance::Dark;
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
    .current(Some(state.theme().id()))
    .option_leading(move |option: &ComboboxOption| {
        let theme = Theme::from_id(&option.id)?;
        let samples = samples(&kit, &theme.kit(neutral, dark, false));
        Some(samples.key(format!("theme/{}", theme.id())))
    })
    .menu_width(space::THEMES)
    .on_choose(|s: &mut Gallery, id: &str, tx: &mut Tx| {
        if let Some(theme) = Theme::from_id(id) {
            s.set_theme(theme);
            let (text, code) = theme.families();
            tx.set_font_families(text, code);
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
