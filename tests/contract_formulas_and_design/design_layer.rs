//! `design-layer@v5`: the values of the layer, and what it does to a `Kit`.

use rune_kit_extended::rune::{Color, Easing, Family, Shadow};
use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::themes::{color_theme, color_themes};
use rune_kit_extended::view::tokens::{
    Breakpoint, ChartTokens, Density, Design, Families, FontPurpose, IconRoles, Level, MotionRoles,
    Scrim, ShapeRoles, Size, Space, StateRoles, TextRoles, TypeStyle, WidthClass,
};

use crate::colors::{contrast, luminance, near, over, ratio};

fn light() -> Kit {
    Kit::neutral(false)
}

fn both() -> [Kit; 2] {
    [Kit::neutral(false), Kit::neutral(true)]
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.001
}

/// Takes a layer apart. That this compiles shows that the groups have these fields and no others.
#[allow(clippy::type_complexity)]
fn groups(
    design: Design,
) -> (
    Space,
    TextRoles,
    ShapeRoles,
    [Level; 4],
    Size,
    Breakpoint,
    MotionRoles,
    StateRoles,
    Scrim,
    IconRoles,
    Density,
) {
    let Design {
        space,
        text,
        shape,
        level,
        size,
        breakpoint,
        motion,
        state,
        scrim,
        icon,
        density,
    } = design;
    (
        space, text, shape, level, size, breakpoint, motion, state, scrim, icon, density,
    )
}

/// `DSL-001`: the neutral distances.
#[test]
fn dsl001_neutral_space() {
    let Space {
        s1,
        s2,
        s3,
        s4,
        s5,
        s6,
        s7,
        s8,
        s9,
        hairline,
        control,
        related,
        group,
        section,
        panel,
        page,
    } = groups(Design::derive(&light())).0;
    let steps = [s1, s2, s3, s4, s5, s6, s7, s8, s9];
    assert_eq!(steps, [4.0, 8.0, 12.0, 16.0, 24.0, 32.0, 48.0, 64.0, 96.0]);
    let purposes = [hairline, control, related, group, section, panel, page];
    assert_eq!(purposes, [2.0, 4.0, 8.0, 16.0, 24.0, 16.0, 24.0]);
}

/// `DSL-001`: the other neutral sizes, and what comes from the `Kit`.
#[test]
fn dsl001_neutral_sizes_and_shapes() {
    for kit in both() {
        let (_, _, shape, level, size, breakpoint, motion, _, scrim, icon, density) =
            groups(Design::derive(&kit));
        let ShapeRoles {
            small,
            control,
            panel,
            overlay,
            full,
            line,
            line_strong,
        } = shape;
        let r = kit.radius;
        assert_eq!(
            [small, control, panel, overlay, full, line, line_strong],
            [r.sm, r.md, r.lg, r.xl, 9999.0, 1.0, 2.0]
        );
        let Size {
            row,
            touch,
            reading,
            content,
            gutter,
        } = size;
        assert_eq!(
            [row, touch, reading, content, gutter],
            [28.0, 44.0, 680.0, 1200.0, 16.0]
        );
        let Breakpoint {
            small,
            medium,
            large,
            wide,
        } = breakpoint;
        assert_eq!([small, medium, large, wide], [640.0, 768.0, 1024.0, 1280.0]);
        let MotionRoles {
            micro,
            standard,
            expand,
            page,
            enter,
            leave,
        } = motion;
        assert_eq!([micro, standard, expand, page], [0.1, 0.2, 0.3, 0.4]);
        assert!(enter == Easing::EASE_OUT && leave == Easing::EASE_IN);
        let IconRoles {
            small,
            regular,
            large,
            sign,
            stroke,
        } = icon;
        assert_eq!(
            [small, regular, large, sign, stroke],
            [12.0, 16.0, 24.0, 28.0, 1.5]
        );
        let Scrim {
            dialog,
            palette,
            image,
        } = scrim;
        assert!(
            [dialog, palette, image]
                .iter()
                .all(|c| near(*c, kit.c.scrim))
        );
        assert!(density == Density::Regular);

        let surfaces = [kit.c.page, kit.c.bg_base, kit.c.bg_base, kit.c.bg_base];
        let e = &kit.elevation;
        let shadows = [&Vec::new(), &e.raised, &e.floating, &e.overlay];
        for (i, level) in level.into_iter().enumerate() {
            let Level {
                surface,
                rim,
                shadow,
            } = level;
            assert!(near(surface, surfaces[i]) && rim.is_empty(), "level {i}");
            assert_eq!(
                format!("{shadow:?}"),
                format!("{:?}", shadows[i]),
                "level {i}"
            );
        }
    }
}

fn heading(text: &TextRoles) -> [TypeStyle; 6] {
    [text.display, text.h1, text.h2, text.h3, text.h4, text.h5]
}

/// `DSL-001`: the neutral text styles. Control text of Rune's neutral look has 13 points.
#[test]
fn dsl001_neutral_text() {
    let kit = light();
    let design = Design::derive(&kit);
    let grow = kit.ty.ui_medium.size / 13.0;
    let expected = [
        (40.0, 700.0, 1.1),
        (32.0, 700.0, 1.2),
        (26.0, 600.0, 1.2),
        (22.0, 600.0, 1.25),
        (18.0, 600.0, 1.3),
        (15.0, 600.0, 1.35),
    ];
    for (style, (size, weight, line)) in heading(&design.text).iter().zip(expected) {
        assert!(
            close(style.size, size * grow),
            "{} is not {size}",
            style.size
        );
        assert!(close(style.weight, weight));
        // A line height may be rounded to whole points.
        assert!(
            (style.line_height - size * grow * line).abs() <= 0.51,
            "{}",
            style.line_height
        );
        assert!(style.family == FontPurpose::Heading);
    }
    let text = &design.text;
    assert!(close(text.body.size, kit.ty.ui.size));
    assert!(close(text.body_large.size, kit.ty.ui.size + 2.0));
    assert!(close(text.code.size, kit.ty.mono.size));
    for style in [text.body, text.body_large, text.caption, text.overline] {
        assert!(style.family == FontPurpose::Body);
    }
    assert!(text.code.family == FontPurpose::Code);
    let Families {
        heading,
        body,
        code,
    } = text.families;
    assert_eq!(heading, kit.ty.ui_medium.family);
    assert_eq!((body, code), (kit.ty.ui.family, kit.ty.mono.family));
}

/// `DSL-002`, `DSL-003`, J1.1, J1.2: a layer that a `Kit` carries comes back unchanged; some fields are set and the others derived.
#[test]
fn dsl002_a_kit_gives_the_layer_that_it_carries() {
    let kit = light();
    let derived = Design::derive(&kit);
    assert_eq!(format!("{:?}", kit.ext::<Design>()), format!("{derived:?}"));
    let space = Space {
        related: 12.0,
        ..derived.space
    };
    let own = Design {
        space,
        density: Density::Compact,
        ..Design::derive(&kit)
    };
    let carried = kit.with_ext(own.clone());
    assert_eq!(format!("{:?}", carried.ext::<Design>()), format!("{own:?}"));
    assert_eq!(carried.ext::<Design>().space.related, 12.0);
    assert_eq!(carried.ext::<Design>().space.section, 24.0);
}

/// `DSL-019`, J1.6: a `Kit` of other colors has the neutral distances, texts, corners, sizes, signs and density.
#[test]
fn dsl019_other_colors_keep_the_neutral_layer() {
    for theme in color_themes() {
        let kit = theme.kit();
        let (own, neutral) = (
            Design::derive(&kit),
            Design::derive(&Kit::neutral(kit.dark)),
        );
        let all = |d: &Design| {
            format!(
                "{:?}{:?}{:?}{:?}{:?}{:?}",
                d.space, d.text, d.shape, d.size, d.icon, d.density
            )
        };
        assert_eq!(all(&own), all(&neutral), "{}", theme.id());
    }
}

/// `DSL-004`: the steps get larger.
#[test]
fn dsl004_steps_increase() {
    let s = Design::derive(&light()).space;
    let steps = [s.s1, s.s2, s.s3, s.s4, s.s5, s.s6, s.s7, s.s8, s.s9];
    assert!(steps.windows(2).all(|w| w[0] < w[1]), "{steps:?}");
    // J1.4: a theme changes one purpose, and the others stay.
    let mut design = Design::derive(&light());
    design.space.section = 40.0;
    let spaced = design.spacing();
    assert_eq!(
        (spaced.section, spaced.related, spaced.control),
        (40.0, 8.0, 4.0)
    );
}

/// `DSL-005`, J1.3: one change gives all headings another family, and nothing else.
#[test]
fn dsl005_one_family_for_all_headings() {
    let mut text = Design::derive(&light()).text;
    let before = text.style(text.body).family;
    text.families.heading = Family::Named("Brand");
    for style in heading(&text) {
        assert_eq!(text.style(style).family, Family::Named("Brand"));
        assert!(close(text.style(style).size, style.size));
        assert!(close(text.style(style).weight, style.weight));
    }
    for style in [text.body, text.body_large, text.caption, text.overline] {
        assert_eq!(text.style(style).family, before);
    }
}

/// `DSL-020`: each heading is at least 15 percent larger than the next, at every text size.
#[test]
fn dsl020_headings_differ_clearly() {
    for scale in [0.8, 1.0, 1.15, 1.3, 1.5, 2.0, 3.0] {
        let kit = light().with_text_scale(scale);
        let text = Design::derive(&kit).text;
        for pair in heading(&text).windows(2) {
            let step = pair[0].size / pair[1].size;
            assert!(step >= 1.15 - 0.001, "{step} at {scale}");
        }
        assert!(text.h5.size > text.body.size, "at {scale}");
    }
}

/// `DSL-006`, J2.1: edges, quiet text, focus and the signs on solid colors, on the page and on a card.
#[test]
fn dsl006_contrasts_of_the_states() {
    for kit in both() {
        let state = Design::derive(&kit).state;
        let c = &kit.c;
        for ground in [c.page, c.bg_base] {
            let of = |color: Color| contrast(color, ground, c.bg_base);
            assert!(of(state.control_edge) >= 3.0, "{}", of(state.control_edge));
            assert!(of(state.text_quiet) >= 4.5, "{}", of(state.text_quiet));
            assert!(of(state.focus) >= 3.0, "{}", of(state.focus));
        }
        for (on, solid) in [
            (state.on_success, c.success.icon),
            (state.on_warning, c.warning.icon),
            (state.on_danger, c.danger.icon),
            (state.on_info, c.info.icon),
        ] {
            let solid = over(solid, c.bg_base);
            assert!(ratio(on, solid) >= 4.5, "{}", ratio(on, solid));
            let other = ratio(c.white, solid).max(ratio(c.black, solid));
            assert!(close(ratio(on, solid), other), "the one with more contrast");
        }
        let widths = [
            state.focus_width,
            state.focus_offset,
            state.disabled_opacity,
        ];
        assert_eq!(widths, [2.0, 2.0, 0.5]);
    }
    let strong = light().increased_contrast();
    let state = Design::derive(&strong).state;
    for ground in [strong.c.page, strong.c.bg_base] {
        assert!(contrast(state.control_edge, ground, strong.c.bg_base) >= 4.5);
    }
}

/// `DSL-008`, J4: the class of a width, exactly at each limit and below it.
#[test]
fn dsl008_classes_of_widths() {
    use WidthClass::{Large, Medium, Narrow, Small, Wide};
    let breakpoint = Design::derive(&light()).breakpoint;
    for (width, class) in [
        (0.0, Narrow),
        (500.0, Narrow),
        (639.9, Narrow),
        (640.0, Small),
        (767.9, Small),
        (768.0, Medium),
        (900.0, Medium),
        (1023.9, Medium),
        (1024.0, Large),
        (1279.9, Large),
        (1280.0, Wide),
        (1400.0, Wide),
    ] {
        assert!(breakpoint.class(width) == class, "{width}");
    }
}

/// `DSL-012`: the factor, the row and the scaled purposes of each density.
#[test]
fn dsl012_densities_scale_the_purposes() {
    let design = Design::derive(&light());
    // hairline, control, related, group, section, panel, page: 2, 4, 8, 16, 24, 16, 24 times the factor, in whole points.
    for (density, scale, row, purposes) in [
        (
            Density::Compact,
            0.75,
            24.0,
            [2.0, 3.0, 6.0, 12.0, 18.0, 12.0, 18.0],
        ),
        (
            Density::Regular,
            1.0,
            28.0,
            [2.0, 4.0, 8.0, 16.0, 24.0, 16.0, 24.0],
        ),
        (
            Density::Comfortable,
            1.25,
            36.0,
            [3.0, 5.0, 10.0, 20.0, 30.0, 20.0, 30.0],
        ),
    ] {
        assert_eq!((density.scale(), density.row()), (scale, row));
        let own = design.clone().with_density(density);
        assert_eq!(own.size.row, row);
        let s = own.spacing();
        let found = [
            s.hairline, s.control, s.related, s.group, s.section, s.panel, s.page,
        ];
        for (i, (found, expected)) in found.iter().zip(purposes).enumerate() {
            // 1.5 and 2.5 lie in the middle of two whole numbers: either way is right.
            let exact = [2.0, 4.0, 8.0, 16.0, 24.0, 16.0, 24.0][i] * scale;
            assert!(
                found.fract() == 0.0 && (found - exact).abs() <= 0.5,
                "{found} for {expected}"
            );
        }
        assert_eq!((s.s1, s.s9), (4.0, 96.0), "the steps stay");
    }
    let mut tiny = design.with_density(Density::Compact);
    tiny.space.hairline = 0.5;
    assert_eq!(tiny.spacing().hairline, 1.0, "never below 1");
    let mut field = Design::derive(&light());
    field.density = Density::Compact;
    assert_eq!(field.size.row, 28.0, "the field alone leaves the row");
}

/// `DSL-017`, J3.4: small text has at least 12 points on lines of 16; what is larger stays.
#[test]
fn dsl017_small_text_can_be_read() {
    let text = Design::derive(&light()).text;
    for style in [text.caption, text.overline] {
        assert_eq!((style.size, style.line_height), (12.0, 16.0));
    }
    let mut kit = light();
    kit.ty.small.size = 15.0;
    assert_eq!(Design::derive(&kit).text.caption.size, 15.0);
}

fn ring(kit: &Kit, color: Color) -> Shadow {
    let line = Design::derive(kit).shape.line;
    Shadow {
        x: 0.0,
        y: 0.0,
        blur: 0.0,
        spread: line,
        color,
        inset: false,
    }
}

fn same(a: &Shadow, b: &Shadow) -> bool {
    let sizes = |s: &Shadow| [s.x, s.y, s.blur, s.spread];
    sizes(a) == sizes(b) && near(a.color, b.color)
}

/// `DSL-010`, J1.2: `apply` sets the fields of `kit_target` from the layer.
#[test]
fn dsl010_apply_sets_the_fields_of_the_kit() {
    let themed = color_theme("nord").unwrap().kit();
    for kit in both().into_iter().chain([themed]) {
        let mut design = Design::derive(&kit);
        design.shape.control = 9.0;
        design.scrim.dialog = Color::srgb(0x11_22_33);
        let done = design.clone().apply(kit.clone());
        let (c, state) = (&done.c, &design.state);
        for (found, expected) in [
            (c.border_weak, state.control_edge),
            (c.std_border, state.control_edge),
            (c.text_muted, state.text_quiet),
            (c.border_focus, state.focus),
            (c.scrim, design.scrim.dialog),
        ] {
            assert!(near(found, expected));
        }
        let edge = ring(&kit, state.control_edge);
        let input = done.elevation.input();
        assert!(input.len() == 1 && same(&input[0], &edge), "{input:?}");
        let button = &done.elevation.button_neutral;
        assert!(same(&button[0], &edge), "{button:?}");
        let soft = kit.elevation.button_neutral.iter().filter(|s| s.blur > 0.0);
        assert_eq!(button.len(), 1 + soft.count());
        assert_eq!(done.metrics.radio_look.unwrap().border_width, 1.0);
        let focus = done.metrics.focus_ring.unwrap();
        assert_eq!((focus.width, focus.offset), (2.0, 2.0));
        let field = done.metrics.field.unwrap();
        assert_eq!(
            (field.focus_width, field.focus_offset, field.radius),
            (2.0, 2.0, 9.0)
        );
        let r = done.radius;
        let s = &design.shape;
        assert_eq!([r.sm, r.md, r.lg, r.xl], [s.small, 9.0, s.panel, s.overlay]);
        assert!(done.ring.is_none());
        let small = design.text.style(design.text.caption);
        assert_eq!(format!("{:?}", done.ty.small), format!("{small:?}"));
        assert_eq!(format!("{:?}", done.ext::<Design>()), format!("{design:?}"));
    }
}

/// `DSL-010`: `apply` leaves every other field as it was, also for a `Kit` from a palette.
#[test]
fn dsl010_apply_leaves_the_other_fields() {
    let themed = color_theme("nord").unwrap().kit();
    for kit in both().into_iter().chain([themed]) {
        let done = Design::derive(&kit).apply(kit.clone());
        let mut c = done.c;
        c.border_weak = kit.c.border_weak;
        c.std_border = kit.c.std_border;
        c.text_muted = kit.c.text_muted;
        c.border_focus = kit.c.border_focus;
        c.scrim = kit.c.scrim;
        assert_eq!(format!("{c:?}"), format!("{:?}", kit.c));
        let mut ty = done.ty;
        ty.small = kit.ty.small;
        ty.small_medium = kit.ty.small_medium;
        assert_eq!(format!("{ty:?}"), format!("{:?}", kit.ty));
        assert_eq!(done.radius.xs, kit.radius.xs);
        assert_eq!(format!("{:?}", done.motion), format!("{:?}", kit.motion));
        // A shadow without blur is painted with the color that `ring` gave, if there was one.
        let painted = |shadows: &[Shadow]| -> Vec<Shadow> {
            let ring = kit.ring.map(|ring| ring(&kit.c));
            let all = shadows.iter().cloned();
            all.map(|mut s| {
                if let (Some(color), true) = (ring, s.blur == 0.0) {
                    s.color = color;
                }
                s
            })
            .collect()
        };
        let (new, old) = (&done.elevation, &kit.elevation);
        for (new, old) in [
            (&new.raised, &old.raised),
            (&new.floating, &old.floating),
            (&new.overlay, &old.overlay),
        ] {
            let old = painted(old);
            assert_eq!(new.len(), old.len());
            assert!(
                new.iter().zip(&old).all(|(a, b)| same(a, b)),
                "{new:?} {old:?}"
            );
        }
    }
}

/// `DSL-021`, J6.1, J6.2: the finished look on neutral and themed `Kit`s.
#[test]
fn dsl021_the_look_of_a_kit() {
    let themed = color_theme("tokyo-night").unwrap().kit();
    for kit in both().into_iter().chain([themed]) {
        let done = Design::look(kit.clone());
        let (c, old) = (&done.c, &kit.c);
        assert!(near(c.bg_base, old.bg_base) && near(c.text_base, old.text_base));
        assert!(near(c.bg_deep, c.bg_base));
        assert!(near(c.border_muted, old.border_muted) && near(c.border_base, old.border_base));
        assert!(near(c.text_faint, old.text_faint.mix(old.text_base, 0.5)));
        assert!(near(c.icon_muted, old.icon_muted.mix(old.icon_base, 0.5)));
        assert!(near(c.icon_faint, old.icon_faint.mix(old.icon_base, 0.5)));
        assert!(near(
            c.border_strong,
            old.border_strong.mix(old.text_base, 1.0 / 3.0)
        ));
        for ground in [c.page, c.bg_base] {
            assert!(contrast(c.text_accent, ground, c.bg_base) >= 4.5);
            assert!(contrast(c.text_muted, ground, c.bg_base) >= 4.5);
        }
        let lightness = |color: Color| color.to_oklab()[0];
        if kit.dark && lightness(old.layer_01) <= lightness(old.bg_base) {
            let steps = [lightness(c.layer_01), lightness(c.layer_02)];
            let base = lightness(c.bg_base);
            assert!((steps[0] - base - 0.03).abs() < 0.002, "{steps:?}");
            assert!((steps[1] - base - 0.06).abs() < 0.002, "{steps:?}");
        }
        let boxes = done.metrics.checkbox.expect("filled boxes");
        assert!(near(boxes.fill, c.bg_accent) && near(boxes.border, c.bg_accent));
        assert!(near(boxes.mark, c.submit_icon));
        let design = done.ext::<Design>();
        assert!(near(c.border_weak, design.state.control_edge));
        assert_eq!((design.space.panel, design.space.page), (16.0, 24.0));
        assert_eq!(design.text.h5.size, Design::derive(&kit).text.h5.size);
        let charts = done
            .ext_override::<ChartTokens>()
            .expect("colors for charts");
        let given = kit.ext::<ChartTokens>().series;
        assert!(charts.series.iter().zip(given).all(|(a, b)| near(*a, b)));
    }
}

/// `DSL-021`: a layer of the theme stays in the look.
#[test]
fn dsl021_the_look_keeps_the_layer_of_a_theme() {
    let mut own = Design::derive(&light());
    own.space.related = 12.0;
    let done = Design::look(light().with_ext(own));
    assert_eq!(done.ext::<Design>().space.related, 12.0);
}

/// `DSL-021`, J6.3: with increased contrast no line and no text gets weaker.
#[test]
fn dsl021_increased_contrast_gets_no_weaker() {
    let themed = color_theme("tokyo-night").unwrap().kit();
    for kit in both().into_iter().chain([themed]) {
        let strong = kit.increased_contrast();
        let done = Design::look(strong.clone());
        let all = |kit: &Kit| {
            let c = kit.c;
            [
                c.text_base,
                c.text_muted,
                c.text_faint,
                c.text_accent,
                c.icon_base,
                c.icon_muted,
                c.icon_faint,
                c.border_muted,
                c.border_weak,
                c.border_base,
                c.border_strong,
                c.border_focus,
                c.std_border,
            ]
            .into_iter()
            .flat_map(|color| [c.bg_base, c.page].map(|ground| contrast(color, ground, c.bg_base)))
            .collect::<Vec<f32>>()
        };
        for (i, (new, old)) in all(&done).into_iter().zip(all(&strong)).enumerate() {
            assert!(new >= old - 0.01, "color {i}: {new} after {old}");
        }
        let edges = |kit: &Kit| contrast(kit.c.border_base, kit.c.bg_base, kit.c.bg_base);
        assert!(edges(&done) > edges(&Design::look(kit)));
        assert!(luminance(done.c.text_base).is_finite());
    }
}
