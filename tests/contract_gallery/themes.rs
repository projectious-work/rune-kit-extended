//! `gallery-application@v7`: themes, appearances, fonts, contrast and the one source of the `Kit`.

use rune_kit_extended::rune::Color;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::themes::{ThemeAppearance, color_themes, family_theme};
use rune_kit_extended::view::tokens::{Density, Design};

use crate::app::{Appearance, Choice, Gallery, Theme};
use crate::common::{
    WINDOW, Window, all_words, at, colors, contrast, element, get, go, inside, is_there, push,
    same_color, window,
};
use crate::recording::last_width;
use crate::support::{press, settle, type_text};

/// The entries of the color themes as `color_theme_choice.entry` makes them: for each family the
/// identity of its default dark theme, or of the light one if it has no dark one, and each theme that is
/// not a default of its family.
fn color_entries() -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = Vec::new();
    let mut families = Vec::new();
    for theme in color_themes() {
        let dark = family_theme(theme.family(), ThemeAppearance::Dark);
        let light = family_theme(theme.family(), ThemeAppearance::Light);
        if !families.contains(&theme.family()) {
            families.push(theme.family());
            let default = dark.or(light).expect("a family without a theme");
            out.push((default.id(), theme.family_name().to_owned()));
        }
        let is_default = [dark, light].iter().flatten().any(|d| d.id() == theme.id());
        if !is_default {
            out.push((theme.id(), theme.name().to_owned()));
        }
    }
    out
}

/// The color in which the title of the page is drawn.
fn title_color(rt: &Window) -> Color {
    let drawn = inside(rt, "page-title");
    drawn
        .iter()
        .find_map(|e| e.text.as_ref().and(e.text_color))
        .expect("the title has no color")
}

/// After zooming in twice, a quarter of all data is in view: each step halves the x window. If a change
/// between the steps had lost the zoom, it would be a half.
fn assert_quarter(rt: &mut Window, scene: &str) {
    let zoomed = last_width(rt, scene);
    rt.state.start_recording(false, None);
    push(rt, &format!("control/{scene}/Reset"));
    let all = last_width(rt, scene);
    assert!((zoomed * 4.0 - all).abs() < all * 1e-3, "{zoomed} of {all}");
}

fn choose(rt: &mut Window, id: &str) {
    push(rt, "theme");
    push(rt, &format!("theme/{id}"));
    assert_eq!(rt.state.theme().id(), id);
}

/// `GAL-066`: the three themes of the contract with their titles; the gallery starts with Neutral.
#[test]
fn gal066_the_themes_are_those_of_the_contract() {
    let found: Vec<_> = Theme::ALL.iter().map(|t| (t.id(), t.title())).collect();
    let wanted = [
        ("neutral", "Neutral"),
        ("projectious", "projectious.work"),
        ("projectious-deep", "projectious.work Deep"),
    ];
    assert_eq!(found, wanted);
    assert_eq!(Gallery::new().theme(), Theme::Neutral);
}

/// `GAL-066`, `GAL-074`, J6.2: the list offers the three themes first, then the color themes in the order
/// of `color_themes()`.
#[test]
fn gal074_the_list_offers_every_color_theme() {
    let entries = Theme::entries();
    let ids: Vec<_> = entries.iter().map(|t| t.id()).collect();
    assert_eq!(ids[..3], ["neutral", "projectious", "projectious-deep"]);
    let wanted = color_entries();
    for (id, title) in &wanted {
        let found = entries.iter().find(|t| t.id() == *id);
        assert_eq!(found.map(|t| t.title()), Some(title.as_str()), "{id}");
    }
    assert_eq!(ids.len(), 3 + wanted.len(), "{ids:?}");

    let mut rt = window(Gallery::new(), WINDOW);
    push(&mut rt, "theme");
    for id in ["neutral", "projectious", "projectious-deep", wanted[0].0] {
        assert!(
            is_there(&rt, &format!("theme/{id}")),
            "{id} is not in the list"
        );
    }
}

/// `GAL-066`, J6.2: a theme changes colors and fonts at once and keeps the state of a page.
#[test]
fn gal066_a_theme_applies_everywhere_and_loses_nothing() {
    let mut rt = at("#plot");
    rt.state.start_recording(false, None);
    push(&mut rt, "control/mixed/Zoom in");
    let fonts = (
        rt.font_families().0.to_owned(),
        rt.font_families().1.to_owned(),
    );
    let neutral = title_color(&rt);
    choose(&mut rt, "projectious");
    let kit = rt.state.kit();
    assert!(
        same_color(title_color(&rt), kit.c.text_base),
        "the title keeps its color"
    );
    assert!(
        !same_color(neutral, kit.c.text_base)
            || colors(&kit) != colors(&Design::look(Kit::neutral(false)))
    );
    let now = (
        rt.font_families().0.to_owned(),
        rt.font_families().1.to_owned(),
    );
    assert_ne!(now, fonts, "the fonts of the theme are not in use");

    push(&mut rt, "control/mixed/Zoom in");
    assert_quarter(&mut rt, "mixed");
}

/// `GAL-074`, J7.7: the search filters all entries by title or family, and says when nothing fits.
#[test]
fn gal074_the_search_filters_the_themes() {
    let mut rt = window(Gallery::new(), WINDOW);
    push(&mut rt, "theme");
    push(&mut rt, "theme/search");
    type_text(&mut rt, "nord");
    let fits = |title: &str| title.to_lowercase().contains("nord");
    for (id, title) in color_entries() {
        let family = color_themes()
            .iter()
            .find(|t| t.id() == id)
            .unwrap()
            .family_name();
        let wanted = fits(&title) || fits(family);
        assert_eq!(
            is_there(&rt, &format!("theme/{id}")),
            wanted,
            "{id} {title}"
        );
    }
    assert!(
        !is_there(&rt, "theme/neutral"),
        "the three themes are not filtered"
    );
    type_text(&mut rt, "qqzz");
    assert!(all_words(&rt).contains("No theme found"));
}

/// `GAL-074`: a family is drawn with its default of the chosen appearance, with the look of the library
/// on the `Kit` of the theme.
#[test]
fn gal074_a_family_follows_the_appearance() {
    let both = color_entries().into_iter().find(|(id, _)| {
        let family = color_themes()
            .iter()
            .find(|t| t.id() == *id)
            .unwrap()
            .family();
        let of = |a| family_theme(family, a);
        of(ThemeAppearance::Light).is_some()
            && of(ThemeAppearance::Dark).is_some_and(|t| t.id() == *id)
    });
    let (id, _) = both.expect("no family with both appearances");
    let family = color_themes()
        .iter()
        .find(|t| t.id() == id)
        .unwrap()
        .family();
    let mut rt = window(Gallery::new(), WINDOW);
    choose(&mut rt, id);
    for (choice, appearance) in [
        ("light", ThemeAppearance::Light),
        ("dark", ThemeAppearance::Dark),
    ] {
        push(&mut rt, &format!("appearance/{choice}"));
        let wanted = Design::look(family_theme(family, appearance).unwrap().kit());
        assert_eq!(
            colors(&rt.state.kit_with(false)),
            colors(&wanted),
            "{id} {choice}"
        );
        assert!(same_color(title_color(&rt), wanted.c.text_base));
    }
}

/// `GAL-074`, `GAL-008`, J7.7: where only one appearance can be drawn, the choice is disabled and says why.
#[test]
fn gal074_one_appearance_disables_the_choice() {
    let single = color_entries().into_iter().find_map(|(id, title)| {
        let theme = color_themes().iter().find(|t| t.id() == id)?;
        let light = family_theme(theme.family(), ThemeAppearance::Light);
        let dark = family_theme(theme.family(), ThemeAppearance::Dark);
        match (light, dark) {
            (None, Some(_)) => Some((id, title, "dark", Appearance::Dark)),
            (Some(_), None) => Some((id, title, "light", Appearance::Light)),
            _ => None,
        }
    });
    let (id, title, only, drawn) = single.expect("no family with one appearance");
    let mut rt = window(Gallery::new(), WINDOW);
    choose(&mut rt, id);
    assert!(get(&rt, "appearance/light").disabled && get(&rt, "appearance/dark").disabled);
    let says = format!("{title} has only a {only} appearance");
    let helps = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.help.or(e.description))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        all_words(&rt).contains(&says) || helps.contains(&says),
        "nothing says: {says}"
    );
    assert_eq!(rt.state.theme().only(), Some(drawn));
    choose(&mut rt, "neutral");
    assert!(
        !get(&rt, "appearance/light").disabled,
        "the choice stays disabled"
    );
}

/// `GAL-008`, J1.4: Light and Dark apply to what is drawn, and System follows the computer.
#[test]
fn gal008_the_appearance_follows_the_choice() {
    let titles: Vec<_> = Choice::ALL.iter().map(|c| (c.id(), c.title())).collect();
    assert_eq!(
        titles,
        [("system", "System"), ("light", "Light"), ("dark", "Dark")]
    );
    let (light, dark) = (
        Design::look(Kit::neutral(false)),
        Design::look(Kit::neutral(true)),
    );
    let mut rt = window(Gallery::new(), WINDOW);
    assert_eq!(rt.state.choice(), Choice::System);
    assert!(same_color(title_color(&rt), light.c.text_base));
    rt.set_system_dark(true);
    settle(&mut rt);
    assert!(
        same_color(title_color(&rt), dark.c.text_base),
        "System does not follow the computer"
    );
    push(&mut rt, "appearance/light");
    assert!(same_color(title_color(&rt), light.c.text_base));
    assert_eq!(rt.state.appearance(), Appearance::Light);
    push(&mut rt, "appearance/dark");
    rt.set_system_dark(false);
    settle(&mut rt);
    assert!(
        same_color(title_color(&rt), dark.c.text_base),
        "Dark follows the computer"
    );
    assert_eq!(rt.state.appearance(), Appearance::Dark);
}

/// `GAL-008`: a change of the appearance keeps the zoom of a plot.
#[test]
fn gal008_the_zoom_stays() {
    let mut rt = at("#plot");
    rt.state.start_recording(false, None);
    push(&mut rt, "control/large/Zoom in");
    push(&mut rt, "appearance/dark");
    push(&mut rt, "control/large/Zoom in");
    assert_quarter(&mut rt, "large");
}

/// `GAL-009`: Left and Right change the appearance by keyboard.
#[test]
fn gal009_the_arrows_change_the_appearance() {
    use rune_kit_extended::rune::Key;
    let mut rt = window(Gallery::new(), WINDOW);
    push(&mut rt, "appearance/light");
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.choice(), Choice::Dark);
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.choice(), Choice::Light);
}

/// A `Kit` that no theme has: pure red text on pure green ground.
fn strange(dark: bool) -> Kit {
    let mut kit = Kit::neutral(dark);
    kit.c.text_base = Color {
        r: 1.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    kit.c.page = Color {
        r: 0.0,
        g: 1.0,
        b: 0.0,
        a: 1.0,
    };
    kit
}

/// `GAL-055`, `GAL-066`: every `Kit` comes from the function that a host sets; it is the one of Neutral.
#[test]
fn gal055_a_host_gives_the_kit() {
    let mut gallery = Gallery::new();
    gallery.set_kit(strange);
    let mut rt = window(gallery, WINDOW);
    for address in ["#start", "#forms", "#plot"] {
        go(&mut rt, address);
        assert!(
            same_color(title_color(&rt), strange(false).c.text_base),
            "{address}"
        );
        let grounds = rt
            .elements()
            .into_iter()
            .filter(|e| e.rect[2] > 600.0 && e.rect[3] > 600.0);
        let green = grounds
            .filter_map(|e| e.effective_fill)
            .any(|c| same_color(c, strange(false).c.page));
        let [r, g, b, _] = rt.clear_color();
        assert!(
            green || (r < 0.01 && g > 0.99 && b < 0.01),
            "{address} has another ground"
        );
    }
    choose(&mut rt, "projectious");
    assert!(
        !same_color(title_color(&rt), strange(false).c.text_base),
        "the host's Kit is not that of Neutral"
    );
}

/// `GAL-042`: a `Kit` that a host sets keeps the density that it carries.
#[test]
fn gal042_a_hosts_kit_keeps_its_density() {
    fn dense(dark: bool) -> Kit {
        let kit = Kit::neutral(dark);
        kit.ext::<Design>()
            .into_owned()
            .with_density(Density::Compact)
            .apply(kit)
    }
    let mut gallery = Gallery::new();
    gallery.set_kit(dense);
    assert_eq!(gallery.kit().ext::<Design>().density, Density::Compact);
}

/// `GAL-042`, J5.10: Neutral and each color theme carry the design layer at Regular, in each appearance.
#[test]
fn gal042_every_kit_carries_the_layer_at_regular() {
    let mut gallery = Gallery::new();
    for theme in Theme::entries()
        .into_iter()
        .filter(|t| matches!(t, Theme::Neutral | Theme::Color(_)))
    {
        gallery.set_theme(theme);
        for appearance in Appearance::ALL {
            gallery.set_appearance(appearance);
            let kit = gallery.kit();
            let design = kit.ext_override::<Design>();
            let design = design.unwrap_or_else(|| panic!("{} carries no layer", theme.id()));
            assert_eq!(design.density, Density::Regular, "{}", theme.id());
        }
    }
}

/// `GAL-042`, `GAL-063`: the `Kit` of Neutral is the look of the library on Rune's neutral `Kit`, so its
/// quiet lines have no raised contrast, unless the system asks for more.
#[test]
fn gal063_quiet_lines_stay_quiet() {
    let mut gallery = Gallery::new();
    for (appearance, dark) in [(Appearance::Light, false), (Appearance::Dark, true)] {
        gallery.set_appearance(appearance);
        let (plain, strong) = (gallery.kit_with(false), gallery.kit_with(true));
        let wanted = Design::look(Kit::neutral(dark));
        assert_eq!(colors(&plain), colors(&wanted), "{}", appearance.id());
        let seen = |kit: &Kit| contrast(kit.c.border_muted, kit.c.bg_base);
        assert!(
            seen(&strong) > seen(&plain),
            "{}: more contrast changes no line",
            appearance.id()
        );
    }
    for (id, _) in color_entries() {
        gallery.set_theme(Theme::from_id(id).unwrap());
        for appearance in Appearance::ALL {
            gallery.set_appearance(appearance);
            let drawn = gallery.theme().drawn(appearance);
            let theme = color_themes().iter().find(|t| t.id() == id).unwrap();
            let wanted = if drawn == Appearance::Dark {
                ThemeAppearance::Dark
            } else {
                ThemeAppearance::Light
            };
            let of_family = family_theme(theme.family(), wanted).unwrap();
            let is_default = [ThemeAppearance::Dark, ThemeAppearance::Light]
                .iter()
                .any(|a| family_theme(theme.family(), *a).is_some_and(|t| t.id() == id));
            let source = if is_default { of_family } else { theme };
            let quiet = Design::look(source.kit());
            let kit = gallery.kit_with(false);
            assert!(
                same_color(kit.c.border_muted, quiet.c.border_muted),
                "{id} {}",
                appearance.id()
            );
            assert!(
                same_color(kit.c.border_base, quiet.c.border_base),
                "{id} {}",
                appearance.id()
            );
        }
    }
}

/// `GAL-043`, `GAL-011`: in each theme and appearance, edges of controls have at least 3 to 1 and quiet
/// text at least 4.5 to 1, on the page and on a card.
#[test]
fn gal043_edges_and_quiet_text_can_be_seen() {
    let mut gallery = Gallery::new();
    for theme in Theme::entries() {
        gallery.set_theme(theme);
        for appearance in Appearance::ALL {
            gallery.set_appearance(appearance);
            let kit = gallery.kit();
            let state = kit.ext::<Design>().state;
            for (place, ground) in [("page", kit.c.page), ("card", kit.c.bg_base)] {
                let at = format!("{} {} on the {place}", theme.id(), appearance.id());
                let edge = contrast(state.control_edge, ground);
                assert!(edge >= 3.0 - 0.01, "{at}: an edge has {edge}");
                for quiet in [state.text_quiet, kit.c.text_muted] {
                    let found = contrast(quiet, ground);
                    assert!(found >= 4.5 - 0.01, "{at}: quiet text has {found}");
                }
            }
        }
    }
}

/// `GAL-043`: the quiet sentences of a page are drawn with that contrast too.
#[test]
fn gal043_the_sentence_of_a_page_can_be_read() {
    let mut rt = at("#forms");
    for id in ["neutral", "projectious", "projectious-deep"] {
        rt.state.set_theme(Theme::from_id(id).unwrap());
        for appearance in Appearance::ALL {
            rt.state.set_appearance(appearance);
            settle(&mut rt);
            let ground = rt.state.kit().c.page;
            for e in inside(&rt, "head")
                .iter()
                .filter(|e| e.text.is_some() && !e.disabled)
            {
                let Some(color) = e.text_color else { continue };
                let on = e.effective_fill.unwrap_or(ground);
                let found = contrast(color, if on.a < 1.0 { ground } else { on });
                assert!(
                    found >= 4.49,
                    "{id} {}: {:?} has {found}",
                    appearance.id(),
                    e.text
                );
            }
        }
    }
}

/// `theme_control`: below 1000 points a button with an icon opens the same list (`GAL-066`).
#[test]
fn gal066_a_narrow_window_has_a_button_for_the_themes() {
    let wide = window(Gallery::new(), WINDOW);
    assert!((get(&wide, "theme").rect[2] - 176.0).abs() < 1.0);
    let mut rt = window(Gallery::new(), (960.0, 800.0));
    assert!(
        get(&rt, "theme").rect[2] < 60.0,
        "{:?}",
        get(&rt, "theme").rect
    );
    push(&mut rt, "theme");
    assert!(
        element(&rt, "theme/projectious-deep").is_some() && element(&rt, "theme/search").is_some()
    );
}

/// `GAL-042`: the gallery offers no choice of the density.
#[test]
fn gal042_no_control_changes_the_density() {
    let rt = window(Gallery::new(), WINDOW);
    for word in ["Density", "Compact", "Comfortable"] {
        for role in ["button", "radio", "radiogroup", "combobox", "switch"] {
            assert!(
                rt.find_all_by_role(role, word).is_empty(),
                "a {role} named {word}"
            );
        }
    }
}
