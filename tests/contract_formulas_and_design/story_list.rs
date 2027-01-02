//! `token-contract-and-stories@v3`: the contract document and the list of stories.

use std::collections::BTreeSet;

use rune_kit_extended::rune::{Color, Cx, El, Env, Runtime, col};
use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::stories::{Story, stories};
use rune_kit_extended::view::tokens::{
    ChartTokens, DocumentTokens, GraphTokens, GridTokens, PatternTokens, PlanningTokens,
};

use crate::colors::near;
use crate::common::{Ink, SHARP, keyed};
use crate::support::{node, settle};

/// The fields of the six groups, in the order of the catalog.
const GROUPS: [(&str, &str, &str); 6] = [
    (
        "PatternTokens",
        "tokens.patterns.default",
        "section_label step_done step_current step_upcoming step_error empty_icon error_icon label_width",
    ),
    (
        "GridTokens",
        "tokens.grid.default",
        "header_bg header_text line stripe row_hover selection focus pending error pinned_edge total_bg total_text row_height",
    ),
    (
        "ChartTokens",
        "tokens.chart.default",
        "background axis grid_line label series sequential_low sequential_high diverging_low diverging_middle diverging_high gain loss missing crosshair selection annotation guide_width axis_width outline_width line_width strong_width marker_size area_share",
    ),
    (
        "PlanningTokens",
        "tokens.planning.default",
        "working non_working label task summary milestone baseline open dependency today conflict preview pending bar_height",
    ),
    (
        "DocumentTokens",
        "tokens.document.default",
        "outline_text outline_current outline_marker search_match search_current embed_frame embed_error content_width",
    ),
    (
        "GraphTokens",
        "tokens.graph.default",
        "node_bg node_border node_text edge edge_label group_bg highlight error edge_width edge_strong",
    ),
];

const SIZES: [&str; 13] = [
    "label_width",
    "row_height",
    "guide_width",
    "axis_width",
    "outline_width",
    "line_width",
    "strong_width",
    "marker_size",
    "area_share",
    "bar_height",
    "content_width",
    "edge_width",
    "edge_strong",
];

#[allow(clippy::disallowed_methods)]
fn document() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/token-contract.md");
    std::fs::read_to_string(path).unwrap()
}

/// The rows of the section of a group, each as its cells.
fn section(document: &str, group: &str) -> Vec<Vec<String>> {
    let head = format!("## {group}");
    let after = document
        .lines()
        .skip_while(|l| l.trim_end() != head)
        .skip(1);
    let lines = after
        .take_while(|l| !l.starts_with("## "))
        .filter(|l| l.starts_with('|'));
    let cells = |l: &str| -> Vec<String> {
        let inner = l.trim().trim_start_matches('|').trim_end_matches('|');
        inner.split('|').map(|c| c.trim().to_owned()).collect()
    };
    lines.map(cells).collect()
}

/// `TCS-010`, `TCS-011`, J1.1: a section for each group, a row of seven cells for each field.
#[test]
fn tcs010_the_document_has_a_row_for_each_field() {
    let document = document();
    let header = [
        "Field",
        "Purpose",
        "Type",
        "Unit",
        "Neutral derivation",
        "Appearances and states",
        "When omitted",
    ];
    for (group, _, fields) in GROUPS {
        let rows = section(&document, group);
        assert!(rows.len() > 2, "no section for {group}");
        assert_eq!(rows[0], header, "{group}");
        for field in fields.split(' ') {
            let name = format!("`{field}`");
            let found: Vec<_> = rows.iter().filter(|r| r[0] == name).collect();
            assert_eq!(found.len(), 1, "{group}.{field}");
            assert_eq!(found[0].len(), 7, "{group}.{field}");
            assert!(found[0].iter().all(|c| !c.is_empty()), "{group}.{field}");
            let size = SIZES.contains(&field);
            // `area_share` is a share and no length, so its unit is open.
            if field != "area_share" {
                assert_eq!(
                    found[0][3],
                    if size { "points" } else { "—" },
                    "{group}.{field}"
                );
            }
        }
    }
    let places = GROUPS.map(|(group, ..)| document.find(&format!("\n## {group}\n")).expect(group));
    assert!(places.is_sorted(), "the order of the catalog");
}

/// `DSL-013`: the document describes the fields of the layer as well.
#[test]
fn dsl013_the_document_describes_the_layer() {
    let document = document();
    for (group, fields) in [
        (
            "Space",
            "s1 s9 hairline control related group section panel page",
        ),
        (
            "TextRoles",
            "display h1 h2 h3 h4 h5 body_large body caption overline code families",
        ),
        (
            "ShapeRoles",
            "small control panel overlay full line line_strong",
        ),
        ("Level", "surface rim shadow"),
        ("Size", "row touch reading content gutter"),
        ("Breakpoint", "small medium large wide"),
        ("MotionRoles", "micro standard expand page enter leave"),
        (
            "StateRoles",
            "control_edge text_quiet focus focus_width focus_offset disabled_opacity on_success on_warning on_danger on_info",
        ),
        ("Scrim", "dialog palette image"),
        ("IconRoles", "small regular large sign stroke"),
    ] {
        let rows = section(&document, group);
        for field in fields.split(' ') {
            let name = format!("`{field}`");
            let found: Vec<_> = rows.iter().filter(|r| r[0] == name).collect();
            assert_eq!(found.len(), 1, "{group}.{field}");
            assert!(found[0].iter().all(|c| !c.is_empty()), "{group}.{field}");
        }
    }
}

/// Whether a part of an identity is a small letter with small letters, digits and `-` behind it.
fn is_part(part: &str) -> bool {
    part.starts_with(|c: char| c.is_ascii_lowercase())
        && part
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// `TCS-013`, `TCS-014`, `TCS-015`, `TCS-016`, J3.2: the list, its identities and the six specimens in their order.
#[test]
fn tcs015_identities_match_and_are_unique() {
    let all: Vec<Story> = stories();
    let mut seen = BTreeSet::new();
    for story in &all {
        let parts: Vec<&str> = story.id.split('.').collect();
        assert!(
            parts.len() == 3 && parts.iter().all(|p| is_part(p)),
            "{}",
            story.id
        );
        assert!(seen.insert(story.id), "{} stands twice", story.id);
        assert!(
            !story.feature.is_empty() && !story.component.is_empty(),
            "{}",
            story.id
        );
        assert!(!story.expected.is_empty(), "{}", story.id);
    }
    let ids = GROUPS.map(|(_, id, _)| id);
    let found: Vec<&Story> = all.iter().filter(|s| ids.contains(&s.id)).collect();
    assert_eq!(found.iter().map(|s| s.id).collect::<Vec<_>>(), ids);
    let features = [
        "patterns",
        "data-grid",
        "charts-core",
        "planning",
        "document-view",
        "diagrams",
    ];
    for (i, story) in found.iter().enumerate() {
        assert_eq!(story.feature, features[i], "{}", story.id);
        assert_eq!(story.component, GROUPS[i].0, "{}", story.id);
        assert_eq!(story.expected, [("group", GROUPS[i].0)], "{}", story.id);
    }
}

struct Stage {
    kit: Kit,
    build: fn(&Kit) -> El,
}

fn stage_view(s: &Stage, _: &mut Cx<Stage>) -> El {
    col().w_full().h_full().child((s.build)(&s.kit))
}

fn draw(story: &Story, kit: &Kit) -> Runtime<Stage> {
    let state = Stage {
        kit: kit.clone(),
        build: story.build,
    };
    let mut rt = Runtime::new(
        state,
        stage_view,
        (900.0, 1200.0),
        Env::new(kit.dark, SHARP),
    );
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

/// The `Kit` of `test_kit`: other colors that differ in pairs, for every field that a derivation uses.
fn test_kit() -> Kit {
    let mut kit = Kit::neutral(false);
    let c = &mut kit.c;
    for (i, field) in [
        &mut c.text_muted,
        &mut c.success.icon,
        &mut c.icon_accent,
        &mut c.icon_muted,
        &mut c.danger.icon,
        &mut c.layer_01,
        &mut c.border_muted,
        &mut c.hover,
        &mut c.bg_accent,
        &mut c.border_focus,
        &mut c.warning.icon,
        &mut c.icon_faint,
        &mut c.text_base,
        &mut c.bg_base,
        &mut c.text_accent,
        &mut c.layer_03,
        &mut c.info.icon,
        &mut c.icon_base,
        &mut c.warning.bg,
        &mut c.border_base,
        &mut c.danger.fg,
        &mut c.layer_02,
    ]
    .into_iter()
    .enumerate()
    {
        let i = u8::try_from(i).unwrap();
        *field = Color::srgb_u8(10 + 11 * i, 250 - 9 * i, 40 + 7 * i);
    }
    kit
}

/// `TCS-017`, J3.3: each story has the roles and names of `expected`, with neutral light, neutral dark and another `Kit`.
#[test]
fn tcs017_each_story_is_drawn() {
    for kit in [Kit::neutral(false), Kit::neutral(true), test_kit()] {
        for story in stories() {
            let mut rt = draw(&story, &kit);
            for (role, name) in story.expected {
                let _ = node(&mut rt, role, name);
            }
        }
    }
}

fn story(id: &str) -> Story {
    let all = stories().into_iter();
    let mut all = all.filter(|s| s.id == id);
    all.next().unwrap_or_else(|| panic!("no story {id}"))
}

/// `TCS-016`: a specimen has a row for each field, in order, with a swatch or five or a bar.
#[test]
fn tcs016_a_specimen_shows_every_field() {
    for (group, id, fields) in GROUPS {
        let mut rt = draw(&story(id), &Kit::neutral(false));
        let _ = node(&mut rt, "group", group);
        let mut below = f32::MIN;
        for field in fields.split(' ') {
            let row = keyed(&rt, &format!("{id}/{field}"));
            assert!(row.rect[1] > below, "{id}/{field} is out of order");
            below = row.rect[1];
            let named = rt.elements().into_iter().any(|e| {
                let inside = e.rect[1] >= row.rect[1] - 0.5
                    && e.rect[1] + e.rect[3] <= row.rect[1] + row.rect[3] + 0.5;
                inside && e.text.as_deref() == Some(field)
            });
            assert!(named, "{id}/{field} has no name");
            if field == "series" {
                for i in 0..5 {
                    let _ = keyed(&rt, &format!("{id}/{field}/swatch-{i}"));
                }
            } else if !SIZES.contains(&field) {
                let _ = keyed(&rt, &format!("{id}/{field}/swatch"));
            }
        }
    }
}

/// `TCS-018`, J3.4: an overridden field shows in its own row only.
#[test]
fn tcs018_a_specimen_shows_the_values_of_the_kit() {
    let kit = Kit::neutral(false);
    let other = Color::srgb(0x12_34_56);
    let themed = kit.with_ext(GridTokens {
        focus: other,
        ..GridTokens::derive(&kit)
    });
    let (id, fields) = (GROUPS[1].1, GROUPS[1].2);
    let (before, after) = (draw(&story(id), &kit), draw(&story(id), &themed));
    for field in fields.split(' ').filter(|f| !SIZES.contains(f)) {
        let key = format!("{id}/{field}/swatch");
        let (old, new) = (keyed(&before, &key).fill, keyed(&after, &key).fill);
        let expected = if field == "focus" { other } else { old };
        assert!(near(new, expected), "{field}: {new:?}");
    }
    let drawn = draw(&story(id), &test_kit());
    let tokens = GridTokens::derive(&test_kit());
    for (field, color) in [
        ("focus", tokens.focus),
        ("error", tokens.error),
        ("stripe", tokens.stripe),
    ] {
        assert!(
            near(keyed(&drawn, &format!("{id}/{field}/swatch")).fill, color),
            "{field}"
        );
    }
}

/// `TCS-019`, J3.5: the same story with the same `Kit` gives the same picture.
#[test]
fn tcs019_a_story_gives_the_same_picture_twice() {
    for (_, id, _) in GROUPS {
        let (one, two) = (story(id), story(id));
        let kit = Kit::neutral(true);
        let (one, two) = (
            Ink::of(&mut draw(&one, &kit)),
            Ink::of(&mut draw(&two, &kit)),
        );
        assert!(one.same(&two), "{id}");
    }
}

/// The colors and the sizes of a group, by the names of their fields.
type Values = (Vec<(&'static str, Color)>, Vec<(&'static str, f32)>);

fn values(kit: &Kit) -> [Values; 6] {
    macro_rules! values {
        ($kit:expr, $group:ident: $($color:ident),*; $($size:ident),*) => {{
            let tokens = $group::derive($kit);
            (
                vec![$((stringify!($color), tokens.$color)),*],
                vec![$((stringify!($size), tokens.$size)),*],
            )
        }};
    }
    [
        values!(kit, PatternTokens: section_label, step_done, step_current, step_upcoming, step_error, empty_icon, error_icon; label_width),
        values!(kit, GridTokens: header_bg, header_text, line, stripe, row_hover, selection, focus, pending, error, pinned_edge, total_bg, total_text; row_height),
        values!(kit, ChartTokens: background, axis, grid_line, label, sequential_low, sequential_high, diverging_low, diverging_middle, diverging_high, gain, loss, missing, crosshair, selection, annotation; guide_width, axis_width, outline_width, line_width, strong_width, marker_size),
        values!(kit, PlanningTokens: working, non_working, label, task, summary, milestone, baseline, open, dependency, today, conflict, preview, pending; bar_height),
        values!(kit, DocumentTokens: outline_text, outline_current, outline_marker, search_match, search_current, embed_frame, embed_error; content_width),
        values!(kit, GraphTokens: node_bg, node_border, node_text, edge, edge_label, group_bg, highlight, error; edge_width, edge_strong),
    ]
}

/// `TCS-016`, `TCS-018`: each swatch has the color of its field, and each size a bar of its length, at most 200 points.
#[test]
fn tcs016_swatches_and_bars_have_the_values() {
    let kit = test_kit();
    for ((group, id, _), (colors, sizes)) in GROUPS.into_iter().zip(values(&kit)) {
        let rt = draw(&story(id), &kit);
        for (field, color) in colors {
            let fill = keyed(&rt, &format!("{id}/{field}/swatch")).fill;
            assert!(near(fill, color), "{group}.{field}: {fill:?}");
        }
        for (field, size) in sizes {
            let row = keyed(&rt, &format!("{id}/{field}")).rect;
            let long = size.min(200.0);
            let bar = rt.elements().into_iter().any(|e| {
                let middle = e.rect[1] + e.rect[3] / 2.0;
                let inside = middle >= row[1] && middle <= row[1] + row[3];
                inside && e.fill.a > 0.0 && (e.rect[2] - long).abs() < 0.6
            });
            assert!(bar, "{group}.{field} has no bar of {long} points");
        }
    }
    let series = ChartTokens::derive(&kit).series;
    let rt = draw(&story(GROUPS[2].1), &kit);
    for (i, color) in series.into_iter().enumerate() {
        let fill = keyed(&rt, &format!("{}/series/swatch-{i}", GROUPS[2].1)).fill;
        assert!(near(fill, color), "series {i}: {fill:?}");
    }
}
