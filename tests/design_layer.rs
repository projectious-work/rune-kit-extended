//! The design layer (`design-layer@v1`) without a window, along the journeys J1 to J4; J5 is in
//! `xtask/tests/no_literal_size.rs`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "data-grid", feature = "charts-core", feature = "planning"))]
#![cfg(all(feature = "workbench", feature = "stories"))]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{CellValue, ColumnSpec, RowSource};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Color, Cx, El, Env, Family, Runtime, col};
use rune_kit_extended::rune_kit::{Button, Checkbox, Kit, KitExt, PaletteSeed};
use rune_kit_extended::view::grid::{DataGrid, DataGridState};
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
        assert_eq!(format!("{:?}", after.ty), format!("{:?}", before.ty));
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
    assert_eq!(neutral.ext::<GridTokens>().row_height, 24.0, "dsl012");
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
    assert_eq!(design.density, Density::Compact);
    let spaced = |d| {
        let s = design.clone().with_density(d).spacing();
        [
            s.hairline, s.control, s.related, s.group, s.section, s.panel, s.page,
        ]
    };
    assert_eq!(
        spaced(Density::Compact),
        [2.0, 3.0, 6.0, 12.0, 18.0, 6.0, 12.0]
    );
    assert_eq!(
        spaced(Density::Regular),
        [2.0, 4.0, 8.0, 16.0, 24.0, 8.0, 16.0]
    );
    assert_eq!(
        spaced(Density::Comfortable),
        [3.0, 5.0, 10.0, 20.0, 30.0, 10.0, 20.0]
    );
    let mut none = design.clone();
    none.space.hairline = 0.0;
    assert_eq!(none.spacing().hairline, 1.0, "never below 1");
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
