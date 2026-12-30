//! The token groups and the story catalogue (`token-contract-and-stories@v2`). The tests also write a
//! picture of every story to `target/gallery/stories/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "stories",
    feature = "data-grid",
    feature = "charts-core",
    feature = "planning",
    feature = "document-view",
    feature = "diagrams"
))]

use std::collections::BTreeSet;
use std::path::Path;

use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune_kit_extended::rune::{Color, Cx, El, Env, Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::stories::{Story, stories};
use rune_kit_extended::view::tokens::{
    ChartTokens, DocumentTokens, GraphTokens, GridTokens, PatternTokens, PlanningTokens,
};
use serde_json::Value;

const CATALOG: &str = include_str!("../docs/specs/token-contract-and-stories/v2/interfaces.toml");
/// The catalog of the grid, which changes how one token is derived.
const GRID: &str = include_str!("../docs/specs/data-grid/v3/interfaces.toml");
const SIZE: (u32, u32) = (420, 620);

/// Group, field and value of every token; the items of an array one after the other.
type Values = Vec<(&'static str, &'static str, Vec<f32>)>;

macro_rules! group {
    ($name:ident, $type:ident, colors: $($color:ident),*; arrays: $($array:ident),*; sizes: $($size:ident),*) => {
        fn $name(kit: &Kit) -> Values {
            let t = kit.ext::<$type>();
            let group = stringify!($type);
            let colors: Values = vec![$((group, stringify!($color), parts(t.$color))),*];
            let arrays: Vec<Values> =
                vec![$(t.$array.map(|c| (group, stringify!($array), parts(c))).to_vec()),*];
            let sizes: Values = vec![$((group, stringify!($size), vec![t.$size])),*];
            [colors, arrays.concat(), sizes].concat()
        }
    };
}

group!(patterns, PatternTokens,
    colors: section_label, step_done, step_current, step_upcoming, step_error, empty_icon, error_icon;
    arrays: ;
    sizes: label_width);
group!(grid, GridTokens,
    colors: header_bg, header_text, line, stripe, row_hover, selection, focus, pending, error, pinned_edge, total_bg, total_text;
    arrays: ;
    sizes: row_height);
group!(chart, ChartTokens,
    colors: background, axis, grid_line, label, sequential_low, sequential_high, diverging_low, diverging_middle, diverging_high, gain, loss, missing, crosshair, selection, annotation;
    arrays: series;
    sizes: line_width, marker_size);
group!(planning, PlanningTokens,
    colors: working, non_working, label, task, summary, milestone, baseline, open, dependency, today, conflict, preview, pending;
    arrays: ;
    sizes: bar_height);
group!(document, DocumentTokens,
    colors: outline_text, outline_current, outline_marker, search_match, search_current, embed_frame, embed_error;
    arrays: ;
    sizes: content_width);
group!(graph, GraphTokens,
    colors: node_bg, node_border, node_text, edge, edge_label, group_bg, highlight, error;
    arrays: ;
    sizes: );

fn values(kit: &Kit) -> Values {
    [patterns, grid, chart, planning, document, graph]
        .iter()
        .flat_map(|group| group(kit))
        .collect()
}

/// `(field, derivation)` of the fields that `data-grid@v3` derives in another way.
const CHANGED: [(&str, &str); 1] = [("total_bg", "c.layer_01")];

/// `(group, field, role, derivation)` of every field of the catalog.
fn catalog() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    let quoted = |line: &'static str, key: &str| {
        let rest = line.split_once(&format!("{key} = \"")).unwrap().1;
        rest.split_once('"').unwrap().0
    };
    let mut group = "";
    let mut out = Vec::new();
    for line in CATALOG.lines() {
        if line.starts_with("type = \"") && line.contains("Tokens") {
            group = quoted(line, "type");
        } else if line.starts_with("  { field = ") {
            let field = quoted(line, "field");
            let own = CHANGED.iter().find(|(name, _)| *name == field);
            let derive = own.map_or_else(|| quoted(line, "derive"), |(_, own)| own);
            out.push((group, field, quoted(line, "role"), derive));
        }
    }
    out
}

fn srgb_encode(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn srgb_decode(v: f32) -> f32 {
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// `top` over an opaque `below`, blended in encoded sRGB (`contrast.blending`).
fn over(top: &[f32], below: [f32; 3]) -> [f32; 3] {
    [0, 1, 2]
        .map(|i| srgb_decode(srgb_encode(top[i]) * top[3] + srgb_encode(below[i]) * (1.0 - top[3])))
}

fn contrast(a: [f32; 3], b: [f32; 3]) -> f32 {
    let [x, y] = [a, b].map(|c| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2] + 0.05);
    x.max(y) / x.min(y)
}

fn parts(c: Color) -> Vec<f32> {
    vec![c.r, c.g, c.b, c.a]
}

#[test]
fn tcs001_the_groups_have_the_fields_of_the_catalog() {
    let have: BTreeSet<_> = values(&Kit::neutral(false))
        .iter()
        .map(|v| (v.0, v.1))
        .collect();
    let want: BTreeSet<_> = catalog().iter().map(|c| (c.0, c.1)).collect();
    assert_eq!(have, want);
    assert_eq!(want.len(), 69);
}

#[test]
fn tcs006_the_neutral_values_are_legible() {
    for dark in [false, true] {
        let kit = Kit::neutral(dark);
        let base = over(&parts(kit.c.bg_base), [1.0; 3]);
        let all = values(&kit);
        for (group, field, role, _) in catalog() {
            for (_, _, value) in all.iter().filter(|v| (v.0, v.1) == (group, field)) {
                if role == "size" {
                    assert!(value[0].is_finite() && value[0] > 0.0, "{group}.{field}");
                    continue;
                }
                let (kind, on) = role.split_once(" on ").unwrap_or((role, ""));
                let below = match all.iter().find(|v| (v.0, v.1) == (group, on)) {
                    Some((_, _, on)) => over(on, base),
                    None => base,
                };
                let (ratio, needed) = match kind {
                    "text" => (contrast(over(value, below), below), 4.5),
                    "mark" => (contrast(over(value, below), below), 3.0),
                    "surface" => {
                        let surface = over(value, base);
                        (
                            contrast(over(&parts(kit.c.text_base), surface), surface),
                            4.5,
                        )
                    }
                    "decoration" => continue,
                    other => panic!("role {other}"),
                };
                assert!(
                    ratio >= needed,
                    "{group}.{field}, dark {dark}: {ratio:.2} < {needed}"
                );
            }
        }
    }
}

/// A list of six-digit colors of `[series_colors]` in the catalog.
fn series_colors(key: &str) -> Vec<Color> {
    let table = CATALOG.split_once("\n[series_colors]\n").unwrap().1;
    let line = table
        .lines()
        .find(|l| l.starts_with(&format!("{key} = ")))
        .unwrap();
    let digits = line.split('"').skip(1).step_by(2);
    digits
        .map(|d| Color::srgb(u32::from_str_radix(d, 16).unwrap()))
        .collect()
}

/// A number or a matrix of `[series_distance]`, as its numbers.
fn distances(key: &str) -> Vec<f32> {
    let table = CATALOG.split_once("\n[series_distance]\n").unwrap().1;
    let start = format!("{key} = ");
    let line = table.lines().find_map(|l| l.strip_prefix(&start)).unwrap();
    line.split([',', '[', ']', ' '])
        .filter(|part| !part.is_empty())
        .map(|part| part.parse().unwrap())
        .collect()
}

fn times(matrix: &[f32], v: [f32; 3]) -> [f32; 3] {
    [0, 3, 6].map(|i| matrix[i] * v[0] + matrix[i + 1] * v[1] + matrix[i + 2] * v[2])
}

/// Linear sRGB in OKLab.
fn oklab(rgb: [f32; 3]) -> [f32; 3] {
    let cones = [
        0.412_221_46,
        0.536_332_55,
        0.051_445_995,
        0.211_903_5,
        0.680_699_5,
        0.107_396_96,
        0.088_302_46,
        0.281_718_85,
        0.629_978_7,
    ];
    let lab = [
        0.210_454_26,
        0.793_617_8,
        -0.004_072_047,
        1.977_998_5,
        -2.428_592_2,
        0.450_593_7,
        0.025_904_037,
        0.782_771_77,
        -0.808_675_77,
    ];
    times(&lab, times(&cones, rgb.map(|c| c.max(0.0))).map(f32::cbrt))
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let [a, b] = [a, b].map(oklab);
    let square: f32 = a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum();
    100.0 * square.sqrt()
}

#[test]
fn tcs020_the_series_are_the_accent_and_four_colors_of_the_appearance() {
    for (dark, key) in [(false, "light"), (true, "dark")] {
        let mut kit = Kit::neutral(dark);
        kit.c.text_accent = kit.c.danger.fg;
        let [first, rest @ ..] = kit.ext::<ChartTokens>().series;
        assert_eq!(first, kit.c.danger.fg);
        assert_eq!(rest.to_vec(), series_colors(key));
    }
}

#[test]
fn tcs021_tcs022_series_differ_from_each_other_and_from_states() {
    let limit = |key| distances(key)[0];
    for dark in [false, true] {
        let kit = Kit::neutral(dark);
        let rgb = |c: Color| [c.r, c.g, c.b];
        let series = kit.ext::<ChartTokens>().series.map(rgb);
        for (i, a) in series.iter().enumerate() {
            for b in &series[..i] {
                let far = distance(*a, *b);
                assert!(far >= limit("any_two_series"), "{far} {dark} {i}");
                for eye in ["protanopia", "deuteranopia"] {
                    let seen = |c: &[f32; 3]| times(&distances(eye), *c);
                    let far = distance(seen(a), seen(b));
                    let least = limit("any_two_series_red_green");
                    assert!(far >= least, "{eye} {far} {dark} {i}");
                }
            }
            let c = &kit.c;
            for state in [c.warning.icon, c.success.icon, c.danger.icon] {
                let far = distance(*a, rgb(state));
                assert!(far >= limit("series_to_state"), "{far} {dark} {i}");
            }
        }
    }
}

/// The fields whose value differs between two kits.
fn changed(a: &Kit, b: &Kit) -> BTreeSet<(&'static str, &'static str)> {
    let (a, b) = (values(a), values(b));
    a.iter()
        .zip(&b)
        .filter(|(a, b)| a != b)
        .map(|(a, _)| (a.0, a.1))
        .collect()
}

/// A change of one palette color, by its name in the catalog.
type Change = (&'static str, fn(&mut Kit, Color));

#[test]
fn tcs007_derived_fields_follow_the_kit_and_no_other_changes() {
    let changes: [Change; 20] = [
        ("c.text_base", |k, c| k.c.text_base = c),
        ("c.text_muted", |k, c| k.c.text_muted = c),
        ("c.text_accent", |k, c| k.c.text_accent = c),
        ("c.icon_base", |k, c| k.c.icon_base = c),
        ("c.icon_muted", |k, c| k.c.icon_muted = c),
        ("c.icon_faint", |k, c| k.c.icon_faint = c),
        ("c.icon_accent", |k, c| k.c.icon_accent = c),
        ("c.border_muted", |k, c| k.c.border_muted = c),
        ("c.border_base", |k, c| k.c.border_base = c),
        ("c.border_focus", |k, c| k.c.border_focus = c),
        ("c.bg_base", |k, c| k.c.bg_base = c),
        ("c.bg_accent", |k, c| k.c.bg_accent = c),
        ("c.layer_01", |k, c| k.c.layer_01 = c),
        ("c.layer_02", |k, c| k.c.layer_02 = c),
        ("c.layer_03", |k, c| k.c.layer_03 = c),
        ("c.hover", |k, c| k.c.hover = c),
        ("c.success.icon", |k, c| k.c.success.icon = c),
        ("c.warning.icon", |k, c| k.c.warning.icon = c),
        ("c.danger.icon", |k, c| k.c.danger.icon = c),
        ("c.info.icon", |k, c| k.c.info.icon = c),
    ];
    let base = Kit::neutral(false);
    let other = Color {
        r: 0.7,
        g: 0.1,
        b: 0.6,
        a: 1.0,
    };
    let mut covered = BTreeSet::new();
    for (field, own) in CHANGED {
        let line = format!("\"GridTokens.{field}\" = \"{own}\"");
        assert!(GRID.contains(&line), "{line} stands in the catalog");
    }
    for (source, set) in changes {
        let mut kit = Kit::neutral(false);
        set(&mut kit, other);
        let names = |d: &str| d.split([',', ' ']).any(|word| word == source);
        let want: BTreeSet<_> = catalog()
            .iter()
            .filter(|c| names(c.3))
            .map(|c| (c.0, c.1))
            .collect();
        assert!(!want.is_empty(), "{source} is used");
        assert_eq!(changed(&base, &kit), want, "{source}");
        covered.extend(want);
    }
    // The two fields left over derive from colors that no other field uses.
    let rest = catalog()
        .iter()
        .filter(|c| c.2 != "size" && !covered.contains(&(c.0, c.1)))
        .count();
    assert_eq!(rest, 2);
}

#[test]
fn tcs004_a_theme_overrides_one_field_and_derives_the_others() {
    let kit = Kit::neutral(true);
    let derived = GridTokens::derive(&kit);
    let focus = kit.c.danger.icon;
    let themed = kit.clone().with_ext(GridTokens {
        focus,
        ..derived.clone()
    });
    assert_eq!(
        changed(&kit, &themed),
        BTreeSet::from([("GridTokens", "focus")])
    );
    assert_eq!(*themed.ext::<GridTokens>(), GridTokens { focus, ..derived });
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

fn drawn(story: Story, kit: &Kit) -> Runtime<App> {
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
    rt
}

/// The picture as RGBA bytes.
fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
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
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

fn holds(node: &Value, role: &str, name: &str) -> bool {
    match node {
        Value::Object(map) => {
            (node["role"] == role && node["name"] == name)
                || map.values().any(|v| holds(v, role, name))
        }
        Value::Array(all) => all.iter().any(|v| holds(v, role, name)),
        _ => false,
    }
}

/// Neutral light with other colors in every field that a derivation uses (`test_kit`).
fn test_kit() -> Kit {
    let mut kit = Kit::neutral(false);
    let c = &mut kit.c;
    let fields = [
        &mut c.text_base,
        &mut c.text_muted,
        &mut c.text_accent,
        &mut c.icon_base,
        &mut c.icon_muted,
        &mut c.icon_faint,
        &mut c.icon_accent,
        &mut c.border_muted,
        &mut c.border_base,
        &mut c.border_focus,
        &mut c.bg_base,
        &mut c.bg_accent,
        &mut c.layer_01,
        &mut c.layer_02,
        &mut c.layer_03,
        &mut c.hover,
        &mut c.success.icon,
        &mut c.warning.icon,
        &mut c.warning.bg,
        &mut c.danger.icon,
        &mut c.danger.fg,
        &mut c.info.icon,
    ];
    for (i, field) in fields.into_iter().enumerate() {
        let i = i as f32;
        *field = Color {
            r: (0.17 * i) % 1.0,
            g: (0.41 * i + 0.2) % 1.0,
            b: (0.73 * i + 0.5) % 1.0,
            a: 1.0,
        };
    }
    kit
}

#[test]
fn tcs014_to_tcs016_the_list_holds_the_six_specimens() {
    let list = stories();
    let ids: Vec<_> = list.iter().map(|s| s.id).collect();
    let unique: BTreeSet<_> = ids.iter().collect();
    assert_eq!(unique.len(), ids.len());
    let ids: Vec<_> = ids
        .into_iter()
        .filter(|id| id.starts_with("tokens."))
        .collect();
    let groups = ["patterns", "grid", "chart", "planning", "document", "graph"];
    assert_eq!(ids, groups.map(|g| format!("tokens.{g}.default")));
    for story in &list {
        assert_eq!(story.id.split('.').count(), 3);
        assert!(story.id.ends_with(story.variant), "{}", story.id);
        assert!(!story.expected.is_empty() && !story.states.is_empty());
    }
}

/// The views that take their data from a host have stories of their own (`RKA-052`).
#[test]
fn plv_each_planning_view_has_a_story() {
    let ids: Vec<_> = stories().iter().map(|s| s.id).collect();
    for id in [
        "planning.resources.day",
        "planning.calendar.month",
        "planning.roadmap.month",
    ] {
        assert!(ids.contains(&id), "{id}");
    }
}

#[test]
fn tcs014_the_list_is_in_the_order_of_the_features() {
    let order = [
        "patterns",
        "special-inputs",
        "workbench",
        "data-grid",
        "charts-core",
        "charts-financial",
        "charts-statistical",
        "charts-network",
        "planning",
        "document-view",
        "diagrams",
        "embeds",
        "export",
        "charts-special",
        "mobile",
        "node-editor",
        "maps",
        "scheduling",
        "exchange",
        "print",
        "editors",
        "viewers",
        "notices",
        "assistant",
        "operations",
    ];
    let ranks: Vec<_> = stories()
        .iter()
        .map(|s| order.iter().position(|f| *f == s.feature).unwrap())
        .collect();
    assert!(ranks.is_sorted(), "{ranks:?}");
}

#[test]
fn tcs015_each_identity_has_three_parts_of_small_letters() {
    // `stories.id_pattern` of the catalog, spelled out.
    for story in stories() {
        let parts: Vec<_> = story.id.split('.').collect();
        assert_eq!(parts.len(), 3, "{}", story.id);
        for part in parts {
            let small = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
            assert!(
                part.starts_with(|c: char| c.is_ascii_lowercase()),
                "{}",
                story.id
            );
            assert!(part.chars().all(small), "{}", story.id);
        }
    }
}

#[test]
fn rka052_the_views_have_their_stories() {
    let ids: Vec<_> = stories()
        .iter()
        .map(|s| s.id)
        .filter(|id| {
            ["workbench.", "planning.", "document."]
                .iter()
                .any(|area| id.starts_with(area))
        })
        .collect();
    let mut want = vec![
        "planning.resources.day",
        "planning.capacity.week",
        "planning.calendar.month",
        "planning.roadmap.month",
        "planning.network.default",
        "planning.gantt.reading",
        "planning.gantt.editing",
        "document.viewer.search",
    ];
    if cfg!(feature = "embeds") {
        want.push("document.embed.blocks");
    }
    if cfg!(feature = "workbench") {
        want.insert(0, "workbench.dashboard.columns");
        want.insert(1, "workbench.docking.tabs");
        want.insert(2, "workbench.ribbon.groups");
    }
    assert_eq!(ids, want);
}

/// The accessible names of the texts in a tree, in order.
fn texts(node: &Value, out: &mut Vec<String>) {
    match node {
        Value::Object(map) => {
            if let Some(name) = map.get("name").and_then(Value::as_str) {
                out.push(name.to_owned());
            }
            map.values().for_each(|v| texts(v, out));
        }
        Value::Array(all) => all.iter().for_each(|v| texts(v, out)),
        _ => {}
    }
}

/// A theme's gallery has a state of its own type: a handler or row of a story that expects another
/// one would stop it.
#[test]
fn rka052_no_story_stops_the_window_when_it_is_used() {
    for story in stories() {
        let mut rt = drawn(story, &Kit::neutral(false));
        for y in (8..SIZE.1).step_by(24) {
            for x in (8..SIZE.0).step_by(60) {
                let (x, y) = (x as f32, y as f32);
                rt.pointer_move(x, y);
                rt.pointer_down(x, y);
                rt.pointer_up(x, y);
            }
            rt.frame(1.0 / 60.0);
        }
        for key in [Key::Tab, Key::Down, Key::Text("a".into()), Key::Enter] {
            let mods = Mods::default();
            rt.key(KeyEvent { key, mods });
            rt.frame(1.0 / 60.0);
        }
    }
}

#[test]
fn tcs018_an_override_in_every_group_leaves_the_other_rows() {
    let kit = Kit::neutral(false);
    let color = kit.c.danger.fg;
    macro_rules! themed {
        ($type:ident, $field:ident) => {
            kit.clone().with_ext($type {
                $field: color,
                ..$type::derive(&kit)
            })
        };
    }
    let cases = [
        ("patterns", "step_done", themed!(PatternTokens, step_done)),
        ("grid", "line", themed!(GridTokens, line)),
        ("chart", "axis", themed!(ChartTokens, axis)),
        ("planning", "task", themed!(PlanningTokens, task)),
        (
            "document",
            "embed_frame",
            themed!(DocumentTokens, embed_frame),
        ),
        ("graph", "edge", themed!(GraphTokens, edge)),
    ];
    for (group, field, themed) in cases {
        let id = format!("tokens.{group}.default");
        let story = stories().into_iter().find(|s| s.id == id).unwrap();
        let (mut a, mut b) = (drawn(story, &kit), drawn(story, &themed));
        let [x, y, w, h] = a
            .presented(&format!("{id}/{field}/swatch"))
            .unwrap()
            .0
            .map(|v| v as usize);
        let (before, after) = (picture(&mut a), picture(&mut b));
        let width = SIZE.0 as usize;
        let differing: Vec<_> = (0..before.len() / 4)
            .filter(|i| before[i * 4..i * 4 + 4] != after[i * 4..i * 4 + 4])
            .map(|i| (i % width, i / width))
            .collect();
        assert!(!differing.is_empty(), "{id}: the swatch changes");
        let inside =
            |&(px, py): &(usize, usize)| (x..=x + w).contains(&px) && (y..=y + h).contains(&py);
        assert!(differing.iter().all(inside), "{id}: nothing else changes");
        let (mut names, mut other) = (Vec::new(), Vec::new());
        texts(
            &serde_json::from_str(&a.accessibility_json().to_string()).unwrap(),
            &mut names,
        );
        texts(
            &serde_json::from_str(&b.accessibility_json().to_string()).unwrap(),
            &mut other,
        );
        assert_eq!(names, other, "{id}");
    }
}

#[test]
fn tcs017_and_tcs019_every_story_is_drawn_with_three_kits() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/stories");
    let kits = [
        ("light", Kit::neutral(false)),
        ("dark", Kit::neutral(true)),
        ("test", test_kit()),
    ];
    for story in stories() {
        let mut seen = Vec::new();
        for (name, kit) in &kits {
            let mut rt = drawn(story, kit);
            let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
            for (role, label) in story.expected {
                assert!(
                    holds(&tree, role, label),
                    "{} {name}: {role} {label}",
                    story.id
                );
            }
            let pixels = picture(&mut rt);
            assert_eq!(
                pixels,
                picture(&mut drawn(story, kit)),
                "{} {name}",
                story.id
            );
            let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels);
            write(&folder, &format!("{}-{name}.png", story.id), &png.unwrap());
            assert!(
                !seen.contains(&pixels),
                "{} looks the same in {name}",
                story.id
            );
            seen.push(pixels);
        }
    }
}

#[test]
fn tcs018_an_override_shows_in_its_own_swatch_only() {
    let story = stories()
        .into_iter()
        .find(|s| s.id == "tokens.grid.default")
        .unwrap();
    let kit = Kit::neutral(false);
    let focus = kit.c.danger.fg;
    let themed = kit.clone().with_ext(GridTokens {
        focus,
        ..GridTokens::derive(&kit)
    });
    let (mut a, mut b) = (drawn(story, &kit), drawn(story, &themed));
    let [x, y, w, h] = a
        .presented("tokens.grid.default/focus/swatch")
        .unwrap()
        .0
        .map(|v| v as usize);
    let (before, after) = (picture(&mut a), picture(&mut b));
    let width = SIZE.0 as usize;
    let differing: Vec<_> = (0..before.len() / 4)
        .filter(|i| before[i * 4..i * 4 + 4] != after[i * 4..i * 4 + 4])
        .map(|i| (i % width, i / width))
        .collect();
    assert!(
        differing.contains(&(x + w / 2, y + h / 2)),
        "the swatch has the new color"
    );
    let inside =
        |&(px, py): &(usize, usize)| (x..=x + w).contains(&px) && (y..=y + h).contains(&py);
    assert!(differing.iter().all(inside), "nothing else changes");
}

/// The highest contrast with the background in the first three pixels from the left edge of the
/// element, at half its height.
fn edge_contrast(rt: &mut Runtime<App>, key: &str) -> f32 {
    let place = rt.presented(key).unwrap().0.map(|v| v as usize);
    let pixels = picture(rt);
    let at = |x: usize, y: usize| {
        let i = (y * SIZE.0 as usize + x) * 4;
        [0, 1, 2].map(|c| srgb_decode(f32::from(pixels[i + c]) / 255.0))
    };
    let (background, y) = (at(1, 1), place[1] + place[3] / 2);
    (place[0]..place[0] + 3)
        .map(|x| contrast(at(x, y), background))
        .fold(0.0, f32::max)
}

#[test]
fn nav010_the_ring_of_the_current_page_can_be_seen() {
    let story = stories()
        .into_iter()
        .find(|s| s.id == "patterns.pagination.middle")
        .unwrap();
    for dark in [false, true] {
        let mut rt = drawn(story, &Kit::neutral(dark));
        let ring = edge_contrast(&mut rt, "pages/page-5");
        assert!(ring >= 3.0, "dark {dark}: {ring:.2}");
        assert!(
            edge_contrast(&mut rt, "pages/page-6") < 1.1,
            "only the current page has a ring"
        );
    }
}
