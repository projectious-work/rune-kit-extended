//! The color themes (`color-themes@v2`), each checked without a window. The tests also write a picture
//! of every specimen with every theme to `target/gallery/themes/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "themes",
    feature = "stories",
    feature = "data-grid",
    feature = "charts-core",
    feature = "planning",
    feature = "document-view",
    feature = "diagrams"
))]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune_kit_extended::rune::{Color, Cx, El, Env, Runtime};
use rune_kit_extended::rune_kit::{Kit, KitExt, legible_on_all};
use rune_kit_extended::view::stories::{Story, stories};
use rune_kit_extended::view::themes::{
    ColorTheme, NOTICE, ThemeAppearance, color_theme, color_themes, family_theme,
};
use rune_kit_extended::view::tokens::{
    ChartTokens, Design, DocumentTokens, GraphTokens, GridTokens, PatternTokens, PlanningTokens,
};

const CATALOG: &str = include_str!("../docs/specs/color-themes/v2/interfaces.toml");
const CONTRACT: &str = include_str!("../docs/token-contract.md");
const SIZE: (u32, u32) = (420, 620);
const TEXT: f32 = 4.5;
const MARK: f32 = 3.0;

/// The entries `[[kind]]` of the catalog: each key with its value as written, without quotes.
fn entries(kind: &str) -> Vec<BTreeMap<&'static str, &'static str>> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in CATALOG.lines() {
        if line.starts_with('[') {
            inside = line == format!("[[{kind}]]");
            if inside {
                out.push(BTreeMap::new());
            }
        } else if inside && let Some((key, value)) = line.split_once(" = ") {
            out.last_mut().unwrap().insert(key, value.trim_matches('"'));
        }
    }
    out
}

fn appearance(name: &str) -> ThemeAppearance {
    match name {
        "light" => ThemeAppearance::Light,
        "dark" => ThemeAppearance::Dark,
        other => panic!("appearance {other}"),
    }
}

fn hex(c: Color) -> String {
    c.hex()[..7].to_uppercase()
}

fn colors(theme: &ColorTheme) -> [Color; 10] {
    let c = theme.colors();
    [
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
    ]
}

#[test]
fn cth003_the_list_is_that_of_the_catalog() {
    let (want, families) = (entries("theme"), entries("family"));
    assert_eq!((want.len(), families.len()), (75, 35));
    assert_eq!(color_themes().len(), want.len());
    for (have, want) in color_themes().iter().zip(want) {
        let id = want["id"];
        assert_eq!(have.id(), id);
        assert_eq!(have.name(), want["name"]);
        assert_eq!(have.family(), want["family"], "{id}");
        let family = families.iter().find(|f| f["id"] == have.family()).unwrap();
        assert_eq!(have.family_name(), family["name"], "{id}");
        assert_eq!(have.appearance(), appearance(want["appearance"]), "{id}");
        let written = colors(have).map(|c| format!("\"{}\"", hex(c))).join(", ");
        assert_eq!(format!("[{written}]"), want["colors"], "{id}");
        let default = family_theme(have.family(), have.appearance()).unwrap();
        assert_eq!((default.id() == id).to_string(), want["default"], "{id}");
    }
}

#[test]
fn cth004_an_identity_is_unique_and_written_in_small_letters() {
    let ids: BTreeSet<_> = color_themes().iter().map(ColorTheme::id).collect();
    assert_eq!(ids.len(), color_themes().len());
    let small = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    assert!(ids.iter().all(|id| id.chars().all(small)));
}

#[test]
fn cth005_a_family_has_one_default_for_each_appearance_of_its_themes() {
    let mut defaults = BTreeMap::new();
    for entry in entries("theme") {
        *defaults
            .entry((entry["family"], entry["appearance"]))
            .or_insert(0) += u32::from(entry["default"] == "true");
    }
    assert!(defaults.values().all(|n| *n == 1), "{defaults:?}");
}

#[test]
fn cth006_an_unknown_text_gives_no_theme() {
    for text in ["", "no such theme", "Tokyo Night", "tokyo-night ", "\u{0}é"] {
        assert!(color_theme(text).is_none(), "{text:?}");
        assert!(family_theme(text, ThemeAppearance::Dark).is_none());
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

fn encode(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn decode(v: f32) -> f32 {
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// `top` over an opaque `below`, blended in encoded sRGB (`contrast.rules`).
fn over(top: Color, below: Color) -> Color {
    let blend = |t: f32, b: f32| decode(encode(t) * top.a + encode(b) * (1.0 - top.a));
    Color {
        r: blend(top.r, below.r),
        g: blend(top.g, below.g),
        b: blend(top.b, below.b),
        a: 1.0,
    }
}

fn contrast(a: Color, b: Color) -> f32 {
    let [x, y] = [a, b].map(|c| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b + 0.05);
    x.max(y) / x.min(y)
}

/// The colors of a field, read from how its group writes itself, so that no list of the fields has to
/// be kept here.
fn field(group: &str, name: &str) -> Vec<Color> {
    let start = group.find(&format!(" {name}: ")).unwrap() + name.len() + 3;
    let rest = &group[start..];
    let end = if rest.starts_with('[') { ']' } else { '}' };
    let value = &rest[..rest.find(end).unwrap()];
    value
        .split("Color {")
        .skip(1)
        .map(|part| {
            let channel = |key: &str| {
                let at = part.find(&format!(" {key}: ")).unwrap() + 4;
                let digits = part[at..].split([',', ' ', '}']).next().unwrap();
                digits.parse::<f32>().unwrap()
            };
            Color {
                r: channel("r"),
                g: channel("g"),
                b: channel("b"),
                a: channel("a"),
            }
        })
        .collect()
}

/// Every token group with colors as it writes itself, by its name in the contract.
fn groups(kit: &Kit) -> Vec<(&'static str, String)> {
    let design = kit.ext::<Design>();
    let mut all = vec![
        ("PatternTokens", format!("{:?}", kit.ext::<PatternTokens>())),
        ("GridTokens", format!("{:?}", kit.ext::<GridTokens>())),
        ("ChartTokens", format!("{:?}", kit.ext::<ChartTokens>())),
        (
            "PlanningTokens",
            format!("{:?}", kit.ext::<PlanningTokens>()),
        ),
        (
            "DocumentTokens",
            format!("{:?}", kit.ext::<DocumentTokens>()),
        ),
        ("GraphTokens", format!("{:?}", kit.ext::<GraphTokens>())),
        ("StateRoles", format!("{:?}", design.state)),
    ];
    all.extend(design.level.iter().map(|l| ("Level", format!("{l:?}"))));
    all
}

/// The rows of a group in `docs/token-contract.md` that hold colors: the field and what it needs.
fn contract(group: &str) -> Vec<(&'static str, &'static str)> {
    let section = CONTRACT.split_once(&format!("\n## {group}\n")).unwrap().1;
    let section = section.split("\n#").next().unwrap();
    let quiet = |s: &'static str| s.trim().trim_matches('`');
    section
        .lines()
        .filter(|line| line.starts_with("| `") && line.contains("Color"))
        .map(|line| {
            let cells: Vec<_> = line.split(" | ").collect();
            (quiet(&cells[0][2..]), cells[5])
        })
        .collect()
}

/// What of `rules` a `Kit` misses, and how many colors were checked.
fn misses(kit: &Kit) -> (Vec<String>, usize) {
    let base = kit.c.bg_base;
    let mut out = Vec::new();
    let mut checked = 0;
    let mut check = |name: &str, color: Color, below: Color, least: f32| {
        checked += 1;
        let ratio = contrast(over(color, below), below);
        if ratio < least {
            out.push(format!("{name} {ratio:.2} < {least}"));
        }
    };
    for (group, written) in groups(kit) {
        for (name, needs) in contract(group) {
            for color in field(&written, name) {
                let name = format!("{group}.{name}");
                if needs.contains("none needed") {
                    continue;
                }
                if needs.contains("`c.text_base` on it needs 4.5:1") {
                    let surface = over(color, base);
                    check(&name, kit.c.text_base, surface, TEXT);
                    continue;
                }
                let least = if needs.contains("needs 4.5:1") {
                    TEXT
                } else {
                    assert!(needs.contains("needs 3:1"), "{name}: {needs}");
                    MARK
                };
                let below = if let Some((_, on)) = needs.split_once(":1 on `") {
                    over(field(&written, on.split('`').next().unwrap())[0], base)
                } else {
                    match name.as_str() {
                        "StateRoles.on_success" => kit.c.success.icon,
                        "StateRoles.on_warning" => kit.c.warning.icon,
                        "StateRoles.on_danger" => kit.c.danger.icon,
                        "StateRoles.on_info" => kit.c.info.icon,
                        _ => base,
                    }
                };
                check(&name, color, below, least);
            }
        }
    }
    let c = &kit.c;
    check("submit_fg", c.submit_fg, c.bg_accent, TEXT);
    for (name, state) in [
        ("success", &c.success),
        ("warning", &c.warning),
        ("danger", &c.danger),
        ("info", &c.info),
    ] {
        check(name, state.fg, over(state.bg, base), TEXT);
    }
    (out, checked)
}

#[test]
fn cth011_every_theme_is_readable_also_with_more_contrast_and_the_design_layer() {
    let mut all = Vec::new();
    for theme in color_themes() {
        let layered = |kit: Kit| Design::derive(&kit).apply(kit);
        let kit = theme.kit();
        let more = kit.clone().increased_contrast();
        let variants = [
            ("plain", kit.clone()),
            ("more contrast", more.clone()),
            ("look", Design::look(kit.clone())),
            ("more contrast, look", Design::look(more.clone())),
            ("design", layered(kit)),
            ("more contrast, design", layered(more)),
        ];
        for (variant, kit) in variants {
            let (found, checked) = misses(&kit);
            // A contract that the test no longer understands must not pass.
            assert!(checked > 60, "{checked}");
            all.extend(
                found
                    .iter()
                    .map(|m| format!("{} ({variant}): {m}", theme.id())),
            );
        }
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}

fn surfaces(kit: &Kit) -> [Color; 3] {
    [kit.c.bg_base, kit.c.layer_01, kit.c.layer_02]
}

#[test]
fn cth010_and_cth012_a_color_that_is_readable_stays_as_it_is() {
    let mut kept = 0;
    for theme in color_themes() {
        let (id, colors, kit) = (theme.id(), theme.colors(), theme.kit());
        assert_eq!(format!("{:?}", kit.c), format!("{:?}", theme.kit().c));
        assert_eq!(
            kit.dark,
            theme.appearance() == ThemeAppearance::Dark,
            "{id}"
        );
        assert_eq!(kit.c.bg_base, colors.background, "{id}");
        assert_eq!(kit.c.text_base, colors.text, "{id}");
        let uses = [
            (colors.quiet, kit.c.text_muted, TEXT),
            (colors.accent, kit.c.text_accent, TEXT),
            (colors.accent, kit.c.bg_accent, MARK),
            (colors.accent, kit.c.border_focus, MARK),
            (colors.green, kit.c.success.icon, MARK),
            (colors.yellow, kit.c.warning.icon, MARK),
            (colors.red, kit.c.danger.icon, MARK),
            (colors.cyan, kit.c.info.icon, MARK),
        ];
        for (color, held, least) in uses {
            let reaches = surfaces(&kit).iter().all(|s| contrast(color, *s) >= least);
            assert_eq!(held == color, reaches, "{id}: {}", hex(color));
            assert_eq!(held, legible_on_all(color, &surfaces(&kit), least), "{id}");
            kept += usize::from(reaches);
        }
    }
    assert!(kept > 400, "{kept} of 600 colors stay");
    let theme = color_theme("tokyo-night").unwrap();
    let kit = theme.kit();
    let chart = kit.ext::<ChartTokens>();
    assert_eq!(chart.series[0], theme.colors().accent);
}

#[test]
fn cth022_cards_stand_out_from_the_window_which_stays_readable() {
    for theme in color_themes() {
        let (id, kit) = (theme.id(), theme.kit());
        let c = &kit.c;
        let [window, card] = [c.page, c.bg_base].map(|color| color.to_oklab()[0]);
        assert!(window < card || card == 0.0, "{id}: {window} below {card}");
        for (color, least) in [
            (c.text_base, TEXT),
            (c.text_muted, TEXT),
            (c.text_accent, TEXT),
            (c.icon_accent, MARK),
            (c.border_focus, MARK),
        ] {
            let ratio = contrast(color, c.page);
            assert!(ratio >= least, "{id}: {} has {ratio}", hex(color));
        }
    }
}

fn distance(a: Color, b: Color) -> f32 {
    let (a, b) = (a.to_oklab(), b.to_oklab());
    100.0 * (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

#[test]
fn cth013_and_cth014_five_series_can_be_told_apart() {
    for theme in color_themes() {
        let kit = theme.kit();
        let chart = kit.ext::<ChartTokens>();
        for (i, one) in chart.series.iter().enumerate() {
            for surface in surfaces(&kit) {
                assert!(contrast(*one, surface) >= MARK, "{} {i}", theme.id());
            }
            for (j, two) in chart.series.iter().enumerate().skip(i + 1) {
                let apart = distance(*one, *two);
                assert!(apart >= 7.0, "{} {i} {j}: {apart}", theme.id());
            }
        }
        let derived = ChartTokens {
            series: chart.series,
            ..ChartTokens::derive(&kit)
        };
        assert_eq!(*chart, derived, "{}", theme.id());
    }
}

#[test]
fn cth015_a_theme_sets_colors_only() {
    for theme in color_themes() {
        let (kit, neutral) = (theme.kit(), Kit::neutral(theme.kit().dark));
        let sizes = |k: &Kit| format!("{:?} {:?} {:?} {:?}", k.ty, k.radius, k.motion, k.metrics);
        assert_eq!(sizes(&kit), sizes(&neutral), "{}", theme.id());
        let (have, want) = (kit.ext::<Design>(), Design::derive(&neutral));
        assert_eq!(have.space, want.space);
        assert_eq!(have.text, want.text);
        assert_eq!(have.shape, want.shape);
        assert_eq!(have.size, want.size);
        assert_eq!(have.motion, want.motion);
        assert_eq!(have.icon, want.icon);
        assert_eq!(have.density, want.density);
    }
}

#[test]
fn cth020_and_cth021_the_notice_names_every_family() {
    let own = NOTICE
        .split_once("## Themes made for aibox")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    for family in entries("family") {
        let name = family["name"];
        if family["source"].is_empty() {
            assert!(
                own.lines()
                    .any(|l| l.trim_end_matches('.').split(", ").any(|n| n == name)),
                "{name}"
            );
            continue;
        }
        let row = NOTICE
            .lines()
            .find(|line| line.starts_with(&format!("| {name} | ")))
            .unwrap_or_else(|| panic!("{name} has no entry"));
        for source in family["source"].split("; ") {
            assert!(row.contains(&format!("<https://github.com/{source}>")));
        }
        let end = format!("| {} | {} |", family["copyright"], family["license"]);
        assert!(row.ends_with(&end), "{row}");
        let has_text = NOTICE
            .lines()
            .filter_map(|line| line.strip_prefix("### "))
            .any(|names| names.split(", ").any(|n| n == name));
        assert!(has_text, "{name} has no license text");
    }
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn write(folder: &Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

struct App {
    story: Story,
    kit: Kit,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    (app.story.build)(&app.kit)
}

/// The picture as RGBA bytes.
fn picture(story: Story, kit: &Kit) -> Vec<u8> {
    let app = App {
        story,
        kit: kit.clone(),
    };
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(kit.dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
    let mut painter = CpuPainter::new(1);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        SIZE,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

/// Draws the specimens with these themes and gives the pictures that were seen before.
fn draw(themes: &[ColorTheme], folder: &Path) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut same = Vec::new();
    for theme in themes {
        let kit = theme.kit();
        for story in stories() {
            if !story.id.starts_with("tokens.") {
                continue;
            }
            let pixels = picture(story, &kit);
            let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels);
            let name = format!("{}-{}.png", theme.id(), story.id);
            write(folder, &name, &png.unwrap());
            if !seen.insert(pixels) {
                same.push(name);
            }
        }
    }
    same
}

// Drawing 450 pictures takes a while, so four threads share them.
#[allow(clippy::disallowed_methods)]
#[test]
fn cth018_every_specimen_is_drawn_with_every_theme() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/themes");
    let folder = folder.as_path();
    let same: Vec<_> = std::thread::scope(|scope| {
        let running: Vec<_> = color_themes()
            .chunks(color_themes().len().div_ceil(4))
            .map(|part| scope.spawn(move || draw(part, folder)))
            .collect();
        running
            .into_iter()
            .flat_map(|t| t.join().unwrap())
            .collect()
    });
    assert!(same.is_empty(), "drawn like another: {same:?}");
}
