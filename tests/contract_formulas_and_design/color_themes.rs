//! `color-themes@v2`: the list of the themes, their `Kit`s and the notice.

use std::collections::BTreeSet;

use rune_kit_extended::model::grid::RowSource;
use rune_kit_extended::rune::{Color, col};
use rune_kit_extended::rune_kit::{
    Kit, KitExt, PaletteFocus, PaletteSeed, StateColors, legible_on_all,
};
use rune_kit_extended::view::stories::stories;
use rune_kit_extended::view::themes::{
    ColorTheme, NOTICE, ThemeAppearance, color_theme, color_themes, family_theme,
};
use rune_kit_extended::view::tokens::{
    CanvasTokens, ChartTokens, Design, GraphTokens, GridTokens, PatternTokens, PlanningTokens,
};

use crate::colors::{contrast, distance, near};
use crate::common::{keyed, show};
use crate::design_use::{rows, table};
use crate::support::{node, settle};
use crate::theme_table::{FAMILIES, THEMES};
use crate::tokens::shortfalls;

/// Each theme with the ten colors of its row: background, text, quiet, accent, green, red, yellow, orange, cyan and
/// magenta.
fn all() -> impl Iterator<Item = (&'static ColorTheme, [Color; 10])> {
    color_themes()
        .iter()
        .zip(THEMES)
        .map(|(theme, row)| (theme, row.5.map(Color::srgb)))
}

/// `CTH-001`, `CTH-003`, `CTH-004`, J1.2, J4.2: 75 themes in their order, as in the table.
#[test]
fn cth003_the_list_of_the_themes() {
    assert_eq!(color_themes().len(), 75);
    for ((theme, colors), (id, name, family, dark, ..)) in all().zip(THEMES) {
        assert_eq!(
            (theme.id(), theme.name(), theme.family()),
            (id, name, family)
        );
        let named = FAMILIES.iter().find(|f| f[0] == family).unwrap()[1];
        assert_eq!(theme.family_name(), named, "{id}");
        let wanted = if dark {
            ThemeAppearance::Dark
        } else {
            ThemeAppearance::Light
        };
        assert_eq!(theme.appearance(), wanted, "{id}");
        let c = theme.colors();
        let found = [
            c.background,
            c.text,
            c.quiet,
            c.accent,
            c.green,
            c.red,
            c.yellow,
            c.orange,
            c.cyan,
            c.magenta,
        ];
        assert!(
            found.iter().zip(colors).all(|(a, b)| near(*a, b)),
            "{id}: {c:?}"
        );
    }
}

/// `CTH-005`, `CTH-006`, J2.1, J2.3: the default of each family for each appearance that it has.
#[test]
fn cth005_one_default_for_each_appearance() {
    for [family, ..] in FAMILIES {
        for (dark, appearance) in [
            (false, ThemeAppearance::Light),
            (true, ThemeAppearance::Dark),
        ] {
            let mut of = THEMES
                .iter()
                .filter(|t| t.2 == family && t.3 == dark && t.4);
            let expected = of.next().map(|t| t.0);
            assert!(of.next().is_none());
            let found = family_theme(family, appearance).map(ColorTheme::id);
            assert_eq!(found, expected, "{family} {appearance:?}");
        }
    }
    let name = |family, appearance| family_theme(family, appearance).map(ColorTheme::name);
    assert_eq!(
        name("catppuccin", ThemeAppearance::Light),
        Some("Catppuccin Latte")
    );
    assert_eq!(
        name("catppuccin", ThemeAppearance::Dark),
        Some("Catppuccin Mocha")
    );
    assert_eq!(name("nord", ThemeAppearance::Light), None);
}

/// `CTH-006`, J1.4: a theme by its identity, and `None` for any other text.
#[test]
fn cth006_an_unknown_identity_gives_none() {
    for (id, ..) in THEMES {
        assert_eq!(color_theme(id).map(ColorTheme::id), Some(id));
    }
    let long = "nord".repeat(100_000);
    for other in [
        "no such theme",
        "",
        " nord",
        "nord ",
        "Nord",
        "nord\0",
        "é",
        "\u{1f600}",
        &long,
    ] {
        assert!(color_theme(other).is_none(), "{:?}", other.get(..8));
        for appearance in [ThemeAppearance::Light, ThemeAppearance::Dark] {
            assert!(family_theme(other, appearance).is_none());
        }
    }
}

/// The `Kit` that the mapping starts with.
fn start(colors: &[Color; 10]) -> Kit {
    let [background, text, _, accent, ..] = *colors;
    let gray = Color::from_oklab([text.to_oklab()[0], 0.0, 0.0, 1.0]);
    let seed = PaletteSeed {
        bg: background,
        fg: gray,
        accent,
    };
    Kit::from_palette_focus(seed, PaletteFocus::Accent)
}

fn surfaces(kit: &Kit) -> [Color; 3] {
    [kit.c.bg_base, kit.c.layer_01, kit.c.layer_02]
}

/// The four colors that the mapping makes of the color of a state.
fn state(color: Color, text: Color, ground: Color, surfaces: [Color; 3]) -> [Color; 4] {
    let mixes = (1..=14_u8)
        .rev()
        .map(|i| ground.mix(color, f32::from(i) / 100.0));
    let bg = mixes
        .into_iter()
        .find(|bg| contrast(text, *bg, *bg) >= 4.5)
        .unwrap_or(ground);
    let [a, b, c] = surfaces;
    let fg = legible_on_all(color, &[a, b, c, bg], 4.5);
    [
        bg,
        fg,
        ground.mix(color, 0.4),
        legible_on_all(color, &surfaces, 3.0),
    ]
}

/// `CTH-010`, `CTH-012`, J1.3: every field that the mapping names has its value, and every other field that of the start.
#[test]
fn cth010_the_kit_follows_the_mapping() {
    for (theme, colors) in all() {
        let (kit, start) = (theme.kit(), start(&colors));
        let [
            background,
            text,
            quiet,
            accent,
            green,
            red,
            yellow,
            _,
            cyan,
            _,
        ] = colors;
        let on = surfaces(&start);
        let held = |color, least| legible_on_all(color, &on, least);
        let muted = held(quiet, 4.5);
        let faint = held(start.c.text_faint, 3.0);
        let mark = held(accent, 3.0);
        let sign = legible_on_all(background, &[mark], 4.5);
        let page = if kit.dark {
            let [l, a, b, _] = background.to_oklab();
            Color::from_oklab([(l - 0.03).max(0.0), a, b, 1.0])
        } else {
            start.c.layer_01
        };
        let mut c = kit.c;
        let s = &start.c;
        // Each named field is compared, and then set back to compare all others at once.
        macro_rules! fields {
            ($($field:ident = $value:expr),* $(,)?) => {$(
                let (found, expected) = (c.$field, $value);
                let name = stringify!($field);
                assert!(near(found, expected), "{} {name}: {found:?}, not {expected:?}", theme.id());
                c.$field = s.$field;
            )*};
        }
        fields!(
            text_base = text,
            text_strong = text,
            std_text = text,
            icon_base = text,
            std_icon_strong = text,
            bg_inverse = text,
            bg_contrast = text,
            bg_icon_button_contrast = text,
            surface_float = text,
            knob = text,
            knob_on = text,
            text_muted = muted,
            text_weak = muted,
            icon_muted = muted,
            std_icon = muted,
            text_faint = faint,
            icon_faint = held(s.icon_faint, 3.0),
            icon_weaker = held(s.icon_weaker, 3.0),
            text_accent = held(accent, 4.5),
            icon_accent = mark,
            border_focus = mark,
            bg_accent = mark,
            submit_fg = sign,
            submit_icon = sign,
            page = page,
        );
        let of = |s: StateColors| [s.bg, s.fg, s.border, s.icon];
        for (name, found, color) in [
            ("success", c.success, green),
            ("warning", c.warning, yellow),
            ("danger", c.danger, red),
            ("info", c.info, cyan),
        ] {
            let (found, expected) = (of(found), state(color, text, background, on));
            for i in 0..4 {
                let (a, b) = (found[i], expected[i]);
                assert!(near(a, b), "{} {name} {i}: {a:?}, not {b:?}", theme.id());
            }
        }
        (c.success, c.warning, c.danger, c.info) = (s.success, s.warning, s.danger, s.info);
        assert_eq!(format!("{c:?}"), format!("{s:?}"), "{}", theme.id());
        assert_eq!(
            format!("{:?}", kit.elevation),
            format!("{:?}", start.elevation)
        );
        assert_eq!(
            format!("{kit:?}"),
            format!("{:?}", theme.kit()),
            "the same on each call"
        );
    }
}

/// `CTH-012`, J3.3: the accent of Tokyo Night needs no change, as text, as a mark and in a chart.
#[test]
fn cth012_a_color_that_is_strong_enough_stays() {
    let theme = color_theme("tokyo-night").unwrap();
    let (kit, accent) = (theme.kit(), theme.colors().accent);
    for color in [
        kit.c.text_accent,
        kit.c.icon_accent,
        kit.c.bg_accent,
        kit.c.border_focus,
    ] {
        assert!(near(color, accent), "{color:?}");
    }
    assert!(near(kit.ext::<ChartTokens>().series[0], accent));
}

/// The pairs of `contrast` beside those of the token groups that miss their contrast.
fn others(kit: &Kit) -> Vec<String> {
    let c = &kit.c;
    let mut pairs = vec![
        ("submit_fg", c.submit_fg, c.bg_accent, 4.5),
        ("text_base on the page", c.text_base, c.page, 4.5),
        ("text_muted on the page", c.text_muted, c.page, 4.5),
        ("text_accent on the page", c.text_accent, c.page, 4.5),
        ("icon_accent on the page", c.icon_accent, c.page, 3.0),
        ("border_focus on the page", c.border_focus, c.page, 3.0),
    ];
    for (name, state) in [
        ("success", c.success),
        ("warning", c.warning),
        ("danger", c.danger),
        ("info", c.info),
    ] {
        pairs.push((name, state.fg, state.bg, 4.5));
    }
    let found = pairs.into_iter().map(|(name, color, ground, least)| {
        let found = contrast(color, ground, c.bg_base);
        // The last digits of the calculation are free.
        (found < least - 0.005).then(|| format!("{name}: {found} is below {least}"))
    });
    found.flatten().collect()
}

/// `CTH-011`, `CTH-016`, J3.1: every theme in every variant has the contrasts of the contract.
#[test]
fn cth011_every_theme_reaches_its_contrast() {
    let mut missed = Vec::new();
    for theme in color_themes() {
        for (strong, kit) in [
            (false, theme.kit()),
            (true, theme.kit().increased_contrast()),
        ] {
            let applied = Design::derive(&kit).apply(kit.clone());
            let look = Design::look(kit.clone());
            for (variant, kit) in [("plain", kit), ("applied", applied), ("look", look)] {
                let found = shortfalls(&kit).into_iter().chain(others(&kit));
                let name = format!("{}, {variant}, more contrast {strong}", theme.id());
                missed.extend(found.map(|f| format!("{name}: {f}")));
            }
        }
    }
    assert!(missed.is_empty(), "{} misses: {missed:#?}", missed.len());
}

/// The five series colors after the steps of `series`.
fn series(kit: &Kit, colors: &[Color; 10]) -> Vec<Color> {
    let [_, _, _, accent, green, red, yellow, orange, cyan, magenta] = *colors;
    let on = surfaces(kit);
    let far = |taken: &[Color], color: Color| taken.iter().all(|t| distance(*t, color) >= 7.0);
    let mut taken: Vec<Color> = Vec::new();
    for candidate in [accent, orange, green, magenta, cyan, yellow, red] {
        let color = legible_on_all(candidate, &on, 3.0);
        if taken.len() < 5 && far(&taken, color) {
            taken.push(color);
        }
    }
    let [_, a, b, _] = taken[0].to_oklab();
    for i in 0..=100_u8 {
        let step = f32::from(if kit.dark { 100 - i } else { i }) / 100.0;
        let color = Color::from_oklab([step, a, b, 1.0]);
        let strong = on.iter().all(|s| contrast(color, *s, *s) >= 3.0);
        if taken.len() < 5 && strong && far(&taken, color) {
            taken.push(color);
        }
    }
    taken
}

/// `CTH-013`, `CTH-014`, J1.3, J3.2: the series colors of each theme; the other colors of charts derive from its `Kit`.
#[test]
fn cth013_five_series_colors() {
    for (theme, colors) in all() {
        let (kit, id) = (theme.kit(), theme.id());
        let tokens = kit
            .ext_override::<ChartTokens>()
            .expect("the colors of charts");
        let found = tokens.series;
        let expected = series(&kit, &colors);
        assert_eq!(expected.len(), 5, "{id}");
        for (i, (a, b)) in found.iter().zip(&expected).enumerate() {
            assert!(near(*a, *b), "{id}, series {i}: {a:?}, not {b:?}");
        }
        let derived = ChartTokens {
            series: found,
            ..ChartTokens::derive(&kit)
        };
        assert!(*tokens == derived, "{id}");
    }
}

/// `CTH-014`, J3.2: the contrast and the distance of the series colors, whatever the way to them.
#[test]
fn cth014_series_can_be_told_apart() {
    for theme in color_themes() {
        let kit = theme.kit();
        let series = kit.ext::<ChartTokens>().series;
        for (i, a) in series.iter().enumerate() {
            for ground in surfaces(&kit) {
                let found = contrast(*a, ground, ground);
                assert!(found >= 2.995, "{}, series {i}: {found}", theme.id());
            }
            for b in &series[i + 1..] {
                let found = distance(*a, *b);
                assert!(found >= 6.99, "{}, series {i}: {found}", theme.id());
            }
        }
    }
}

/// `CTH-015`, J1.3: a theme changes no size, distance, corner, font, motion or density.
#[test]
fn cth015_a_theme_sets_colors_only() {
    for theme in color_themes() {
        let (kit, id) = (theme.kit(), theme.id());
        let neutral = Kit::neutral(theme.appearance() == ThemeAppearance::Dark);
        assert_eq!(kit.dark, neutral.dark, "{id}");
        assert_eq!(
            format!("{:?}", kit.metrics),
            format!("{:?}", neutral.metrics),
            "{id}"
        );
        assert_eq!(
            format!("{:?}", kit.radius),
            format!("{:?}", neutral.radius),
            "{id}"
        );
        assert_eq!(format!("{:?}", kit.ty), format!("{:?}", neutral.ty), "{id}");
        assert_eq!(
            format!("{:?}", kit.motion),
            format!("{:?}", neutral.motion),
            "{id}"
        );
        assert!(kit.ext_override::<Design>().is_none(), "{id}");
        let (own, plain) = (kit.ext::<Design>(), neutral.ext::<Design>());
        assert!(own.density == plain.density);
        assert_eq!(
            format!("{:?}", own.space),
            format!("{:?}", plain.space),
            "{id}"
        );
        assert_eq!(
            format!("{:?}", own.text),
            format!("{:?}", plain.text),
            "{id}"
        );
        assert!(
            kit.ext_override::<GridTokens>().is_none(),
            "{id}: only charts get colors"
        );
        assert!(kit.ext_override::<PlanningTokens>().is_none(), "{id}");
        assert!(kit.ext_override::<PatternTokens>().is_none(), "{id}");
        assert!(kit.ext_override::<GraphTokens>().is_none(), "{id}");
        assert!(kit.ext_override::<CanvasTokens>().is_none(), "{id}");
    }
}

/// `CTH-016`: a host changes the `Kit` further, and the theme in the list stays as it was.
#[test]
fn cth016_a_host_changes_the_kit_further() {
    let theme = color_theme("nord").unwrap();
    let before = format!("{:?}", theme.kit());
    let kit = theme.kit();
    let other = Color::srgb(0x12_34_56);
    let own = kit.with_ext(GridTokens {
        focus: other,
        ..GridTokens::derive(&kit)
    });
    assert!(near(own.ext::<GridTokens>().focus, other));
    assert!(own.increased_contrast().is_increased_contrast());
    let applied = Design::derive(&kit).apply(kit.clone());
    assert!(applied.ext_override::<Design>().is_some());
    for changed in [&own, &applied, &Design::look(kit.clone())] {
        assert!(near(changed.c.bg_base, kit.c.bg_base));
        let (new, old) = (
            changed.ext::<ChartTokens>().series,
            kit.ext::<ChartTokens>().series,
        );
        assert!(new.iter().zip(old).all(|(a, b)| near(*a, b)));
    }
    assert_eq!(format!("{:?}", theme.kit()), before);
}

/// `CTH-022`, J5.1, J5.2: the window is darker than the cards, except with a black background.
#[test]
fn cth022_cards_stand_out_from_the_window() {
    let light = |color: Color| color.to_oklab()[0];
    for (theme, colors) in all() {
        let c = theme.kit().c;
        assert!(near(c.bg_base, colors[0]), "{}", theme.id());
        if near(colors[0], Color::BLACK) {
            assert!(near(c.page, Color::BLACK), "{}", theme.id());
        } else {
            assert!(light(c.page) < light(c.bg_base), "{}", theme.id());
        }
    }
    assert!(near(
        color_theme("contrast-dark-max").unwrap().kit().c.page,
        Color::BLACK
    ));
    assert!(!near(
        color_theme("tokyo-night").unwrap().kit().c.page,
        Color::BLACK
    ));
}

/// `CTH-007`, J2.2: the host changes to the other theme of a family; nothing of the first choice stays.
#[test]
fn cth007_the_host_holds_the_choice() {
    let of = |appearance| family_theme("catppuccin", appearance).unwrap().kit();
    let (light, dark) = (of(ThemeAppearance::Light), of(ThemeAppearance::Dark));
    let mut rt = table(light.clone());
    let id = rt.state.rows.id(3).clone();
    rt.update(|s, _| {
        let _ = s.grid.select_row(&id);
    });
    settle(&mut rt);
    let before = rows(&rt);
    rt.update(|s, _| s.kit = dark);
    settle(&mut rt);
    assert_eq!(rows(&rt), before, "the distances are the same");
    assert_eq!(rt.state.grid.selection(), [id]);
    assert_eq!(
        format!("{:?}", of(ThemeAppearance::Light)),
        format!("{light:?}")
    );
}

/// `CTH-017`, `CTH-018`, J1.3, J4.1: every specimen is drawn with every theme and shows the colors of its `Kit`.
#[test]
fn cth018_every_specimen_with_every_theme() {
    for theme in color_themes() {
        let kit = theme.kit();
        for story in stories()
            .into_iter()
            .filter(|s| s.id.starts_with("tokens."))
        {
            let build = story.build;
            let mut rt = show(kit.clone(), (900.0, 1200.0), move |kit| {
                col().w_full().h_full().child(build(kit))
            });
            settle(&mut rt);
            for (role, name) in story.expected {
                let _ = node(&mut rt, role, name);
            }
            let (row, color) = match story.id {
                "tokens.grid.default" => ("header_text", kit.c.text_muted),
                "tokens.chart.default" => ("label", kit.c.text_muted),
                "tokens.planning.default" => ("task", kit.c.bg_accent),
                _ => continue,
            };
            let found = keyed(&rt, &format!("{}/{row}/swatch", story.id)).fill;
            assert!(near(found, color), "{} {}: {found:?}", theme.id(), story.id);
        }
    }
}

#[allow(clippy::disallowed_methods)]
fn notice() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/THIRD_PARTY_THEMES.md");
    std::fs::read_to_string(path).unwrap()
}

/// `CTH-020`, `CTH-021`, J4.3: each family with its source, copyright and license, and the texts of the licenses.
#[test]
fn cth020_the_notice_names_every_family() {
    assert!(NOTICE == notice(), "`NOTICE` is the text of the file");
    let words = NOTICE.split_whitespace().collect::<Vec<_>>().join(" ");
    let small = words.to_lowercase();
    for [id, name, source, license, copyright] in FAMILIES {
        assert!(NOTICE.contains(name), "{id}");
        if source.is_empty() {
            continue;
        }
        for (all, part) in [source, license, copyright].map(|all| (all, all.split("; "))) {
            for part in part {
                assert!(
                    small.contains(&part.to_lowercase()),
                    "{id}: {part} of {all}"
                );
            }
        }
    }
    for text in [
        "Permission is hereby granted, free of charge, to any person obtaining a copy",
        "THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND",
        "TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION",
        "aibox",
        "projectious.work",
    ] {
        assert!(words.contains(text), "{text}");
    }
    assert!(small.contains("changed"), "that the colors were changed");
    assert!(small.contains("owner"), "that names belong to their owners");
    let apart = ["connect", "affiliat", "associat", "endors", "relat"];
    assert!(
        apart.iter().any(|word| small.contains(word)),
        "that no connection to the owners exists"
    );
    // The full text stands once for each copyright of the MIT license.
    let holders: BTreeSet<&str> = FAMILIES
        .iter()
        .filter(|f| !f[2].is_empty() && f[3] == "MIT")
        .map(|f| f[4])
        .collect();
    let texts = words
        .matches("Permission is hereby granted, free of charge, to any person obtaining a copy")
        .count();
    assert!(
        texts >= holders.len(),
        "{texts} texts for {} copyrights",
        holders.len()
    );
}
