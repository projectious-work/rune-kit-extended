//! `projectious-theme@v2`: the brand's values in the token groups of this library, read from the theme.

use std::path::{Path, PathBuf};

use rune_kit_extended::model::grid::RowSource;
use rune_kit_extended::rune::{Color, col, el::Shadow};
use rune_kit_extended::rune_kit::{DialogMetrics, Kit, KitEnv, KitExt, MenuMetrics, PopupBackdrop};
use rune_kit_extended::view::stories::stories;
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
    MapTokens, PatternTokens, PeopleTokens, PlanningTokens, TypeStyle, ViewerTokens,
};

use crate::colors::{contrast, luminance, near};
use crate::common::{keyed, show};
use crate::design_use::{rows, table};
use crate::support::{node, settle};

const CHOICES: [AppearanceChoice; 3] = [
    AppearanceChoice::Light,
    AppearanceChoice::NavyDark,
    AppearanceChoice::DeepDark,
];

/// One appearance in one environment: what the theme gives, and what this library makes of it.
struct Case {
    name: String,
    choice: AppearanceChoice,
    values: BrandValues,
    own: Kit,
    kit: Kit,
}

/// Each appearance without and with increased contrast, and with a larger text.
fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    for choice in CHOICES {
        let appearance = choice.resolve(false);
        let env = KitEnv::new(appearance.is_dark());
        for env in [env, env.increased_contrast(true), env.text_scale(1.5)] {
            out.push(Case {
                name: format!("{appearance:?}, {env:?}"),
                choice,
                values: BrandValues::of(appearance),
                own: ThemeOptions::new().with_appearance(choice).kit(&env),
                kit: kit(choice, &env),
            });
        }
    }
    out
}

/// The `Kit` of the theme with its surfaces put where the components of this library draw.
fn surfaced(own: &Kit) -> Kit {
    let mut kit = own.clone();
    kit.c.bg_base = own.c.layer_01;
    kit.c.bg_deep = own.c.layer_01;
    kit.c.layer_01 = own.c.layer_02;
    kit.c.layer_02 = own.c.layer_03;
    kit
}

/// The `Kit` with its boxes written out, so that none and the measures of Rune are the same.
fn boxes(kit: &Kit, own: &Kit) -> (MenuMetrics, DialogMetrics, PopupBackdrop) {
    let m = &kit.metrics;
    (
        m.menu.unwrap_or_else(|| MenuMetrics::kit(own)),
        m.dialog.unwrap_or_else(|| DialogMetrics::kit(own)),
        m.popup_backdrop.unwrap_or(PopupBackdrop::NONE),
    )
}

/// `PTH-005`: menus, dialogs and popups stay on the surface of cards, and keep everything else.
#[test]
fn pth005_boxes_keep_the_surface_of_cards() {
    for case in cases() {
        let card = Some(case.own.c.layer_01);
        let mut expected = boxes(&case.own, &case.own);
        expected.0.fill = expected.0.fill.or(card);
        expected.1.fill = expected.1.fill.or(card);
        expected.2.fill = expected.2.fill.or(card);
        assert_eq!(boxes(&case.kit, &case.own), expected, "{}", case.name);
    }
}

/// `PTH-005`, `PTH-008`, J1.2: the surfaces, the five assigned groups, and nothing else changed or attached.
#[test]
fn pth005_the_kit_is_that_of_the_theme_with_its_surfaces() {
    for case in cases() {
        let (kit, own, name) = (&case.kit, &case.own, &case.name);
        for (found, expected) in [
            (kit.c.bg_base, own.c.layer_01),
            (kit.c.bg_deep, own.c.layer_01),
            (kit.c.layer_01, own.c.layer_02),
            (kit.c.layer_02, own.c.layer_03),
            (kit.c.page, own.c.page),
        ] {
            assert!(near(found, expected), "{name}");
        }
        // The fields of the Kit in words. The number of the attached groups is one of them.
        let expected = surfaced(own)
            .with_ext(0_u8)
            .with_ext(0_u16)
            .with_ext(0_u32)
            .with_ext(0_u64)
            .with_ext(0_i8);
        // The boxes have a test of their own.
        let mut found = kit.clone();
        found.metrics.menu = own.metrics.menu;
        found.metrics.dialog = own.metrics.dialog;
        found.metrics.popup_backdrop = own.metrics.popup_backdrop;
        assert_eq!(format!("{found:?}"), format!("{expected:?}"), "{name}");
    }
}

/// `PTH-008`, J3.3: the assigned groups are attached and the derived ones are not.
#[test]
fn pth008_each_group_is_assigned_or_derived() {
    for case in cases() {
        let kit = &case.kit;
        macro_rules! attached {
            ($wanted:expr, $($group:ident),*) => {$(
                let found = kit.ext_override::<$group>().is_some();
                assert_eq!(found, $wanted, "{} in {}", stringify!($group), case.name);
            )*};
        }
        attached!(
            true,
            Design,
            ChartTokens,
            PlanningTokens,
            GridTokens,
            GridFormatTokens
        );
        attached!(
            false,
            PatternTokens,
            DocumentTokens,
            GraphTokens,
            ViewerTokens,
            CodeTokens,
            EditorTokens,
            MapTokens,
            ChessTokens,
            ChemistryTokens,
            CanvasTokens,
            PeopleTokens
        );
    }
}

/// `PTH-017`, J1.2: cards stand on the page, and in Light no band is lighter than its card.
#[test]
fn pth017_the_order_of_the_surfaces() {
    let env = KitEnv::new(false);
    for env in [env, env.increased_contrast(true)] {
        let c = kit(AppearanceChoice::Light, &env).c;
        let card = luminance(c.bg_base);
        assert!(luminance(c.layer_01) <= card && luminance(c.layer_02) <= card);
    }
    for case in cases() {
        let grid = case.kit.ext::<GridTokens>();
        let c = &case.kit.c;
        assert!(near(grid.header_bg, c.layer_01) && near(grid.total_bg, c.layer_01));
        assert!(near(case.kit.ext::<ChartTokens>().background, c.bg_base));
    }
}

fn text(found: TypeStyle, style: TextStyle, family: FontPurpose, scale: f32, name: &str) {
    let size = style.size * scale;
    assert!(
        (found.size - size).abs() < 0.01,
        "{name}: {} is not {size}",
        found.size
    );
    assert_eq!(found.weight, style.weight, "{name}");
    let height = size * style.line_height;
    assert!(
        (found.line_height - height).abs() < 0.02,
        "{name}: {}",
        found.line_height
    );
    assert_eq!(found.letter_spacing, 0.0, "{name}");
    assert!(found.family == family, "{name}");
}

/// `PTH-006`, `PTH-009`, J1.2: distances, texts, widths and motion of the brand.
#[test]
fn pth006_the_layer_has_the_values_of_the_brand() {
    for case in cases() {
        let (values, name) = (&case.values, case.name.as_str());
        let design = case.kit.ext::<Design>();
        let derived = Design::derive(&surfaced(&case.own));
        let s = &design.space;
        let steps = values.spacing;
        assert_eq!(
            [s.s1, s.s2, s.s3, s.s4, s.s5, s.s6, s.s7, s.s8, s.s9],
            steps,
            "{name}"
        );
        let purposes = [s.control, s.related, s.panel, s.group, s.page, s.section];
        assert_eq!(
            purposes,
            [steps[0], steps[1], steps[3], steps[3], steps[4], steps[4]],
            "{name}"
        );
        assert_eq!(s.hairline, derived.space.hairline);
        assert!(design.density == Density::Regular);
        let (t, v, scale) = (&design.text, &values.text, case.kit.text_scale());
        for (found, style) in [
            (t.display, v.display),
            (t.h1, v.h1),
            (t.h2, v.h2),
            (t.h3, v.h3),
            (t.h4, v.h4),
            (t.h5, v.h5),
        ] {
            text(found, style, FontPurpose::Heading, scale, name);
        }
        for (found, style) in [
            (t.body_large, v.body_large),
            (t.body, v.body),
            (t.caption, v.caption),
            (t.overline, v.overline),
        ] {
            text(found, style, FontPurpose::Body, scale, name);
        }
        text(t.code, v.code, FontPurpose::Code, scale, name);
        let (b, w) = (&design.breakpoint, &values.breakpoints);
        assert_eq!(
            [b.small, b.medium, b.large, b.wide],
            [w.small, w.medium, w.large, w.extra_large]
        );
        let (m, v) = (&design.motion, &values.motion);
        assert_eq!(
            [m.micro, m.standard, m.expand, m.page],
            [v.micro, v.standard, v.expand, v.page]
        );
        assert_eq!(format!("{:?}", m.enter), format!("{:?}", v.ease_out));
        assert_eq!(format!("{:?}", m.leave), format!("{:?}", v.ease_in));
        for (found, expected) in [
            (
                format!("{:?}", design.shape),
                format!("{:?}", derived.shape),
            ),
            (format!("{:?}", design.size), format!("{:?}", derived.size)),
            (
                format!("{:?}", design.state),
                format!("{:?}", derived.state),
            ),
            (
                format!("{:?}", design.scrim),
                format!("{:?}", derived.scrim),
            ),
            (format!("{:?}", design.icon), format!("{:?}", derived.icon)),
            (
                format!("{:?}", t.families),
                format!("{:?}", derived.text.families),
            ),
        ] {
            assert_eq!(found, expected, "{name}");
        }
    }
}

fn same(a: &[Shadow], b: &[Shadow]) -> bool {
    let sizes = |s: &Shadow| ([s.x, s.y, s.blur, s.spread], s.inset);
    let one = |(a, b): (&Shadow, &Shadow)| sizes(a) == sizes(b) && near(a.color, b.color);
    a.len() == b.len() && a.iter().zip(b).all(one)
}

/// `PTH-006`, `PTH-009`: the surface, the light edge and the shadow of each level; shadows are those of the `Kit`.
#[test]
fn pth006_the_levels_of_the_brand() {
    for case in cases() {
        let levels = &case.values.levels;
        let design = case.kit.ext::<Design>();
        let shadows = &case.own.elevation;
        let none = Vec::new();
        for (i, (level, edge, shadow)) in [
            (levels.page, 0.0, &none),
            (levels.card, levels.card.light_edge, &shadows.raised),
            (
                levels.floating,
                levels.floating.light_edge,
                &shadows.floating,
            ),
            (levels.dialog, levels.dialog.light_edge, &shadows.overlay),
        ]
        .into_iter()
        .enumerate()
        {
            let found = &design.level[i];
            assert!(
                near(found.surface, level.surface),
                "{}, level {i}",
                case.name
            );
            let mut rim = Vec::new();
            if edge > 0.0 {
                let color = case.own.c.white.alpha(edge);
                rim.push(Shadow {
                    x: 0.0,
                    y: 1.0,
                    blur: 0.0,
                    spread: 0.0,
                    color,
                    inset: true,
                });
            }
            assert!(
                same(&found.rim, &rim),
                "{}, level {i}: {:?}",
                case.name,
                found.rim
            );
            assert!(
                same(&found.shadow, shadow),
                "{}, level {i}: {:?}",
                case.name,
                found.shadow
            );
        }
    }
}

/// `PTH-007`, `PTH-009`, J1.2, J2.1: the colors of charts; the series stay with increased contrast.
#[test]
fn pth007_charts_have_the_colors_of_the_brand() {
    for case in cases() {
        let (values, derived) = (&case.values, ChartTokens::derive(&surfaced(&case.own)));
        let [first, second, ..] = values.charts.series;
        let expected = ChartTokens {
            series: values.charts.series,
            selection: first,
            gain: values.charts.gain,
            loss: values.charts.loss,
            sequential_low: values.scales.midnight[2],
            sequential_high: values.scales.midnight[10],
            diverging_low: second,
            diverging_high: first,
            ..derived
        };
        let found = case.kit.ext::<ChartTokens>();
        assert!(
            *found == expected,
            "{}: {found:?} is not {expected:?}",
            case.name
        );
    }
}

/// `PTH-016`, `PTH-009`, J1.2: bars in the first series color, and days off that are not lighter than others in Light.
#[test]
fn pth016_plans_have_the_colors_of_the_brand() {
    for case in cases() {
        let derived = PlanningTokens::derive(&surfaced(&case.own));
        let light = case.choice == AppearanceChoice::Light;
        let expected = PlanningTokens {
            task: case.values.charts.series[0],
            non_working: if light {
                derived.non_working
            } else {
                case.own.c.page
            },
            ..derived
        };
        let found = case.kit.ext::<PlanningTokens>();
        assert!(
            *found == expected,
            "{}: {found:?} is not {expected:?}",
            case.name
        );
        if light {
            assert!(
                luminance(found.non_working) <= luminance(found.working),
                "{}",
                case.name
            );
        }
    }
}

/// `PTH-018`, `PTH-009`: a selection and the bars of values in the first series color, as strong as in the neutral look.
#[test]
fn pth018_tables_have_the_colors_of_the_brand() {
    for case in cases() {
        let (base, first) = (surfaced(&case.own), case.values.charts.series[0]);
        let derived = GridTokens::derive(&base);
        let expected = GridTokens {
            selection: first.alpha(derived.selection.a),
            ..derived
        };
        let found = case.kit.ext::<GridTokens>();
        assert!(
            *found == expected,
            "{}: {found:?} is not {expected:?}",
            case.name
        );
        let derived = GridFormatTokens::derive(&base);
        let expected = GridFormatTokens {
            scale: first.alpha(derived.scale.a),
            bar: first.alpha(derived.bar.a),
            block: first.alpha(derived.block.a),
            block_fill: first.alpha(derived.block_fill.a),
            ..derived
        };
        let found = case.kit.ext::<GridFormatTokens>();
        assert!(
            *found == expected,
            "{}: {found:?} is not {expected:?}",
            case.name
        );
    }
}

/// `PTH-010`, J1.2: the theme of a window gives the same `Kit`, also where the choice follows the system.
#[test]
fn pth010_the_theme_gives_the_same_kit() {
    for &choice in AppearanceChoice::all() {
        let theme = kit_theme(choice);
        for dark in [false, true] {
            let env = KitEnv::new(dark);
            for env in [env, env.increased_contrast(true), env.text_scale(1.5)] {
                let (found, expected) = (theme.kit(&env), kit(choice, &env));
                let name = format!("{choice:?}, {env:?}");
                assert_eq!(format!("{found:?}"), format!("{expected:?}"), "{name}");
                let all = |kit: &Kit| {
                    let charts = (kit.ext::<ChartTokens>(), kit.ext::<PlanningTokens>());
                    let grids = (kit.ext::<GridTokens>(), kit.ext::<GridFormatTokens>());
                    format!("{:?} {charts:?} {grids:?}", kit.ext::<Design>())
                };
                assert_eq!(all(&found), all(&expected), "{name}");
            }
        }
    }
    let env = KitEnv::new(true);
    let (system, navy) = (
        kit(AppearanceChoice::System, &env),
        kit(AppearanceChoice::NavyDark, &env),
    );
    assert_eq!(format!("{system:?}"), format!("{navy:?}"));
}

/// `PTH-001`, `PTH-011`, J1.2, J1.3: the host has the fonts and the choice, and a change keeps the selected row.
#[test]
fn pth011_the_host_changes_the_look_while_it_runs() {
    assert!(!FONTS.is_empty() && FONTS.iter().all(|font| !font.is_empty()));
    assert!(!FAMILIES.0.is_empty() && !FAMILIES.1.is_empty());
    assert_eq!(Appearance::all().len(), 3);
    let (neutral, brand) = (
        Kit::neutral(false),
        kit(AppearanceChoice::Light, &KitEnv::new(false)),
    );
    let mut rt = table(neutral.clone());
    let id = rt.state.rows.id(2).clone();
    rt.update(|s, _| {
        let _ = s.grid.select_row(&id);
    });
    settle(&mut rt);
    let before = rows(&rt);
    for look in [brand.clone(), neutral] {
        rt.update(|s, _| s.kit = look);
        settle(&mut rt);
        assert_eq!(rt.state.grid.selection(), std::slice::from_ref(&id));
    }
    assert_eq!(rows(&rt), before, "nothing of the brand stays");
    let again = kit(AppearanceChoice::Light, &KitEnv::new(false));
    assert_eq!(format!("{again:?}"), format!("{brand:?}"));
}

/// The colors of a name in `fixtures/contrast.toml`.
fn named(kit: &Kit, name: &str) -> Vec<Color> {
    let (group, field) = name.split_once('.').unwrap_or(("", name));
    macro_rules! field {
        ($tokens:expr, $($name:ident),*) => {{
            let tokens = $tokens;
            match field {
                $(stringify!($name) => vec![tokens.$name],)*
                _ => panic!("no field {name}"),
            }
        }};
    }
    match group {
        "" => vec![match field {
            "page" => kit.c.page,
            "card" => kit.c.bg_base,
            "surface" => kit.c.layer_01,
            _ => panic!("no surface {name}"),
        }],
        "c" => field!(&kit.c, text_base, text_muted),
        "PatternTokens" => field!(
            kit.ext::<PatternTokens>(),
            section_label,
            step_done,
            step_current,
            step_upcoming,
            step_error
        ),
        "GridTokens" => field!(
            kit.ext::<GridTokens>(),
            header_text,
            focus,
            pending,
            error,
            pinned_edge,
            header_bg,
            total_bg
        ),
        "ChartTokens" if field == "series" => kit.ext::<ChartTokens>().series.to_vec(),
        "ChartTokens" => field!(
            kit.ext::<ChartTokens>(),
            label,
            axis,
            sequential_high,
            gain,
            loss,
            crosshair,
            selection,
            background
        ),
        "PlanningTokens" => field!(
            kit.ext::<PlanningTokens>(),
            label,
            summary,
            milestone,
            baseline,
            dependency,
            today,
            task,
            open,
            working,
            non_working
        ),
        "DocumentTokens" => field!(
            kit.ext::<DocumentTokens>(),
            outline_text,
            outline_current,
            embed_error,
            outline_marker,
            search_current,
            search_match
        ),
        "GraphTokens" => field!(
            kit.ext::<GraphTokens>(),
            edge_label,
            node_border,
            edge,
            highlight,
            error,
            node_bg,
            group_bg
        ),
        "ViewerTokens" => field!(
            kit.ext::<ViewerTokens>(),
            data_name,
            data_text,
            data_number,
            data_word,
            search_current,
            folder,
            search_match,
            paper,
            paper_text
        ),
        "Design" => {
            let names = ["level.page", "level.card", "level.floating", "level.dialog"];
            let i = names.iter().position(|n| *n == field).expect("a level");
            vec![kit.ext::<Design>().level[i].surface]
        }
        _ => panic!("no group {name}"),
    }
}

/// The pairs of `fixtures/contrast.toml`: fields, backgrounds and the minimum.
const PAIRS: [(&str, &str, f32); 11] = [
    (
        "PatternTokens.section_label GridTokens.header_text ChartTokens.label PlanningTokens.label DocumentTokens.outline_text DocumentTokens.outline_current DocumentTokens.embed_error GraphTokens.edge_label",
        "page card surface",
        4.5,
    ),
    (
        "PatternTokens.step_done PatternTokens.step_current PatternTokens.step_upcoming PatternTokens.step_error GridTokens.focus GridTokens.pending GridTokens.error GridTokens.pinned_edge ChartTokens.axis PlanningTokens.summary PlanningTokens.milestone PlanningTokens.baseline PlanningTokens.dependency PlanningTokens.today DocumentTokens.outline_marker DocumentTokens.search_current GraphTokens.node_border GraphTokens.edge GraphTokens.highlight GraphTokens.error",
        "page card surface",
        3.0,
    ),
    (
        "ChartTokens.series ChartTokens.sequential_high ChartTokens.gain ChartTokens.loss ChartTokens.crosshair ChartTokens.selection PlanningTokens.task",
        "page card",
        3.0,
    ),
    (
        "c.text_base",
        "GridTokens.header_bg GridTokens.total_bg ChartTokens.background PlanningTokens.working PlanningTokens.non_working DocumentTokens.search_match GraphTokens.node_bg GraphTokens.group_bg Design.level.page Design.level.card Design.level.floating Design.level.dialog",
        4.5,
    ),
    (
        "c.text_muted",
        "page card surface Design.level.floating Design.level.dialog",
        4.5,
    ),
    ("PlanningTokens.open", "PlanningTokens.task", 3.0),
    (
        "PlanningTokens.task PlanningTokens.summary PlanningTokens.milestone PlanningTokens.baseline PlanningTokens.dependency PlanningTokens.today",
        "PlanningTokens.non_working",
        3.0,
    ),
    (
        "ViewerTokens.data_name ViewerTokens.data_text ViewerTokens.data_number ViewerTokens.data_word",
        "page card surface",
        4.5,
    ),
    (
        "ViewerTokens.search_current ViewerTokens.folder",
        "page card surface",
        3.0,
    ),
    ("c.text_base", "ViewerTokens.search_match", 4.5),
    ("ViewerTokens.paper_text", "ViewerTokens.paper", 4.5),
];

/// The entries of `deviation`: a pair, the appearance and the ratio that it has at least.
const DEVIATIONS: [(&str, &str, AppearanceChoice, f32); 3] = [
    (
        "c.text_muted",
        "Design.level.floating",
        AppearanceChoice::NavyDark,
        4.43,
    ),
    (
        "c.text_muted",
        "Design.level.dialog",
        AppearanceChoice::NavyDark,
        3.71,
    ),
    (
        "c.text_muted",
        "Design.level.dialog",
        AppearanceChoice::DeepDark,
        3.71,
    ),
];

/// `PTH-012`, J2.2: each pair reaches its minimum in each appearance, except the three known ones.
#[test]
fn pth012_every_pair_reaches_its_contrast() {
    let mut missed = Vec::new();
    for case in cases() {
        let kit = &case.kit;
        for (fields, grounds, minimum) in PAIRS {
            for (field, ground) in fields
                .split(' ')
                .flat_map(|f| grounds.split(' ').map(move |g| (f, g)))
            {
                let known = DEVIATIONS
                    .iter()
                    .find(|d| (d.0, d.1, d.2) == (field, ground, case.choice));
                let least = known.map_or(minimum, |d| d.3);
                let on = named(kit, ground)[0];
                for color in named(kit, field) {
                    let found = contrast(color, on, kit.c.bg_base);
                    // The ratios of the contract are rounded to two digits.
                    if found < least - 0.005 {
                        missed.push(format!("{}: {field} on {ground}: {found}", case.name));
                    }
                }
            }
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

/// `PTH-014`, J3.2: every story is drawn in each appearance; the specimen of the charts has the colors of the brand.
#[test]
fn pth014_every_story_in_each_appearance() {
    for choice in CHOICES {
        let appearance = choice.resolve(false);
        let look = kit(choice, &KitEnv::new(appearance.is_dark()));
        for story in stories() {
            let build = story.build;
            let mut rt = show(look.clone(), (900.0, 1200.0), move |kit| {
                col().w_full().h_full().child(build(kit))
            });
            settle(&mut rt);
            for (role, name) in story.expected {
                let _ = node(&mut rt, role, name);
            }
            if story.id == "tokens.chart.default" {
                for (i, color) in BrandValues::of(appearance).charts.series.iter().enumerate() {
                    let swatch = keyed(&rt, &format!("{}/series/swatch-{i}", story.id));
                    assert!(near(swatch.fill, *color), "{appearance:?}, series {i}");
                }
            }
        }
    }
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The files below a folder with one of these endings, without some folders.
#[allow(clippy::disallowed_methods)]
fn files(folder: &Path, endings: &[&str], without: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let (path, name) = (
            entry.path(),
            entry.file_name().to_string_lossy().into_owned(),
        );
        if path.is_dir() && !path.is_symlink() {
            if !without.contains(&name.as_str()) {
                out.extend(files(&path, endings, without));
            }
        } else if endings.iter().any(|e| name.ends_with(e)) {
            out.push(path);
        }
    }
    out
}

/// `PTH-004`, `PTH-013`, J3.1: the module writes down no color and no measure. It takes 0 and 1 for the shape of a rim.
#[test]
#[allow(clippy::disallowed_methods)]
fn pth004_the_module_holds_no_value_of_the_brand() {
    let view = root().join("src/view");
    let mut all = files(&view.join("theme_projectious"), &[".rs"], &[]);
    all.extend(Some(view.join("theme_projectious.rs")).filter(|p| p.is_file()));
    assert!(!all.is_empty(), "the module `view::theme_projectious`");
    for path in all {
        let text = std::fs::read_to_string(&path).unwrap();
        let code = text.split("#[cfg(test)]").next().unwrap();
        for (i, line) in code.lines().enumerate() {
            let line = line.split("//").next().unwrap();
            let at = format!("{}:{}: {line}", path.display(), i + 1);
            for literal in ["0x", "srgb(", "srgb_u8(", "from_oklab(", "hex("] {
                assert!(!line.contains(literal), "{at}");
            }
            let words = line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_'));
            for word in words.filter(|w| w.starts_with(|c: char| c.is_ascii_digit())) {
                let number = word.trim_end_matches("f32").trim_end_matches('_');
                // Whole numbers without a point are places in a list of the theme.
                let fine = !number.contains('.') || ["0.0", "1.0", "0.", "1."].contains(&number);
                assert!(fine, "{at}");
            }
        }
    }
}

/// `PTH-015`, J1.1, J1.3: a page of the documentation shows the feature, the fonts and the change of the look.
#[test]
#[allow(clippy::disallowed_methods)]
fn pth015_the_documentation_shows_the_theme() {
    let without = [
        "specs",
        "dev-notes",
        "node_modules",
        "public",
        "themes",
        "target",
        "ideas",
    ];
    let mut pages = files(&root().join("docs"), &[".md", ".mdx"], &without);
    pages.extend(files(&root().join("docs-site"), &[".md", ".mdx"], &without));
    pages.push(root().join("README.md"));
    let shown = pages.iter().any(|page| {
        let text = std::fs::read_to_string(page).unwrap();
        let look = text.contains("theme_projectious::kit") || text.contains("kit_theme(");
        let all = ["theme-projectious", "FONTS", "FAMILIES"]
            .iter()
            .all(|w| text.contains(w));
        look && all && text.to_lowercase().contains("neutral")
    });
    assert!(
        shown,
        "no page shows the feature, the fonts, the families and the choice"
    );
}

/// `PTH-008`: every token group that the library has is in one of the two lists, so a new one needs a decision.
#[test]
#[allow(clippy::disallowed_methods)]
fn pth008_no_token_group_is_forgotten() {
    // `groups.assigned` but for `Design`, then `groups.derived`.
    let known = [
        "ChartTokens",
        "PlanningTokens",
        "GridTokens",
        "GridFormatTokens",
        "PatternTokens",
        "DocumentTokens",
        "GraphTokens",
        "ViewerTokens",
        "CodeTokens",
        "EditorTokens",
        "MapTokens",
        "ChessTokens",
        "ChemistryTokens",
        "CanvasTokens",
        "PeopleTokens",
    ];
    let view = root().join("src/view");
    let mut all = files(&view.join("tokens"), &[".rs"], &[]);
    all.extend(Some(view.join("tokens.rs")).filter(|p| p.is_file()));
    let mut found = Vec::new();
    for path in all {
        let text = std::fs::read_to_string(&path).unwrap();
        for line in text.lines().filter_map(|l| l.strip_prefix("pub struct ")) {
            let name = line.split(|c: char| !c.is_ascii_alphanumeric()).next();
            found.extend(name.filter(|n| n.ends_with("Tokens")).map(str::to_owned));
        }
    }
    for name in known {
        assert!(found.iter().any(|f| f == name), "{name} is not there");
    }
    found.retain(|f| !known.contains(&f.as_str()));
    assert!(found.is_empty(), "without a decision: {found:?}");
}
