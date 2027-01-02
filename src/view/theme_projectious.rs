//! Module `view.theme_projectious`: the projectious.work theme with values for what this library adds to
//! the theming of Rune (`projectious-theme@v2`).
//!
//! The theme itself depends on Rune only and knows nothing of this library. Here its published numbers
//! fill [`Design`], [`ChartTokens`] and
//! [`PlanningTokens`]. The colors of grids, patterns, documents and
//! diagrams need no values: they derive from the theme's `Kit`.
//!
//! The host keeps the choice of the appearance, and registers [`FONTS`] and [`FAMILIES`] itself:
//!
//! ```no_run
//! use rune_kit_extended::rune::{AppSpec, Cx, El, Tx, col};
//! use rune_kit_extended::rune_kit::{Button, KitEnv, KitTheme, Kit};
//! use rune_kit_extended::view::theme_projectious::{self as projectious, AppearanceChoice};
//!
//! struct State {
//!     branded: bool,
//! }
//!
//! fn view(state: &State, cx: &mut Cx<State>) -> El {
//!     let theme = if state.branded {
//!         projectious::kit_theme(AppearanceChoice::System)
//!     } else {
//!         KitTheme::new(|env: &KitEnv| Kit::neutral(env.dark))
//!     };
//!     let k = theme.kit(&KitEnv::new(cx.system_dark()));
//!     let change = Button::new("Change the theme").on_press(|s: &mut State, tx: &mut Tx| {
//!         s.branded = !s.branded;
//!         let (sans, mono) = if s.branded { projectious::FAMILIES } else { ("Inter", "ui-monospace") };
//!         tx.set_font_families(sans, mono);
//!     });
//!     col().fill(k.c.page).child(change.build(&k))
//! }
//!
//! let mut app = AppSpec::without_init("Example", (800.0, 600.0), view);
//! app.fonts = projectious::FONTS;
//! app.with_state(State { branded: false }).run();
//! ```

use crate::view::tokens::{
    Breakpoint, Design, Families, FontPurpose, Level, MotionRoles, Space, TextRoles, TypeStyle,
};
use rune::{Color, Shadow};
use rune_kit::{DialogMetrics, Kit, KitEnv, KitExt as _, KitTheme, MenuMetrics, PopupBackdrop};
use rune_theme_projectious::ThemeOptions;
use rune_theme_projectious::values::{self, BrandValues};

#[cfg(any(feature = "charts-base", feature = "planning-base"))]
use crate::view::tokens::ChartTokens;
#[cfg(feature = "planning-base")]
use crate::view::tokens::PlanningTokens;

#[cfg(feature = "data-grid-base")]
use crate::view::tokens::{GridFormatTokens, GridTokens};

pub use rune_theme_projectious;
pub use rune_theme_projectious::{Appearance, AppearanceChoice, FAMILIES, FONTS};

/// The `Kit` of the theme for `choice` in `env`, with the design layer, the chart colors and the plan
/// colors of the brand attached as far as the enabled features use them.
#[must_use]
pub fn kit(choice: AppearanceChoice, env: &KitEnv) -> Kit {
    let kit = ThemeOptions::new().with_appearance(choice).kit(env);
    rune::theme::with_blend(env.srgb_blend, || {
        attach(surfaces(kit), choice.resolve(env.dark))
    })
}

/// [`kit`] as a `KitTheme`, which follows the environment of the window.
#[must_use]
pub fn kit_theme(choice: AppearanceChoice) -> KitTheme {
    KitTheme::new(move |env| kit(choice, env))
}

/// `kit` with its surfaces in the order that the components of this library expect: cards, tables and
/// fields on `bg_base`, quiet bands on `layer_01` and `layer_02`, the ground of the window on `page`.
///
/// The theme gives `bg_base` the color of the page and draws cards on `layer_01`, so without this a card
/// would have no surface of its own, and headers and totals would be the brightest places of a table.
/// What floats keeps the surface of a card.
fn surfaces(mut kit: Kit) -> Kit {
    let c = &mut kit.c;
    let card = c.layer_01;
    (c.bg_base, c.bg_deep) = (card, card);
    (c.layer_01, c.layer_02) = (c.layer_02, c.layer_03);
    let menu = kit.metrics.menu.unwrap_or_else(|| MenuMetrics::kit(&kit));
    let dialog = kit.metrics.dialog;
    let dialog = dialog.unwrap_or_else(|| DialogMetrics::kit(&kit));
    let popup = kit.metrics.popup_backdrop.unwrap_or(PopupBackdrop::NONE);
    kit.metrics.menu = Some(MenuMetrics {
        fill: menu.fill.or(Some(card)),
        ..menu
    });
    kit.metrics.dialog = Some(DialogMetrics {
        fill: dialog.fill.or(Some(card)),
        ..dialog
    });
    kit.metrics.popup_backdrop = Some(PopupBackdrop {
        fill: popup.fill.or(Some(card)),
        ..popup
    });
    kit
}

/// The finished `kit` of `appearance` with the brand's design layer and chart colours attached, and
/// otherwise unchanged.
///
/// `Design::apply` is not used: it would assign edges, corners and the focus ring to the `Kit`, where
/// `mapping` has already put the brand's.
fn attach(kit: Kit, appearance: Appearance) -> Kit {
    let neutral = Design::derive(&kit);
    let values = BrandValues::of(appearance);
    let design = Design {
        space: space(neutral.space, values.spacing),
        text: text(neutral.text.families, values.text, kit.text_scale()),
        level: levels(&kit, values.levels),
        breakpoint: Breakpoint {
            small: values.breakpoints.small,
            medium: values.breakpoints.medium,
            large: values.breakpoints.large,
            wide: values.breakpoints.extra_large,
        },
        motion: MotionRoles {
            micro: values.motion.micro,
            standard: values.motion.standard,
            expand: values.motion.expand,
            page: values.motion.page,
            enter: values.motion.ease_out,
            leave: values.motion.ease_in,
        },
        ..neutral
    };
    #[cfg(any(feature = "charts-base", feature = "planning-base"))]
    let kit = {
        let chart = chart(&kit, &values);
        kit.with_ext(chart)
    };
    #[cfg(feature = "planning-base")]
    let kit = {
        let neutral = PlanningTokens::derive(&kit);
        // The band of the neutral look is too close to the blue of the bars in the dark appearances.
        // The brand's accent is close to the red of critical tasks and of too much work.
        let plan = PlanningTokens {
            task: kit.ext::<ChartTokens>().series[0],
            non_working: if appearance == Appearance::Light {
                neutral.non_working
            } else {
                kit.c.page
            },
            ..neutral
        };
        kit.with_ext(plan)
    };
    let kit = kit.with_ext(design);
    #[cfg(feature = "data-grid-base")]
    let kit = {
        let (grid, formats) = grid(&kit, values.charts.series[0]);
        kit.with_ext(grid).with_ext(formats)
    };
    kit
}

/// The marks of a table in `mark` instead of the accent, which is too close to the red of a refused
/// value: selected rows and cells, and the bars and color scales behind values. Each keeps the strength
/// of the neutral look.
#[cfg(feature = "data-grid-base")]
fn grid(kit: &Kit, mark: Color) -> (GridTokens, GridFormatTokens) {
    let (grid, formats) = (GridTokens::derive(kit), GridFormatTokens::derive(kit));
    let like = |neutral: Color| mark.alpha(neutral.a);
    (
        GridTokens {
            selection: like(grid.selection),
            ..grid
        },
        GridFormatTokens {
            scale: like(formats.scale),
            bar: like(formats.bar),
            block: like(formats.block),
            block_fill: like(formats.block_fill),
            ..formats
        },
    )
}

/// The brand's nine steps. It has no names for purposes, so those stay as they are.
fn space(purposes: Space, steps: [f32; 9]) -> Space {
    let [s1, s2, s3, s4, s5, s6, s7, s8, s9] = steps;
    Space {
        s1,
        s2,
        s3,
        s4,
        s5,
        s6,
        s7,
        s8,
        s9,
        control: s1,
        related: s2,
        panel: s4,
        group: s4,
        page: s5,
        section: s5,
        ..purposes
    }
}

/// The brand's text styles. The families for running text and code are those of the `Kit`, which the
/// application fills with `FAMILIES`. They grow by `scale` like the other text of the `Kit`, which follows
/// the text size of the system.
fn text(families: Families, t: values::TextStyles, scale: f32) -> TextRoles {
    let style = |v: values::TextStyle, family| TypeStyle {
        size: v.size * scale,
        weight: v.weight,
        line_height: v.size * v.line_height * scale,
        letter_spacing: 0.0,
        family,
    };
    let heading = |values| style(values, FontPurpose::Heading);
    let body = |values| style(values, FontPurpose::Body);
    TextRoles {
        display: heading(t.display),
        h1: heading(t.h1),
        h2: heading(t.h2),
        h3: heading(t.h3),
        h4: heading(t.h4),
        h5: heading(t.h5),
        body_large: body(t.body_large),
        body: body(t.body),
        caption: body(t.caption),
        overline: body(t.overline),
        code: style(t.code, FontPurpose::Code),
        families,
    }
}

/// Page, card, floating and dialog: the brand's surfaces and light edges, with the shadows of `kit`.
fn levels(kit: &Kit, l: values::Levels) -> [Level; 4] {
    let level = |v: values::Level, shadow: &[Shadow]| Level {
        surface: v.surface,
        rim: rim(kit.c.white, v.light_edge),
        shadow: shadow.to_vec(),
    };
    let e = &kit.elevation;
    [
        level(l.page, &[]),
        level(l.card, &e.raised),
        level(l.floating, &e.floating),
        level(l.dialog, &e.overlay),
    ]
}

/// Series, gains, losses and the ends of ramps; axes, labels and the rest follow `kit`. Ordered data runs
/// from step 3 of the brand's primary color to its step 11, because the steps 6 to 8 are too close to a
/// card in the dark appearances to stand out as the highest value.
#[cfg(any(feature = "charts-base", feature = "planning-base"))]
fn chart(kit: &Kit, values: &BrandValues) -> ChartTokens {
    let c = values.charts;
    let series = c.series;
    let [_, _, low, .., high, _] = values.scales.midnight;
    ChartTokens {
        series,
        // The neutral one is the ring of the focus, a dark blue that marks a row with grey.
        selection: series[0],
        sequential_low: low,
        sequential_high: high,
        diverging_low: series[1],
        diverging_high: series[0],
        gain: c.gain,
        loss: c.loss,
        ..ChartTokens::derive(kit)
    }
}

/// A light edge of one unit along the top, or none where the brand has none.
fn rim(white: Color, opacity: f32) -> Vec<Shadow> {
    let edge = Shadow {
        y: 1.0,
        color: white.alpha(opacity),
        inset: true,
        ..Shadow::default()
    };
    (opacity > 0.0).then_some(edge).into_iter().collect()
}

#[cfg(all(test, feature = "charts-statistical-base"))]
mod tests {
    use crate::view::theme_projectious::{AppearanceChoice, kit};
    use crate::view::tokens::cells_hard_to_read;

    #[test]
    fn sta033_numbers_are_easily_read_on_every_cell() {
        for choice in [
            AppearanceChoice::Light,
            AppearanceChoice::NavyDark,
            AppearanceChoice::DeepDark,
        ] {
            let wrong = cells_hard_to_read(&kit(choice, &rune_kit::KitEnv::new(false)));
            assert!(wrong.is_empty(), "{choice:?}: {wrong:?}");
        }
    }
}
