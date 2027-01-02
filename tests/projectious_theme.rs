//! The projectious.work theme with the values of this library (`projectious-theme@v3`). Expected values
//! come from the theme. One test writes a picture of every story in each appearance to
//! `target/gallery/projectious/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
// The rule against file access protects the library; a test reads sources and writes its pictures.
#![allow(clippy::disallowed_methods)]
#![cfg(all(
    feature = "theme-projectious",
    feature = "stories",
    feature = "canvas",
    feature = "data-grid",
    feature = "charts-core",
    feature = "chemistry",
    feature = "planning",
    feature = "document-view",
    feature = "diagrams",
    feature = "editors",
    feature = "chess",
    feature = "maps",
    feature = "marks",
    feature = "viewers"
))]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune_kit_extended::rune::{Color, Cx, El, Env, Runtime, Shadow};
use rune_kit_extended::rune_kit::{Kit, KitEnv, KitExt as _, PopupBackdrop};
use rune_kit_extended::view::stories::{Story, stories};
use rune_kit_extended::view::theme_projectious::rune_theme_projectious::ThemeOptions;
use rune_kit_extended::view::theme_projectious::rune_theme_projectious::values::{
    BrandValues, TextStyle,
};
use rune_kit_extended::view::theme_projectious::{
    Appearance, AppearanceChoice, FAMILIES, FONTS, kit, kit_theme,
};
use rune_kit_extended::view::tokens::{
    CanvasTokens, ChartTokens, ChemistryTokens, ChessTokens, CodeTokens, Density, Design,
    DocumentTokens, EditorTokens, FontPurpose, GraphTokens, GridFormatTokens, GridTokens,
    MapTokens, MarkTokens, PatternTokens, PeopleTokens, PlanningTokens, TypeStyle, ViewerTokens,
};

const CATALOG: &str = include_str!("../docs/specs/projectious-theme/v3/interfaces.toml");
const CONTRAST: &str = include_str!("../docs/specs/projectious-theme/v3/fixtures/contrast.toml");
const SIZE: (u32, u32) = (420, 620);

const LOOKS: [(&str, AppearanceChoice, Appearance); 3] = [
    ("light", AppearanceChoice::Light, Appearance::Light),
    ("navy", AppearanceChoice::NavyDark, Appearance::NavyDark),
    ("deep", AppearanceChoice::DeepDark, Appearance::DeepDark),
];

/// Every environment that changes a `Kit`: dark, blending, contrast and touch.
fn environments() -> Vec<KitEnv> {
    (0..16_u8)
        .map(|bits| {
            KitEnv::new(bits & 1 != 0)
                .srgb_blend(bits & 2 != 0)
                .increased_contrast(bits & 4 != 0)
                .touch_controls(bits & 8 != 0)
        })
        .collect()
}

/// The `Kit` of the theme with the surfaces that the catalog assigns (`surfaces`).
fn surfaces(mut kit: Kit) -> Kit {
    let card = kit.c.layer_01;
    kit.c.bg_base = card;
    kit.c.bg_deep = card;
    kit.c.layer_01 = kit.c.layer_02;
    kit.c.layer_02 = kit.c.layer_03;
    kit.metrics.menu.as_mut().unwrap().fill.get_or_insert(card);
    let dialog = kit.metrics.dialog.as_mut().unwrap();
    dialog.fill.get_or_insert(card);
    let popup = kit
        .metrics
        .popup_backdrop
        .get_or_insert(PopupBackdrop::NONE);
    popup.fill.get_or_insert(card);
    kit
}

/// Calls `check` with the name, the appearance, the `Kit` here and the theme's own one, for every look
/// in every environment.
fn each(check: impl Fn(&str, Appearance, &Kit, &Kit)) {
    for (name, choice, appearance) in LOOKS {
        for env in environments() {
            let own = surfaces(ThemeOptions::new().with_appearance(choice).kit(&env));
            check(name, appearance, &kit(choice, &env), &own);
        }
    }
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The words in quotes of the line of `text` that begins with `key`.
fn words<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    let line = text.lines().find(|l| l.starts_with(key)).unwrap();
    let quoted = line.split('"').skip(1).step_by(2);
    quoted.collect()
}

#[test]
fn pth004_the_module_holds_no_value_of_its_own() {
    let source = include_str!("../src/view/theme_projectious.rs");
    let code: String = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    for name in ["Color::rgb", "Color::srgb", "Color::hex", "oklch"] {
        assert!(!code.contains(name), "{name}");
    }
    let numbers: BTreeSet<&str> = code
        .split(|c: char| !(c.is_alphanumeric() || c == '.' || c == '_'))
        .filter(|word| word.starts_with(|c: char| c.is_ascii_digit()) && word.contains('.'))
        .collect();
    // No letter spacing and no blur, and the light edge of one unit (`rim_shape`).
    assert_eq!(numbers, ["0.0", "1.0"].into());
}

#[test]
fn pth003_the_lock_file_holds_each_package_once() {
    let lock = include_str!("../Cargo.lock");
    for name in [
        "rune",
        "rune-kit",
        "rune-kit-extended",
        "rune-theme-projectious",
    ] {
        let line = format!("name = \"{name}\"");
        assert_eq!(lock.lines().filter(|l| *l == line).count(), 1, "{name}");
    }
}

#[test]
fn pth005_the_rest_of_the_kit_is_the_themes() {
    each(|name, _, have, own| {
        let design = have.ext_override::<Design>().unwrap().clone();
        let chart = have.ext_override::<ChartTokens>().unwrap().clone();
        let plan = have.ext_override::<PlanningTokens>().unwrap().clone();
        let grid = have.ext_override::<GridTokens>().unwrap().clone();
        let formats = *have.ext_override::<GridFormatTokens>().unwrap();
        // Debug shows every field, also those that this crate cannot read.
        let expected = own.clone().with_ext(chart).with_ext(plan).with_ext(design);
        let expected = expected.with_ext(grid).with_ext(formats);
        assert_eq!(format!("{have:?}"), format!("{expected:?}"), "{name}");
    });
}

fn style(v: TextStyle, family: FontPurpose) -> TypeStyle {
    TypeStyle {
        size: v.size,
        weight: v.weight,
        line_height: v.size * v.line_height,
        letter_spacing: 0.0,
        family,
    }
}

#[test]
fn pth006_distances_text_and_motion_are_the_brands() {
    each(|name, appearance, have, own| {
        let design = have.ext_override::<Design>().unwrap();
        let (brand, neutral) = (BrandValues::of(appearance), Design::derive(own));
        let s = design.space;
        let [s1, s2, s3, s4, s5, s6, s7, s8, s9] = brand.spacing;
        assert_eq!(
            [s.s1, s.s2, s.s3, s.s4, s.s5, s.s6, s.s7, s.s8, s.s9],
            [s1, s2, s3, s4, s5, s6, s7, s8, s9],
            "{name}"
        );
        assert_eq!(
            [
                s.control, s.related, s.panel, s.group, s.page, s.section, s.hairline
            ],
            [s1, s2, s4, s4, s5, s5, neutral.space.hairline],
            "{name}"
        );
        assert_eq!(design.density, Density::Regular);

        let (t, b) = (design.text, brand.text);
        use FontPurpose::{Body, Code, Heading};
        assert_eq!(t.display, style(b.display, Heading));
        for (have, want) in [
            (t.h1, b.h1),
            (t.h2, b.h2),
            (t.h3, b.h3),
            (t.h4, b.h4),
            (t.h5, b.h5),
        ] {
            assert_eq!(have, style(want, Heading), "{name}");
        }
        for (have, want) in [
            (t.body_large, b.body_large),
            (t.body, b.body),
            (t.caption, b.caption),
            (t.overline, b.overline),
        ] {
            assert_eq!(have, style(want, Body), "{name}");
        }
        assert_eq!(t.code, style(b.code, Code));
        assert_eq!(t.families, neutral.text.families);

        let (p, b_points) = (design.breakpoint, brand.breakpoints);
        assert_eq!(
            [p.small, p.medium, p.large, p.wide],
            [
                b_points.small,
                b_points.medium,
                b_points.large,
                b_points.extra_large
            ]
        );
        let (m, motion) = (design.motion, brand.motion);
        assert_eq!(
            [m.micro, m.standard, m.expand, m.page],
            [motion.micro, motion.standard, motion.expand, motion.page]
        );
        assert_eq!([m.enter, m.leave], [motion.ease_out, motion.ease_in]);
    });
}

/// Also `PTH-009`: the shadows are those of the `Kit` with increased contrast, the surfaces stay.
#[test]
fn pth006_the_levels_have_the_brands_surfaces_and_light_edges() {
    each(|name, appearance, have, own| {
        let levels = &have.ext_override::<Design>().unwrap().level;
        let brand = BrandValues::of(appearance).levels;
        let e = &own.elevation;
        for (level, want, shadow) in [
            (&levels[0], brand.page, &Vec::new()),
            (&levels[1], brand.card, &e.raised),
            (&levels[2], brand.floating, &e.floating),
            (&levels[3], brand.dialog, &e.overlay),
        ] {
            assert_eq!(level.surface, want.surface, "{name}");
            assert_eq!(&level.shadow, shadow, "{name}");
            let edge = Shadow {
                y: 1.0,
                color: own.c.white.alpha(want.light_edge),
                inset: true,
                ..Shadow::default()
            };
            let rim = if want.light_edge > 0.0 {
                vec![edge]
            } else {
                Vec::new()
            };
            assert_eq!(level.rim, rim, "{name}");
        }
        assert!(levels[0].rim.is_empty());
    });
}

#[test]
fn pth006_the_other_fields_of_design_are_derived() {
    each(|name, _, have, own| {
        let design = have.ext_override::<Design>().unwrap();
        let expected = Design {
            space: design.space,
            text: design.text,
            level: design.level.clone(),
            breakpoint: design.breakpoint,
            motion: design.motion,
            ..Design::derive(own)
        };
        assert_eq!(design, &expected, "{name}");
    });
}

#[test]
fn pth006_text_grows_with_the_text_size_of_the_system() {
    let sizes = |scale: f32| {
        let env = KitEnv::new(false).text_scale(scale);
        let kit = kit(AppearanceChoice::Light, &env);
        let text = kit.ext_override::<Design>().unwrap().text;
        (kit.text_scale(), text.body, text.h1, kit.ty.ui.size)
    };
    let (_, body, h1, ui) = sizes(1.0);
    let (scale, larger_body, larger_h1, larger_ui) = sizes(2.0);
    assert!(scale > 1.0 && larger_ui > ui);
    for (have, was) in [(larger_body, body), (larger_h1, h1)] {
        assert!((have.size - was.size * scale).abs() < 0.01);
        assert!((have.line_height - was.line_height * scale).abs() < 0.01);
    }
}

#[test]
fn pth007_and_pth016_charts_and_plans_have_the_assigned_colors() {
    each(|name, appearance, have, own| {
        let values = BrandValues::of(appearance);
        let (brand, steps) = (values.charts, values.scales.midnight);
        let chart = ChartTokens {
            series: brand.series,
            gain: brand.gain,
            loss: brand.loss,
            selection: brand.series[0],
            sequential_low: steps[2],
            sequential_high: steps[10],
            diverging_low: brand.series[1],
            diverging_high: brand.series[0],
            ..ChartTokens::derive(own)
        };
        assert_eq!(have.ext_override::<ChartTokens>(), Some(&chart), "{name}");
        // The neutral plan reads the chart colors of its `Kit`.
        let mut plan = PlanningTokens::derive(&own.clone().with_ext(chart));
        plan.task = brand.series[0];
        assert_ne!(plan.task, own.c.bg_accent);
        if appearance != Appearance::Light {
            plan.non_working = own.c.page;
        } else {
            assert!(luminance(plan.non_working) <= luminance(plan.working));
        }
        assert_eq!(have.ext_override::<PlanningTokens>(), Some(&plan), "{name}");
    });
}

#[test]
fn pth017_cards_stand_out_from_the_page_and_bands_from_the_cards() {
    each(|name, appearance, have, _| {
        let c = &have.c;
        assert_ne!(c.page, c.bg_base, "{name}");
        assert_ne!(c.bg_base, c.layer_01, "{name}");
        assert_eq!(c.bg_base, BrandValues::of(appearance).levels.card.surface);
        if appearance == Appearance::Light {
            let [card, band, second] = [c.bg_base, c.layer_01, c.layer_02].map(luminance);
            assert!(card > band && band > second, "{name}");
        }
    });
}

#[test]
fn pth018_selections_and_bars_of_tables_are_not_in_the_accent() {
    each(|name, appearance, have, _| {
        let mark = BrandValues::of(appearance).charts.series[0];
        let mut plain = have.clone();
        plain.c.bg_accent = mark;
        let (grid, formats) = (GridTokens::derive(&plain), GridFormatTokens::derive(&plain));
        assert_eq!(have.ext_override::<GridTokens>(), Some(&grid), "{name}");
        assert_eq!(
            have.ext_override::<GridFormatTokens>(),
            Some(&formats),
            "{name}"
        );
        assert_ne!(mark, have.c.bg_accent);
    });
}

/// The token groups of the crate, from its sources: every type of `view.tokens` that implements `KitExt`.
fn token_groups() -> BTreeSet<String> {
    let folder = root().join("src/view/tokens");
    let files = std::fs::read_dir(folder)
        .unwrap()
        .map(|f| f.unwrap().path());
    let mut out = BTreeSet::new();
    for file in files.filter(|p| p.extension().is_some_and(|e| e == "rs")) {
        for line in std::fs::read_to_string(file).unwrap().lines() {
            if let Some(name) = line.strip_prefix("impl KitExt for ") {
                out.insert(name.trim_end_matches([' ', '{']).to_owned());
            }
        }
    }
    out
}

#[test]
fn pth008_every_token_group_is_assigned_or_derived() {
    let assigned = words(CATALOG, "assigned = ");
    let derived = words(CATALOG, "derived = ");
    let decided: BTreeSet<String> = assigned
        .iter()
        .chain(&derived)
        .map(|s| s.to_string())
        .collect();
    assert_eq!(
        token_groups(),
        decided,
        "a new token group needs a decision in projectious-theme"
    );
    each(|name, _, have, _| {
        let attached: BTreeMap<&str, bool> = [
            ("Design", have.ext_override::<Design>().is_some()),
            ("ChartTokens", have.ext_override::<ChartTokens>().is_some()),
            (
                "PlanningTokens",
                have.ext_override::<PlanningTokens>().is_some(),
            ),
            ("GridTokens", have.ext_override::<GridTokens>().is_some()),
            (
                "GridFormatTokens",
                have.ext_override::<GridFormatTokens>().is_some(),
            ),
            (
                "PatternTokens",
                have.ext_override::<PatternTokens>().is_some(),
            ),
            (
                "DocumentTokens",
                have.ext_override::<DocumentTokens>().is_some(),
            ),
            ("GraphTokens", have.ext_override::<GraphTokens>().is_some()),
            ("CodeTokens", have.ext_override::<CodeTokens>().is_some()),
            (
                "EditorTokens",
                have.ext_override::<EditorTokens>().is_some(),
            ),
            ("ChessTokens", have.ext_override::<ChessTokens>().is_some()),
            (
                "ChemistryTokens",
                have.ext_override::<ChemistryTokens>().is_some(),
            ),
            ("MarkTokens", have.ext_override::<MarkTokens>().is_some()),
            ("MapTokens", have.ext_override::<MapTokens>().is_some()),
            (
                "PeopleTokens",
                have.ext_override::<PeopleTokens>().is_some(),
            ),
            (
                "CanvasTokens",
                have.ext_override::<CanvasTokens>().is_some(),
            ),
            (
                "ViewerTokens",
                have.ext_override::<ViewerTokens>().is_some(),
            ),
        ]
        .into();
        assert_eq!(attached.len(), decided.len());
        for (group, attached) in attached {
            assert_eq!(attached, assigned.contains(&group), "{name} {group}");
        }
    });
}

#[test]
fn pth009_increased_contrast_keeps_the_brand_and_strengthens_the_rest() {
    for (name, choice, _) in LOOKS {
        let env = KitEnv::new(false);
        let plain = kit(choice, &env);
        let strong = kit(choice, &env.increased_contrast(true));
        assert!(strong.is_increased_contrast());
        let [a, b] = [&plain, &strong].map(|k| k.ext::<Design>());
        assert_eq!((a.space, a.text), (b.space, b.text), "{name}");
        let [a, b] = [&plain, &strong].map(|k| k.ext::<ChartTokens>());
        assert_eq!(a.series, b.series, "{name}");
        assert_ne!(a.axis, b.axis, "{name}");
    }
}

#[test]
fn pth010_the_theme_gives_the_same_kit() {
    for &choice in AppearanceChoice::all() {
        let theme = kit_theme(choice);
        for env in environments() {
            assert_eq!(
                format!("{:?}", theme.kit(&env)),
                format!("{:?}", kit(choice, &env)),
                "{choice:?}"
            );
        }
    }
}

fn luminance(c: Color) -> f32 {
    0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
}

/// Contrast after WCAG 2 of two colors. A translucent one lies on `ground`, blended in encoded sRGB.
fn contrast(a: Color, b: Color, ground: Color) -> f32 {
    let encode = |v: f32| {
        if v <= 0.003_130_8 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        }
    };
    let decode = |v: f32| {
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let over = |top: Color, below: Color| {
        let mix = |t: f32, u: f32| decode(encode(t) * top.a + encode(u) * (1.0 - top.a));
        Color {
            r: mix(top.r, below.r),
            g: mix(top.g, below.g),
            b: mix(top.b, below.b),
            a: 1.0,
        }
    };
    let below = over(b, ground);
    let [x, y] = [luminance(over(a, below)), luminance(below)].map(|l| l + 0.05);
    x.max(y) / x.min(y)
}

/// The colors that a name of the fixture stands for.
fn named(kit: &Kit, name: &str) -> Vec<Color> {
    let (p, g) = (kit.ext::<PatternTokens>(), kit.ext::<GridTokens>());
    let (c, n) = (kit.ext::<ChartTokens>(), kit.ext::<PlanningTokens>());
    let (d, r) = (kit.ext::<DocumentTokens>(), kit.ext::<GraphTokens>());
    let v = kit.ext::<ViewerTokens>();
    let level = |i: usize| kit.ext::<Design>().level[i].surface;
    vec![match name {
        "page" => kit.c.page,
        "card" => kit.c.bg_base,
        "surface" => kit.c.layer_01,
        "c.text_base" => kit.c.text_base,
        "c.text_muted" => kit.c.text_muted,
        "PatternTokens.section_label" => p.section_label,
        "PatternTokens.step_done" => p.step_done,
        "PatternTokens.step_current" => p.step_current,
        "PatternTokens.step_upcoming" => p.step_upcoming,
        "PatternTokens.step_error" => p.step_error,
        "GridTokens.header_text" => g.header_text,
        "GridTokens.header_bg" => g.header_bg,
        "GridTokens.total_bg" => g.total_bg,
        "GridTokens.focus" => g.focus,
        "GridTokens.pending" => g.pending,
        "GridTokens.error" => g.error,
        "GridTokens.pinned_edge" => g.pinned_edge,
        "ChartTokens.label" => c.label,
        "ChartTokens.axis" => c.axis,
        "ChartTokens.series" => return c.series.to_vec(),
        "ChartTokens.sequential_high" => c.sequential_high,
        "ChartTokens.gain" => c.gain,
        "ChartTokens.loss" => c.loss,
        "ChartTokens.crosshair" => c.crosshair,
        "ChartTokens.selection" => c.selection,
        "ChartTokens.background" => c.background,
        "PlanningTokens.label" => n.label,
        "PlanningTokens.task" => n.task,
        "PlanningTokens.summary" => n.summary,
        "PlanningTokens.milestone" => n.milestone,
        "PlanningTokens.baseline" => n.baseline,
        "PlanningTokens.dependency" => n.dependency,
        "PlanningTokens.today" => n.today,
        "PlanningTokens.working" => n.working,
        "PlanningTokens.non_working" => n.non_working,
        "PlanningTokens.open" => n.open,
        "DocumentTokens.outline_text" => d.outline_text,
        "DocumentTokens.outline_current" => d.outline_current,
        "DocumentTokens.outline_marker" => d.outline_marker,
        "DocumentTokens.embed_error" => d.embed_error,
        "DocumentTokens.search_current" => d.search_current,
        "DocumentTokens.search_match" => d.search_match,
        "GraphTokens.edge_label" => r.edge_label,
        "GraphTokens.node_border" => r.node_border,
        "GraphTokens.edge" => r.edge,
        "GraphTokens.highlight" => r.highlight,
        "GraphTokens.error" => r.error,
        "GraphTokens.node_bg" => r.node_bg,
        "GraphTokens.group_bg" => r.group_bg,
        "ViewerTokens.data_name" => v.data_name,
        "ViewerTokens.data_text" => v.data_text,
        "ViewerTokens.data_number" => v.data_number,
        "ViewerTokens.data_word" => v.data_word,
        "ViewerTokens.search_current" => v.search_current,
        "ViewerTokens.search_match" => v.search_match,
        "ViewerTokens.folder" => v.folder,
        "ViewerTokens.paper" => v.paper,
        "ViewerTokens.paper_text" => v.paper_text,
        "Design.level.page" => level(0),
        "Design.level.card" => level(1),
        "Design.level.floating" => level(2),
        "Design.level.dialog" => level(3),
        other => panic!("unknown name {other}"),
    }]
}

/// Whether the catalog excuses this pair in this appearance.
fn excused(look: &str, field: &str, on: &str) -> bool {
    CATALOG.split("[[deviation]]").skip(1).any(|block| {
        words(block, "target = ") == [field]
            && words(block, "against = ") == [on]
            && words(block, "appearances = ").contains(&look)
    })
}

#[test]
fn pth012_the_pairs_reach_their_contrast() {
    let mut checked = 0;
    for (look, choice, _) in LOOKS {
        for strong in [false, true] {
            let env = KitEnv::new(false)
                .srgb_blend(true)
                .increased_contrast(strong);
            let kit = kit(choice, &env);
            for block in CONTRAST.split("[[pair]]").skip(1) {
                let minimum = block.lines().find_map(|l| l.strip_prefix("minimum = "));
                let minimum: f32 = minimum.unwrap().parse().unwrap();
                for field in words(block, "fields = ") {
                    for on in words(block, "on = ") {
                        for color in named(&kit, field) {
                            let ratio = contrast(color, named(&kit, on)[0], kit.c.bg_base);
                            assert!(
                                ratio >= minimum || excused(look, field, on),
                                "{look}, increased {strong}: {field} on {on} has {ratio}"
                            );
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 600, "{checked}");
}

struct App {
    story: Story,
    kit: Kit,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    (app.story.build)(&app.kit)
}

fn picture(story: Story, kit: &Kit) -> Vec<u8> {
    let app = App {
        story,
        kit: kit.clone(),
    };
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(kit.dark, 1.0));
    rt.set_srgb_blend(true);
    rt.update(|_, tx| {
        for font in FONTS {
            assert!(
                !tx.add_static_font(font).is_empty(),
                "a font of the theme loads"
            );
        }
        tx.set_font_families(FAMILIES.0, FAMILIES.1);
    });
    attach_text(&mut rt.text.atlas);
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let ground = rt.clear_color();
    let scene = Scene::new(&rt.instances, &rt.text.atlas, &rt.images, SIZE, ground)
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

#[test]
fn pth014_every_story_is_drawn_in_each_appearance() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/projectious");
    std::fs::create_dir_all(&folder).unwrap();
    let looks =
        LOOKS.map(|(name, choice, _)| (name, kit(choice, &KitEnv::new(false).srgb_blend(true))));
    for story in stories() {
        let mut seen = Vec::new();
        for (name, kit) in &looks {
            let pixels = picture(story, kit);
            assert!(!seen.contains(&pixels), "{} in {name}", story.id);
            let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels);
            std::fs::write(
                folder.join(format!("{name}-{}.png", story.id)),
                png.unwrap(),
            )
            .unwrap();
            seen.push(pixels);
        }
    }
}
