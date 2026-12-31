//! The design layer (`design-layer@v5`) without a window, along the journeys J1 to J4; J5 is in
//! `xtask/tests/no_literal_size.rs`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "data-grid", feature = "charts-core", feature = "planning"))]
#![cfg(all(feature = "workbench", feature = "stories"))]

#[path = "support/spacing.rs"]
mod spacing;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{CellValue, ColumnSpec, RowSource};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Color, Cx, El, Env, Family, Runtime, col};
use rune_kit_extended::rune_kit::{Button, Checkbox, Kit, KitExt, PaletteSeed};
use rune_kit_extended::view::grid::{ColumnManager, DataGrid, DataGridState, FilterBar};
use rune_kit_extended::view::patterns::{Pagination, StatePanel, Step, StepState, Stepper};
use rune_kit_extended::view::stories::stories;
use rune_kit_extended::view::tokens::{
    Breakpoint, Density, Design, FontPurpose, GridTokens, ShapeRoles, Space, TextRoles, WidthClass,
};

// --- contrast, as `token-contract-and-stories` defines it ---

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

fn over(top: Color, below: Color) -> Color {
    let channel = |t: f32, b: f32| decode(encode(t) * top.a + encode(b) * (1.0 - top.a));
    Color {
        r: channel(top.r, below.r),
        g: channel(top.g, below.g),
        b: channel(top.b, below.b),
        a: 1.0,
    }
}

fn contrast(color: Color, on: Color) -> f32 {
    let (a, b) = (over(color, on).luminance() + 0.05, on.luminance() + 0.05);
    a.max(b) / a.min(b)
}

// --- J1: a theme author sets a brand ---

/// A theme of another crate: sections, headings and corners of its own, the rest derived.
fn brand(kit: &Kit) -> Design {
    let neutral = Design::derive(kit);
    Design {
        space: Space {
            section: 40.0,
            ..neutral.space
        },
        shape: ShapeRoles {
            control: 2.0,
            ..neutral.shape
        },
        text: TextRoles {
            families: rune_kit_extended::view::tokens::Families {
                heading: Family::Mono,
                ..neutral.text.families
            },
            ..neutral.text
        },
        ..neutral
    }
}

#[test]
fn j1_apply_passes_edges_and_corners_to_runes_controls_and_changes_no_other_field() {
    for dark in [false, true] {
        let before = Kit::neutral(dark);
        let design = brand(&before);
        let edge = design.state.control_edge;
        let after = design.clone().apply(before.clone());
        assert_eq!(*after.ext::<Design>(), design, "dsl002");
        assert_eq!(after.radius.md, 2.0);
        assert_eq!(after.c.border_weak, edge);
        assert_eq!(after.elevation.input()[0].color, edge);
        assert_eq!(after.c.text_muted, design.state.text_quiet);
        assert_eq!(after.c.border_focus, design.state.focus);
        assert_eq!(after.c.scrim, design.scrim.dialog);
        let ring = after.metrics.focus_ring.unwrap();
        assert_eq!((ring.width, ring.offset), (2.0, 2.0));
        // With the fields of `kit_target` put back, the palette is the one from before.
        let mut palette = after.c;
        palette.border_weak = before.c.border_weak;
        palette.text_muted = before.c.text_muted;
        palette.border_focus = before.c.border_focus;
        palette.scrim = before.c.scrim;
        palette.std_border = before.c.std_border;
        assert_eq!(format!("{palette:?}"), format!("{:?}", before.c));
        // The small text is that of the layer; every other style stays.
        let text = design.text;
        assert_eq!(after.ty.small, text.style(text.caption), "dsl010");
        assert_eq!(after.ty.small_medium, text.style(text.overline), "dsl010");
        let mut ty = after.ty;
        (ty.small, ty.small_medium) = (before.ty.small, before.ty.small_medium);
        assert_eq!(format!("{ty:?}"), format!("{:?}", before.ty));
        assert_eq!(after.radius.xs, before.radius.xs);
        let radio = after.metrics.radio_look.unwrap();
        assert_eq!(radio.unchecked_border, Some(edge));
        assert_eq!(after.elevation.button_neutral[0].color, edge);
        let blurred = |kit: &Kit| {
            let all = kit.elevation.button_neutral.iter();
            let kept: Vec<_> = all.filter(|s| s.blur > 0.0).copied().collect();
            format!("{kept:?}")
        };
        assert_eq!(blurred(&after), blurred(&before), "the shadow stays");
        assert_eq!(
            format!("{:?}", after.elevation.raised),
            format!("{:?}", before.elevation.raised)
        );
    }
}

/// A palette's `Kit` paints every ring in one of its colors, unless the layer settles them.
#[test]
fn j1_the_edge_of_a_field_is_painted_on_a_kit_from_a_palette() {
    let hex = |s| rune_kit_extended::rune::color::hex(s).unwrap();
    for (bg, fg) in [("#fffaf0", "#201a10"), ("#101418", "#e8eef4")] {
        let before = Kit::from_palette(PaletteSeed {
            bg: hex(bg),
            fg: hex(fg),
            accent: hex("#3366cc"),
        });
        let design = Design::derive(&before);
        let after = design.clone().apply(before.clone());
        let edge = after.shadow_layers(after.elevation.input()).next().unwrap();
        assert_eq!(edge.color, design.state.control_edge);
        assert!(contrast(edge.color, after.c.bg_base) >= 3.0, "{bg}");
        // Every other ring looks as before.
        let painted = |kit: &Kit| {
            let raised = kit.shadow_layers(&kit.elevation.raised);
            let overlay = kit.shadow_layers(&kit.elevation.overlay);
            format!("{:?}", raised.chain(overlay).collect::<Vec<_>>())
        };
        assert_eq!(painted(&after), painted(&before));
        assert_eq!(design.level[1].shadow, after.elevation.raised);
    }
}

#[test]
fn j1_a_change_of_the_family_of_headings_reaches_every_heading_and_nothing_else() {
    let kit = Kit::neutral(false);
    let text = brand(&kit).text;
    let headings = [text.display, text.h1, text.h2, text.h3, text.h4, text.h5];
    for heading in headings {
        assert_eq!(heading.family, FontPurpose::Heading);
        assert_eq!(text.style(heading).family, Family::Mono);
    }
    for other in [text.body_large, text.body, text.caption, text.overline] {
        assert_ne!(text.style(other).family, Family::Mono);
    }
    assert_eq!(text.style(text.code).family, kit.ty.mono.family);
}

struct Page {
    kit: Kit,
}

fn empty(page: &Page, _: &mut Cx<Page>) -> El {
    col().child(
        StatePanel::empty("state")
            .action("Add", |_: &mut Page, _| {})
            .build(&page.kit),
    )
}

fn run<S: 'static>(state: S, view: fn(&S, &mut Cx<S>) -> El, size: (f32, f32)) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn settle<S>(rt: &mut Runtime<S>) {
    rt.invalidate();
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn rect<S>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0
}

#[test]
fn j1_a_change_of_one_purpose_moves_sections_and_leaves_buttons() {
    let plain = Kit::neutral(false);
    let mut wide = Design::derive(&plain);
    wide.space.section = 64.0;
    let a = run(Page { kit: plain.clone() }, empty, (400.0, 600.0));
    let b = run(
        Page {
            kit: wide.apply(plain),
        },
        empty,
        (400.0, 600.0),
    );
    let [(a_panel, a_button), (b_panel, b_button)] =
        [&a, &b].map(|rt| (rect(rt, "state"), rect(rt, "state/action")));
    assert!(b_panel[3] > a_panel[3], "the section distance grew");
    assert_eq!(a_button[2..], b_button[2..], "the button stayed");
}

// --- J2: a user reads the dark appearance ---

#[test]
fn j2_edges_and_quiet_text_can_be_read_on_the_page_and_on_a_card() {
    for dark in [false, true] {
        let kit = Kit::neutral(dark);
        let kit = Design::derive(&kit).apply(kit.clone());
        let state = kit.ext::<Design>().state;
        for on in [kit.c.page, kit.c.bg_base] {
            let edge = kit.elevation.input()[0].color;
            for (what, color, least) in [
                ("control_edge", state.control_edge, 3.0),
                ("the edge of a field", edge, 3.0),
                ("the edge of a box", kit.c.border_weak, 3.0),
                ("focus", state.focus, 3.0),
                ("quiet text", kit.c.text_muted, 4.5),
            ] {
                let found = contrast(color, on);
                assert!(found >= least, "{what}, dark {dark}: {found:.2}");
            }
        }
        for (color, solid) in [
            (state.on_success, kit.c.success.icon),
            (state.on_warning, kit.c.warning.icon),
            (state.on_danger, kit.c.danger.icon),
            (state.on_info, kit.c.info.icon),
        ] {
            assert!(contrast(color, over(solid, kit.c.bg_base)) >= 4.5, "dsl006");
        }
    }
}

// --- J3: a user chooses a density ---

struct Rows(Vec<Id>);

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn is_loaded(&self, _: usize) -> bool {
        true
    }
    fn id(&self, row: usize) -> &Id {
        &self.0[row]
    }
    fn value(&self, row: usize, _: &Id) -> CellValue {
        CellValue::Text(format!("Row {row}"))
    }
}

struct Orders {
    rows: Rows,
    grid: DataGridState,
    kit: Kit,
}

fn orders(app: &Orders, _: &mut Cx<Orders>) -> El {
    DataGrid::new(
        "Orders",
        |a: &Orders| &a.grid,
        |a: &mut Orders| &mut a.grid,
        |a: &Orders| &a.rows,
    )
    .build(app, &app.kit)
}

fn at_density(kit: &Kit, density: Density) -> Kit {
    Design::derive(kit).with_density(density).apply(kit.clone())
}

fn order_grid(kit: Kit) -> Runtime<Orders> {
    let rows = Rows((0..100).map(|n| Id::new(format!("r{n}"))).collect());
    let column = ColumnSpec {
        id: Id::new("c0"),
        title: "Name".into(),
        width: 140.0,
        editor: None,
        aggregate: None,
    };
    let mut grid = DataGridState::new("grid", vec![column]);
    grid.refresh(&rows).unwrap();
    run(Orders { rows, grid, kit }, orders, (400.0, 300.0))
}

#[test]
fn j3_a_change_of_density_keeps_the_selected_row_in_view() {
    let neutral = Kit::neutral(false);
    let mut rt = order_grid(at_density(&neutral, Density::Compact));
    assert_eq!(neutral.ext::<GridTokens>().row_height, 28.0, "dsl012");
    rt.wheel(100.0, 150.0, -480.0);
    settle(&mut rt);
    let row = "r/0/r24";
    rt.click(row);
    settle(&mut rt);
    let cursor = rt.state.grid.cursor().unwrap();
    let small = rect(&rt, row);
    rt.state.kit = at_density(&neutral, Density::Comfortable);
    settle(&mut rt);
    assert_eq!(rt.state.grid.cursor().unwrap(), cursor, "still selected");
    let big = rect(&rt, row);
    assert_eq!((small[3], big[3]), (24.0, 36.0));
    let grid = rect(&rt, "grid");
    assert!(
        big[1] >= grid[1] && big[1] + big[3] <= grid[1] + grid[3],
        "in view: {big:?}"
    );
}

fn controls(page: &Page, _: &mut Cx<Page>) -> El {
    let kit = &page.kit;
    let steps = [("a", StepState::Done), ("b", StepState::Current)].map(|(id, state)| Step {
        id: Id::new(id),
        label: id.into(),
        state,
    });
    col()
        .child(
            Pagination::new("pages", 2, 9)
                .on_select(|_: &mut Page, _, _| {})
                .build(kit),
        )
        .child(
            Stepper::new("steps", &steps)
                .on_select(|_: &mut Page, _, _| {})
                .build(kit),
        )
        .child(
            StatePanel::empty("state")
                .action("Add", |_: &mut Page, _| {})
                .build(kit),
        )
        .child(Button::new("A").build(kit).key("button"))
        .child(Checkbox::new(false).label("Box").build(kit).key("box"))
}

#[test]
fn j3_on_a_touch_screen_every_button_can_be_hit_at_44_points() {
    let kit = Kit::neutral(false).with_touch_controls(true);
    let rt = run(Page { kit }, controls, (500.0, 700.0));
    let keys = rt.elements().into_iter().filter_map(|e| e.key);
    let buttons: Vec<_> = keys
        .filter(|key| {
            let of = ["pages/", "steps/", "state/action", "button"];
            of.iter().any(|k| key.starts_with(k))
        })
        .map(|key| (rect(&rt, &key), key))
        .collect();
    assert!(buttons.len() >= 6, "{buttons:?}");
    let small: Vec<_> = buttons
        .iter()
        .filter(|(r, _)| r[2] < 44.0 || r[3] < 44.0)
        .collect();
    assert!(small.is_empty(), "dsl007: {small:?}");
}

#[test]
fn dsl007_the_rows_of_the_grid_are_targets_on_touch() {
    let kit = Kit::neutral(false).with_touch_controls(true);
    assert_eq!(kit.ext::<GridTokens>().row_height, 44.0);
    let rt = order_grid(kit);
    assert_eq!(rect(&rt, "r/0/r0")[3], 44.0);
}

// --- J4: a host lays out a page ---

#[test]
fn j4_a_width_has_a_class() {
    let breakpoint: Breakpoint = Design::derive(&Kit::neutral(false)).breakpoint;
    let classes = [500.0, 640.0, 900.0, 1400.0].map(|width| breakpoint.class(width));
    use WidthClass::{Medium, Narrow, Small, Wide};
    assert_eq!(classes, [Narrow, Small, Medium, Wide], "dsl008");
}

// --- the layer itself ---

#[test]
fn dsl004_steps_increase_and_density_rounds_to_whole_points() {
    let design = Design::derive(&Kit::neutral(false));
    let s = design.space;
    let steps = [s.s1, s.s2, s.s3, s.s4, s.s5, s.s6, s.s7, s.s8, s.s9];
    assert!(steps.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(design.density, Density::Regular);
    let spaced = |d| {
        let s = design.clone().with_density(d).spacing();
        [
            s.hairline, s.control, s.related, s.group, s.section, s.panel, s.page,
        ]
    };
    assert_eq!(
        spaced(Density::Compact),
        [2.0, 3.0, 6.0, 12.0, 18.0, 12.0, 18.0]
    );
    assert_eq!(
        spaced(Density::Regular),
        [2.0, 4.0, 8.0, 16.0, 24.0, 16.0, 24.0]
    );
    assert_eq!(
        spaced(Density::Comfortable),
        [3.0, 5.0, 10.0, 20.0, 30.0, 20.0, 30.0]
    );
    let mut none = design.clone();
    none.space.hairline = 0.0;
    assert_eq!(none.spacing().hairline, 1.0, "never below 1");
}

/// The controls of the grid beside the table, as a host shows them.
fn grid_tools(app: &Orders, _: &mut Cx<Orders>) -> El {
    let get: fn(&Orders) -> &DataGridState = |a| &a.grid;
    let get_mut: fn(&mut Orders) -> &mut DataGridState = |a| &mut a.grid;
    let rows: fn(&Orders) -> &Rows = |a| &a.rows;
    let filters = FilterBar::new(get, get_mut, rows)
        .values_of([Id::new("c0")])
        .export(rune_kit_extended::model::grid::Delimiter::Csv)
        .build(app, &app.kit);
    let columns = ColumnManager::new(get, get_mut, rows).build(app, &app.kit);
    let space = app.kit.ext::<Design>().spacing();
    col().w_full().gap(space.group).children([filters, columns])
}

#[test]
fn dsl016_separate_controls_stand_apart_at_each_density_and_when_a_row_wraps() {
    let mut measured = 0;
    let mut close = Vec::new();
    for density in [Density::Compact, Density::Regular, Density::Comfortable] {
        let kit = at_density(&Kit::neutral(false), density);
        let space = kit.ext::<Design>().spacing();
        for width in [900.0, 300.0] {
            let size = (width, 1400.0);
            for story in stories() {
                let page = Built {
                    kit: kit.clone(),
                    build: story.build,
                };
                let rt = run(page, |p: &Built, _| (p.build)(&p.kit), size);
                measured += spacing::controls(&rt.elements()).len();
                let found = spacing::too_close(&rt, space, |_, _| false);
                close.extend(
                    found
                        .into_iter()
                        .map(|f| format!("{} at {width}, {density:?}: {f}", story.id)),
                );
            }
            let rows = Rows((0..6).map(|n| Id::new(format!("r{n}"))).collect());
            let column = |id: &str| ColumnSpec {
                id: Id::new(id),
                title: format!("Column {id}"),
                width: 140.0,
                editor: None,
                aggregate: None,
            };
            let mut grid = DataGridState::new("grid", ["c0", "c1", "c2"].map(column).to_vec());
            let mut config = grid.config().clone();
            config.group = vec![Id::new("c1"), Id::new("c2")];
            grid.set_config(config).unwrap();
            grid.refresh(&rows).unwrap();
            let kit = kit.clone();
            let rt = run(Orders { rows, grid, kit }, grid_tools, size);
            let controls = spacing::controls(&rt.elements()).len();
            assert!(controls > 20, "{controls}");
            let found = spacing::too_close(&rt, space, |_, _| false);
            close.extend(
                found
                    .into_iter()
                    .map(|f| format!("grid at {width}, {density:?}: {f}")),
            );
        }
    }
    assert!(measured > 300, "{measured}");
    assert!(close.is_empty(), "{}", close.join("\n"));
}

#[test]
fn dsl015_one_changed_purpose_moves_the_controls_and_not_their_parts() {
    let plain = Kit::neutral(false);
    let mut wide = Design::derive(&plain);
    wide.space.related = 12.0;
    let space = wide.spacing();
    let kit = wide.apply(plain);
    for story in stories() {
        let page = Built {
            kit: kit.clone(),
            build: story.build,
        };
        let rt = run(page, |p: &Built, _| (p.build)(&p.kit), (900.0, 1400.0));
        let found = spacing::too_close(&rt, space, |_, _| false);
        assert!(found.is_empty(), "{}: {found:?}", story.id);
    }
}

#[test]
fn dsl017_small_text_can_be_read_and_the_text_of_a_theme_stays() {
    for dark in [false, true] {
        let kit = Kit::neutral(dark);
        let text = Design::derive(&kit).text;
        for style in [text.caption, text.overline] {
            assert_eq!((style.size, style.line_height), (12.0, 16.0));
        }
    }
    let mut large = Kit::neutral(false);
    large.ty.small.size = 14.0;
    large.ty.small.line_height = 20.0;
    let caption = Design::derive(&large).text.caption;
    assert_eq!((caption.size, caption.line_height), (14.0, 20.0));
    let kit = Kit::neutral(false);
    let mut own = Design::derive(&kit);
    own.text.caption.size = 10.0;
    assert_eq!(own.apply(kit).ty.small.size, 10.0, "the theme decides");
}

#[test]
fn dsl016_the_panels_of_a_dashboard_stand_apart_by_the_distance_of_groups() {
    let story = stories();
    let story = story.iter().find(|s| s.id == "workbench.dashboard.columns");
    let build = story.unwrap().build;
    let kit = Kit::neutral(false);
    let group = kit.ext::<Design>().spacing().group;
    let page = Built { kit, build };
    let rt = run(page, |p: &Built, _| (p.build)(&p.kit), (900.0, 700.0));
    let all = rt.elements();
    let panels = all.iter().filter(|e| {
        let key = e.key.as_deref().unwrap_or_default();
        key.starts_with("dashboard/panel/") && key.ends_with("/panel")
    });
    let panels: Vec<[f32; 4]> = panels.map(|e| e.rect).collect();
    assert!(panels.len() > 1);
    for (at, one) in panels.iter().enumerate() {
        // The nearest other panel, along the axis on which the two lie apart.
        let others = panels.iter().enumerate().filter(|(other, _)| *other != at);
        let apart = others.map(|(_, other)| {
            let between = |axis: usize| {
                let end = |r: &[f32; 4]| r[axis] + r[axis + 2];
                (other[axis] - end(one)).max(one[axis] - end(other))
            };
            between(0).max(between(1))
        });
        let nearest = apart.fold(f32::INFINITY, f32::min);
        assert!((nearest - group).abs() < 0.6, "{nearest} {group}");
    }
}

#[test]
fn dsl018_the_header_of_a_panel_holds_quiet_buttons_apart_from_its_title() {
    let story = stories();
    let story = story.iter().find(|s| s.id == "workbench.dashboard.columns");
    let build = story.unwrap().build;
    for touch in [false, true] {
        let kit = Kit::neutral(false).with_touch_controls(touch);
        let space = kit.ext::<Design>().spacing();
        let h5 = kit.ext::<Design>().text.h5;
        let page = Built {
            kit: kit.clone(),
            build,
        };
        let rt = run(page, |p: &Built, _| (p.build)(&p.kit), (900.0, 700.0));
        let all = rt.elements();
        let header = all.iter().position(|e| {
            let key = e.key.as_deref().unwrap_or_default();
            key.starts_with("dashboard/panel/") && key.ends_with("/header")
        });
        let header = header.unwrap();
        let of = all.iter().filter(|e| e.parent == Some(header));
        let [handle, title, maximize, close] = <[_; 4]>::try_from(of.collect::<Vec<_>>()).unwrap();
        assert!(handle.key.as_deref().unwrap().ends_with("/move"));
        assert!(maximize.key.as_deref().unwrap().ends_with("/maximize"));
        assert!(close.key.as_deref().unwrap().ends_with("/close"));
        let style = title.text_style.as_ref().unwrap();
        assert_eq!(style.size, h5.size);
        assert!(title.truncate);
        let right = |r: [f32; 4]| r[0] + r[2];
        let box_of = all[header].rect;
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.6, "{a} {b}");
        near(handle.rect[0] - box_of[0], space.related);
        near(title.rect[0] - right(handle.rect), space.related);
        near(maximize.rect[0] - right(title.rect), space.related);
        near(close.rect[0] - right(maximize.rect), space.related);
        near(right(box_of) - right(close.rect), space.related);
        near(box_of[3] - handle.rect[3], 2.0 * space.control);
        for button in [handle, maximize, close] {
            assert!(button.border_color.is_none(), "no edge at rest");
            assert!(button.effective_fill.is_none_or(|c| c.a == 0.0));
            assert!(button.accessible_name.is_some());
            if touch {
                assert!(button.rect[2] >= 44.0 && button.rect[3] >= 44.0);
            }
        }
    }
}

#[test]
fn dsl019_a_theme_of_colors_alone_keeps_the_neutral_measures() {
    let neutral = Design::derive(&Kit::neutral(false));
    let hex = |s| rune_kit_extended::rune::color::hex(s).unwrap();
    let mut kit = Kit::neutral(false);
    kit.c.page = hex("#fffaf0");
    kit.c.bg_base = hex("#fff4dc");
    kit.c.text_base = hex("#201a10");
    kit.c.border_base = hex("#c0a880");
    let own = Design::derive(&kit);
    assert_eq!(own.space, neutral.space);
    assert_eq!(own.text, neutral.text);
    assert_eq!(own.shape, neutral.shape);
    assert_eq!(own.size, neutral.size);
    assert_eq!(own.icon, neutral.icon);
    assert_eq!(own.density, neutral.density);
}

#[test]
fn dsl020_each_heading_is_clearly_larger_than_the_next_at_every_text_size() {
    for scale in [1.0, 1.5] {
        let kit = Kit::neutral(false).with_text_scale(scale);
        let text = Design::derive(&kit).text;
        let headings = [text.display, text.h1, text.h2, text.h3, text.h4, text.h5];
        for pair in headings.windows(2) {
            assert!(pair[0].size >= 1.15 * pair[1].size, "{pair:?}");
        }
        assert!(text.h5.size > text.body.size);
        assert!(
            (text.h5.size - 15.0 * scale).abs() < 0.01,
            "{}",
            text.h5.size
        );
        assert!(headings.iter().all(|h| h.line_height > h.size));
    }
}

#[test]
fn dsl021_the_look_is_applied_once_and_leaves_dividing_lines_quiet() {
    for dark in [false, true] {
        let plain = Kit::neutral(dark);
        let kit = Design::look(plain.clone());
        let design = kit.ext_override::<Design>().unwrap();
        assert_eq!(kit.c.border_weak, design.state.control_edge);
        assert_eq!(kit.c.border_muted, plain.c.border_muted);
        assert_eq!(kit.c.border_base, plain.c.border_base);
        assert_eq!(kit.c.bg_deep, kit.c.bg_base);
        assert!(!kit.is_increased_contrast());
        let boxes = kit.metrics.checkbox.unwrap();
        assert_eq!(
            (boxes.fill, boxes.mark),
            (kit.c.bg_accent, kit.c.submit_icon)
        );
        for on in [kit.c.page, kit.c.bg_base] {
            assert!(contrast(kit.c.text_accent, on) >= 4.5);
            assert!(contrast(kit.c.border_weak, on) >= 3.0);
        }
        let [card, band] = [kit.c.bg_base, kit.c.layer_01].map(|c| c.to_oklab()[0]);
        assert!(!dark || band > card, "a band is lighter than a card");
        // A layer of the host's own stays, with its values.
        let mut own = Design::derive(&plain);
        own.space.panel = 6.0;
        let kept = Design::look(own.apply(plain));
        assert_eq!(kept.ext_override::<Design>().unwrap().space.panel, 6.0);
    }
}

#[test]
fn dsl021_more_contrast_makes_no_line_and_no_text_weaker() {
    for dark in [false, true] {
        let strong = Kit::neutral(dark).increased_contrast();
        let kit = Design::look(strong.clone());
        assert!(kit.is_increased_contrast());
        assert_eq!(kit.c.border_muted, strong.c.border_muted);
        assert_eq!(kit.c.border_base, strong.c.border_base);
        assert_eq!(kit.c.border_strong, strong.c.border_strong);
        let of = |c: Color| contrast(c, kit.c.bg_base);
        assert!(of(kit.c.text_muted) >= of(strong.c.text_muted));
        assert!(of(kit.c.text_accent) >= of(strong.c.text_accent));
        let quiet = Design::look(Kit::neutral(dark));
        assert!(of(kit.c.border_weak) >= of(quiet.c.border_weak));
    }
}

#[test]
fn dsl013_each_group_has_a_story_drawn_in_both_appearances() {
    let all = stories();
    let design: Vec<_> = all.iter().filter(|s| s.id.starts_with("design.")).collect();
    assert_eq!(design.len(), 11);
    for story in design {
        let mut seen = Vec::new();
        for dark in [false, true] {
            let kit = Kit::neutral(dark);
            let page = Built {
                kit,
                build: story.build,
            };
            let mut rt = run(page, |p: &Built, _| (p.build)(&p.kit), (460.0, 520.0));
            rt.set_srgb_blend(true);
            let pixels = picture(&mut rt, (460, 520));
            assert!(!seen.contains(&pixels), "{} looks the same", story.id);
            let name = if dark { "dark" } else { "light" };
            save(&format!("{}-{name}", story.id), &pixels, (460, 520));
            seen.push(pixels);
        }
    }
}

struct Built {
    kit: Kit,
    build: fn(&Kit) -> El,
}

fn picture<S>(rt: &mut Runtime<S>, size: (u32, u32)) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        size,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(name: &str, pixels: &[u8], size: (u32, u32)) {
    let folder =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/design-layer");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, pixels).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}
